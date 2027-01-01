# Attaches a running Runtime as a Session of the Actor

```http
POST /v1/workspaces/{workspace}/actors/{actor}/attach
```

Creates an Actor of kind `agent` and a Session with `startKind` `attach` and `ownership` `attached`. Creates the Actor if it does not exist; for an existing Actor, keeps its `launchSpec`.

If the Runtime process to attach is the same entity as an `attached` current Session, reissues the token without creating a Session, invalidates the old token, and sets `reattached` to `true`.

A Workspace key or Actor name that does not match the grammar, and a `runtime` or `placement.provider` that is not installed, get `400`; a nonexistent Workspace gets `404`.

An Actor of kind `job`, a Runtime process that is the current Session of another Actor, and an attach that admission rejects get `409`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `placement` ([Placement](schemas.md#placement))
- `runtime` (string): Example: `claude-code`, `codex`.
- `runtimeTelemetryPrepared` (boolean, optional): Whether the Runtime process started with the telemetry environment Feld prepared. When false, the Session metrics other than context window utilization are `unavailable`, and `source` holds the reason. Default: `true`.

## Responses

### 200

The attached Session and its Session token

Content type: `application/json`

Type: [AttachResponse](schemas.md#attachresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
