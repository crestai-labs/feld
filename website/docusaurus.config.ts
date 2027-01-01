import { existsSync, realpathSync } from "node:fs";
import path from "node:path";
import type * as Preset from "@docusaurus/preset-classic";
import type { Config } from "@docusaurus/types";
import { themes } from "prism-react-renderer";
import githubAlerts from "./plugins/github-alerts.ts";
import repositoryLinks from "./plugins/repository-links.ts";

const repository = "https://github.com/crestai-labs/feld";

// The file of a page in the repository: its translation where there is one, else its original.
// The API reference is generated from the definition.
const sourceOf = (locale: string, docPath: string) => {
  if (docPath.startsWith("guide/api/")) return "docs/guide/daemon-api.openapi.yaml";
  const translation = path.join(__dirname, "i18n", locale, "docusaurus-plugin-content-docs/current", docPath);
  return existsSync(translation)
    ? path.relative(path.resolve(__dirname, ".."), realpathSync(translation))
    : `docs/${docPath}`;
};

const config: Config = {
  title: "Feld",
  tagline: "Agent Loop Control Plane",
  url: "https://crestai-labs.github.io",
  baseUrl: "/feld/",
  organizationName: "crestai-labs",
  projectName: "feld",
  favicon: "feld-logo.png",
  staticDirectories: ["../docs/assets"],
  trailingSlash: false,

  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  onDuplicateRoutes: "throw",

  // The pages of a locale are in `i18n/<locale>/` (README.md).
  i18n: {
    defaultLocale: "en",
    locales: ["en", "ja"],
    localeConfigs: {
      en: { label: "English" },
      ja: { label: "日本語" },
    },
  },

  // `.md` is read as the CommonMark that GitHub renders, `.mdx` as MDX.
  markdown: {
    format: "detect",
    mermaid: true,
    hooks: {
      onBrokenMarkdownLinks: "throw",
      onBrokenMarkdownImages: "throw",
    },
  },
  themes: ["@docusaurus/theme-mermaid"],
  plugins: [
    // webpack resolves the theme's import of this optional package even while it is unused.
    () => ({
      name: "mermaid-without-elk",
      configureWebpack: () => ({ resolve: { alias: { "@mermaid-js/layout-elk": false } } }),
    }),
    // A translation kept in `docs/` is a symbolic link in `i18n/`, and is the page at the link.
    () => ({
      name: "linked-translations",
      configureWebpack: () => ({ resolve: { symlinks: false } }),
    }),
  ],

  presets: [
    [
      "classic",
      {
        docs: {
          path: "../docs",
          routeBasePath: "/",
          include: ["guide/*.md", "guide/api/*.md", "spec/concepts/**/*.md", "spec/design/**/*.md"],
          // The index of the directory on GitHub, and the translations GitHub shows.
          exclude: ["guide/README.md", "guide/*.ja.md", "guide/*.zh-CN.md"],
          sidebarPath: "./sidebars.ts",
          editUrl: ({ locale, docPath }) => `${repository}/edit/main/${sourceOf(locale ?? "en", docPath)}`,
          beforeDefaultRemarkPlugins: [[repositoryLinks, { repository }], githubAlerts],
        },
        blog: false,
        theme: { customCss: "./src/css/custom.css" },
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    colorMode: { respectPrefersColorScheme: true },
    navbar: {
      title: "Feld",
      logo: { alt: "", src: "feld-logo.png" },
      items: [
        { type: "docSidebar", sidebarId: "quickstart", label: "Quickstart" },
        { type: "docSidebar", sidebarId: "concepts", label: "Concepts" },
        { type: "docSidebar", sidebarId: "guides", label: "Guides" },
        { type: "docSidebar", sidebarId: "operations", label: "Operations" },
        { type: "docSidebar", sidebarId: "cli", label: "CLI" },
        { type: "docSidebar", sidebarId: "api", label: "API" },
        { type: "localeDropdown", position: "right" },
        { href: repository, label: "GitHub", position: "right" },
      ],
    },
    docs: { sidebar: { hideable: true } },
    footer: {
      links: [
        { label: "GitHub", href: repository },
        { label: "Releases", href: `${repository}/releases` },
        { label: "License", href: `${repository}/blob/main/LICENSE` },
      ],
    },
    prism: {
      theme: themes.github,
      darkTheme: themes.dracula,
      additionalLanguages: ["bash", "json"],
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
