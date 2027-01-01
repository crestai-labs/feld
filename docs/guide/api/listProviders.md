# Lists installed Execution Providers

```http
GET /v1/providers
```

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Responses

### 200

The list of Execution Providers

Content type: `application/json`

Type: object

- `providers` (array of [ProviderEntry](schemas.md#providerentry))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
