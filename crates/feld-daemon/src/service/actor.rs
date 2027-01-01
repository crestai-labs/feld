use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use tokio::sync::Notify;

use crate::store::{
    ActorPatch, ActorWrite, ActorWriteError, LabelWriter, LaunchUpdate, Store, Writer,
};
use feld_core::cron::{last_run_at_or_before, validate_cron, validate_timezone};
use feld_core::id::{valid_key, valid_sender};
use feld_core::model::{
    Actor, ActorKind, DeclarationFields, DeclareAction, FieldChange, Grant, LaunchSpec,
    LaunchSpecPatch, ScheduleDeclaration, ScheduleFields, SchedulePatch,
};
use feld_core::plugin::protocol::ResolveRequest;
use feld_core::plugin::{NODES, Plugins, Registry};
use feld_core::time;

#[derive(Debug, thiserror::Error)]
pub enum ActorError {
    /// The request itself is refused, in the words given.
    #[error("{0}")]
    Invalid(String),
    #[error("Workspace '{0}' was not found")]
    WorkspaceNotFound(String),
    #[error(transparent)]
    Write(#[from] ActorWriteError),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

/// How long a tick may take to fire before the Actor shows it as overdue.
const OVERDUE_AFTER: chrono::Duration = chrono::Duration::seconds(60);

/// What a new Schedule declares: its `timezone` falls back to the daemon's.
pub struct ScheduleRequest {
    pub cron: String,
    pub timezone: Option<String>,
}

/// What a creation declares of an Actor beside its name.
pub struct ActorDeclaration<'a> {
    pub kind: ActorKind,
    pub launch: &'a LaunchSpec,
    pub schedule: Option<ScheduleRequest>,
    /// The grants the declaration gives, kept from a replaced declaration when None.
    pub grants: Option<&'a BTreeSet<Grant>>,
    /// The names of the Actors it accepts Messages from, kept from a replaced declaration
    /// when None.
    pub accept_from: Option<&'a BTreeSet<String>>,
    /// The `name` of the declaration file that declares it, kept from a replaced declaration
    /// when None.
    pub declared_in: Option<&'a str>,
    pub writer: Writer,
}

/// The Schedule a declaration gives a Job. `timezone` and `enabled` left out keep those of
/// the live Schedule; a new Schedule takes the daemon's timezone and is enabled.
pub struct DeclaredSchedule {
    pub cron: String,
    pub timezone: Option<String>,
    pub enabled: Option<bool>,
}

/// What a declaration states of an Actor beside its name. Each field that is None is kept
/// as it is on a live Actor, and takes its default on a new one.
pub struct Declaration<'a> {
    pub kind: ActorKind,
    pub launch: &'a LaunchSpec,
    pub schedule: Option<DeclaredSchedule>,
    pub grants: Option<&'a BTreeSet<Grant>>,
    /// `Some(None)` accepts every Actor of the Workspace.
    pub accept_from: Option<Option<&'a BTreeSet<String>>>,
    pub declared_in: Option<&'a str>,
    pub writer: Writer,
}

/// What declaring an Actor did, or would do.
pub struct Declared {
    pub action: DeclareAction,
    pub fields: Vec<FieldChange>,
    /// The Actor after the write, or, when nothing was written, as it is.
    pub actor: Option<Actor>,
}

/// Actor declarations: their creation, update and deletion, with the Execution Provider's
/// `resolve` of the launchSpec and the wake-up of the Scheduler.
pub struct ActorService {
    store: Arc<Store>,
    registry: Arc<Registry>,
    /// The timezone a Schedule declared without one runs in.
    timezone: String,
    schedule_notify: Arc<Notify>,
    /// When this daemon began serving. A tick before it is one no daemon was there to fire.
    started_at: DateTime<Utc>,
}

impl ActorService {
    pub fn new(
        store: Arc<Store>,
        registry: Arc<Registry>,
        timezone: String,
        schedule_notify: Arc<Notify>,
        started_at: DateTime<Utc>,
    ) -> Self {
        Self {
            store,
            registry,
            timezone,
            schedule_notify,
            started_at,
        }
    }

