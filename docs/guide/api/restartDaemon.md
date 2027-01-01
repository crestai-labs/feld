# Requests the daemon to restart

```http
POST /v1/daemon/restart
```

Stops the daemon and starts it again, like `feld daemon restart`. It stops after returning the response; the new daemon has a different `instanceId` and inherits the `localToken`. Requests made during a restart join the same restart. Leaves Sessions untouched.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`

## Responses

### 200

The restart request was accepted

Content type: `application/json`

Type: object

- `accepted` (`true`)
- `pid` (integer): The pid of the daemon that stops.
- `instanceId` (string): The instance ID of the daemon that stops.

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
