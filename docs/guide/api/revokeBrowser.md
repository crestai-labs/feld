# Revokes a browser token

```http
DELETE /v1/ui/browsers/{browserId}
```

The browser's next request gets `401`. An `id` that does not exist, has expired, or is already revoked gets `404`. `browserToken` and `sessionToken` get `403`.

[Authentication](README.md#rules): `localToken`

## Path parameters

- `browserId` (string): The `id` of the browser token. Example: `browser_5c1f0e9a2b7d4c86a3e1f4b2d9c07a51`.

## Responses

### 200

The revoked browser token

Content type: `application/json`

Type: object

- `browser` ([Browser](schemas.md#browser))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
