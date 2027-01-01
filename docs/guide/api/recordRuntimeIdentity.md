# Records the Runtime identity of the caller's Session

```http
POST /v1/self/runtime
```

Records the Runtime-side session id, the location of the transcript file, and `model`. Resending the same content is idempotent, and its arrival flows to `GET /v1/events` as a change in the Session's log cursor.

The session id and location do not change once recorded, and a different pair returns `409`. When attach reissues the token, the record is cleared, and the next pair that arrives with the new token is recorded. `model` takes each non-null value that arrives, and null keeps the recorded value.

A Session that is not agent-runtime returns `409`.

[Authentication](README.md#rules): `sessionToken`

## Request body

Content type: `application/json`

Type: [RuntimeIdentity](schemas.md#runtimeidentity)

## Responses

### 200

The Session after recording. `subAgents` is always empty.

Content type: `application/json`

Type: [SessionResponse](schemas.md#sessionresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`: Called with `localToken` or `browserToken`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
