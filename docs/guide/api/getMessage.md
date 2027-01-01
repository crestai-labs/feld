# Returns a Message

```http
GET /v1/messages/{message}
```

Also returns deleted Messages.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `message` (string): Example: `message_3a9cde0fa6424ab2a2c249f85bba7552`.

## Responses

### 200

Message

Content type: `application/json`

Type: [MessageResponse](schemas.md#messageresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
