# Returns Session metrics

```http
GET /v1/sessions/{session}/metrics
```

Returns, from the Session's Runtime telemetry, the `status` and `source` of each metric, plus series when `reported`. Omitting the range aggregates the whole Session. Given the ID of a Sub Agent Session, returns every metric as `n/a` ("Included in the parent Session").

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): A Session ID, or the ID of a Sub Agent Session.

## Query parameters

- `start` (date-time string, optional): The start of the range (inclusive). RFC 3339.
- `end` (date-time string, optional): The end of the range (exclusive). RFC 3339.
- `bucket` (integer, optional): The width of a time-series bin in seconds. 60 or more. Omitted, the whole range is one bin. Minimum: 60.
- `metric` ([MetricName](schemas.md#metricname), optional): Narrows the returned metrics to one.

## Responses

### 200

The list of metrics

Content type: `application/json`

Type: [SessionMetrics](schemas.md#sessionmetrics)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
