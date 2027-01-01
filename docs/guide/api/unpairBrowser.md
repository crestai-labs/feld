# Revokes the request's browser token and clears the cookie

```http
POST /v1/ui/unpair
```

Sign out of the Web UI. `localToken` and `sessionToken` get `403`.

[Authentication](README.md#rules): `browserToken` with `browserKey`

## Responses

### 204

Revoked

Headers:

- `Set-Cookie` (string)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
