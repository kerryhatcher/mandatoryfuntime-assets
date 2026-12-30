// Publish the map's data and self-contained Leaflet bundles with the R2 release.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, unlinkSync, readdirSync } from "node:fs";
import { catalog } from "./src/data.js";
import { mapFilename, mapParcels } from "./src/map-data.js";

const page = "dist/map/index.html";
let html = readFileSync(page, "utf8");
const parcels = mapParcels();
const assets = new Map([
  [mapFilename(parcels), Buffer.from(JSON.stringify(parcels))],
]);
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
if (!html.includes(catalog.base + mapFilename(parcels)))
  throw Error("Map data URL mismatch");
for (const file of readdirSync("dist/_astro")) {
  if (!/^map\..+\.(js|css)$/.test(file)) continue;
  const url = "/_astro/" + file;
  const bytes = readFileSync("dist" + url);
  if (!html.includes(url)) throw Error("Unexpected map bundle " + file);
  const key = "map-" + hash(bytes).slice(0, 20) + "." + file.split(".").pop();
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
    if (/^map-[0-9a-f]{20}\.(js|css|json)$/.test(name)) {
      if (!assets.has(name)) unlinkSync(dir + "/" + name);
    } else keep.push(line);
  }
  for (const [name, bytes] of assets) {
    writeFileSync(dir + "/" + name, bytes);
    keep.push(hash(bytes) + "  " + name);
  }
  writeFileSync(path, keep.join("\n") + "\n");
}
