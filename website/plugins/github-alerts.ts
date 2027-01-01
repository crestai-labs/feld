import type { Blockquote, Root } from "mdast";
import { visit } from "unist-util-visit";

const types: Record<string, string> = {
  NOTE: "note",
  TIP: "tip",
  IMPORTANT: "info",
  WARNING: "warning",
  CAUTION: "danger",
};

// Draws a GitHub alert (`> [!NOTE]`) as an admonition.
export default function githubAlerts() {
  return (tree: Root) => {
    visit(tree, "blockquote", (quote: Blockquote) => {
      const paragraph = quote.children[0];
      const text = paragraph?.type === "paragraph" ? paragraph.children[0] : undefined;
      if (text?.type !== "text") return;
      const marker = /^\[!([A-Z]+)\]\s*/.exec(text.value);
      const type = marker && types[marker[1]];
      if (!type) return;
      text.value = text.value.slice(marker[0].length);
      quote.data = { ...quote.data, hName: "admonition", hProperties: { type } };
    });
  };
}
