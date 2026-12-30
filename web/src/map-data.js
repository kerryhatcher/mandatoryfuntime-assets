import { existsSync, readFileSync } from "node:fs";
import { articles } from "../wiki.mjs";
import { items, sceneLinks } from "./data.js";

// A release supplies optional GIS layers. The checkout defines map coverage.
export function mapParcels({ local = false } = {}) {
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
    layers.get(id)[asset.id] = asset.file;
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
    const { parcel: _boundary, ...overlays } = layers.get(id) ?? {};
    const scene = sceneLinks.get(id);
    const readLayer = (file) =>
      file && JSON.parse(readFileSync("release/" + file, "utf8"));
    const footprints = readLayer(overlays.footprints);
    const modeledBuildings = readLayer(overlays["modeled-buildings"]);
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
      streets,
      hasStreet,
      buildings,
      boundary:
        (hasStreet || satellite) &&
        ((!satellite?.coverage_verified &&
          boundaries[id]?.match !== "extent-overlap") ||
          satellite?.covered_county_ids?.length)
          ? boundaries[id]
          : undefined,
      href: scene ?? href,
      preview: !!scene,
    };
  });
}
