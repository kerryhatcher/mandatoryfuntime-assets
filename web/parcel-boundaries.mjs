import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { articles } from "./wiki.mjs";

function boundsFor(features) {
  const bounds = [Infinity, Infinity, -Infinity, -Infinity];
  function visit(coords) {
    if (typeof coords[0] === "number") {
      const [x, y] = coords;
      bounds[0] = Math.min(bounds[0], x);
      bounds[1] = Math.min(bounds[1], y);
      bounds[2] = Math.max(bounds[2], x);
      bounds[3] = Math.max(bounds[3], y);
    } else {
      for (const part of coords) visit(part);
    }
  }
  for (const feature of features) visit(feature.geometry.coordinates);
  return bounds.every(Number.isFinite) ? bounds : undefined;
}

export function prepareBoundaries() {
  const index = {};
  for (const { parcel: id } of articles()) {
    const source = "../parcels/" + id + "/parcel.geojson";
    if (!existsSync(source)) continue;
    const data = JSON.parse(readFileSync(source, "utf8"));
    const features =
      data.type === "FeatureCollection"
        ? data.features
        : [
            {
              type: "Feature",
              properties: { parcel_no: id.split("/").pop().replace("-", "") },
              geometry: data,
            },
          ];
    const bounds = boundsFor(features);
    if (!bounds) continue;
    const url = "/parcel-boundaries/" + id + ".geojson";
    const dest = "public" + url;
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(
      dest,
      JSON.stringify({
        type: "FeatureCollection",
        features,
      }),
    );
    index[id] = { url, bounds, match: data.match ?? "parcel-id" };
  }
  mkdirSync("public/parcel-boundaries", { recursive: true });
  writeFileSync("public/parcel-boundaries/index.json", JSON.stringify(index));
}
