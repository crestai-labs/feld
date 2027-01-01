# Returns Runtime metrics

```http
GET /v1/runtimes/{runtime}/metrics
```

Returns series that aggregate, per Runtime and account, the metrics of Sessions in all Workspaces that overlap the range, along with the account quota.

Omitting `metric` returns all metrics and `quota`. With `metric=quota`, `metrics` is empty and only `quota` is returned.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Path parameters

- `runtime` (string): The name of an installed Runtime Adapter. Example: `claude-code`, `codex`.

## Query parameters

- `start` (date-time string, optional): The start of the range (inclusive). RFC 3339.
- `end` (date-time string, optional): The end of the range (exclusive). RFC 3339.
- `bucket` (integer, optional): The width of a time-series bin in seconds. 60 or more. Omitted, the whole range is one bin. Minimum: 60.
- `metric` ([MetricName](schemas.md#metricname) or `quota`, optional): Narrows the returned metrics to one.

## Responses

### 200

Runtime metrics

Content type: `application/json`

Type: [RuntimeMetrics](schemas.md#runtimemetrics)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`: The Runtime Adapter is not installed
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
