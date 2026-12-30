import { existsSync, readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { articles } from "../wiki.mjs";
import { items, sceneLinks, catalog } from "./data.js";

// A release supplies optional GIS layers. The checkout defines map coverage.
const vectorName = (url) =>
  "map-vector-" +
  createHash("sha256")
    .update(readFileSync("public" + url))
    .digest("hex")
    .slice(0, 20) +
  ".geojson";
const vectorUrl = (url, local) =>
  local ? url : catalog.base + vectorName(url);

export function mapParcels({ local = false, localUrls = local } = {}) {
  const boundaries = JSON.parse(
    readFileSync("public/parcel-boundaries/index.json", "utf8"),
  );
  const imagery = JSON.parse(
    readFileSync("public/satellite/index.json", "utf8"),
  );
  if (local && existsSync("public/satellite/local-index.json")) {
    const localImagery = JSON.parse(
      readFileSync("public/satellite/local-index.json", "utf8"),
    );
    for (const [id, value] of Object.entries(localImagery))
      if (!imagery[id]) imagery[id] = value;
  }
  const layers = new Map();
  for (const asset of items) {
    if (asset.format !== "geojson") continue;
    const id = asset.site.id;
    if (!layers.has(id)) layers.set(id, {});
    layers.get(id)[asset.id] = asset;
  }

  return articles().map(({ parcel: id, title, address, aliases, href }) => {
    const { parcel, bounds } = JSON.parse(
      readFileSync("../parcels/" + id + "/parcel-index.json", "utf8"),
    );
    const [west, south, east, north] = bounds;
    if (
      parcel.id !== id ||
      bounds.length !== 4 ||
      !bounds.every(Number.isFinite) ||
      !(
        west >= -180 &&
        west < east &&
        east <= 180 &&
        south >= -90 &&
        south < north &&
        north <= 90
      )
    )
      throw Error("Invalid parcel index for " + id);
    const { parcel: _boundary, ...assets } = layers.get(id) ?? {};
    const overlays = Object.fromEntries(
      Object.entries(assets).map(([key, asset]) => [
        key,
        localUrls ? "/__local-release/" + asset.file : asset.url,
      ]),
    );
    const scene = sceneLinks.get(id);
    const readLayer = (asset) =>
      asset && JSON.parse(readFileSync("release/" + asset.file, "utf8"));
    const footprints = readLayer(assets.footprints);
    const modeledBuildings = readLayer(assets["modeled-buildings"]);
    const image = imagery[id];
    const satellite =
      image && existsSync("public" + image.image) ? image : undefined;
    const streets =
      satellite?.street && existsSync("public" + satellite.street)
        ? satellite.street
        : undefined;
    const buildings = footprints?.features.length
      ? footprints
      : modeledBuildings;
    const hasStreet = Boolean(
      buildings?.features.length ||
      (streets &&
        (satellite.street_features ??
          JSON.parse(readFileSync("public" + streets, "utf8")).features
            .length)),
    );
    return {
      id,
      title,
      address,
      aliases,
      bounds,
      overlays,
      imagery: satellite,
      streets: streets && vectorUrl(streets, localUrls),
      hasStreet,
      buildings,
      boundary:
        (hasStreet || satellite) &&
        ((!satellite?.coverage_verified &&
          boundaries[id]?.match !== "extent-overlap") ||
          satellite?.covered_county_ids?.length)
          ? boundaries[id] && {
              ...boundaries[id],
              url: vectorUrl(boundaries[id].url, localUrls),
            }
          : undefined,
      href: scene ?? href,
      preview: !!scene,
    };
  });
}

export const mapFilename = (parcels) =>
  "map-" +
  createHash("sha256")
    .update(JSON.stringify(parcels))
    .digest("hex")
    .slice(0, 20) +
  ".json";

export function mapVectorFiles() {
  const files = new Map();
  for (const parcel of mapParcels({ localUrls: true })) {
    for (const url of [parcel.streets, parcel.boundary?.url]) {
      if (url) files.set(vectorName(url), "public" + url);
    }
  }
  return files;
}
