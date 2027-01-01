# Attributes telemetry received by the Collector to a Session and stores it as Telemetry

```http
POST /v1/self/telemetry
```

The request body is limited to 8 MiB, and the base64-decoded payload to 4 MiB.

[Authentication](README.md#rules): `internalToken`

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `requestId` (string): The ID the Collector gave the request. Minimum length: 1.
- `token` (string): The telemetry token the Runtime Adapter put in the OTLP header (a value derived from the Session token). Minimum length: 1.
- `signal` (`metrics` or `logs`)
- `contentType` (`application/x-protobuf`)
- `payload` (string): Encoding: base64.

## Responses

### 200

Stored, or Telemetry with the same request ID is already stored

Content type: `application/json`

Type: object

- `accepted` (`true`)
- `duplicate` (boolean)
- `session` (string)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `409`: Different content arrived with the same `requestId`
- `413`
- `422`: No Session can be identified from the token
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
