# Returns the log (stdout / stderr lines) of a program Session

```http
GET /v1/sessions/{session}/output
```

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): Example: `session_a248d4409be346b0ba85b3addd900222`.

## Query parameters

- `after` (integer, optional): Returns rows after this sequence, oldest first. Minimum: 0. Default: `0`.
- `before` (integer, optional): Returns `limit` rows before this sequence, from the newest side. `400` when used with `after` or `tail`. Minimum: 0.
- `limit` (integer, optional): The maximum number of rows to return. A value over 1000 is rounded down to 1000. Omitted, all rows. Minimum: 0.
- `tail` (boolean, optional): When `after` is 0, returns the latest `limit` rows. `true` without a value. Default: `false`.

## Responses

### 200

A page of output

Content type: `application/json`

Type: [OutputPage](schemas.md#outputpage)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`: An agent-runtime Session was specified
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
