import { readFileSync, readdirSync } from "node:fs";
const json = (path) => JSON.parse(readFileSync(path, "utf8"));
export const catalog = json("release/catalog.json");
export const sites = Object.values(catalog.parcels);
export const sizes = json("public/thumbs/sizes.json");
export const locationName = (s) => s.name.replace(/, Macon, Georgia$/, "");
export const formatBytes = (n) =>
  n >= 1048576
    ? (n / 1048576).toFixed(1) + " MB"
    : Math.max(1, Math.round(n / 1024)) + " KB";
export const files = readdirSync("release");
const first = [
  "bench-01",
  "tree-01",
  "bridge-01",
  "sculpture-bear",
  "Q073-0248-library",
  "park-sign",
  "fountain",
  "Q073-0606-usps",
  "scene",
  "Q073-0248-scene",
  "Q073-0606-scene",
  "stone-house",
  "grass",
  "surfaces",
  "parcel",
  "contours",
];
const names = {
  scene: "Full scene",
  library: "Washington Memorial Library",
  usps: "College Street Post Office",
  "sculpture-bear": "Bear sculpture",
  "bridge-01": "Stone footbridge",
  "bench-01": "Park bench 01",
  grass: "Grass texture",
  surfaces: "Surface kit",
  parcel: "Parcel boundary",
  "site-boundary": "Authored site boundary",
};
export const items = sites
  .flatMap((site) =>
    Object.entries(site.assets)
      .filter(
        ([id, a]) =>
          id !== "intersection" &&
          !a.runtime_only &&
          !a.url.endsWith("wiki.md"),
      )
      .map(([id, a]) => {
        const file = a.url.split("/").pop(),
          slug = file.slice(0, file.lastIndexOf("."));
        const name =
          id === "scene"
            ? locationName(site)
            : names[id] ||
              id[0].toUpperCase() + id.slice(1).replaceAll("-", " ");
        const kind =
          a.group === "gis"
            ? "GIS"
            : id === "scene"
              ? "Scenes"
              : a.format === "glb"
                ? "Models"
                : id === "grass" || id === "surfaces"
                  ? "Textures"
                  : "Metadata";
        return {
          ...a,
          slug,
          name,
          id,
          site,
          file,
          kind,
          href: "/assets/" + slug + "/",
          rank: first.includes(slug)
            ? first.indexOf(slug)
            : id === "scene"
              ? 100
              : 999,
        };
      }),
  )
  .sort(
    (a, b) =>
      a.rank - b.rank || a.name.localeCompare(b.name, "en", { numeric: true }),
  );
export const modelCount = items.filter((a) => a.format === "glb").length;

// Use actual catalog URLs, including the park's unprefixed scene.
export const sceneLinks = new Map(
  items.filter((a) => a.id === "scene").map((a) => [a.site.id, a.href]),
);