    /// The Actors of a live Workspace: the ones with a current Session first, then the ones
    /// asking for attention, each by name.
    pub fn list(
        &self,
        workspace: &str,
        kind: Option<&str>,
        include_deleted: bool,
    ) -> Result<Vec<Actor>, ActorError> {
        if !self
            .store
            .get_workspace(workspace)?
            .is_some_and(|workspace| workspace.deleted_at.is_none())
        {
            return Err(ActorError::WorkspaceNotFound(workspace.to_owned()));
        }
        let kind = kind
            .map(str::parse::<ActorKind>)
            .transpose()
            .map_err(ActorError::Invalid)?;
        self.store.expire_labels()?;
        let mut actors = self.store.list_actors(workspace, kind, include_deleted)?;
        for actor in &mut actors {
            self.mark_overdue(actor)?;
        }
        actors.sort_by(|left, right| {
            actor_rank(left)
                .cmp(&actor_rank(right))
                .then_with(|| left.name.cmp(&right.name))
                .then_with(|| left.created_at.cmp(&right.created_at))
        });
        Ok(actors)
    }

    pub fn get(&self, workspace: &str, actor: &str) -> anyhow::Result<Option<Actor>> {
        self.store.expire_labels()?;
        self.store
            .get_actor(workspace, actor)?
            .map(|actor| self.with_overdue(actor))
            .transpose()
    }

    pub fn get_by_id(&self, actor: &str) -> anyhow::Result<Option<Actor>> {
        self.store.expire_labels()?;
        self.store
            .get_actor_by_id(actor)?
            .map(|actor| self.with_overdue(actor))
            .transpose()
    }

    fn with_overdue(&self, mut actor: Actor) -> anyhow::Result<Actor> {
        self.mark_overdue(&mut actor)?;
        Ok(actor)
    }

    /// Marks the latest tick that should have fired by now and did not. Only a tick after
    /// this daemon began serving and after the Actor last changed counts, since those
    /// before are ones the Scheduler never planned.
    fn mark_overdue(&self, actor: &mut Actor) -> anyhow::Result<()> {
        let Some(schedule) = actor.schedule.as_mut() else {
            return Ok(());
        };
        if !schedule.enabled || actor.deleted_at.is_some() {
            return Ok(());
        }
        let Ok(Some(planned)) = last_run_at_or_before(
            &schedule.cron,
            &schedule.timezone,
            Utc::now() - OVERDUE_AFTER,
        ) else {
            return Ok(());
        };
        let since = [
            schedule.enabled_at.as_deref(),
            Some(actor.updated_at.as_str()),
        ]
        .into_iter()
        .flatten()
        .filter_map(|at| time::parse(at).ok())
        .fold(self.started_at, DateTime::max);
        if time::parse(&planned).is_ok_and(|instant| instant <= since) {
            return Ok(());
        }
        if !self.store.tick_recorded(&actor.id, &planned)? {
            schedule.overdue_tick = Some(planned);
        }
        Ok(())
    }

    pub fn create(
        &self,
        workspace: &str,
        name: &str,
        declaration: ActorDeclaration<'_>,
        caller: Option<&serde_json::Value>,
    ) -> Result<Actor, ActorError> {
        let ActorDeclaration {
            kind,
            launch,
            schedule,
            grants,
            accept_from,
            declared_in,
            writer,
        } = declaration;
        if !valid_key(name) {
            return Err(ActorError::Invalid(
                "Actor names must match ^[a-z0-9][a-z0-9-]*$".to_owned(),
            ));
        }
        validate_accept_from(accept_from)?;
        if declared_in.is_some_and(|name| !valid_key(name)) {
            return Err(ActorError::Invalid(
                "declaredIn must match ^[a-z0-9][a-z0-9-]*$".to_owned(),
            ));
        }
        let launch = self
            .admit_launch(kind, launch, caller)
            .map_err(ActorError::Invalid)?;
        let schedule = schedule
            .map(|schedule| self.resolve_schedule(schedule))
            .transpose()?;
        let actor = self.store.create_actor_as(
            workspace,
            name,
            kind,
            &launch,
            schedule.as_ref(),
            grants,
            accept_from,
            declared_in,
            writer,
        )?;
        self.schedule_notify.notify_one();
        Ok(actor)
    }

