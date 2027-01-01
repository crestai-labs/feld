# Searches records

```http
GET /v1/records
```

Returns records in `sequence` order (the overall order along time). Pass `nextAfter` as `after` to read the rest.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Query parameters

- `workspace` (string, optional): Filters the target by Workspace key. Omitted, targets all Workspaces.
- `actor` (string, optional): Filters the target by Actor `name`.
- `session` (string, optional): ID of the Session the record belongs to. A `spawned` record also belongs to the Session of `spawnerSessionId`.
- `kind` ([RecordKind](schemas.md#recordkind), optional)
- `start` (date-time string, optional): The start of the range (inclusive). RFC 3339.
- `end` (date-time string, optional): The end of the range (exclusive). RFC 3339.
- `after` (integer, optional): Returns records after this `sequence`. Minimum: 0. Default: `0`.

## Responses

### 200

The list of records

Content type: `application/json`

Type: object

- `records` (array of [Record](schemas.md#record))
- `nextAfter` (integer): The `sequence` of the last record. The request's `after` when there is none.

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
