// Generates the API reference, `docs/guide/api/`, from the daemon API's OpenAPI definition:
// a page per operation, the index (`README.md`), the schemas (`schemas.md`), and the sidebar
// (`sidebar.json`). A part of the definition it cannot draw stops it.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { parse } from "yaml";

type Schema = {
  $ref?: string;
  type?: string | string[];
  description?: string;
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  prefixItems?: Schema[];
  additionalProperties?: boolean | Schema;
  oneOf?: Schema[];
  anyOf?: Schema[];
  allOf?: Schema[];
  enum?: unknown[];
  const?: unknown;
  default?: unknown;
  examples?: unknown[];
  format?: string;
  pattern?: string;
  minimum?: number;
  minLength?: number;
  minItems?: number;
  maxItems?: number;
  uniqueItems?: boolean;
  contentEncoding?: string;
  contentMediaType?: string;
};
type Content = Record<string, { schema: Schema }>;
type Parameter = { $ref?: string; name: string; in: string; required?: boolean; allowEmptyValue?: boolean; description?: string; schema: Schema };
type Response = { $ref?: string; description: string; headers?: Record<string, { schema: Schema }>; content?: Content };
type Operation = {
  tags: string[];
  operationId: string;
  summary: string;
  description?: string;
  security?: Record<string, string[]>[];
  parameters?: Parameter[];
  requestBody?: { required?: boolean; content: Content };
  responses: Record<string, Response>;
};
type Definition = {
  info: { title: string; description: string };
  tags: { name: string; description?: string }[];
  "x-tagGroups": { name: string; tags: string[] }[];
  security: Record<string, string[]>[];
  paths: Record<string, Record<string, unknown> & { parameters?: Parameter[] }>;
  components: Record<string, Record<string, unknown>> & { schemas: Record<string, Schema> };
};

const source = path.resolve(import.meta.dirname, "../../docs/guide/daemon-api.openapi.yaml");
const output = path.resolve(import.meta.dirname, "../../docs/guide/api");
const definition = parse(readFileSync(source, "utf8")) as Definition;

const methods = ["get", "post", "put", "patch", "delete", "head", "options", "trace"];
const pathKeys = new Set(["parameters", ...methods]);
const schemaKeys = new Set(
  "$ref type description properties required items prefixItems additionalProperties oneOf anyOf allOf enum const default examples format pattern minimum minLength minItems maxItems uniqueItems contentEncoding contentMediaType".split(" "),
);

function resolve<T extends { $ref?: string }>(value: T): T {
  if (!value.$ref) return value;
  const [, , kind, name] = value.$ref.split("/");
  const target = definition.components[kind]?.[name];
  if (!target) throw new Error(`unresolved ${value.$ref}`);
  return target as T;
}

const code = (value: unknown) => {
  const text = typeof value === "string" ? value : JSON.stringify(value);
  return text.includes("`") ? `\`\` ${text} \`\`` : `\`${text}\``;
};
const lines = (text: string) => text.trim().split("\n");
const indent = (block: string[], depth: number) => block.map((line) => (line ? "  ".repeat(depth) + line : line));
// A description in a list item, whose lines are sentences of one paragraph.
const inline = (text: string) => lines(text).map((line) => line.trim()).join(" ");
// A description on its own, where a line outside a list is a paragraph.
const paragraphs = (text: string) =>
  lines(text).flatMap((line, index, all) => {
    const next = all[index + 1];
    const list = /^\s*- /;
    return next === undefined || next === "" || line === "" || (list.test(line) && list.test(next)) ? [line] : [line, ""];
  });

const isNull = (schema: Schema) => schema.type === "null";
const variants = (schema: Schema) => schema.oneOf ?? schema.anyOf;

// The type in words. Its parts that have fields are drawn by `fields`.
function typeOf(schema: Schema): string {
  const unknown = Object.keys(schema).filter((key) => !schemaKeys.has(key));
  if (unknown.length) throw new Error(`unsupported schema keywords: ${unknown.join(", ")}`);
  if (schema.$ref) {
    resolve(schema);
    const name = schema.$ref.split("/")[3];
    return `[${name}](schemas.md#${name.toLowerCase()})`;
  }
  const options = variants(schema);
  if (options) return options.map(typeOf).join(" or ");
  if (schema.allOf) return schema.allOf.map(typeOf).join(" and ");
  if (schema.const !== undefined) return code(schema.const);
  if (schema.enum) return schema.enum.map(code).join(" or ");
  const types = schema.type === undefined ? ["any"] : [schema.type].flat();
  // `null` goes before an array or a map, apart from the type of its items.
  const ordered = types.some((type) => type === "array" || type === "object") ? [...types.filter((type) => type === "null"), ...types.filter((type) => type !== "null")] : types;
  return ordered
    .map((type) => {
      if (type === "array" && schema.items) {
        const item = typeOf(schema.items);
        return `array of ${item.includes(" or ") ? `(${item})` : item}`;
      }
      if (type === "array" && schema.prefixItems) return `array of [${schema.prefixItems.map(typeOf).join(", ")}]`;
      if (type === "object" && typeof schema.additionalProperties === "object") return `map of ${typeOf(schema.additionalProperties)}`;
      if (type === "string" && schema.format) return `${schema.format} string`;
      return type;
    })
    .join(" or ");
}

