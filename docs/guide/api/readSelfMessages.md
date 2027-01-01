# Records `read` for Messages whose delivery is done

```http
POST /v1/self/messages/read
```

Records and returns `read` for each Message. For a Message that already has `read`, returns that `read`.

[Authentication](README.md#rules): `sessionToken`

## Request body

Content type: `application/json`

Type: array of string

The list of Message IDs.

## Responses

### 200

The recorded `read`

Content type: `application/json`

Type: object

- `reads` (array of [MessageRead](schemas.md#messageread))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`: Called with `localToken` or `browserToken`, or specified a Message not addressed to the caller's Actor
- `404`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
