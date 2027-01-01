# Requests the daemon to stop

```http
POST /v1/daemon/shutdown
```

Leaves Sessions untouched.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Responses

### 200

The stop request was accepted

Content type: `application/json`

Type: object

- `accepted` (`true`)
- `pid` (integer)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
