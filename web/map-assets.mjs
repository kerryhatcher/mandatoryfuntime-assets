// Publish the map's data and self-contained Leaflet bundles with the R2 release.
import { createHash } from "node:crypto";
import {
  readFileSync,
  writeFileSync,
  unlinkSync,
  readdirSync,
  rmSync,
} from "node:fs";
import { execFileSync } from "node:child_process";
import { catalog } from "./src/data.js";
import { mapFilename, mapData, mapVectorFiles } from "./src/map-data.js";

const page = "dist/map/index.html";
let html = readFileSync(page, "utf8");
const assets = new Map([[mapFilename, Buffer.from(JSON.stringify(mapData()))]]);
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
if (!html.includes(catalog.base + mapFilename))
  throw Error("Map data URL mismatch");
for (const file of readdirSync("dist/_astro")) {
  if (!/^map\..+\.(js|css)$/.test(file)) continue;
  const url = "/_astro/" + file;
  const bytes = readFileSync("dist" + url);
  if (!html.includes(url)) throw Error("Unexpected map bundle " + file);
  const key = "map." + file.split(".").pop();
  html = html.replaceAll(url, catalog.base + key);
  assets.set(key, bytes);
  unlinkSync("dist" + url);
}
if (assets.size !== 3) throw Error("Expected map data, script and stylesheet");
writeFileSync(page, html);
// The GitHub transport and staged CDN release have separate checksum lists.
for (const dir of ["../dist", "release"]) {
  const path = dir + "/SHA256SUMS";
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const keep = [];
  for (const line of lines) {
    const name = line.split("  ")[1];
    if (/^map(?:-[0-9a-f]{20})?\.(js|css|json)$/.test(name)) {
      if (!assets.has(name)) unlinkSync(dir + "/" + name);
    } else keep.push(line);
  }
  for (const [name, bytes] of assets) {
    writeFileSync(dir + "/" + name, bytes);
    keep.push(hash(bytes) + "  " + name);
  }
  writeFileSync(path, keep.join("\n") + "\n");
}

// Source renders and vectors are build inputs. The static site hosts only the
// interface; the standard XYZ pyramid and geographic layers belong to R2.
const vectorManifest = "../target/map-vectors.json";
const vectors = mapVectorFiles();
for (const file of readdirSync("public/regions").sort())
  vectors.set("regions/" + file, "public/regions/" + file);
writeFileSync(
  vectorManifest,
  JSON.stringify(Object.fromEntries(vectors)),
);
execFileSync("python3", ["cdn_map_bundle.py", vectorManifest], {
  stdio: "inherit",
});
for (const directory of [
  "regions",
  "satellite",
  "satellite-tiles",
  "satellite-tiles-local",
  "parcel-boundaries",
  "layers",
])
  rmSync("dist/" + directory, { recursive: true, force: true });
