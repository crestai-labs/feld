# Launches the next-generation Session with the Actor's launchSpec

```http
POST /v1/workspaces/{workspace}/actors/{actor}/start
```

Launches when admission passes. `startKind` is `start` for the first generation, and `replacement` when a previous generation exists.

Records spawned for each request; when called with a `sessionToken`, the Actor of that Session becomes the `spawner`.

An Actor without a `launchSpec`, and a launch that admission rejects, get `409`.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Responses

### 200

The launched Session

Content type: `application/json`

Type: [StartResponse](schemas.md#startresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
