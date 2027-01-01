# API reference

The endpoints of the [daemon API](../daemon-api.md), generated from its [OpenAPI definition](../daemon-api.openapi.yaml). The types they share are in [Schemas](schemas.md).

## Control API

### Daemon

| Endpoint | Description |
|---|---|
| [`GET /v1/daemon/status`](getDaemonStatus.md) | Returns the daemon status |
| [`POST /v1/daemon/shutdown`](shutdownDaemon.md) | Requests the daemon to stop |
| [`POST /v1/daemon/restart`](restartDaemon.md) | Requests the daemon to restart |
| [`GET /v1/runtimes`](listRuntimes.md) | Lists installed Runtime Adapters |
| [`GET /v1/providers`](listProviders.md) | Lists installed Execution Providers |

### Workspace

| Endpoint | Description |
|---|---|
| [`GET /v1/workspaces`](listWorkspaces.md) | Lists Workspaces |
| [`POST /v1/workspaces`](createWorkspace.md) | Creates a Workspace |
| [`GET /v1/workspaces/{workspace}`](getWorkspace.md) | Returns a Workspace |
| [`DELETE /v1/workspaces/{workspace}`](deleteWorkspace.md) | Soft-deletes a Workspace |
| [`PUT /v1/workspaces/{workspace}/accept-from/{fromWorkspace}/{actorPattern}`](allowWorkspaceFrom.md) | Accepts Messages from Actors of other Workspaces |
| [`DELETE /v1/workspaces/{workspace}/accept-from/{fromWorkspace}/{actorPattern}`](denyWorkspaceFrom.md) | Removes an entry of the Workspace's acceptFrom |

### Actor

| Endpoint | Description |
|---|---|
| [`GET /v1/workspaces/{workspace}/actors`](listActors.md) | Lists the Actors of a Workspace |
| [`POST /v1/workspaces/{workspace}/actors`](createActor.md) | Creates an Actor |
| [`GET /v1/workspaces/{workspace}/actors/{actor}`](getActor.md) | Returns an Actor |
| [`PUT /v1/workspaces/{workspace}/actors/{actor}`](declareActor.md) | Declares an Actor once, or with `dryRun` answers what the declaration would change |
| [`PATCH /v1/workspaces/{workspace}/actors/{actor}`](updateActor.md) | Partially updates the name, launchSpec, Schedule, grants, and acceptFrom of an Actor |
| [`DELETE /v1/workspaces/{workspace}/actors/{actor}`](deleteActor.md) | Soft-deletes an Actor |
| [`GET /v1/actors/{actor}`](getActorById.md) | Returns an Actor by `id` |
| [`POST /v1/workspaces/{workspace}/actors/{actor}/start`](startActor.md) | Launches the next-generation Session with the Actor's launchSpec |
| [`POST /v1/workspaces/{workspace}/actors/{actor}/attach`](attachActor.md) | Attaches a running Runtime as a Session of the Actor |
| [`POST /v1/workspaces/{workspace}/actors/{actor}/restart`](restartActor.md) | Stops the current Session and launches the next generation |
| [`PUT /v1/workspaces/{workspace}/actors/{actor}/labels/{key}`](setActorLabel.md) | Sets a label on an Actor |
| [`DELETE /v1/workspaces/{workspace}/actors/{actor}/labels/{key}`](clearActorLabel.md) | Clears a label of an Actor |

### Session

| Endpoint | Description |
|---|---|
| [`GET /v1/sessions`](listSessions.md) | Lists Sessions |
| [`GET /v1/sessions/{session}`](getSession.md) | Returns a Session and the Sub Agent Sessions projected from its transcript entries |
| [`POST /v1/sessions/{session}/stop`](stopSession.md) | Requests a Session to stop |
| [`POST /v1/sessions/{session}/kill`](killSession.md) | Requests a Session to be killed |
| [`POST /v1/sessions/{session}/observe`](observeSession.md) | Has the Provider observe the Session's entity now, and records and returns the result |
| [`GET /v1/sessions/{session}/transcript`](getTranscript.md) | Returns the transcript of an agent-runtime Session |
| [`GET /v1/sessions/{session}/output`](getOutput.md) | Returns the log (stdout / stderr lines) of a program Session |

