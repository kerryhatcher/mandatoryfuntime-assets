import { existsSync, readFileSync } from "node:fs";
import { articles } from "../wiki.mjs";
import { items, sceneLinks, catalog } from "./data.js";

// A release supplies optional GIS layers. The checkout defines map coverage.
const vectorName = (id, kind) => "map/" + kind + "/" + id + ".geojson";
const vectorUrl = (url, local, id, kind) =>
  local ? url : catalog.base + vectorName(id, kind);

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
      streets: streets && vectorUrl(streets, localUrls, id, "streets"),
      hasStreet,
      buildings,
      boundary:
        boundaries[id]?.match === "site-boundary" ||
        (hasStreet || satellite) &&
        ((!satellite?.coverage_verified &&
          boundaries[id]?.match !== "extent-overlap") ||
          satellite?.covered_county_ids?.length)
          ? boundaries[id] && {
              ...boundaries[id],
              url: vectorUrl(boundaries[id].url, localUrls, id, "boundaries"),
            }
          : undefined,
      href: scene ?? href,
      preview: !!scene,
    };
  });
}

export function mapRoads({ localUrls = false } = {}) {
  const imagery = JSON.parse(
    readFileSync("public/satellite/index.json", "utf8"),
  );
  return Object.entries(imagery)
    .filter(([, entry]) => ["road", "intersection"].includes(entry.kind))
    .map(([id, entry]) => {
      const [[south, west], [north, east]] = entry.bounds;
      return {
        id,
        title: entry.title,
        address: "",
        bounds: [west, south, east, north],
        kind: entry.kind,
        hasStreet: entry.street_features > 0,
        streets: vectorUrl(entry.street, localUrls, id, "streets"),
        href: localUrls
          ? "/__local-release/" + entry.download
          : catalog.base + entry.download,
        preview: false,
      };
    });
}

export function mapData(options = {}) {
  return {
    parcels: mapParcels(options),
    roads: mapRoads({ localUrls: options.localUrls ?? options.local }),
  };
}

export const mapFilename = "map.json";

export function mapVectorFiles() {
  const files = new Map();
  for (const parcel of mapParcels({ localUrls: true })) {
    if (parcel.streets)
      files.set(vectorName(parcel.id, "streets"), "public" + parcel.streets);
    if (parcel.boundary?.url)
      files.set(
        vectorName(parcel.id, "boundaries"),
        "public" + parcel.boundary.url,
      );
  }
  for (const road of mapRoads({ localUrls: true }))
    files.set(vectorName(road.id, "streets"), "public" + road.streets);
  return files;
}
