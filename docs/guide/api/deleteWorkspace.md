# Soft-deletes a Workspace

```http
DELETE /v1/workspaces/{workspace}
```

Records `deletedAt`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.

## Responses

### 200

The deleted Workspace

Content type: `application/json`

Type: [WorkspaceResponse](schemas.md#workspaceresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`: It is the default Workspace, or it has an Actor that is not deleted
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