### Record

| Endpoint | Description |
|---|---|
| [`GET /v1/records`](listRecords.md) | Searches records |

### Message

| Endpoint | Description |
|---|---|
| [`POST /v1/workspaces/{workspace}/actors/{actor}/messages`](sendMessage.md) | Sends a Message to an Actor |
| [`GET /v1/messages`](listMessages.md) | Returns Messages that are not deleted |
| [`GET /v1/messages/{message}`](getMessage.md) | Returns a Message |
| [`DELETE /v1/messages/{message}`](deleteMessage.md) | Deletes a Message |

### Metrics

| Endpoint | Description |
|---|---|
| [`GET /v1/runtimes/{runtime}/metrics`](getRuntimeMetrics.md) | Returns Runtime metrics |
| [`GET /v1/sessions/{session}/metrics`](getSessionMetrics.md) | Returns Session metrics |

### Events

| Endpoint | Description |
|---|---|
| [`GET /v1/events`](streamEvents.md) | Notifies resource changes with Server-Sent Events |

### Pairing

Pairing of Web UI browsers and management of browser tokens.

| Endpoint | Description |
|---|---|
| [`GET /v1/ui/access`](getUiAccess.md) | Returns what the Web UI may do as its caller |
| [`POST /v1/ui/pairing-codes`](createPairingCode.md) | Issues a pairing code |
| [`POST /v1/ui/pair`](pairBrowser.md) | Redeems a pairing code for a browser token |
| [`POST /v1/ui/unpair`](unpairBrowser.md) | Revokes the request's browser token and clears the cookie |
| [`GET /v1/ui/browsers`](listBrowsers.md) | Lists valid browser tokens |
| [`DELETE /v1/ui/browsers/{browserId}`](revokeBrowser.md) | Revokes a browser token |

## Runtime API

### Self

Runtime API. Runtime Adapter helpers and the `feld` CLI call it as the caller's Session.

| Endpoint | Description |
|---|---|
| [`GET /v1/self`](getSelf.md) | Returns the caller's Session |
| [`GET /v1/self/messages`](getSelfMessages.md) | Takes unread Messages from the mailbox of the caller's Actor |
| [`POST /v1/self/messages/queued`](queueSelfMessages.md) | Records `queued` for Messages put into the Runtime's queue |
| [`DELETE /v1/self/messages/{message}/queued`](unqueueSelfMessage.md) | Withdraws `queued` from Messages the Runtime did not put into its queue |
| [`POST /v1/self/messages/read`](readSelfMessages.md) | Records `read` for Messages whose delivery is done |
| [`POST /v1/self/runtime`](recordRuntimeIdentity.md) | Records the Runtime identity of the caller's Session |

### Telemetry

Runtime API. The Collector calls it with the internal token.

| Endpoint | Description |
|---|---|
| [`POST /v1/self/telemetry`](recordTelemetry.md) | Attributes telemetry received by the Collector to a Session and stores it as Telemetry |
| [`POST /v1/self/telemetry/token`](checkTelemetryToken.md) | Checks the telemetry token before the Collector reads the export body |

## Web UI

| Endpoint | Description |
|---|---|
| [`GET /`](redirectRoot.md) | Redirects to the Web UI |
| [`GET /ui`](redirectUi.md) | Redirects to the Web UI |
| [`GET /ui/`](getUiIndex.md) | Returns the index.html of the Web UI |
| [`GET /ui/{path}`](getUiAsset.md) | Returns a file of the Web UI build, or index.html for a page route |

## Rules

The HTTP API that `feld daemon` serves on loopback. The routes correspond to `routes` in `crates/feld-daemon/src/api/mod.rs` (the API and the Web UI of module `web`), and the test `openapi_describes_every_route` checks that paths and methods match.

