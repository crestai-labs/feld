# Sends a Message to an Actor

```http
POST /v1/workspaces/{workspace}/actors/{actor}/messages
```

`from` and `fromSessionId` are determined by the token: Admin for a `localToken`, and the Actor of that Session for a `sessionToken`.

`toSessionId` is the recipient's current Session at the time of acceptance.

A `body` that is empty after trimming, and a `label` that does not match the `Key` grammar, get `400`.

With a `sessionToken`, sending to an Actor in another Workspace whose `acceptFrom` does not accept that Session's Actor, or to an Actor whose `acceptFrom` does not accept it, gets `403`.

The `sessionToken` of a closed Session gets `409` as session closed.

[Authentication](README.md#rules): `localToken`, or `browserToken` with `browserKey`, or `sessionToken`

## Path parameters

- `workspace` (string): The key of the Workspace. Example: `default`.
- `actor` (string): The `name` of the Actor.

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `label` (string, optional): A name given to the kind of Message. Follows the same grammar as `Key`.
- `body` (string)

## Responses

### 200

The accepted Message

Content type: `application/json`

Type: [MessageResponse](schemas.md#messageresponse)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`
- `404`
- `409`: The token's Session is closed (session closed)
- `500`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
