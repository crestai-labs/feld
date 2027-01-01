# Lists Sessions

```http
GET /v1/sessions
```

Returns newest first. A time range selects Sessions whose `[start, end)` overlaps it.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Query parameters

- `workspace` (string, optional): Filters the target by Workspace key. Omitted, targets all Workspaces.
- `actor` (string, optional): Filters the target by Actor `name`.
- `kind` ([ActorKind](schemas.md#actorkind), optional): The kind of the Actor.
- `current` (boolean, optional): Returns only Sessions without `end`. `true` without a value. Default: `false`.
- `start` (date-time string, optional): The start of the range (inclusive). RFC 3339.
- `end` (date-time string, optional): The end of the range (exclusive). RFC 3339.
- `subAgents` (boolean, optional): Includes in `subAgents` the Sub Agent Sessions projected from the transcript entries of the returned Sessions. `true` without a value. Default: `false`.

## Responses

### 200

The list of Sessions

Content type: `application/json`

Type: object

- `sessions` (array of [Session](schemas.md#session))
- `subAgents` (array of [SubAgentSession](schemas.md#subagentsession), optional): Returned only when `subAgents` is specified.

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
