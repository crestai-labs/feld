# Sets a label on an Actor

```http
PUT /v1/workspaces/{workspace}/actors/{actor}/labels/{key}
```

Replaces the label of the same key, and records `label.set`. `by` is `admin` for a `localToken` or browser token, and `actor` for a `sessionToken`.

A `sessionToken` sets labels only on the Actor of its Session; another Actor gets `403`.

A `key` that does not match the `Key` grammar, and an `until` that is not RFC 3339 or is not after now, get `400`.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.
- `key` (string): The key of the label. Follows the same grammar as `Key`. Example: `waiting-upstream`.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `until` (date-time string, optional): When the label lapses. Omitted, it stays until cleared.
- `reason` (string, optional)

## Responses

### 200

The labelled Actor

Content type: `application/json`

Type: [ActorResponse](schemas.md#actorresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
