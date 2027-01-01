# Redeems a pairing code for a browser token

```http
POST /v1/ui/pair
```

`code` is matched ignoring case and hyphens, and is consumed. Issues a browser token and returns the cookie value in `Set-Cookie` and the key in the body's `key`. If the request carries a valid browser token cookie and key, revokes that token before issuing.

`403` if `Origin` does not match the request's destination. `401` if the code does not exist, has expired, or is already used. After 5 consecutive `401`s, invalidates all codes valid at that moment.

[Authentication](README.md#rules): None

## Request body

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `code` (string): Example: `K7QM-4XPD`.

## Responses

### 200

The issued browser token. The cookie value appears only in `Set-Cookie`, and the key only in the body's `key`

Headers:

- `Set-Cookie` (string)

Content type: `application/json`

Type: object

- `browser` ([Browser](schemas.md#browser))
- `key` (string): The value the Web UI keeps in the origin's `localStorage` and sends with the cookie in the `X-Feld-Browser-Key` header.

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
