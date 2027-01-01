# Returns the index.html of the Web UI

```http
GET /ui/
```

[Authentication](README.md#rules): None

## Responses

### 200

index.html

Content type: `text/html`

Type: string

### 304

`If-None-Match` matches the `ETag` of index.html

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
