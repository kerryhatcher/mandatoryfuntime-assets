import { readFile, readdir } from "node:fs/promises";
import { validateBytes } from "gltf-validator";

const network = process.argv.includes("--network");
const railroads = process.argv.includes("--railroads");
const roads = process.argv.includes("--roads");
const root = railroads ? "../../target/game/railroads/terminal-station/" : network ? "../../target/game/roads/" : roads ? "../../target/game/poplar/" : process.argv.includes("--registry") ? "../../web/release/" : "../../dist/";
const dist = new URL(root, import.meta.url);
async function sectionFiles(path) {
  const section = JSON.parse(await readFile(new URL(path + "/scene.json", dist), "utf8"));
  const assets = new Set(section.members.map(m => m.asset));
  if (!assets.size) throw Error("Empty network section " + path);
  return [...assets].map(asset => path + "/" + asset + ".glb");
}
let files;
if (network) {
  const index = JSON.parse(await readFile(new URL("../../dist/roads-network.json", import.meta.url), "utf8"));
  files = [];
  for (const {file, sections} of index.tiles) {
    const dir = file.slice(0, -4);
    const route = JSON.parse(await readFile(new URL(dir + "/scene.json", dist), "utf8"));
    if (JSON.stringify(route.members.map(m => m.node)) !== JSON.stringify(sections))
      throw Error("Mismatched tile " + file);
    for (const {parcel} of route.members)
      files.push(...await sectionFiles(dir + "/" + parcel.split("/").at(-1)));
  }
} else if (roads || railroads) {
  const route = JSON.parse(await readFile(new URL("scene.json", dist), "utf8"));
  files = [];
  for (const {parcel} of route.members)
    files.push(...await sectionFiles(parcel.split("/").at(-1)));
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
  if (!network || issues.numErrors || issues.numWarnings) console.log(`${name}: ${issues.numErrors} errors, ${issues.numWarnings} warnings`);
  if (issues.numErrors || issues.numWarnings) {
    console.error(issues.messages.slice(0, 3));
    process.exitCode = 1;
  }
}
if (network) console.log(`Validated ${files.length} street assets`);
