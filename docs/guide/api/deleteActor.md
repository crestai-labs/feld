# Soft-deletes an Actor

```http
DELETE /v1/workspaces/{workspace}/actors/{actor}
```

Records `deletedAt`. A deleted Actor is reached with `GET /v1/actors/{actor}`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Responses

### 200

The deleted Actor

Content type: `application/json`

Type: [ActorResponse](schemas.md#actorresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`: The current Session is running
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
