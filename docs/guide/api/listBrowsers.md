# Lists valid browser tokens

```http
GET /v1/ui/browsers
```

Returns browser tokens that are unexpired and not revoked, in order of issue time. Values are not included. `browserToken` and `sessionToken` get `403`.

[Authentication](README.md#rules): `localToken`

## Responses

### 200

The list of browser tokens

Content type: `application/json`

Type: object

- `browsers` (array of [Browser](schemas.md#browser))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
