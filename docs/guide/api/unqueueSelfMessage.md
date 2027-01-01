# Withdraws `queued` from Messages the Runtime did not put into its queue

```http
DELETE /v1/self/messages/{message}/queued
```

Removes the `queued` recorded by the caller's Session and returns the Messages. Returns as-is a Message that has `read` or whose `queued` another Session recorded.

[Authentication](README.md#rules): `sessionToken`

## Path parameters

- `message` (string)

## Responses

### 200

Message

Content type: `application/json`

Type: [MessageResponse](schemas.md#messageresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`: Called with `localToken` or `browserToken`, or specified a Message not addressed to the caller's Actor
- `404`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