The API consists of two surfaces: the Control API and the Runtime API (under `/v1/self`).

- Authentication uses `Authorization: Bearer <token>`, or the cookie and key of a browser token. The scheme is case-insensitive. When `Authorization` is present, the cookie and key are ignored. The tokens each operation accepts are given in its `security` and description.
  - `localToken`: the local token in `FELD_HOME/admin/api-token`. Treated as Admin.
  - `browserToken` and `browserKey`: a browser token issued by pairing. It is carried as the pair of the cookie `feld_browser_<port>` and the `X-Feld-Browser-Key` header, and passes only when both are present. Treated as Admin. Not accepted as Bearer.
  - `sessionToken`: the token of a Session that Feld launched or attached. Treated as the Actor of that Session.
  - `internalToken`: a token the daemon generates at each start and passes only to the OTel Collector.
- The Control API accepts `localToken`, `browserToken`, and `sessionToken`. A `sessionToken` passes only for a Session without `end`, a `browserToken` passes only when it is within its expiry and not revoked, and anything else gets `401`. The token used for the call becomes the `spawner` of spawned, the `from` of a Message, and the `requesterSessionId` of stop / kill. With a `sessionToken`, callable operations are limited to operations on the caller itself and operations opened by the grants of the Session's Actor; anything else gets `403` ("Authorization decisions" in `docs/spec/design/auth.md`). Pairing management (`/v1/ui/pairing-codes`, `/v1/ui/browsers`) accepts only `localToken`; anything else gets `403`.
- A daemon started with `feld daemon start --anonymous-read` serves a request without `Authorization` and without a valid browser token as Admin when it is `GET` or `HEAD`, and answers `403` to any other method. `POST /v1/ui/pair` stays callable, and the Runtime API and pairing management stay refused with `403`. Without the flag such a request gets `401`.
- Reads with a `sessionToken` are limited to the Session's Workspace, and target that Workspace when the `workspace` query is omitted. Records are limited to those of the caller's own Actor unless it has the grant `read`. The `launchSpec` of another Actor and the `execution.command` of its Session are returned as `null`.
- The daemon responds only to requests whose destination name is a loopback name (`127.0.0.1`, `localhost`, `[::1]`; the port is the daemon's port) or a name allowed with `feld daemon start --allow-host`. If any one of `Host` and `X-Forwarded-Host` falls outside these, it returns `403` with a `text/plain` body (the disallowed name and the command that allows it) before checking the token.
- Requests other than `GET` authenticated with a browser token, and `POST /v1/ui/pair`, get `403` unless the host and port of `Origin` match the request destination (`X-Forwarded-Host`, or `Host` when absent). An omitted port is filled with the scheme default (http 80, https 443).
- The Runtime API targets the caller's Session (self) and accepts only `sessionToken`. `localToken` and `browserToken` get `403`, the token of a closed Session gets `409` (session closed), and a token that matches no Session gets `401`.
- Errors are returned as `Error` (`{"message": "..."}`). Only the `403` for a request whose destination name is not allowed is returned as `text/plain`. The daemon checks the token before reading the body and query, so a request whose token is rejected gets one of `401`, `403`, or `409` regardless of its format. A malformed JSON body (including unknown fields) gets `400`, `415`, or `422`, and a malformed query gets `400`. A nonexistent path gets `404`, and a method the path does not accept gets `405`.
- Boolean queries (`includeDeleted`, `current`, `waiting`, `wait`, `tail`) are `true` when given without a value.
- `application/json` responses are returned after replacing strings containing stored tokens and the `localToken` with `[REDACTED]`. The `preview` of a Message is built from the `body` after replacement. The `token` of `POST .../attach` is returned as is.
- Time queries (`start`, `end`) are accepted in RFC 3339 and normalized to UTC with millisecond precision. The range is `[start, end)`. Unparsable values, or a `start` later than `end` (for metrics, a `start` at or after `end`), get `400`.
- Paths and queries that refer to an Actor by name (`actor`, `from`, `to`) refer to an Actor that is not deleted.

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
