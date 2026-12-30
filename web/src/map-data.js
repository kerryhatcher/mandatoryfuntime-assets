import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { articles } from "../wiki.mjs";
import { items, sceneLinks } from "./data.js";

// A release supplies optional GIS layers. The checkout defines map coverage.
export function mapParcels() {
  const layers = new Map();
  for (const asset of items) {
    if (asset.format !== "geojson") continue;
    const id = asset.site.id;
    if (!layers.has(id)) layers.set(id, {});
    layers.get(id)[asset.id] = asset.url;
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
    const { parcel: boundary, ...overlays } = layers.get(id) ?? {};
    const geometry =
      boundary &&
      JSON.parse(readFileSync("release/" + boundary.split("/").pop(), "utf8"));
    const scene = sceneLinks.get(id);
    return {
      id,
      title,
      address,
      aliases,
      bounds,
      overlays,
      geometry: geometry?.features?.length ? geometry : undefined,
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