// What the type leaves out: the description, the limits, the default, and the examples.
function notes(schema: Schema): string {
  const facts = [
    schema.pattern && `Pattern: ${code(schema.pattern)}`,
    schema.minimum !== undefined && `Minimum: ${schema.minimum}`,
    schema.minLength !== undefined && `Minimum length: ${schema.minLength}`,
    schema.minItems !== undefined && `Minimum items: ${schema.minItems}`,
    schema.maxItems !== undefined && `Maximum items: ${schema.maxItems}`,
    schema.uniqueItems && "Unique items",
    schema.contentEncoding && `Encoding: ${schema.contentEncoding}`,
    schema.contentMediaType && `Media type: ${schema.contentMediaType}`,
    schema.default !== undefined && `Default: ${code(schema.default)}`,
    // An example of several lines is drawn as a block by `content`.
    schema.examples?.length && !String(schema.examples[0]).includes("\n") && `Example: ${schema.examples.map(code).join(", ")}`,
  ].filter((fact) => typeof fact === "string");
  const sentence = (text: string) => (/[.:!?]$/.test(text) ? text : `${text}.`);
  return [schema.description && inline(schema.description), ...facts].filter((part) => typeof part === "string").map(sentence).join(" ");
}

const item = (head: string, schema: Schema, description = notes(schema)) => [
  `- ${head}${description ? `: ${description}` : ""}`,
  ...indent(fields(schema), 1),
];

// The fields of an inline object, as a nested list. A component's are on its own heading.
function fields(schema: Schema): string[] {
  if (schema.$ref) return [];
  const options = variants(schema)?.filter((option) => !isNull(option));
  if (options) {
    const inlined = options.filter((option) => fields(option).length);
    if (inlined.length < 2) return inlined.flatMap(fields);
    return inlined.flatMap((option, index) => item(`Variant ${index + 1}`, option));
  }
  const own = Object.entries(schema.properties ?? {}).flatMap(([name, property]) =>
    item(`${code(name)} (${typeOf(property)}${schema.required?.includes(name) ? "" : ", optional"})`, property),
  );
  const of = [schema.items, ...(schema.prefixItems ?? []), ...(schema.allOf ?? []), schema.additionalProperties];
  const parts = of.filter((part): part is Schema => typeof part === "object");
  // An item's own description and limits have no field to sit on.
  const described = [schema.items, schema.additionalProperties]
    .filter((part): part is Schema => typeof part === "object" && !part.$ref && notes(part) !== "")
    .map((part) => `- Each: ${notes(part)}`);
  const positions = (schema.prefixItems ?? []).map((part, index) => `- ${index + 1} (${typeOf(part)})${notes(part) ? `: ${notes(part)}` : ""}`);
  return [...own, ...described, ...positions, ...parts.flatMap(fields)];
}

function schemaBlock(schema: Schema): string[] {
  const note = notes(schema);
  const list = fields(schema);
  const closed = schema.additionalProperties === false ? ["Unknown fields are rejected.", ""] : [];
  return [`Type: ${typeOf(schema)}`, "", ...(note ? [note, ""] : []), ...closed, ...(list.length ? [...list, ""] : [])];
}

function content(value: Content): string[] {
  return Object.entries(value).flatMap(([media, { schema }]) => {
    const block = schema.examples?.map(String).filter((example) => example.includes("\n")) ?? [];
    return [
      `Content type: ${code(media)}`,
      "",
      ...schemaBlock(schema),
      ...block.flatMap((example) => ["```text", ...lines(example), "```", ""]),
    ];
  });
}

function security(requirements: Record<string, string[]>[]): string {
  if (!requirements.length) return "None";
  return requirements
    .map((requirement) => Object.keys(requirement).map(code).join(" with ") || "no token")
    .join(", or ");
}

// A response that says no more than the `Error` it carries.
const isError = ({ headers, content }: Response) =>
  !headers && Object.keys(content ?? {}).join() === "application/json" && content?.["application/json"].schema.$ref === "#/components/schemas/Error";

