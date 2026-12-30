import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { chromium } from "playwright-core";
import { items, catalog } from "./src/data.js";

test("every catalog entry has a versioned CDN URL, page and preview where applicable", () => {
  assert.deepEqual(
    JSON.parse(readFileSync("dist/api/v1/catalog.json")),
    catalog,
  );
  for (const a of items) {
    assert.equal(
      a.url,
      "https://cdn.mandatoryfun.org/" + catalog.release + "/" + a.file,
    );
    assert.ok(existsSync("dist" + a.href + "index.html"), a.href);
    if (a.format === "glb" || a.kind === "Scenes")
      assert.ok(existsSync("dist/thumbs/" + a.slug + ".webp"), a.slug);
  }
});

test("filter, open a model immediately, render it, then inspect parcels", async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "/usr/bin/google-chrome",
    args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(20000);
    const errors = [];
    const requests = [];
    page.on("pageerror", (err) => errors.push(err.message));
    if (!process.env.LIVE_SITE) {
      await page.route("**/*", (route) => {
        const u = new URL(route.request().url());
        if (u.hostname === "cdn.mandatoryfun.org") {
          const file = u.pathname.split("/").pop();
          assert.equal(u.pathname, "/" + catalog.release + "/" + file);
          requests.push(file);
          return route.fulfill({
            path: "release/" + file,
            headers: {
              "Access-Control-Allow-Origin": "https://assets.mandatoryfun.org",
            },
          });
        }
        if (u.hostname === "tile.openstreetmap.org") {
          return route.fulfill({
            contentType: "image/png",
            body: Buffer.from(
              "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jG1sAAAAASUVORK5CYII=",
              "base64",
            ),
          });
        }
        assert.equal(u.hostname, "assets.mandatoryfun.org");
        return route.fulfill({
          path:
            "dist" +
            u.pathname +
            (u.pathname.endsWith("/") ? "index.html" : ""),
        });
      });
    }
    const base = "https://assets.mandatoryfun.org";
    await page.goto(base + "/");
    await page.getByRole("searchbox").fill("bench");
    assert.ok((await page.locator(".card:visible").count()) > 0);
    await page.locator('.card[href="/assets/bench-01/"]').click();
    await page.locator("#launch").click();
    await page.locator("canvas").waitFor();
    await page.getByText("Reset view").click();
    if (!process.env.LIVE_SITE) {
      await page.goto(base + "/assets/Q073-0248-library/");
      await page.locator("#launch").click();
      await page.locator("canvas").waitFor();
      assert.deepEqual(requests, ["bench-01.glb", "Q073-0248-library.glb"]);
      const toggle = page.locator("[data-layer] button");
      await toggle.click();
      await page.getByLabel("Hide exterior").check();
      await toggle.click();
      await toggle.click();
      assert.equal(await toggle.getAttribute("aria-pressed"), "true");
      assert.deepEqual(requests.slice(2), ["Q073-0248-library-interior.glb"]);
      await page.goto(base + "/assets/Q073-0248-scene/");
      await page.locator("#launch").click();
      await page.locator("canvas").waitFor();
      assert.deepEqual(
        requests.slice(3).sort(),
        [
          "Q073-0248-scene.json",
          "Q073-0248-library.glb",
          "Q073-0248-library-paths.glb",
          "Q073-0248-terrain-surface-shared.glb",
          catalog.parcels["us/ga/bibb/Q073-0248"].assets[
            "terrain-surface-shared"
          ].dependencies[0].asset + ".png",
        ].sort(),
      );
      const start = requests.length;
      await page.goto(base + "/assets/intersection/");
      await page.locator("#launch").click();
      await page.getByText("Reset view").waitFor({ timeout: 60000 });
      const loaded = requests.slice(start);
      const images = loaded.filter((name) => /\.(jpg|png)$/.test(name));
      assert.ok(images.length > 1);
      assert.equal(new Set(images).size, images.length);
      assert.ok(loaded.includes("tree-01-shared.glb"));
      assert.ok(!loaded.includes("tree-01.glb"));
      await page.getByRole("link", { name: "Wiki", exact: true }).click();
      await page.getByRole("searchbox").fill("Bellamy");
      await page
        .locator(".directory a:visible")
        .filter({ hasText: "Washington Memorial Library" })
        .click();
      await page.getByRole("heading", { name: "Sources" }).waitFor();
      assert.equal(
        await page.locator(".wiki .primary").getAttribute("href"),
        "/assets/Q073-0248-scene/",
      );
      await page.setViewportSize({ width: 375, height: 740 });
      assert.ok(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      );
      await page.setViewportSize({ width: 1280, height: 720 });
    }
    await page.goto(base + "/map/");
    await page.getByText("4 features", { exact: true }).waitFor();
    await page.getByLabel("Satellite (rendered)").check();
    await page.locator(".leaflet-satellite-pane img").first().waitFor();
    await page.waitForFunction(() =>
      [...document.querySelectorAll(".leaflet-satellite-pane img")].every(
        (image) => image.complete && image.naturalWidth > 0,
      ),
    );
    await page.getByLabel("Street map").check();
    assert.equal(await page.locator(".leaflet-satellite-pane img").count(), 0);
    await page.getByLabel("Satellite (rendered)").check();
    await page.selectOption("#layer", "objects");
    await page.locator("path.leaflet-interactive").nth(5).waitFor();
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});
