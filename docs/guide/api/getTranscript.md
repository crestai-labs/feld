# Returns the transcript of an agent-runtime Session

```http
GET /v1/sessions/{session}/transcript
```

A sequence of transcript entries that the Runtime Adapter projects from the transcript file into a common form. Given the ID of a Sub Agent Session, returns the transcript entries of that Sub Agent.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `session` (string): A Session ID, or the ID of a Sub Agent Session.

## Query parameters

- `after` (string, optional): Returns transcript entries after this cursor, oldest first. The cursor is a string defined by the Runtime Adapter. A cursor that points to no transcript entry gets `400`.
- `before` (string, optional): Returns `limit` transcript entries before this cursor, from the newest side. `400` when used with `after` or `tail`. A cursor that points to no transcript entry gets `400`.
- `limit` (integer, optional): The maximum number of rows to return. A value over 1000 is rounded down to 1000. Omitted, all rows. Minimum: 0.
- `tail` (boolean, optional): When `after` is absent, returns the latest `limit` entries. `true` without a value. Default: `false`.
- `view` (`conversation` or `all`, optional): `conversation` excludes transcript entries of kind `other`. Default: `all`.

## Responses

### 200

A page of the transcript

Content type: `application/json`

Type: [TranscriptPage](schemas.md#transcriptpage)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`: A program Session was specified
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
