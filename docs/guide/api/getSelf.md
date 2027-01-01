# Returns the caller's Session

```http
GET /v1/self
```

[Authentication](README.md#rules): `sessionToken`

## Responses

### 200

The caller's Session and its Sub Agent Sessions

Content type: `application/json`

Type: [SessionResponse](schemas.md#sessionresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`: Called with `localToken` or `browserToken`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
