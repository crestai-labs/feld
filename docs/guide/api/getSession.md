# Returns a Session and the Sub Agent Sessions projected from its transcript entries

```http
GET /v1/sessions/{session}
```

Given the ID of a Sub Agent Session, returns that Sub Agent Session projected from the transcript entries of the parent Session.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): Example: `session_a248d4409be346b0ba85b3addd900222`.

## Responses

### 200

The Session, or the Sub Agent Session

Content type: `application/json`

Type: [SessionResponse](schemas.md#sessionresponse) or [SubAgentSessionResponse](schemas.md#subagentsessionresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
