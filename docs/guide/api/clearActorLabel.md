# Clears a label of an Actor

```http
DELETE /v1/workspaces/{workspace}/actors/{actor}/labels/{key}
```

Records `label.cleared`. An Actor without the label stays as it is, and nothing is recorded.

A `sessionToken` clears labels only of the Actor of its Session; another Actor gets `403`.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.
- `key` (string): The key of the label. Follows the same grammar as `Key`. Example: `waiting-upstream`.

## Responses

### 200

The Actor

Content type: `application/json`

Type: [ActorResponse](schemas.md#actorresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
