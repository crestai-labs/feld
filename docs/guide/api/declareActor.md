# Declares an Actor once, or with `dryRun` answers what the declaration would change

```http
PUT /v1/workspaces/{workspace}/actors/{actor}
```

Makes the Actor match the declaration once: creates it when no live Actor holds the name (`action: create`), brings a differing live Actor to match while keeping its `id` (`replace`), or leaves a matching one as it is (`unchanged`). `fields` are the fields that differ, by dotted path (`env.EPIC`, `schedule.cron`, `grants`), as `before` and `after`; a create lists every field of the new Actor, and `unchanged` lists none.

The `launchSpec` is admitted as `POST` admits one, so the `providerOptions` the Execution Provider fills in are compared too. A field the request leaves out is kept as it is on a live Actor and takes its default on a new one: `grants` (none), `acceptFrom` (every Actor of the Workspace; `null` states that again), `declaredIn` (none), `schedule.timezone` (the daemon's) and `schedule.enabled` (true). A Job without `schedule` has no Schedule.

With `dryRun=true`, nothing is written, and `actor` is the live Actor, or `null` for a create.

The same refusals as `POST` apply: a different kind gets `409`, a `launchSpec` that does not fit the kind or a `schedule` on an Agent gets `400`, and `grants` or `trustWorkdir` from a Session token get `403`. `feld diff` and `feld apply` declare each Actor of a declaration file this way.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Query parameters

- `dryRun` (boolean, optional): Answers what the declaration would change, writing nothing. `true` without a value. Default: `false`.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `kind` ([ActorKind](schemas.md#actorkind))
- `launchSpec` ([LaunchSpec](schemas.md#launchspec))
- `grants` ([Grants](schemas.md#grants), optional)
- `acceptFrom` ([AcceptFrom](schemas.md#acceptfrom) or null, optional)
- `declaredIn` ([Key](schemas.md#key), optional)
- `caller` ([Caller](schemas.md#caller), optional)
- `schedule` (object, optional)
  - `cron` (string): 5-field cron expression.
  - `timezone` (string, optional): IANA timezone.
  - `enabled` (boolean, optional)

## Responses

### 200

What the declaration did, or with `dryRun` would do

Content type: `application/json`

Type: [DeclareResponse](schemas.md#declareresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
