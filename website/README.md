# Documentation site

The [Docusaurus](https://docusaurus.io/) site of Feld's documentation. Its pages are the Markdown in [`docs/guide/`](../docs/guide/) and [`docs/spec/`](../docs/spec/), read in place, so a document is edited there.

```sh
npm --prefix website ci      # once
npm --prefix website start   # dev server at http://localhost:3000/feld/
make site                    # generate the API reference, type-check and build into website/build; a broken link or anchor fails it
```

## Layout

- `docusaurus.config.ts`: the site, its menus, and which documents it takes
- `sidebars.ts`: one sidebar per menu. A new document is added here
- `scripts/generate-api.mts`: writes the API reference, [`docs/guide/api/`](../docs/guide/api/), and its sidebar from the [OpenAPI definition](../docs/guide/daemon-api.openapi.yaml) (`make api-docs`)
- `plugins/repository-links.ts`: points links to repository files outside the site at GitHub
- `plugins/github-alerts.ts`: draws GitHub alerts (`> [!NOTE]`) as admonitions
- `src/`: the top page and the styles

Images come from `docs/assets/`. A `.md` file is read as CommonMark, the way GitHub renders it.

## Translations

English is the default, and a page without a translation shows the English. A translated page is at the path of its original under `docs/`:

```text
website/i18n/<locale>/docusaurus-plugin-content-docs/current/guide/quickstart.md
```

- It keeps the relative links of its original and the anchors of its headings (`## インストール {#install}`)
- A translation that GitHub also shows stays in `docs/`, such as `docs/guide/quickstart.ja.md`, and its path in `i18n/` is a symbolic link to it
- The strings of the top page are in `website/i18n/<locale>/code.json`
- A change to an original updates its translations in the same PR

Japanese covers Quickstart, Guides, Operations, and `docs/spec/concepts/`. The dev server serves one language: `npm --prefix website start -- --locale ja`.

To add a language, add it to `i18n.locales` in `docusaurus.config.ts`. `npm --prefix website run docusaurus write-translations -- --locale <locale>` writes the files for the strings of the menus and the theme.
