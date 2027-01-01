# Creates an Actor

```http
POST /v1/workspaces/{workspace}/actors
```

If an Actor with the same name that is not deleted exists, replaces its `launchSpec` and Schedule with the request contents, keeping the same `id`.

The Schedule is replaced, keeping `enabled`, when `schedule` is present, and removed when it is absent. Only a Job accepts `schedule`; an Agent gets `400`. A different kind gets `409`, and a `launchSpec` other than `runtime` for kind `agent` or other than `command` for `job` gets `400`, without writing anything.

Omitting `schedule.timezone` uses the daemon's timezone.

Only an Admin token can give `grants`; a Session token request that includes `grants` gets `403`. A replacement that omits `grants` keeps the Actor's grants.

A replacement that omits `acceptFrom` keeps the Actor's `acceptFrom`.

`declaredIn` is the name of the declaration file whose `feld apply` declares the Actor. A replacement that omits it keeps the Actor's `declaredIn`.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `name` ([Key](schemas.md#key))
- `kind` ([ActorKind](schemas.md#actorkind))
- `launchSpec` ([LaunchSpec](schemas.md#launchspec))
- `grants` ([Grants](schemas.md#grants), optional)
- `acceptFrom` ([AcceptFrom](schemas.md#acceptfrom), optional)
- `declaredIn` ([Key](schemas.md#key), optional)
- `caller` ([Caller](schemas.md#caller), optional)
- `schedule` (null or object, optional)
  - `cron` (string): 5-field cron expression.
  - `timezone` (string or null, optional): IANA timezone.

## Responses

### 200

The created or replaced Actor

Content type: `application/json`

Type: [ActorResponse](schemas.md#actorresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
