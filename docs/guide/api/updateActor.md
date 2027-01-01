# Partially updates the name, launchSpec, Schedule, grants, and acceptFrom of an Actor

```http
PATCH /v1/workspaces/{workspace}/actors/{actor}
```

`name` changes the Actor's name, keeping its `id`, Session history, and mailbox. Renaming to a name held by another live Actor in the same Workspace, and renaming an Actor whose current Session is running, get `409`.

`launchSpec` is handled per top-level field: replaced when present, kept when absent, and removed when `null`. The merged `launchSpec` is validated with the same rules as creation.

`schedule` replaces only those of `cron`, `timezone`, and `enabled` that are present, and only a Job accepts it. For a Job without a Schedule, `cron` is required and a Schedule is created. A `schedule` for an Agent, and a `schedule` without `cron` for a Job without a Schedule, get `400`.

Toggling `schedule.enabled` is pause / resume. A Session token with the `control` grant can send a request that changes only `schedule.enabled` to any Job in its Workspace, including one with grants; any other change needs `manage-agent` / `manage-job` and an Actor without grants or `trustWorkdir`.

`grants` replaces the Actor's grants entirely. Only an Admin token can give it; a Session token request that includes `grants` gets `403`.

`acceptFrom` replaces the Actor's `acceptFrom` entirely; `null` reverts it to omitted (accepting from all Actors the Workspace accepts).

A request with no `name`, no fields in `launchSpec` or `schedule`, and neither `grants` nor `acceptFrom` gets `400`.

Changes to launchSpec and Schedule leave the current Session untouched and take effect from the next launch.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `name` ([Key](schemas.md#key), optional)
- `launchSpec` ([LaunchSpecPatch](schemas.md#launchspecpatch), optional)
- `schedule` (object, optional)
  - `cron` (string, optional)
  - `timezone` (string, optional)
  - `enabled` (boolean, optional)
- `grants` ([Grants](schemas.md#grants), optional)
- `acceptFrom` ([AcceptFrom](schemas.md#acceptfrom) or null, optional)
- `caller` ([Caller](schemas.md#caller), optional)

## Responses

### 200

The updated Actor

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
