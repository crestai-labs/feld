# Returns the daemon status

```http
GET /v1/daemon/status
```

`version` is the same value as `feld --version`, `otlp` is the current Collector endpoint, `startedAt` is the daemon start time, and `serverTime` is the response time.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Responses

### 200

The daemon status

Content type: `application/json`

Type: [DaemonStatus](schemas.md#daemonstatus)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
