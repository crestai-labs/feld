# Returns an Actor by `id`

```http
GET /v1/actors/{actor}
```

Also returns deleted Actors.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `actor` (string): The `id` of the Actor. Example: `actor_360d61e8b0d44c83ac93d34f59f78e79`.

## Responses

### 200

Actor

Content type: `application/json`

Type: [ActorResponse](schemas.md#actorresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `401`
- `403`
- `404`
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
