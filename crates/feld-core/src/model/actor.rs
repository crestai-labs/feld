use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::{LaunchSpec, Outcome, Schedule, Session};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ActorKind {
    Agent,
    Job,
}

impl ActorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Job => "job",
        }
    }
}

impl fmt::Display for ActorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ActorKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "agent" => Ok(Self::Agent),
            "job" => Ok(Self::Job),
            _ => Err(format!("unknown Actor kind '{value}'")),
        }
    }
}

/// An operation on the other Actors of its Workspace that the Admin lets an Actor's Sessions
/// call.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Grant {
    Read,
    Control,
    ManageAgent,
    ManageJob,
}

impl Grant {
    pub const ALL: [Self; 4] = [
        Self::Read,
        Self::Control,
        Self::ManageAgent,
        Self::ManageJob,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Control => "control",
            Self::ManageAgent => "manage-agent",
            Self::ManageJob => "manage-job",
        }
    }
}

impl fmt::Display for Grant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Grant {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|grant| grant.as_str() == value)
            .ok_or_else(|| {
                format!(
                    "unknown grant '{value}'; expected one of {}",
                    Self::ALL.map(Self::as_str).join(", ")
                )
            })
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Actor {
    /// The opaque ID Feld gives the Actor, which stays with it after a delete.
    pub id: String,
    pub name: String,
    pub workspace: String,
    pub kind: ActorKind,
    pub launch_spec: Option<LaunchSpec>,
    pub schedule: Option<Schedule>,
    /// What the Admin lets the Actor's Sessions do to the other Actors of its Workspace, each
    /// once and in order.
    pub grants: BTreeSet<Grant>,
    /// The names of the Actors of its Workspace whose Messages the Actor accepts, besides the
    /// Admin's. None accepts every Actor of the Workspace.
    pub accept_from: Option<BTreeSet<String>>,
    /// The `name` of the declaration file whose `feld apply` declares the Actor. None for an
    /// Actor declared otherwise.
    pub declared_in: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub current_session: Option<Session>,
    pub latest_session: Option<Session>,
    pub sessions: Vec<Session>,
    /// The labels the Actor's Sessions and the Admin set on it, by key.
    #[serde(default)]
    pub labels: Vec<ActorLabel>,
    pub attention: bool,
    pub waiting_count: u64,
    pub unread_mail: bool,
    pub skip_mark: bool,
    pub unlinked_mark: bool,
}

/// Who set a label: the Admin, or a Session of the labelled Actor.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LabelSetter {
    Admin,
    Actor,
}

impl LabelSetter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Actor => "actor",
        }
    }
}

impl FromStr for LabelSetter {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "admin" => Ok(Self::Admin),
            "actor" => Ok(Self::Actor),
            _ => Err(format!("unknown label setter '{value}'")),
        }
    }
}

/// A state an Actor declares about itself, whose meaning its readers decide. It lasts until
/// `until`, or until it is cleared when it has none.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorLabel {
    pub key: String,
    pub until: Option<String>,
    pub reason: Option<String>,
    pub by: LabelSetter,
    pub set_at: String,
}

impl Actor {
    /// Derives what the stored Actor implies. `last_skipped_at` is when admission last
    /// refused a tick of its Schedule.
    pub fn derive(&mut self, last_skipped_at: Option<&str>) {
        if let Some(schedule) = &mut self.schedule {
            schedule.derive_next_run();
            // A deleted Actor is no longer a start target, so its Schedule never fires again.
            if self.deleted_at.is_some() {
                schedule.next_run = None;
            }
        }
        self.sessions.iter_mut().for_each(Session::derive);
        self.current_session = self
            .sessions
            .iter()
            .find(|session| session.end.is_none())
            .cloned();
        self.latest_session = self.sessions.first().cloned();
        let evaluated = self
            .current_session
            .as_ref()
            .or(self.latest_session.as_ref());
        self.attention = evaluated.is_some_and(|session| {
            matches!(
                session.outcome,
                Outcome::Failed | Outcome::Exited | Outcome::Unknown
            ) || (session.end.is_none()
                && session
                    .observation
                    .as_ref()
                    .is_some_and(|observation| observation.kind.is_unavailable()))
        });
        let current_start = self.current_session.as_ref().map(|session| &session.start);
        self.unread_mail = current_start.is_some() && self.waiting_count > 0;
        self.unlinked_mark = self
            .current_session
            .as_ref()
            .is_some_and(Session::is_unlinked);
        // A refused tick marks the current Session it was refused for.
        self.skip_mark = current_start
            .is_some_and(|start| last_skipped_at.is_some_and(|skipped| skipped > start.as_str()));
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorReference {
    pub id: String,
    pub workspace: String,
    pub name: String,
}

impl ActorReference {
    /// The name as read from the Workspace `workspace`: the qualified `workspace/actor` for an
    /// Actor of another Workspace.
    pub fn name_in(&self, workspace: &str) -> String {
        qualified(&self.workspace, &self.name, workspace)
    }
}

fn qualified(own_workspace: &str, name: &str, workspace: &str) -> String {
    if own_workspace == workspace {
        name.to_owned()
    } else {
        format!("{own_workspace}/{name}")
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Requester {
    Admin,
    Actor {
        id: String,
        workspace: String,
        name: String,
    },
}

impl Requester {
    /// The name a person reads the requester as.
    pub fn name(&self) -> &str {
        match self {
            Requester::Admin => "Admin",
            Requester::Actor { name, .. } => name,
        }
    }

    /// The name as read from the Workspace `workspace`: the qualified `workspace/actor` for an
    /// Actor of another Workspace.
    pub fn name_in(&self, workspace: &str) -> String {
        match self {
            Requester::Admin => "Admin".to_owned(),
            Requester::Actor {
                workspace: own_workspace,
                name,
                ..
            } => qualified(own_workspace, name, workspace),
        }
    }

    /// The Workspace of the requesting Actor, which the Admin has none of.
    pub fn workspace(&self) -> Option<&str> {
        match self {
            Requester::Admin => None,
            Requester::Actor { workspace, .. } => Some(workspace),
        }
    }

    /// Which kind of requester this is, `admin` or `actor`, which a name alone leaves open
    /// because `admin` is also an Actor name.
    pub fn kind(&self) -> &'static str {
        match self {
            Requester::Admin => "admin",
            Requester::Actor { .. } => "actor",
        }
    }

    /// The `id` of the requesting Actor, which the Admin has none of.
    pub fn actor_id(&self) -> Option<&str> {
        match self {
            Requester::Admin => None,
            Requester::Actor { id, .. } => Some(id),
        }
    }
}
