# Returns a Workspace

```http
GET /v1/workspaces/{workspace}
```

Also returns deleted Workspaces.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.

## Responses

### 200

Workspace

Content type: `application/json`

Type: [WorkspaceResponse](schemas.md#workspaceresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
