# Notifies resource changes with Server-Sent Events

```http
GET /v1/events
```

Every event has the event name `resource`, and its data is the JSON `{"resource": <kind>, "id": <ID>}`. It carries no values; the client redoes the corresponding read.

The kinds are `workspace`, `actor`, `session`, `record`, `message`, `log`, `quota`, plus `daemon` and `resync`, which handle the connection.

The ID of `actor` is the Actor's `name`; the ID of `record` is the ID of the Session the record was added to (the Actor's `name` for a record without a Session); the ID of `log` is the ID of the Session whose log cursor advanced. Workspace creation and deletion are notified as `workspace`, which belongs to no Workspace. Telemetry arrival is notified as `session` for a change in Session metrics, and as `quota` (whose ID is the request ID), which belongs to no Workspace, for a change in the quota of Runtime metrics.

Right after connecting, sends `{"resource":"daemon","id":<instanceId>}`. When the daemon starts to stop, sends `{"resource":"daemon","id":"shutdown"}` and closes.

When notifications fall behind, sends `{"resource":"resync","id":<workspace or "*">}`.

Sends a keep-alive comment every 15 seconds.

A `sessionToken` connection that omits `workspace` is treated as specifying the Session's Workspace, and any other `workspace` gets `403`. Of the `workspace` events, it receives only those of the Session's Workspace. `browserToken` and `sessionToken` connections close when the token becomes invalid.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Query parameters

- `workspace` ([Key](schemas.md#key), optional): Sends only events of this Workspace and events that belong to no Workspace.

## Responses

### 200

The event stream

Content type: `text/event-stream`

Type: string

```text
event: resource
data: {"resource":"session","id":"session_a248d4409be346b0ba85b3addd900222"}
```

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
