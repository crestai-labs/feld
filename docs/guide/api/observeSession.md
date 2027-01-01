# Has the Provider observe the Session's entity now, and records and returns the result

```http
POST /v1/sessions/{session}/observe
```

A closed Session gets `409`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): Example: `session_a248d4409be346b0ba85b3addd900222`.

## Responses

### 200

The Session after observation. `subAgents` is always empty.

Content type: `application/json`

Type: [SessionResponse](schemas.md#sessionresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
