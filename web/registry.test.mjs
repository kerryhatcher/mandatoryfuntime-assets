import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { chromium } from "playwright-core";
import { mapParcels } from "./src/map-data.js";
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
    await page.goto(base + "/map/");
    const parcels = mapParcels();
    const status = page.locator(".map-key [role=status]");
    await page
      .getByText(parcels.length + " parcels", { exact: true })
      .waitFor();
    assert.equal(await page.locator(".leaflet-parcel-boundaries-pane path.leaflet-interactive").count(), 0);
    const ids = await page
      .locator("#place option")
      .evaluateAll((opts) => opts.slice(1).map((opt) => opt.value));
    assert.deepEqual(
      ids,
      parcels.map((p) => p.id),
    );
    for (const p of parcels)
      assert.ok(existsSync("dist" + p.href + "index.html"), p.id);
    await page.getByLabel("Satellite (rendered)").check();
    await page.locator(".leaflet-satellite-pane img").first().waitFor();
    await page.waitForFunction(() => [...document.querySelectorAll(".leaflet-satellite-pane img")].every(image => image.complete && image.naturalWidth > 0));
    await page.getByLabel("Street map").check();
    assert.equal(await page.locator(".leaflet-satellite-pane img").count(), 0);
    await page.locator(".leaflet-cartography-pane path").first().waitFor();
    const search = page.getByRole("searchbox");
    await search.fill("830 Poplar");
    assert.equal(await status.textContent(), "1 parcel");
    assert.equal(await page.locator("path[stroke-dasharray]").count(), 0);
    const popup = page.locator(".parcel-popup a");
    await popup.waitFor();
    assert.equal(
      await popup.getAttribute("href"),
      "/wiki/us/ga/bibb/Q074-0489/",
    );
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
    await search.fill("no-such-parcel");
    assert.match(await status.textContent(), /No matches/);
    await search.fill("Q0730257");
    await popup.waitFor();
    assert.equal(await popup.getAttribute("href"), "/assets/Q073-0248-scene/");
    await search.fill("Wesleyan Slide");
    await popup.waitFor();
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
