import { readFile, readdir } from "node:fs/promises";
import { validateBytes } from "gltf-validator";

const roads = process.argv.includes("--roads");
const root = roads ? "../../target/game/poplar/" : process.argv.includes("--registry") ? "../../web/release/" : "../../dist/";
const dist = new URL(root, import.meta.url);
let files;
if (roads) {
  const route = JSON.parse(await readFile(new URL("scene.json", dist), "utf8"));
  files = route.members.map(({ parcel, node }) => `${parcel.split("/").at(-1)}/${node}.glb`);
} else {
  files = (await readdir(dist)).filter(file => file.endsWith(".glb"));
}
for (const name of files) {
  const bytes = await readFile(new URL(name, dist));
  const { issues } = await validateBytes(bytes, {
    externalResourceFunction: async (uri) => {
      if (!/^[a-f0-9]{64}\.(jpg|png)$/.test(uri)) throw Error("Invalid texture URI");
      return readFile(new URL(uri, dist));
    },
  });
  console.log(`${name}: ${issues.numErrors} errors, ${issues.numWarnings} warnings`);
  if (issues.numErrors || issues.numWarnings) {
    console.error(issues.messages.slice(0, 3));
    process.exitCode = 1;
  }
}
