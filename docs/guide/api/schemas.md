# Schemas

## Error

Type: object

- `message` (string)
- `next` (string, optional): The next step for a person to take. Only rejections that can show one have it. Example: `feld workspace create default`.

## Key

Type: string

Pattern: `^[a-z0-9][a-z0-9-]*$`.

## Plugin

Type: object

The name and display name of an installed Plugin. The display name is the manifest's label.

- `name` (string): Example: `claude-code`, `codex`, `tmux`, `herdr`.
- `label` (string): Example: `Claude Code`, `Codex`, `tmux`, `herdr`.

## RuntimeEntry

Type: [Plugin](schemas.md#plugin) and object

An installed Runtime. runningSessions is the number of current Sessions across all Workspaces whose execution uses that Runtime.

- `runningSessions` (integer): Minimum: 0.

## ProviderEntry

Type: [Plugin](schemas.md#plugin) and object

An installed Execution Provider. nodes are the daemon's Nodes, and runningSessions is the number of current Sessions across all Workspaces placed on that Provider.

- `nodes` (array of string)
- `runningSessions` (integer): Minimum: 0.

## DaemonStatus

Type: object

- `state` (`running`)
- `version` (string): The same value as `feld --version`. Example: `0.6.0 (built 2026-09-28T00:00:00Z)`.
- `instanceId` (string)
- `pid` (integer)
- `home` (string)
- `api` (string): Example: `http://127.0.0.1:7381`.
- `startedAt` (date-time string)
- `serverTime` (date-time string)
- `historyStart` (date-time string or null): The at of the oldest record. null when there is no record.
- `timezone` (string): The daemon's local timezone (IANA). Used as the default for Schedules. UTC when it cannot be determined.
- `runtimes` (array of [Plugin](schemas.md#plugin)): Installed Runtime Adapters.
- `providers` (array of [Plugin](schemas.md#plugin)): Installed Execution Providers.
- `nodes` (array of `local`)
- `webUi` (string or null): Example: `http://127.0.0.1:7381/ui/`.
- `allowedHosts` (array of string): Names allowed with `--allow-host`. Excludes loopback names.
  - Each: Example: `macbook.tail1234.ts.net`.
- `anonymousRead` (boolean): Whether the daemon serves reads without a token as Admin (`--anonymous-read`).
- `otlp` (string or null): OTLP endpoint of the Collector. null if the Collector is not running.
- `restored` (object)
  - `actors` (integer)
  - `runningSessions` (integer)
  - `schedules` (integer)
- `scheduler` (object)
  - `wokeAt` (date-time string or null): Time the Scheduler last woke.
  - `planned` (array of object): Ticks that enabled Schedules are waiting for, earliest planned time first.
    - `workspace` (string)
    - `actor` (string)
    - `planned` (date-time string)
  - `restarts` (integer): Number of times the Scheduler has been restarted since the daemon started.
  - `lastRestart` (null or object)
    - `at` (date-time string)
    - `reason` (string)

## Workspace

Type: object

- `id` (string): Example: `workspace_c164df316fda46ad8f682500e6a2b691`.
- `key` ([Key](schemas.md#key))
- `actorCount` (integer)
- `acceptFrom` (array of [WorkspaceAcceptFrom](schemas.md#workspaceacceptfrom)): Actors of other Workspaces from which the Workspace's Actors receive Messages. Empty, only Actors in the same Workspace send to them.
- `createdAt` (date-time string)
- `deletedAt` (date-time string or null)

## WorkspaceAcceptFrom

Type: object

- `workspace` ([KeyPattern](schemas.md#keypattern))
- `actor` ([KeyPattern](schemas.md#keypattern))

## KeyPattern

Type: string

A Workspace key or an Actor `name` in which `*` matches any run of characters. It also covers Workspaces and Actors created later. Pattern: `^[a-z0-9*][a-z0-9*-]*$`. Example: `*-leader`.

## WorkspaceResponse

Type: object

- `workspace` ([Workspace](schemas.md#workspace))

## ActorKind

Type: `agent` or `job`

## Grants

Type: array of (`read` or `control` or `manage-agent` or `manage-job`)

Operations on other Actors in the same Workspace that Admin allows the Actor's Session. Unique items.

## AcceptFrom

Type: array of string

Actors from which the Actor receives Messages in addition to Admin. The `name` of an Actor in the same Workspace, and `workspace/actor` for an Actor in another Workspace. Unique items.

- Each: Pattern: `^[a-z0-9][a-z0-9-]*(/[a-z0-9][a-z0-9-]*)?$`.

## Caller

Type: object

The caller's own location, obtained by the creating or updating CLI from the Provider's `self`. The Provider's `resolve` fills omitted `providerOptions` from it. Example: `{"socket":"/tmp/tmux-501/default","pane":"%3"}`, `{"session":"/tmp/feldherdr/herdr/sessions/feldtest/herdr.sock","pane":"w1:p1"}`.

## LaunchSpec

Type: object

Has exactly one of `runtime` and `command`. `runtime` is the name of an installed Runtime Adapter, and `provider` the name of an installed Execution Provider; an unknown name is rejected with 400. `workdir` must be an absolute path, and `node` must be `local`. `providerOptions` is stored with omitted values filled by the Provider's `resolve`; options the Provider rejects return 400.

Unknown fields are rejected.

- `runtime` (string, optional): Example: `claude-code`, `codex`.
- `runtimeSettings` (object, optional): Runtime settings. The Runtime Adapter defines the contents; the daemon stores them without reading and passes them to the Adapter at launch. `codex` takes the items of Codex's `config.toml`. Keys owned by the Adapter (`ownedSettings` in the manifest: `otelHeadersHelper` and `statusLine` for `claude-code`, `hooks` and `otel` for `codex`) cannot be specified. Requires `runtime`.
- `trustWorkdir` (boolean, optional): Whether Admin allows settings that the workdir brings into the Runtime (such as Codex's `.codex/` settings and hooks) to take effect without confirmation. Defaults to false. Handling is defined by each Runtime Adapter. Requires `runtime`. Only an Admin token can set it to true; a Session token request that includes true returns 403.
- `command` (array of string, optional): Minimum items: 1.
- `workdir` (string)
- `env` (map of string, optional): Environment variables added to the environment that launches the Session. Names consist of alphanumerics and `_` and do not start with a digit. Variables that Feld sets (such as `FELD_*`) take precedence over values of the same name. Example: `{"GH_CONFIG_DIR":"/home/me/.config/gh-agent","GIT_AUTHOR_NAME":"agent"}`.
- `envFile` (string, optional): Absolute path of a file of `KEY=VALUE` lines. The daemon reads it at each launch, and its variables go beneath `env`. Only the path is stored. A file that cannot be read or parsed fails that launch. Example: `/home/me/Dev/harness/.env`.
- `provider` (string): Example: `tmux`, `herdr`.
- `node` (`local`)
- `providerOptions` (object, optional): Provider-specific options, built from the CLI's `--<provider>-<key> <value>`. tmux has `socket`, `unit` (`session` / `window` / `pane`), and the borrowed `session` / `window`. herdr has `session` (a session name or socket path), `unit` (`workspace` / `tab` / `pane`), the borrowed `workspace` / `pane`, and `split` (`right` / `down`) when `unit` is `pane`. Example: `{"socket":"feld","unit":"session"}`, `{"session":"feldtest","unit":"workspace"}`.

## LaunchSpecPatch

Type: object

For each top-level field, replaces it if present, keeps it if absent, and removes it if `null`.

Unknown fields are rejected.

- `runtime` (string or null, optional)
- `runtimeSettings` (null or object, optional)
- `trustWorkdir` (boolean or null, optional)
- `command` (null or array of string, optional)
- `workdir` (string or null, optional)
- `env` (null or map of string, optional): Replaced as a whole.
- `envFile` (string or null, optional)
- `provider` (string or null, optional)
- `node` (string or null, optional)
- `providerOptions` (null or object, optional): Replaced as a whole.

## Schedule

Type: object

- `cron` (string)
- `timezone` (string)
- `enabled` (boolean)
- `createdAt` (date-time string)
- `pausedAt` (date-time string or null)
- `enabledAt` (date-time string or null)
- `nextRun` (date-time string or null): Next run time (UTC) when enabled. `cron` is interpreted in the time of `timezone`.
- `skippedTicks` (integer): Number of the Actor's `schedule.skipped` records.
- `overdueTick` (date-time string or null): Planned time of the latest tick, after the daemon started and after the Actor's last change, for which neither a Session nor `schedule.skipped` nor `schedule.missed` remains 60 seconds past its planned time.

## Actor

Type: object

- `id` (string): ID assigned by Feld. Remains on the Actor after deletion. Example: `actor_360d61e8b0d44c83ac93d34f59f78e79`.
- `name` ([Key](schemas.md#key))
- `workspace` (string)
- `kind` ([ActorKind](schemas.md#actorkind))
- `launchSpec` ([LaunchSpec](schemas.md#launchspec) or null): null for an Actor created only by attach, and for another Actor read with a `sessionToken`.
- `schedule` ([Schedule](schemas.md#schedule) or null)
- `grants` ([Grants](schemas.md#grants))
- `acceptFrom` ([AcceptFrom](schemas.md#acceptfrom) or null): If null, receives from every Actor in the same Workspace.
- `declaredIn` ([Key](schemas.md#key) or null): Name of the declaration file whose `feld apply` declares the Actor. null for an Actor declared otherwise.
- `labels` (array of [ActorLabel](schemas.md#actorlabel)): By key. The daemon removes a label within seconds after its `until`, records `label.expired`, and sends the Actor's resource event.
- `createdAt` (date-time string)
- `updatedAt` (date-time string)
- `deletedAt` (date-time string or null)
- `currentSession` ([Session](schemas.md#session) or null): Session without `end`.
- `latestSession` ([Session](schemas.md#session) or null): First of `sessions`.
- `sessions` (array of [Session](schemas.md#session)): Newest first.
- `attention` (boolean): True when the evaluated Session (current, or latest if none) has outcome `failed`, `exited`, or `unknown`, or is running with observation `lost` or `mismatched`.
- `waitingCount` (integer): Number of unread Messages.
- `unreadMail` (boolean)
- `skipMark` (boolean)
- `unlinkedMark` (boolean): True when the current Session is an `owned` `agent-runtime` Session whose Runtime identity has not arrived yet.

## ActorLabel

Type: object

- `key` ([Key](schemas.md#key))
- `until` (date-time string or null): When the label lapses. null stays until cleared.
- `reason` (string or null)
- `by` (`admin` or `actor`): `admin`, or `actor` for a Session of the Actor.
- `setAt` (date-time string)

## ActorResponse

Type: object

- `actor` ([Actor](schemas.md#actor))

## FieldChange

Type: object

One field of an Actor declaration as it changes, by its dotted path.

- `field` (string): Example: `env.EPIC`, `schedule.cron`, `grants`.
- `before` (any): The value the live Actor holds; null when the field was absent.
- `after` (any): The value the declaration gives; null when it removes the field.

## DeclareResponse

Type: object

- `action` (`create` or `replace` or `unchanged`)
- `fields` (array of [FieldChange](schemas.md#fieldchange)): The fields the declaration changes; empty when `unchanged`.
- `actor` ([Actor](schemas.md#actor) or null): The Actor after the write; with `dryRun`, the live Actor, or null for a create.

## Requester

Type: object or object

- Variant 1
  - `type` (`admin`)
- Variant 2
  - `type` (`actor`)
  - `id` (string): `id` of the Actor.
  - `workspace` (string)
  - `name` (string)

## ActorReference

Type: object

- `id` (string): `id` of the Actor.
- `workspace` (string)
- `name` (string)

## Outcome

Type: `running` or `stopped` or `succeeded` or `failed` or `exited` or `ended` or `unknown`

## ObservationKind

Type: `running` or `relocated` or `gone` or `lost` or `mismatched` or `unknown`

## Observation

Type: object

- `kind` ([ObservationKind](schemas.md#observationkind))
- `at` (date-time string)
- `since` (date-time string, optional): Time the current kind was recorded (the time of the `observation` record where the kind changed). Present on the latest observation of a Session.
- `detail` (string, optional)
- `exitCode` (integer, optional)

## Execution

Type: object

- `type` (`agent-runtime` or `program`)
- `runtime` (string, optional): Name of the Runtime Adapter. Present on Sessions whose `type` is `agent-runtime`. Example: `claude-code`, `codex`.
- `label` (string): Label from the Runtime Adapter's manifest, or a display name built from the program's argv. Example: `Claude Code`, `Codex`, `echo program`.
- `command` (null or array of string): argv of the launched `program`. null for `agent-runtime`, where the Adapter manages the launch. Also null for the Session of another Actor read with a `sessionToken`.
- `ai` (boolean)

## ProcessIncarnation

Type: object

- `pid` (integer)
- `startTime` (string)

## TmuxPlacement

Type: object

- `summary` (string): Unit, stable ID, name at read time, and origin. Example: `session $1 (feld-default-hello-1, created)`.
- `attachCommand` (string, optional): Example: `tmux -L feld attach-session -t '$1'`.
- `endpoint` (object)
  - `kind` (`name` or `path`)
  - `value` (string)
- `unit` (`session` or `window` or `pane`)
- `borrowed` (string or null)
- `workdir` (string)
- `server` ([ProcessIncarnation](schemas.md#processincarnation))
- `sessionId` (string)
- `sessionCreatedAt` (integer)
- `sessionOrigin` (`created` or `existing`)
- `windowId` (string)
- `windowOrigin` (`created` or `existing`)
- `paneId` (string)
- `paneOrigin` (`created` or `existing`)
- `paneProcess` ([ProcessIncarnation](schemas.md#processincarnation))
- `program` ([ProcessIncarnation](schemas.md#processincarnation), optional)
- `process` ([ProcessIncarnation](schemas.md#processincarnation), optional)

## HerdrPlacement

Type: object

- `summary` (string): Unit, ID, name at read time, and origin. Example: `workspace w1 (feld-default-hello-1, created)`.
- `attachCommand` (string, optional): Example: `herdr --session feldtest terminal attach term_65bf2ed9cdf7a1`.
- `endpoint` (object)
  - `kind` (`session` or `path`)
  - `value` (string)
- `unit` (`workspace` or `tab` or `pane`)
- `split` (`right` or `down`, optional): Split direction when `unit` is `pane`.
- `borrowed` (object, optional): Borrowed existing resource. Consists of the selector a person wrote and IDs checked right before creating resources.
  - `selector` (string)
  - `workspaceId` (string)
  - `tabId` (string, optional)
  - `paneId` (string, optional)
  - `terminalId` (string, optional)
- `workdir` (string)
- `workspaceId` (string, optional): Example: `w1`.
- `workspaceOrigin` (`created` or `existing`, optional)
- `tabId` (string, optional): Example: `w1:t1`.
- `tabOrigin` (`created` or `existing`, optional)
- `paneId` (string, optional): Example: `w1:p1`.
- `paneOrigin` (`created` or `existing`, optional)
- `terminalId` (string, optional): id that herdr assigns to the pane's actual terminal. Changes when the server restarts. Example: `term_65bf2ed9cdf7a1`.
- `paneProcess` ([ProcessIncarnation](schemas.md#processincarnation), optional)
- `program` ([ProcessIncarnation](schemas.md#processincarnation), optional)
- `process` ([ProcessIncarnation](schemas.md#processincarnation), optional)

## Placement

Type: object

- `provider` (string): Example: `tmux`, `herdr`.
- `node` (string): Example: `local`.
- `workdir` (string)
- `placement` ([TmuxPlacement](schemas.md#tmuxplacement) or [HerdrPlacement](schemas.md#herdrplacement) or object): Placement returned by the Provider, stored as is. Until the launch is settled, it holds the in-progress placement (a subset of the fields). core reads only four keys; the rest belong to the Provider. `summary` is how to read the resource and `attachCommand` is the command a person uses to reach the resource; core writes both as answered by the Provider. The Runtime process that an `attached` Session attached goes into the Provider-independent `process`, and the process of the `<command>` that an `owned` Session launched goes into `program`.

## LifecycleAction

Type: object

- `accepted` (date-time string)
- `requesterSessionId` (string or null): Requester's Session when requested with `sessionToken`.
- `attempt` (string or null): What the Provider attempted. null while not settled.
- `observed` ([Observation](schemas.md#observation) or null)

## StartKind

Type: `start` or `replacement` or `attach` or `schedule`

## Session

Type: object

- `id` (string)
- `workspace` (string)
- `actorId` (string): `id` of the Actor.
- `actor` (string): `name` of the Actor.
- `actorKind` ([ActorKind](schemas.md#actorkind))
- `generation` (integer): Minimum: 1.
- `start` (date-time string)
- `end` (date-time string or null)
- `startKind` ([StartKind](schemas.md#startkind))
- `ownership` (`owned` or `attached`)
- `endKind` (`running` or `stopped` or `exited` or `unknown`)
- `exitCode` (integer or null)
- `planned` (date-time string or null): Planned time (UTC) of a launch by the Schedule.
- `execution` ([Execution](schemas.md#execution))
- `placement` ([Placement](schemas.md#placement))
- `lifecycle` (object)
  - `startSettled` (date-time string or null)
  - `startFailed` (date-time string or null): Time it was settled that the Provider finished the launch without creating the entity and the Session did not start.
  - `stop` ([LifecycleAction](schemas.md#lifecycleaction) or null)
  - `kill` ([LifecycleAction](schemas.md#lifecycleaction) or null)
- `observation` ([Observation](schemas.md#observation) or null)
- `model` ([SessionModel](schemas.md#sessionmodel), optional)
- `spawnedBy` (object, optional): Projection of the spawned record that launched this Session.
  - `spawner` ([Requester](schemas.md#requester))
  - `spawnerSessionId` (string or null)
- `outcome` ([Outcome](schemas.md#outcome))
- `turn` ([Turn](schemas.md#turn), optional): Turn of a current `agent-runtime` Session. Session and Actor reads derive it from the transcript and attach it.
- `lastEntryAt` (date-time string or null, optional): `at` of the transcript entry that the turn was derived from. Present only on Sessions with `turn`; null for `unavailable` and for a turn derived from an entry without `at`.

## Turn

Type: `responding` or `waiting-input` or `unavailable`

## ConsoleState

Type: `pending` or `missing` or `lost` or `readable`

## SubAgentSession

Type: object

- `id` (string): Parent Session ID and Sub Agent ID joined with `_subagent_`.
- `workspace` (string)
- `actor` (string)
- `subAgent` (string): ID of the Sub Agent indicated by the transcript entry's `subAgent`.
- `parentSession` (string)
- `start` (date-time string or null)
- `end` (date-time string or null)
- `startKind` (`sub-agent`)
- `ownership` (null)
- `endKind` (null)
- `exitCode` (integer or null)
- `execution` ([Execution](schemas.md#execution))
- `model` ([SessionModel](schemas.md#sessionmodel) or null)
- `placement` (any)
- `observation` (any)
- `outcome` ([Outcome](schemas.md#outcome))
- `consoleState` ([ConsoleState](schemas.md#consolestate))
- `consoleDetail` (string or null)

## SessionResponse

Type: object

- `session` ([Session](schemas.md#session))
- `subAgents` (array of [SubAgentSession](schemas.md#subagentsession))

## SubAgentSessionResponse

Type: object

- `subAgentSession` ([SubAgentSession](schemas.md#subagentsession))

## StartResponse

Type: object

- `session` ([Session](schemas.md#session))
- `replacedSession` (string or null): Session ID of the previous generation that this launch replaced.

## RestartResponse

Type: object

- `stopped` ([Session](schemas.md#session))
- `session` ([Session](schemas.md#session) or null): The next generation, when the stopped Session closed before the response. Otherwise null, and it launches when the Session closes.

## PairingCode

Type: object

- `code` (string): Example: `K7QM-4XPD`.
- `name` (string): Name of the browser token issued on redemption.
- `expiresAt` (date-time string)

## UiAccess

Type: object

- `access` (`admin` or `read`): `admin` operates as Admin; `read` reads as Admin and gets `403` for anything else.

## Browser

Type: object

- `id` (string): Example: `browser_5c1f0e9a2b7d4c86a3e1f4b2d9c07a51`.
- `name` (string): Example: `laptop`.
- `pairedAt` (date-time string)
- `lastUsedAt` (date-time string)
- `expiresAt` (date-time string): The earlier of 7 days from `lastUsedAt` and 30 days from `pairedAt`.
- `revokedAt` (date-time string, optional): Present only in the revocation response.

## AttachResponse

Type: object

- `session` ([Session](schemas.md#session))
- `token` (string): Session token.
- `reattached` (boolean): Whether the token of an existing Session was reissued.

## SessionModel

Type: array of [string, any]

Pair of the Runtime's display name and the model reported by the Runtime Adapter (null if not reported). Present on Sessions whose Runtime identity has arrived. Minimum items: 2. Maximum items: 2.

- 1 (string): Example: `Claude Code`.
- 2 (any): Model the Runtime is running. Example: `claude-haiku`.

## RuntimeIdentity

Type: object

- `sessionId` (string): Session id on the Runtime side.
- `transcriptPath` (string): Location of the transcript file.
- `model` (any): Model the Runtime is running. null keeps the recorded value.

## RecordKind

Type: `session.started` or `session.ended` or `spawned` or `message.accepted` or `message.sent` or `message.read` or `stop.requested` or `kill.requested` or `observation` or `schedule.skipped` or `schedule.missed` or `schedule.paused` or `schedule.resumed` or `label.set` or `label.cleared` or `label.expired`

## Record

Type: object

record.

- `sequence` (integer): Global order.
- `at` (date-time string)
- `kind` ([RecordKind](schemas.md#recordkind))
- `actor` ([ActorReference](schemas.md#actorreference))
- `sessionId` (string or null)
- `data` (object): Contents per kind. `spawned`: `spawner`, `spawnerSessionId`. `session.started`: `startKind`, `planned`. `session.ended`: `endKind`, `exitCode`. `observation`: `kind`, `detail`, `exitCode`. `stop.requested` / `kill.requested`: `requesterSessionId`. `message.sent`: `messageId`, `to`, `toSessionId`, `anchor`. `message.accepted`: `messageId`, `from`, `fromSessionId`, and `waiting` at read time. `message.read`: `messageId`, `readId`, `fifo`. `schedule.skipped`: `planned`, `currentSessionId`. `schedule.missed`: `planned`, `reason`. `schedule.paused` / `schedule.resumed`: `requesterSessionId`. `label.set`: `key`, `until`, `reason`, `by`; `sessionId` is the setting Session for `by: actor`. `label.cleared`: `key`, `by`. `label.expired`: `key`, `until`, `by` of the label.

## TranscriptEntry

Type: object

Transcript entry in the common form projected by the Runtime Adapter.

- `cursor` (string): Adapter-defined string pointing to this transcript entry.
- `at` (date-time string or null)
- `kind` (`input` or `notification` or `response` or `thinking` or `tool-call` or `tool-result` or `system` or `other`)
- `text` (string): Body for display. The name and input for a tool call, the result for a tool result.
- `error` (boolean, optional): Whether the tool result reports a failure. Present only on `tool-result`.
- `state` (`readable` or `lost`, optional): Whether what this transcript entry represents is readable. `lost` means the transcript file is unreachable, and `text` gives the reason.
- `subAgent` (string, optional): ID of the Sub Agent this transcript entry belongs to.
- `subAgentEnded` (string, optional): ID of the Sub Agent whose completion this transcript entry indicates.
- `raw` (any): The line as written by the Runtime to the transcript file.

## TranscriptPage

Type: object

- `session` (string)
- `state` ([ConsoleState](schemas.md#consolestate))
- `detail` (string or null)
- `after` (string or null)
- `nextAfter` (string or null): Cursor to pass to `after` next.
- `previousBefore` (string or null): Cursor to pass to `before` next.
- `hasOlder` (boolean)
- `records` (array of [TranscriptEntry](schemas.md#transcriptentry))

## OutputPage

Type: object

- `session` (string)
- `after` (integer)
- `nextAfter` (integer)
- `previousBefore` (integer or null)
- `hasOlder` (boolean)
- `lines` (array of object)
  - `sequence` (integer)
  - `stream` (`stdout` or `stderr`)
  - `timestamp` (date-time string)
  - `text` (string)

## MetricName

Type: `token_usage` or `estimated_cost` or `api_errors` or `prompt_cache_hit_rate` or `api_request_latency_p95` or `tool_calls` or `context_window_utilization` or `active_time`

## MetricStatus

Type: `reported` or `unavailable` or `n/a`

## MetricBin

Type: object

- `start` (date-time string)
- `end` (date-time string or null)
- `value` (any)
- `session` (string, optional): Session whose value the bin took, for the context window utilization of Runtime metrics.

## SessionMetrics

Type: object

- `session` (string)
- `start` (date-time string or null)
- `end` (date-time string or null)
- `bucket` (integer or null)
- `metrics` (array of object)
  - `metric` ([MetricName](schemas.md#metricname))
  - `status` ([MetricStatus](schemas.md#metricstatus))
  - `source` (string): Source of the value, or the reason there is no value. Example: `Claude Code Runtime telemetry`, `Claude Code status line`, `Codex Runtime telemetry`, `Codex rollout`.
  - `series` (array of [MetricBin](schemas.md#metricbin), optional): Time series when `reported`.

## RuntimeMetrics

Type: object

- `runtime` (string): Example: `claude-code`, `codex`.
- `start` (date-time string or null)
- `end` (date-time string or null)
- `bucket` (integer or null)
- `metrics` (array of object): Session metrics aggregated by the rule of each metric.
  - `metric` ([MetricName](schemas.md#metricname))
  - `status` ([MetricStatus](schemas.md#metricstatus))
  - `source` (string)
  - `sessions` (object): Count of aggregated Sessions per status.
    - `reported` (integer)
    - `unavailable` (integer)
    - `n/a` (integer)
  - `accounts` (array of object, optional): Series aggregated from `reported` Sessions per account.
    - `account` ([Account](schemas.md#account), optional): Account of the Session. Sessions with an unknown account have no series.
    - `series` (array of [MetricBin](schemas.md#metricbin))
- `quota` ([RuntimeQuota](schemas.md#runtimequota), optional)

## Account

Type: object

- `id` (string)
- `name` (string): Display name. The ID if absent.

## RuntimeQuota

Type: object

5-hour / 7-day quota of the account.

- `status` ([MetricStatus](schemas.md#metricstatus))
- `source` (string): Example: `Claude Code status line`, `Codex rollout`, `No rate limit report`.
- `series` (array of object, optional)
  - `account` ([Account](schemas.md#account), optional): Account of the report. Present on series of reports whose account is known.
  - `window` (`five_hour` or `seven_day`)
  - `resetsAt` (date-time string)
  - `end` (date-time string)
  - `points` (array of [QuotaPoint](schemas.md#quotapoint))
  - `latest` ([QuotaPoint](schemas.md#quotapoint))
  - `reportedBy` (object)
    - `session` (string)
    - `workspace` (string)
    - `actor` (string)

## QuotaPoint

Type: object

- `at` (date-time string)
- `usedPercent` (number)

## MessageQueued

Type: object

- `sessionId` (string)
- `at` (date-time string)

## MessageRead

Type: object

- `sessionId` (string)
- `at` (date-time string)
- `readId` (string)
- `fifo` (integer)

## MessageSummary

Type: object

Message in a list. The body is shown in `preview`.

- `id` (string)
- `fifo` (integer): Order within the destination mailbox.
- `from` ([Requester](schemas.md#requester))
- `fromSessionId` (string or null)
- `to` ([ActorReference](schemas.md#actorreference))
- `toSessionId` (string or null)
- `accepted` (date-time string)
- `label` ([Key](schemas.md#key) or null)
- `queued` ([MessageQueued](schemas.md#messagequeued) or null)
- `read` ([MessageRead](schemas.md#messageread) or null)
- `preview` (string): First 48 characters of the body after redaction. Ends with `…` if more follows.
- `anchor` (string): Example: `feld:message_3a9cde0fa6424ab2a2c249f85bba7552`.
- `waiting` (boolean)
- `deletedAt` (date-time string or null)

## Message

Type: [MessageSummary](schemas.md#messagesummary) and object

- `body` (string)

## MessageResponse

Type: object

- `message` ([Message](schemas.md#message))

## MessageList

Type: object

- `messages` (array of [Message](schemas.md#message))

## MessageSummaryList

Type: object

- `messages` (array of [MessageSummary](schemas.md#messagesummary))

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
