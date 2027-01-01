# Requests a Session to stop

```http
POST /v1/sessions/{session}/stop
```

Records `lifecycle.stop` and `stop.requested`. Only `owned` Sessions accept it; other Sessions and closed Sessions get `409`.

A stop after a stop, or after a kill, on a Session that is not closed returns the existing record and sets `alreadyRequested` to `true`. A stop whose `observed` is `unknown` returns a retried record.

A Session whose observation is `lost` / `mismatched` closes with `endKind: unknown`.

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
