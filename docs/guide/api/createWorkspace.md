# Creates a Workspace

```http
POST /v1/workspaces
```

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `key` ([Key](schemas.md#key))

## Responses

### 200

The created Workspace

Content type: `application/json`

Type: [WorkspaceResponse](schemas.md#workspaceresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `409`: A Workspace with the same key already exists
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
