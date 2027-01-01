# Lists Workspaces

```http
GET /v1/workspaces
```

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Query parameters

- `includeDeleted` (boolean, optional): Includes deleted ones. `true` without a value. Default: `false`.

## Responses

### 200

The list of Workspaces

Content type: `application/json`

Type: object

- `workspaces` (array of [Workspace](schemas.md#workspace))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