function operationPage(method: string, route: string, operation: Operation, shared: Parameter[]): string {
  const own = (operation.parameters ?? []).map(resolve);
  const parameters = [
    ...shared.map(resolve).filter((parameter) => !own.some(({ name, in: where }) => name === parameter.name && where === parameter.in)),
    ...own,
  ];
  const page = [
    `# ${operation.summary}`,
    "",
    "```http",
    `${method.toUpperCase()} ${route}`,
    "```",
    "",
    ...(operation.description ? [...paragraphs(operation.description), ""] : []),
    `[Authentication](README.md#rules): ${security(operation.security ?? definition.security)}`,
    "",
  ];
  for (const where of ["path", "query", "header", "cookie"]) {
    const group = parameters.filter((parameter) => parameter.in === where);
    if (!group.length) continue;
    page.push(`## ${where[0].toUpperCase()}${where.slice(1)} parameters`, "");
    for (const { name, required, description, schema, allowEmptyValue } of group) {
      const own = [description && inline(description).replace(/([^.:!?])$/, "$1."), allowEmptyValue && "`true` without a value.", notes(schema)];
      page.push(...item(`${code(name)} (${typeOf(schema)}${required ? "" : ", optional"})`, schema, own.filter(Boolean).join(" ")));
    }
    page.push("");
  }
  if (operation.requestBody) {
    page.push("## Request body", "", ...(operation.requestBody.required ? [] : ["Optional.", ""]), ...content(operation.requestBody.content));
  }
  page.push("## Responses", "");
  const responses = Object.entries(operation.responses).map(([status, response]) => [status, resolve(response)] as const);
  for (const [status, response] of responses.filter(([, response]) => !isError(response))) {
    page.push(`### ${status}`, "", ...paragraphs(response.description), "");
    const headers = Object.entries(response.headers ?? {});
    if (headers.length) page.push("Headers:", "", ...headers.flatMap(([name, { schema }]) => item(`${code(name)} (${typeOf(schema)})`, schema)), "");
    if (response.content) page.push(...content(response.content));
  }
  const errors = responses.filter(([, response]) => isError(response));
  if (errors.length) {
    page.push("### Errors", "", "Each answers an [Error](schemas.md#error) as `application/json`.", "");
    for (const [status, { description }] of errors) page.push(`- ${code(status)}${description === "Error" ? "" : `: ${inline(description)}`}`);
  }
  return finish(page);
}

// At the end, since Docusaurus takes the title from a heading on the first line.
const generated = "<!-- Generated from daemon-api.openapi.yaml by `make api-docs`. -->";
const finish = (page: string[]) => `${page.join("\n").replace(/\n{3,}/g, "\n\n").trim()}\n\n${generated}\n`;

const pages = new Map<string, string>();
const byTag = new Map<string, { id: string; method: string; route: string; summary: string }[]>();
for (const [route, entry] of Object.entries(definition.paths)) {
  const unknown = Object.keys(entry).filter((key) => !pathKeys.has(key));
  if (unknown.length) throw new Error(`${route}: unsupported ${unknown.join(", ")}`);
  for (const method of methods) {
    const operation = entry[method] as Operation | undefined;
    if (!operation) continue;
    const { operationId: id, summary, tags: [tag] } = operation;
    const file = `${id}.md`;
    if (pages.has(file)) throw new Error(`${id}: duplicate operationId`);
    pages.set(file, operationPage(method, route, operation, entry.parameters ?? []));
    byTag.set(tag, [...(byTag.get(tag) ?? []), { id, method, route, summary }]);
  }
}

const groups = definition["x-tagGroups"];
const grouped = new Set(groups.flatMap(({ tags }) => tags));
for (const tag of byTag.keys()) if (!grouped.has(tag)) throw new Error(`${tag}: in no x-tagGroups`);

const index = ["# API reference", "", `The endpoints of the [daemon API](../daemon-api.md), generated from its [OpenAPI definition](../daemon-api.openapi.yaml). The types they share are in [Schemas](schemas.md).`, ""];
for (const group of groups) {
  index.push(`## ${group.name}`, "");
  for (const tag of group.tags) {
    const description = definition.tags.find(({ name }) => name === tag)?.description;
    if (group.tags.length > 1) index.push(`### ${tag}`, "");
    if (description) index.push(description, "");
    index.push("| Endpoint | Description |", "|---|---|");
    for (const { id, method, route, summary } of byTag.get(tag) ?? []) index.push(`| [\`${method.toUpperCase()} ${route}\`](${id}.md) | ${summary} |`);
    index.push("");
  }
}
index.push("## Rules", "", ...paragraphs(definition.info.description));
pages.set("README.md", finish(index));

pages.set(
  "schemas.md",
  finish(["# Schemas", "", ...Object.entries(definition.components.schemas).flatMap(([name, schema]) => [`## ${name}`, "", ...schemaBlock(schema)])]),
);

const category = (tag: string) => ({
  type: "category",
  label: tag,
  items: (byTag.get(tag) ?? []).map(({ id, method }) => ({ type: "doc", id: `guide/api/${id}`, label: id, className: `api-operation api-${method}` })),
});
const sidebar = [
  { type: "doc", id: "guide/api/README", label: "API reference" },
  ...groups.map(({ name, tags }) =>
    tags.length === 1 && tags[0] === name ? category(name) : { type: "category", label: name, collapsed: false, items: tags.map(category) },
  ),
  { type: "doc", id: "guide/api/schemas", label: "Schemas" },
];
pages.set("sidebar.json", `${JSON.stringify(sidebar, null, 2)}\n`);

rmSync(output, { recursive: true, force: true });
mkdirSync(output, { recursive: true });
for (const [file, text] of pages) writeFileSync(path.join(output, file), text);
