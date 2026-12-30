import { defineConfig } from "astro/config";
import {
  createReadStream,
  statSync,
  realpathSync,
  readFileSync,
} from "node:fs";
import { resolve } from "node:path";

const types = {
  ".glb": "model/gltf-binary",
  ".json": "application/json",
  ".geojson": "application/geo+json",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".webp": "image/webp",
  ".zip": "application/zip",
};

export default defineConfig({
  vite: {
    server: { fs: { allow: [resolve(".."), realpathSync("node_modules")] } },
    plugins: [
      {
        name: "local-release-assets",
        configureServer(server) {
          server.middlewares.use("/__local-tiles", (req, res, next) => {
            const file = new URL(req.url, "http://localhost").pathname.slice(1);
            if (
              !/^(?:[0-9]{1,2}\/[0-9]+\/[0-9]+\.png|tilejson\.json)$/.test(file)
            )
              return next();
            const path = resolve("../target/map-tiles", file);
            let stat;
            try {
              stat = statSync(path);
            } catch {
              return next();
            }
            if (!stat.isFile()) return next();
            if (file === "tilejson.json") {
              const index = JSON.parse(readFileSync(path, "utf8"));
              index.pyramid_id = index.version;
              index.version = "1.0.0";
              index.tiles = [
                "http://" + req.headers.host + "/__local-tiles/{z}/{x}/{y}.png",
              ];
              res.setHeader("Content-Type", "application/json");
              return res.end(JSON.stringify(index));
            }
            res.setHeader("Content-Type", "image/png");
            res.setHeader("Content-Length", stat.size);
            if (req.method === "HEAD") return res.end();
            createReadStream(path).pipe(res);
          });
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
