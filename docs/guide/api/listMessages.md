# Returns Messages that are not deleted

```http
GET /v1/messages
```

Returns Messages oldest `accepted` first. The time range filters on `accepted`. An Actor's mailbox is the result of filtering by `to`. The body is shown as `preview`; read the full text with `GET /v1/messages/{message}`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Query parameters

- `workspace` (string, optional): Filters the target by Workspace key. Omitted, targets all Workspaces.
- `from` (string, optional): The `name` of the sender Actor, in the `workspace` when it is given; `workspace/actor` for a sender in another Workspace.
- `to` (string, optional): The `name` of the recipient Actor.
- `label` (string, optional): The `label` of the Message.
- `waiting` (boolean, optional): Returns only Messages without `read`. `true` without a value. Default: `false`.
- `start` (date-time string, optional): The start of the range (inclusive). RFC 3339.
- `end` (date-time string, optional): The end of the range (exclusive). RFC 3339.

## Responses

### 200

The list of Messages

Content type: `application/json`

Type: [MessageSummaryList](schemas.md#messagesummarylist)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
