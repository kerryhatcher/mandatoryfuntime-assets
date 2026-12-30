import {
  cleanBuildOutputDir,
  writeAssets,
  writeWorkerConfig,
  writeRootConfig,
} from "@cloudflare/build-output-utils";
import { resolve } from "node:path";

const root = process.cwd();
await cleanBuildOutputDir(root);
await writeRootConfig({ root, buildContext: { isPreview: false } });
await writeAssets({ root, sourceDirectory: resolve("dist") });
await writeWorkerConfig({
  root,
  config: {
    name: "mandatoryfun-assets",
    compatibilityDate: "2026-12-01",
    domains: ["assets.mandatoryfun.org"],
    workersDev: false,
    previewUrls: false,
    assets: {
      htmlHandling: "force-trailing-slash",
      notFoundHandling: "404-page",
    },
  },
});
