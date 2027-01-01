# Accepts Messages from Actors of other Workspaces

```http
PUT /v1/workspaces/{workspace}/accept-from/{fromWorkspace}/{actorPattern}
```

Adds the entry to the Workspace's `acceptFrom`; an entry already present is kept as is.

A `fromWorkspace` equal to the Workspace, and a parameter that does not match its grammar, get `400`.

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
