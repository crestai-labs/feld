# Deletes a Message

```http
DELETE /v1/messages/{message}
```

Records `deletedAt`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Path parameters

- `message` (string): Example: `message_3a9cde0fa6424ab2a2c249f85bba7552`.

## Responses

### 200

The deleted Message

Content type: `application/json`

Type: [MessageResponse](schemas.md#messageresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `409`: The Message has `read` or `queued`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
