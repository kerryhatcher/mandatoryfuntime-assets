import {
  readFileSync,
  readdirSync,
  lstatSync,
  copyFileSync,
  mkdirSync,
  rmSync,
} from "node:fs";
import { join } from "node:path";
import MarkdownIt from "markdown-it";
import { parse } from "yaml";

const markdown = new MarkdownIt({ html: false });
markdown.renderer.rules.image = () => {
  throw Error("Declare images with rights evidence in frontmatter");
};
markdown.validateLink = (link) =>
  link.startsWith("https://") || link.startsWith("#");
const text = (v) => typeof v === "string" && v.trim().length > 0;
const secure = (v) =>
  text(v) && URL.canParse(v) && new URL(v).protocol === "https:";
const strings = (v) => Array.isArray(v) && v.every(text);
const rights = new Set([
  "public-domain",
  "CC0-1.0",
  "government-public-domain",
]);

export function parseWiki(raw, id) {
  const match = raw
    .replaceAll("\r\n", "\n")
    .match(/^---\n([\s\S]*?)\n---\n([\s\S]*)$/);
  if (!match) throw Error("Missing YAML frontmatter for " + id);
  const data = parse(match[1], { maxAliasCount: 0 });
  const body = match[2].trim();
  if (
    data.schema !== 1 ||
    data.parcel !== id ||
    !text(data.title) ||
    !text(data.address) ||
    !["article", "model"].includes(data.kind) ||
    !strings(data.tags) ||
    !strings(data.aliases) ||
    !Array.isArray(data.sources) ||
    !data.sources.length ||
    !data.sources.every((s) => text(s.title) && secure(s.url)) ||
    !Array.isArray(data.images) ||
    !body
  )
    throw Error("Invalid wiki fields for " + id);
  for (const image of data.images) {
    if (
      !/^[a-z0-9_-]+\.(jpg|jpeg|png|webp)$/.test(image.file) ||
      !text(image.alt) ||
      !text(image.creator) ||
      !secure(image.source) ||
      !secure(image.proof) ||
      !rights.has(image.rights)
    )
      throw Error("Missing rights evidence or invalid image for " + id);
  }
  const html = markdown.render(body);
  const search = [
    id,
    data.title,
    data.address,
    ...data.aliases,
    ...data.tags,
    body,
    ...data.sources.map((s) => s.title),
    ...data.images.flatMap((i) => [i.alt, i.creator]),
  ]
    .join(" ")
    .toLowerCase();
  return { ...data, body, html, search, href: "/wiki/" + id + "/" };
}

export function readWiki(id) {
  return parseWiki(readFileSync(join("../parcels", id, "wiki.md"), "utf8"), id);
}

export function articles() {
  const root = "../parcels";
  return readdirSync(root, { recursive: true })
    .filter((p) => p.endsWith("/manifest.json"))
    .map((path) => {
      const id = path.slice(0, -"/manifest.json".length);
      if (
        !/^[a-zA-Z0-9_-]+(\/[a-zA-Z0-9_-]+)*$/.test(id) ||
        JSON.parse(readFileSync(join(root, path), "utf8")).id !== id
      )
        throw Error("Invalid parcel path " + id);
      return readWiki(id);
    })
    .sort(
      (a, b) =>
        a.kind.localeCompare(b.kind) ||
        a.title.localeCompare(b.title, "en", { numeric: true }),
    );
}

export function prepareWiki() {
  const out = "public/parcel-notes";
  const entries = articles();
  rmSync(out, { recursive: true, force: true });
  for (const entry of entries) {
    const dir = join("../parcels", entry.parcel);
    const dest = join(out, entry.parcel);
    mkdirSync(dest, { recursive: true });
    for (const file of ["wiki.md", ...entry.images.map((i) => i.file)]) {
      const path = join(dir, file);
      if (!lstatSync(path).isFile())
        throw Error("Expected a regular file " + path);
      copyFileSync(path, join(dest, file));
    }
  }
}
