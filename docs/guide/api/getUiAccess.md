# Returns what the Web UI may do as its caller

```http
GET /v1/ui/access
```

`admin` for `localToken` and `browserToken`, `read` for a caller without a token on a daemon started with `--anonymous-read`. `sessionToken` gets `403`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or no token

## Responses

### 200

The caller's access

Content type: `application/json`

Type: [UiAccess](schemas.md#uiaccess)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
