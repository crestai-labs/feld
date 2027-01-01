# Lists the Actors of a Workspace

```http
GET /v1/workspaces/{workspace}/actors
```

Orders Actors with a current Session first, then Actors in `attention`, then the rest; ties are ordered by `name`, then `createdAt`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.

## Query parameters

- `kind` ([ActorKind](schemas.md#actorkind), optional)
- `includeDeleted` (boolean, optional): Includes deleted ones. `true` without a value. Default: `false`.

## Responses

### 200

The list of Actors

Content type: `application/json`

Type: object

- `workspace` (string)
- `actors` (array of [Actor](schemas.md#actor))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`: The Workspace does not exist or is deleted
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
