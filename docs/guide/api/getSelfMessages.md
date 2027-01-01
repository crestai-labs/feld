# Takes unread Messages from the mailbox of the caller's Actor

```http
GET /v1/self/messages
```

Returns Messages without `read` in FIFO order and records nothing.

With `wait=true`, holds the response until an unread Message arrives. Returns `503` when the daemon starts to stop.

[Authentication](README.md#rules): `sessionToken`

## Query parameters

- `limit` (integer, optional): The maximum number of Messages to return. Omitted, returns all. Minimum: 0.
- `wait` (boolean, optional): `true` without a value. Default: `false`.

## Responses

### 200

Unread Messages

Content type: `application/json`

Type: [MessageList](schemas.md#messagelist)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`: Called with `localToken` or `browserToken`
- `404`
- `409`: The token's Session is closed (session closed)
- `500`
- `503`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
