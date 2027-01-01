# Requests a Session to be killed

```http
POST /v1/sessions/{session}/kill
```

Records `lifecycle.kill` and `kill.requested` in the same form as stop. Accepted after a stop is accepted, as long as there is no `end`.

A kill after a kill on a Session that is not closed returns the existing record and sets `alreadyRequested` to `true`. A kill whose `observed` is `unknown` returns a retried record.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): Example: `session_a248d4409be346b0ba85b3addd900222`.

## Responses

### 200

The accepted stop / kill. `alreadyRequested` is `true` when an existing record is returned.

Content type: `application/json`

Type: object

- `session` ([Session](schemas.md#session))
- `alreadyRequested` (boolean)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
