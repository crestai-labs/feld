import { existsSync } from "node:fs";
import path from "node:path";
import type { Link, Root } from "mdast";
import { visit } from "unist-util-visit";

const root = path.resolve(__dirname, "../..");
const translations = /\/i18n\/([^/]+)\/docusaurus-plugin-content-docs\/current\//;

// The documents the site leaves out, and every file that is not a document.
const onSite = (file: string) =>
  /^docs\/(guide|spec\/(concepts|design))\/.*\.md$/.test(file) &&
  !/^docs\/guide\/(README|.*\.(ja|zh-CN))\.md$/.test(file);

// A link between the languages of one document (`quickstart.ja.md` from the original,
// `quickstart.md` from the translation), as the URL of that page relative to this one.
function languageLink(source: string, target: string, locale?: string) {
  const page = path.relative("docs", source).replace(/\.md$/, "");
  const targetLocale = new RegExp(`^docs/${page}\\.([\\w-]+)\\.md$`).exec(target)?.[1];
  const translation = `website/i18n/${targetLocale}/docusaurus-plugin-content-docs/current/${page}.md`;
  const toTranslation = targetLocale && existsSync(path.join(root, translation));
  if (!toTranslation && !(locale && target === source)) return undefined;
  const from = path.join(locale ?? "", path.dirname(page));
  return `pathname://${path.relative(from, path.join(toTranslation ? targetLocale : "", page))}`;
}

// Writes a relative link between pages from the root of the documents, where Docusaurus looks
// for the translation first and then for the original, and points a link to a repository file
// outside the site at GitHub. A link to a file the repository lacks fails the build.
export default function repositoryLinks({ repository }: { repository: string }) {
  return (tree: Root, file: { path: string }) => {
    // A translation keeps the relative links of the document it translates.
    const [, locale, translated] = file.path.split(translations);
    const source = translated ? path.join(root, "docs", translated) : file.path;
    visit(tree, "link", (link: Link) => {
      if (/^([a-z][a-z+.-]*:|#|\/)/i.test(link.url)) return;
      const [target, hash] = link.url.split("#");
      const absolute = path.resolve(path.dirname(source), decodeURI(target));
      const relative = path.relative(root, absolute);
      const language = languageLink(path.relative(root, source), relative, locale);
      if (language) {
        link.url = language;
        return;
      }
      if (onSite(relative)) {
        link.url = `/${path.relative("docs", relative)}${hash ? `#${hash}` : ""}`;
        return;
      }
      if (relative.startsWith("..") || !existsSync(absolute)) {
        throw new Error(`${file.path}: broken link to ${link.url}`);
      }
      link.url = `${repository}/blob/main/${relative}${hash ? `#${hash}` : ""}`;
    });
  };
}
