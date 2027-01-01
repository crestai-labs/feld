# Issues a pairing code

```http
POST /v1/ui/pairing-codes
```

The code is 8 characters drawn from 31 characters, the digits and uppercase letters excluding `0`, `1`, `I`, `L`, and `O`, and is returned in the form `XXXX-XXXX`. It is valid for 5 minutes after issue and can be used once. The daemon keeps the code only in memory, as a hash.

`name` becomes the name of the browser token issued on redemption. `browserToken` and `sessionToken` get `403`.

[Authentication](README.md#rules): `localToken`

## Request body

Optional.

Content type: `application/json`

Type: object

Unknown fields are rejected.

- `name` (string, optional): Default: `browser`. Example: `laptop`.

## Responses

### 200

The issued pairing code

Content type: `application/json`

Type: [PairingCode](schemas.md#pairingcode)

### Errors

Each answers an [Error](schemas.md#error) as `application/json`.

- `400`
- `401`
- `403`

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
