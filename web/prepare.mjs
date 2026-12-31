import { execFileSync } from "node:child_process";
import { prepareWiki } from "./wiki.mjs";
import { prepareBoundaries } from "./parcel-boundaries.mjs";
import {
  mkdirSync,
  copyFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
prepareWiki();
prepareBoundaries();
execFileSync(
  "uv",
  [
    "run",
    "--project",
    "../tools",
    "--locked",
    "python",
    "../tools/region/map_layers.py",
  ],
  { stdio: "inherit" },
);
rmSync("public/layers", { recursive: true, force: true });
for (const dir of ["swatches", "api/v1"])
  mkdirSync("public/" + dir, { recursive: true });
for (const file of readdirSync("release")) {
  if (file.endsWith(".png") && !/^[0-9a-f]{64}\./.test(file))
    copyFileSync("release/" + file, "public/swatches/" + file);
}
for (const file of readdirSync("../surfaces")) {
  if (file.endsWith(".jpg") && !file.includes("relief"))
    copyFileSync("../surfaces/" + file, "public/swatches/" + file);
}
copyFileSync("release/catalog.json", "public/api/v1/catalog.json");
writeFileSync(
  "public/_headers",
  "/api/v1/catalog.json\n  Cache-Control: no-cache\n  Access-Control-Allow-Origin: *\n",
);
