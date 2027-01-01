import { existsSync } from "node:fs";
import path from "node:path";
import type { Link, Root } from "mdast";
import { visit } from "unist-util-visit";

const root = path.resolve(__dirname, "../..");
const translations = /\/i18n\/[^/]+\/docusaurus-plugin-content-docs\/current\//;

// The documents the site leaves out, and every file that is not a document.
const onSite = (file: string) =>
  /^docs\/(guide|spec\/(concepts|design))\/.*\.md$/.test(file) &&
  !/^docs\/guide\/(README|.*\.(ja|zh-CN))\.md$/.test(file);

// Writes a relative link between pages from the root of the documents, where Docusaurus looks
// for the translation first and then for the original, and points a link to a repository file
// outside the site at GitHub. A link to a file the repository lacks fails the build.
export default function repositoryLinks({ repository }: { repository: string }) {
  return (tree: Root, file: { path: string }) => {
    // A translation keeps the relative links of the document it translates.
    const [, translated] = file.path.split(translations);
    const source = translated ? path.join(root, "docs", translated) : file.path;
    visit(tree, "link", (link: Link) => {
      if (/^([a-z][a-z+.-]*:|#|\/)/i.test(link.url)) return;
      const [target, hash] = link.url.split("#");
      const absolute = path.resolve(path.dirname(source), decodeURI(target));
      const relative = path.relative(root, absolute);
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
