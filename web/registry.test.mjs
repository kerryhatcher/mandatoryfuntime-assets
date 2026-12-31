import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, existsSync } from "node:fs";
import { chromium } from "playwright-core";
import { mapParcels } from "./src/map-data.js";
import { items, catalog } from "./src/data.js";

test(
  "Poplar downloads link to the complete corridor and all individual packs",
  {
    skip: !existsSync("release/roads-poplar.json"),
  },
  () => {
    const index = JSON.parse(readFileSync("release/roads-poplar.json", "utf8"));
    const html = readFileSync("dist/downloads/index.html", "utf8");
    assert.ok(html.includes(catalog.base + "roads-poplar.json"));
    assert.equal(new Set(index.assets.map((a) => a.file)).size, 60);
    for (const { file, sha256 } of [index, ...index.assets]) {
      assert.ok(html.includes(catalog.base + file), file);
      const bytes = readFileSync("release/" + file);
      assert.equal(
        createHash("sha256").update(bytes).digest("hex"),
        sha256,
        file,
      );
    }
  },
);

test("terrain files cover every scene and use the CDN", () => {
  const tiles = JSON.parse(readFileSync("release/regional-terrain.json")).tiles;
  const page = readFileSync("dist/downloads/index.html", "utf8");
  assert.ok(page.includes(catalog.base + "regional-terrain.json"));
  assert.equal(tiles.length, 146);
  for (const { file, sha256 } of tiles) {
    assert.ok(page.includes(catalog.base + file));
    const bytes = readFileSync("release/" + file);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), sha256);
  }
  for (const { assets, module } of Object.values(catalog.parcels)) {
    assert.equal(assets["game-height"].format, "tif");
    assert.equal(assets.terrain.format, "glb");
    assert.equal(assets.contours.format, "geojson");
    assert.ok(assets.parcel || assets["site-boundary"] || assets["model-extent"]);
    if (module)
      assert.ok(assets.scene.dependencies.some((d) => d.asset === "terrain"));
  }
});

