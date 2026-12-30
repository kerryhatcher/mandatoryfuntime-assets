import { readFile, readdir } from "node:fs/promises";
import { validateBytes } from "gltf-validator";

const dist = new URL(process.argv.includes("--registry") ? "../../web/release/" : "../../dist/", import.meta.url);
for (const name of (await readdir(dist)).filter(file => file.endsWith(".glb"))) {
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
