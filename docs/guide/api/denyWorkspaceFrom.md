# Removes an entry of the Workspace's acceptFrom

```http
DELETE /v1/workspaces/{workspace}/accept-from/{fromWorkspace}/{actorPattern}
```

Removes the entry from the Workspace's `acceptFrom`; an absent entry leaves it as is. Actors that another entry matches are still accepted.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `fromWorkspace` ([KeyPattern](schemas.md#keypattern)): The other Workspaces, as a key or a pattern.
- `actorPattern` ([KeyPattern](schemas.md#keypattern)): The Actors of those Workspaces, as a name or a pattern.

## Responses

### 200

The Workspace

Content type: `application/json`

Type: [WorkspaceResponse](schemas.md#workspaceresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
