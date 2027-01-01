# Lists installed Runtime Adapters

```http
GET /v1/runtimes
```

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Responses

### 200

The list of Runtime Adapters

Content type: `application/json`

Type: object

- `runtimes` (array of [RuntimeEntry](schemas.md#runtimeentry))

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
