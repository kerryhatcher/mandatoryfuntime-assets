import { defineConfig } from "astro/config";
import { createReadStream, statSync, realpathSync } from "node:fs";
import { resolve } from "node:path";

const types = {
  ".glb": "model/gltf-binary",
  ".json": "application/json",
  ".geojson": "application/geo+json",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".webp": "image/webp",
};

export default defineConfig({
  vite: {
    server: { fs: { allow: [resolve(".."), realpathSync("node_modules")] } },
    plugins: [
      {
        name: "local-release-assets",
        configureServer(server) {
          server.middlewares.use("/__local-release", (req, res, next) => {
            const file = new URL(req.url, "http://localhost").pathname.slice(1);
            if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(file)) return next();
            const path = resolve("release", file);
            const type = types[file.slice(file.lastIndexOf("."))];
            if (!type) return next();
            let stat;
            try {
              stat = statSync(path);
            } catch {
              return next();
            }
            if (!stat.isFile()) return next();
            res.setHeader("Content-Type", type);
            res.setHeader("Content-Length", stat.size);
            if (req.method === "HEAD") return res.end();
            createReadStream(path).pipe(res);
          });
        },
      },
    ],
  },
});
