# Stops the current Session and launches the next generation

```http
POST /v1/workspaces/{workspace}/actors/{actor}/restart
```

Accepted only when the current Session is `owned` and running; otherwise returns `409`. Responds once stop has been requested for the current Session, and launches the next generation as `replacement` when that Session closes.

Records spawned.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Responses

### 200

The Session that stop was requested for, and the next generation launched by the time of the response

Content type: `application/json`

Type: [RestartResponse](schemas.md#restartresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
