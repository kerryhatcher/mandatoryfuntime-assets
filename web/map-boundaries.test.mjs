import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { chromium } from "playwright-core";
import { mapParcels } from "./src/map-data.js";

test("county boundaries load at the 100 m scale and leave the map when zoomed out", async () => {
  const parcels = mapParcels();
  const boundaries = parcels.filter((p) => p.boundary);
  assert.ok(boundaries.length > 0);
  assert.ok(boundaries.every((p) => p.hasStreet || p.imagery));
  for (const parcel of boundaries) {
    const file = JSON.parse(readFileSync("dist" + parcel.boundary.url, "utf8"));
    assert.equal(file.type, "FeatureCollection");
    assert.ok(file.features.length);
  }

  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "/usr/bin/google-chrome",
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 1280, height: 900 },
    });
    const requests = [];
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.route("**/*", (route) => {
      const url = new URL(route.request().url());
      assert.equal(url.hostname, "assets.mandatoryfun.org");
      if (url.pathname.startsWith("/parcel-boundaries/"))
        requests.push(url.pathname);
      return route.fulfill({
        path:
          "dist" +
          url.pathname +
          (url.pathname.endsWith("/") ? "index.html" : ""),
      });
    });
    await page.goto("https://assets.mandatoryfun.org/map/");
    await page
      .getByText(parcels.length + " parcels", { exact: true })
      .waitFor();
    const paths = page.locator(".leaflet-parcel-boundaries-pane path");
    const scale = page.locator(".leaflet-control-scale-line");
    assert.equal(requests.length, 0);
    assert.equal(await paths.count(), 0);

    const station = parcels.find((p) => p.id === "us/ga/bibb/Q073-0613");
    const target =
      station?.hasStreet && station?.imagery
        ? station
        : boundaries.find(
            (p) => p.hasStreet && p.imagery && p.boundary.match === "parcel-id",
          );
    assert.ok(target);
    await page.goto("https://assets.mandatoryfun.org/map/?parcel=" + target.id);
    await page.locator(".leaflet-cartography-pane path").first().waitFor();
    await paths.first().waitFor();
    assert.ok(requests.length > 0 && requests.length <= boundaries.length);
    await page.getByLabel("County parcel boundaries").uncheck();
    assert.equal(await paths.count(), 0);
    await page.getByLabel("County parcel boundaries").check();
    await paths.first().waitFor();
    await page.getByLabel("Satellite (rendered)").check();
    await page.locator(".leaflet-satellite-pane img").first().waitFor();
    await paths.first().waitFor();
    for (let i = 0; i < 12 && (await scale.textContent()) !== "100 m"; i++) {
      const previous = await scale.textContent();
      await page.getByRole("button", { name: "Zoom out" }).click();
      await page.waitForFunction(
        (value) =>
          document.querySelector(".leaflet-control-scale-line").textContent !==
          value,
        previous,
      );
    }
    assert.equal(await scale.textContent(), "100 m");
    await paths.first().waitFor();
    await page.getByRole("button", { name: "Zoom out" }).click();
    await paths.first().waitFor({ state: "detached" });
    assert.equal(await paths.count(), 0);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});