test("every catalog entry has a versioned CDN URL, page and preview where applicable", () => {
  assert.deepEqual(
    JSON.parse(readFileSync("dist/api/v1/catalog.json")),
    catalog,
  );
  const scenes = items.filter((a) => a.kind === "Scenes");
  const parcels = mapParcels();
  assert.equal(scenes.length, parcels.length);
  assert.equal(new Set(items.map((a) => a.slug)).size, items.length);
  assert.ok(parcels.every((p) => p.preview));
  for (const a of scenes) {
    assert.equal(a.id, "scene");
    const group = JSON.parse(readFileSync("release/" + a.file));
    assert.equal(group.kind, "parcel");
    assert.equal(group.parcel, a.site.id);
    assert.ok(group.members.length > 0);
    for (const m of group.members) {
      assert.ok(catalog.parcels[m.parcel].assets[m.asset]);
      assert.ok(
        a.dependencies.some(
          (d) => d.parcel === m.parcel && d.asset === m.asset,
        ),
      );
    }
  }
  for (const a of items) {
    assert.equal(a.url, catalog.base + a.file);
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
          assert.ok(u.href.startsWith(catalog.base), u.href);
          const file = u.href.slice(catalog.base.length);
          requests.push(file);
          return route.fulfill({
            path: "release/" + file,
            headers: {
              "Access-Control-Allow-Origin": "https://assets.mandatoryfun.org",
            },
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
    await page.getByText("Reset view").press("Enter");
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
      await page.getByRole("link", { name: "Wiki", exact: true }).click();
      await page.getByRole("searchbox").fill("Bellamy");
      await page
        .locator(".directory a:visible")
        .filter({ hasText: "Washington Memorial Library" })
        .click();
      await page.getByRole("heading", { name: "Sources" }).waitFor();
      assert.equal(page.url(), base + "/assets/Q073-0248-scene/");
      assert.equal(await page.locator("h1").count(), 1);
      await page.locator("#launch").waitFor();
      await page.goto(base + "/wiki/us/ga/bibb/Q073-0606/");
      await page.waitForURL(base + "/assets/Q073-0606-scene/");
      await page
        .getByText("George Beattie", { exact: false })
        .first()
        .waitFor();
      await page.locator('a[href="#about"]').click();
      await page.setViewportSize({ width: 375, height: 740 });
      assert.ok(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      );
      await page.setViewportSize({ width: 1280, height: 720 });
    }
    await page.goto(base + "/?type=Scenes");
    const total = Object.keys(catalog.parcels).length;
    await page.getByText(String(total), { exact: true }).waitFor();
    assert.equal(
      await page.locator('.card[data-kind="Scenes"]').count(),
      total,
    );
    assert.equal(
      await page.locator('.card[href="/assets/intersection/"]').count(),
      0,
    );
    await page.locator("#more").click();
    assert.equal(await page.locator(".card:visible").count(), 96);
    await page.getByRole("searchbox").fill("Q074-0489");
    await page.locator(".card:visible").click();
    assert.equal(page.url(), base + "/assets/Q074-0489-scene/");
    await page.locator("#launch").click();
    await page.locator("canvas").waitFor({ timeout: 60000 });
    await page.locator(".wiki .prose").waitFor();
    await page.goto(base + "/map/");
    const parcels = mapParcels();
    const status = page.locator(".map-key [role=status]");
    await page
      .getByText(parcels.length + " parcels", { exact: true })
      .waitFor();
    const ids = await page
      .locator("#place option")
      .evaluateAll((opts) => opts.slice(1).map((opt) => opt.value));
    assert.deepEqual(
      ids,
      parcels.map((p) => p.id),
    );
    for (const p of parcels)
      assert.ok(existsSync("dist" + p.href + "index.html"), p.id);
    const search = page.getByRole("searchbox");
    await search.fill("830 Poplar");
    await page.getByText("1 parcel", { exact: true }).waitFor();
    const popup = page.locator(".parcel-popup a");
    await popup.waitFor();
    assert.equal(await popup.getAttribute("href"), "/assets/Q074-0489-scene/");
    assert.ok(
      await page.locator('#layer option[value="objects"]').isDisabled(),
    );
    await popup.click();
    await page.getByText("View parcel map").click();
    await page.getByText("1 parcel", { exact: true }).waitFor();
    assert.equal(
      await page.locator("#place").inputValue(),
      "us/ga/bibb/Q074-0489",
    );
    await page.locator(".leaflet-popup-close-button").click();
    await page.locator("path.leaflet-interactive").first().click();
    await popup.waitFor();
    for (const [layer, name] of [["buildings","Regional buildings"],["landcover","Regional land cover"]]) {
      const toggle = page.getByLabel(name);
      const paths = page.locator("path.regional-"+layer);
      assert.equal(await paths.count(), 0);
      await toggle.check();
      await paths.first().waitFor({state:"attached"});
      await toggle.uncheck();
      await paths.first().waitFor({state:"detached"});
    }
    await page.selectOption("#layer", "contours");
    await page.getByText(/features across 1 parcel/).waitFor();
    await page.selectOption("#layer", "parcel");
    await search.fill("no-such-parcel");
    assert.match(await status.textContent(), /No matches/);
    await popup.waitFor({ state: "hidden" });
    await search.fill("Q0730257");
    await page.locator('.parcel-popup a[href="/assets/Q073-0248-scene/"]').waitFor();
    assert.equal(await popup.getAttribute("href"), "/assets/Q073-0248-scene/");
    await search.fill("Wesleyan Slide");
    await page.locator('.parcel-popup a[href="/assets/scene/"]').waitFor();
    assert.equal(await popup.getAttribute("href"), "/assets/scene/");
    await page.setViewportSize({ width: 375, height: 740 });
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.getByRole("button", { name: "Reset map" }).click();
    await page.selectOption("#layer", "objects");
    await page.locator("path.leaflet-interactive").nth(5).waitFor();
    await page.getByText(/features across 3 parcels/).waitFor();
    await page.goto(
      base + "/map/?parcel=us/ga/bibb/Q073-0606&layer=footprints&embed=1",
    );
    await page
      .getByText(/features across 1 parcel/)
      .waitFor({ state: "attached" });
    assert.ok(await page.locator(".map-key").isHidden());
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});

test("street tiles cover the named sections exactly once", {
  skip: !existsSync("release/roads-network.json"),
}, () => {
  const index = JSON.parse(readFileSync("release/roads-network.json", "utf8"));
  const html = readFileSync("dist/downloads/index.html", "utf8");
  assert.ok(html.includes(catalog.base + "roads-network.json"));
  const ids = index.tiles.flatMap((tile) => tile.sections);
  assert.equal(new Set(ids).size, ids.length);
  assert.deepEqual(ids.sort(), Object.keys(index.names).sort());
  for (const { file, sha256 } of index.tiles) {
    assert.ok(html.includes(catalog.base + file), file);
    const bytes = readFileSync("release/" + file);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), sha256, file);
  }
});
