# Returns a file of the Web UI build, or index.html for a page route

```http
GET /ui/{path}
```

If `path` is a file of the build, returns that file. For a path without an extension (a page route such as `daemon` or `settings`),

returns index.html, and the page renders the route. Every file is returned with `Cache-Control: no-cache` and an `ETag` of the SHA-256 of its content,

and `304` is returned if `If-None-Match` matches the `ETag`.

[Authentication](README.md#rules): None

## Path parameters

- `path` (string): Example: `app.js`, `app.css`, `index.html`, `assets/feld-logo-<hash>.png`, `daemon`, `settings`.

## Responses

### 200

A file of the build, or index.html

Content type: `text/html`

Type: string

Content type: `text/javascript`

Type: string

Content type: `text/css`

Type: string

Content type: `image/png`

Type: string

Media type: image/png.

### 304

`If-None-Match` matches the `ETag` of the file

### 404

No file exists for a path with an extension, or the path contains a `..` segment

<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->