    /// Declares the Actor `name` once: creates it, or brings the declaration of the live
    /// Actor of the same name to match, which keeps its `id`; an Actor whose declaration
    /// already matches is left as it is. The launchSpec is admitted as a creation admits it,
    /// and the fields that differ are those of the admitted declaration against the live
    /// Actor. With `dry_run`, nothing is written.
    pub fn declare(
        &self,
        workspace: &str,
        name: &str,
        declaration: Declaration<'_>,
        caller: Option<&serde_json::Value>,
        dry_run: bool,
    ) -> Result<Declared, ActorError> {
        let Declaration {
            kind,
            launch,
            schedule,
            grants,
            accept_from,
            declared_in,
            writer,
        } = declaration;
        if !valid_key(name) {
            return Err(ActorError::Invalid(
                "Actor names must match ^[a-z0-9][a-z0-9-]*$".to_owned(),
            ));
        }
        validate_accept_from(accept_from.flatten())?;
        if declared_in.is_some_and(|name| !valid_key(name)) {
            return Err(ActorError::Invalid(
                "declaredIn must match ^[a-z0-9][a-z0-9-]*$".to_owned(),
            ));
        }
        if schedule.is_some() && kind != ActorKind::Job {
            return Err(ActorWriteError::NotJob(name.to_owned()).into());
        }
        if !self
            .store
            .get_workspace(workspace)?
            .is_some_and(|workspace| workspace.deleted_at.is_none())
        {
            return Err(ActorError::WorkspaceNotFound(workspace.to_owned()));
        }
        let current = self.store.get_actor(workspace, name)?;
        if let Some(existing) = current.as_ref().filter(|current| current.kind != kind) {
            return Err(ActorWriteError::KindMismatch {
                actor: name.to_owned(),
                existing: existing.kind,
                requested: kind,
            }
            .into());
        }
        let launch = self
            .admit_launch(kind, launch, caller)
            .map_err(ActorError::Invalid)?;
        // What the Actor holds after the write: each field the declaration leaves out stays.
        let live_schedule = current.as_ref().and_then(|actor| actor.schedule.as_ref());
        let schedule = schedule
            .map(|declared| {
                let timezone = declared
                    .timezone
                    .or_else(|| live_schedule.map(|schedule| schedule.timezone.clone()));
                let enabled = declared
                    .enabled
                    .or_else(|| live_schedule.map(|schedule| schedule.enabled))
                    .unwrap_or(true);
                self.resolve_schedule(ScheduleRequest {
                    cron: declared.cron,
                    timezone,
                })
                .map(|declaration| (declaration, enabled))
            })
            .transpose()?;
        let grants = grants
            .cloned()
            .or_else(|| current.as_ref().map(|actor| actor.grants.clone()))
            .unwrap_or_default();
        let accept_from = match accept_from {
            Some(accept_from) => accept_from.cloned(),
            None => current.as_ref().and_then(|actor| actor.accept_from.clone()),
        };
        let declared_in = declared_in
            .map(str::to_owned)
            .or_else(|| current.as_ref().and_then(|actor| actor.declared_in.clone()));
        let after = DeclarationFields {
            launch: Some(&launch),
            schedule: schedule
                .as_ref()
                .map(|(declaration, enabled)| ScheduleFields {
                    cron: &declaration.cron,
                    timezone: &declaration.timezone,
                    enabled: *enabled,
                }),
            grants: &grants,
            accept_from: accept_from.as_ref(),
            declared_in: declared_in.as_deref(),
        };
        let fields = match &current {
            Some(actor) => DeclarationFields::of(actor).changes_to(&after),
            None => after
                .flatten()
                .into_iter()
                .map(|(field, value)| FieldChange {
                    field,
                    before: None,
                    after: Some(value),
                })
                .collect(),
        };
        let action = match (&current, fields.is_empty()) {
            (None, _) => DeclareAction::Create,
            (Some(_), false) => DeclareAction::Replace,
            (Some(_), true) => DeclareAction::Unchanged,
        };
        if dry_run || action == DeclareAction::Unchanged {
            return Ok(Declared {
                action,
                fields,
                actor: current,
            });
        }
        let actor = self.store.declare_actor_as(
            workspace,
            name,
            ActorWrite {
                kind,
                launch_spec: &launch,
                schedule: schedule.as_ref().map(|(declaration, _)| declaration),
                enabled: schedule.as_ref().map(|(_, enabled)| *enabled),
                grants: Some(&grants),
                accept_from: Some(accept_from.as_ref()),
                declared_in: declared_in.as_deref(),
            },
            writer,
        )?;
        self.schedule_notify.notify_one();
        Ok(Declared {
            action,
            fields,
            actor: Some(actor),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &self,
        workspace: &str,
        actor: &str,
        rename: Option<&str>,
        launch: Option<LaunchSpecPatch>,
        schedule: Option<SchedulePatch>,
        grants: Option<&BTreeSet<Grant>>,
        accept_from: Option<Option<&BTreeSet<String>>>,
        caller: Option<&serde_json::Value>,
        writer: Writer,
        requester_session_id: Option<&str>,
    ) -> Result<Actor, ActorError> {
        let launch = launch.filter(|patch| !patch.is_empty());
        let schedule = schedule.filter(|patch| {
            patch.cron.is_some() || patch.timezone.is_some() || patch.enabled.is_some()
        });
        if rename.is_none()
            && launch.is_none()
            && schedule.is_none()
            && grants.is_none()
            && accept_from.is_none()
        {
            return Err(ActorError::Invalid(
                "Actor update must contain a name, launchSpec, schedule, grants or acceptFrom field"
                    .to_owned(),
            ));
        }
        if rename.is_some_and(|name| !valid_key(name)) {
            return Err(ActorError::Invalid(
                "Actor names must match ^[a-z0-9][a-z0-9-]*$".to_owned(),
            ));
        }
        validate_accept_from(accept_from.flatten())?;
        if let Some(cron) = schedule.as_ref().and_then(|patch| patch.cron.as_ref()) {
            validate_cron(cron).map_err(ActorError::Invalid)?;
        }
        if let Some(timezone) = schedule.as_ref().and_then(|patch| patch.timezone.as_ref()) {
            validate_timezone(timezone).map_err(ActorError::Invalid)?;
        }
        // The Execution Provider resolves the merged launchSpec before the write, which keeps
        // it only while the Actor still holds the launchSpec the patch was merged over. A write
        // refused that way lost to another update that committed, so the patch merges again.
        let actor = loop {
            let resolved = match &launch {
                Some(patch) => {
                    let current = self.store.get_actor(workspace, actor)?.ok_or_else(|| {
                        ActorWriteError::ActorNotFound {
                            workspace: workspace.to_owned(),
                            actor: actor.to_owned(),
                        }
                    })?;
                    let merged = current
                        .launch_spec
                        .clone()
                        .unwrap_or_default()
                        .apply_patch(patch);
                    let resolved = self
                        .admit_launch(current.kind, &merged, caller)
                        .map_err(ActorWriteError::InvalidLaunch)?;
                    Some((current.launch_spec, resolved))
                }
                None => None,
            };
            let update = resolved.as_ref().map(|(expected, resolved)| LaunchUpdate {
                expected: expected.as_ref(),
                resolved,
            });
            match self.store.update_actor_as(
                workspace,
                actor,
                ActorPatch {
                    rename,
                    launch: update,
                    schedule: schedule.as_ref(),
                    grants,
                    accept_from,
                    requester_session_id,
                },
                &self.timezone,
                writer,
            ) {
                Err(ActorWriteError::LaunchChanged(_)) => {}
                result => break result?,
            }
        };
        // The Scheduler plans ticks by name, so a rename plans them again as a Schedule does.
        if schedule.is_some() || rename.is_some() {
            self.schedule_notify.notify_one();
        }
        Ok(actor)
    }

    /// Sets the label `key` on the live Actor, as [`Store::set_label`] does.
    pub fn set_label(
        &self,
        workspace: &str,
        actor: &str,
        key: &str,
        until: Option<&str>,
        reason: Option<&str>,
        writer: LabelWriter<'_>,
    ) -> Result<Actor, ActorWriteError> {
        let actor = self
            .store
            .set_label(workspace, actor, key, until, reason, writer)?;
        self.with_overdue(actor).map_err(ActorWriteError::from)
    }

    /// Clears the label `key` of the live Actor, as [`Store::clear_label`] does.
    pub fn clear_label(
        &self,
        workspace: &str,
        actor: &str,
        key: &str,
        writer: LabelWriter<'_>,
    ) -> Result<Actor, ActorWriteError> {
        let actor = self.store.clear_label(workspace, actor, key, writer)?;
        self.with_overdue(actor).map_err(ActorWriteError::from)
    }

    pub fn delete(
        &self,
        workspace: &str,
        actor: &str,
        writer: Writer,
    ) -> Result<Actor, ActorWriteError> {
        let actor = self.store.delete_actor_as(workspace, actor, writer)?;
        self.schedule_notify.notify_one();
        Ok(actor)
    }

    /// A launchSpec is accepted when its shape holds, an Actor of `kind` can start from it,
    /// the Plugin names it chooses are installed, and the Execution Provider's `resolve` fills
    /// in the options the caller left out. What it answers is the declaration the Actor keeps.
    fn admit_launch(
        &self,
        kind: ActorKind,
        launch: &LaunchSpec,
        caller: Option<&serde_json::Value>,
    ) -> Result<LaunchSpec, String> {
        launch.validate()?;
        launch.validate_kind(kind)?;
        launch
            .validate_installed(self.registry.as_ref())
            .map_err(|refusal| refusal.to_string())?;
        let node = launch.node.as_deref().unwrap_or_default();
        if !NODES.contains(&node) {
            return Err(format!("Node '{node}' is unknown"));
        }
        let provider = launch.provider.as_deref().unwrap_or_default();
        let resolved = self
            .registry
            .provider(provider)
            .expect("the Provider is installed")
            .resolve(&ResolveRequest {
                options: launch.provider_options.clone().unwrap_or_default(),
                caller: caller.cloned(),
            })
            .map_err(|error| format!("{error:#}"))?;
        Ok(LaunchSpec {
            provider_options: Some(resolved.options),
            ..launch.clone()
        })
    }

    fn resolve_schedule(
        &self,
        request: ScheduleRequest,
    ) -> Result<ScheduleDeclaration, ActorError> {
        validate_cron(&request.cron).map_err(ActorError::Invalid)?;
        let timezone = request.timezone.unwrap_or_else(|| self.timezone.clone());
        validate_timezone(&timezone).map_err(ActorError::Invalid)?;
        Ok(ScheduleDeclaration {
            cron: request.cron,
            timezone,
        })
    }
}

fn actor_rank(actor: &Actor) -> u8 {
    if actor.current_session.is_some() {
        0
    } else if actor.attention {
        1
    } else {
        2
    }
}

/// The senders an Actor accepts are Actor names, and `workspace/actor` for those of another
/// Workspace.
fn validate_accept_from(accept_from: Option<&BTreeSet<String>>) -> Result<(), ActorError> {
    match accept_from
        .into_iter()
        .flatten()
        .find(|sender| !valid_sender(sender))
    {
        Some(sender) => Err(ActorError::Invalid(format!(
            "acceptFrom names Actors, as `actor` or `workspace/actor` in the grammar \
             ^[a-z0-9][a-z0-9-]*$; got '{sender}'"
        ))),
        None => Ok(()),
    }
}
