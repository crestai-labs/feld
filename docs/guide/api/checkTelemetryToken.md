# Checks the telemetry token before the Collector reads the export body

```http
POST /v1/self/telemetry/token
```

[Authentication](README.md#rules): `internalToken`

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `token` (string): The telemetry token the Runtime Adapter put in the OTLP header. Minimum length: 1.

## Responses

### 204

The token derives from the current token of a Session without `end`

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `422`: No Session can be identified from the token
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
