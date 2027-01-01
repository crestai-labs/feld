# Redirects to the Web UI

```http
GET /ui
```

The query (`workspace`, `session`) is appended as-is to the redirect target.

[Authentication](README.md#rules): None

## Responses

### 307

Redirects to `/ui/` (`/ui/?<query>` when there is a query)

Headers:

- `Location` (string): Example: `/ui/`, `/ui/?workspace=default`.

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
