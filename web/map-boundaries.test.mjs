import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import test from "node:test";
import { chromium } from "playwright-core";
import { mapParcels, mapRoads } from "./src/map-data.js";
import { catalog } from "./src/data.js";
import { readdirSync } from "node:fs";

test("county boundaries load at the 100 m scale and leave the map when zoomed out", async () => {
  const parcels = mapParcels();
  const boundaries = parcels.filter((p) => p.boundary);
  assert.ok(boundaries.length > 0);
  assert.ok(boundaries.every((p) => p.hasStreet || p.imagery || p.boundary.match === "site-boundary"));
  for (const parcel of boundaries) {
    assert.ok(parcel.boundary.url.startsWith(catalog.base));
    const file = JSON.parse(
      readFileSync(
        "release/" + parcel.boundary.url.slice(catalog.base.length),
        "utf8",
      ),
    );
    assert.equal(file.type, "FeatureCollection");
    assert.ok(file.features.length);
  }

  const prefix = readdirSync("release").find((name) => name === "satellite");
  assert.ok(prefix);
  const tilejson = JSON.parse(
    readFileSync("release/" + prefix + "/tilejson.json", "utf8"),
  );
  assert.equal(tilejson.scheme, "xyz");
  assert.equal(tilejson.tileSize, 256);
  assert.equal(tilejson.maxzoom, 23);
  assert.deepEqual(tilejson.tiles, [
    catalog.base + prefix + "/{z}/{x}/{y}.png",
  ]);
  const park = parcels.find((parcel) => parcel.id === "us/ga/bibb/Q073-0648");
  assert.ok(park?.streets);
  const parkGeometry = JSON.parse(
    readFileSync("release/" + park.streets.slice(catalog.base.length)),
  );
  for (const asset of ["bench-01", "lamp-01"]) {
    assert.ok(
      parkGeometry.features.some(
        (feature) =>
          feature.properties.asset_id === asset &&
          feature.properties.kind === "object",
      ),
    );
  }
  const roads = mapRoads();
  if (existsSync("release/roads-poplar.json")) {
    const { assets } = JSON.parse(readFileSync("release/roads-poplar.json"));
    const expected = new Set(assets.map((asset) => asset.id));
    assert.ok(
      [...expected].every((id) => roads.some((road) => road.id === id)),
    );
    for (const road of roads) {
      const geometry = JSON.parse(
        readFileSync("release/" + road.streets.slice(catalog.base.length)),
      );
      assert.ok(
        geometry.features.some((feature) => feature.properties.kind === "road"),
      );
      assert.ok(road.href.startsWith(catalog.base));
    }
    const map = JSON.parse(readFileSync("release/map.json"));
    assert.deepEqual(map.roads, roads);
    assert.equal(map.parcels.length, parcels.length);
  }
  const boundaryUrls = new Set(boundaries.map((p) => p.boundary.url));
  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "/usr/bin/google-chrome",
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 1280, height: 900 },
    });
    const requests = [];
    const tileRequests = [];
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.route("**/*", (route) => {
      const url = new URL(route.request().url());
      if (url.hostname === "cdn.mandatoryfun.org") {
        assert.ok(url.href.startsWith(catalog.base), url.href);
        if (boundaryUrls.has(url.href)) requests.push(url.href);
        if (
          url.pathname.includes("/satellite/") &&
          url.pathname.endsWith(".png")
        )
          tileRequests.push(url.href);
        return route.fulfill({
          path: "release/" + url.href.slice(catalog.base.length),
          headers: {
            "Access-Control-Allow-Origin": "https://assets.mandatoryfun.org",
          },
        });
      }
      assert.equal(url.hostname, "assets.mandatoryfun.org");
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

    if (roads.length) {
      await page.goto(
        "https://assets.mandatoryfun.org/map/?parcel=us/ga/bibb/Q074-0489",
      );
      const roadPaths = page.locator(".leaflet-road-cartography-pane path");
      await roadPaths.first().waitFor();
      await page.getByLabel("Satellite (rendered)").check();
      await page
        .locator('.leaflet-satellite-pane img[src*="/satellite/"]')
        .first()
        .waitFor();
      await roadPaths.first().waitFor({ state: "detached" });
    }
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
    await page.getByLabel("County and site boundaries").uncheck();
    assert.equal(await paths.count(), 0);
    await page.getByLabel("County and site boundaries").check();
    await paths.first().waitFor();
    await page.getByLabel("Satellite (rendered)").check();
    const tiles = page.locator(
      '.leaflet-satellite-pane img[src*="/satellite/"]',
    );
    await tiles.first().waitFor();
    await paths.first().waitFor();
    const firstLevel = tileRequests[0].match(/satellite\/(\d+)\//)[1];
    await page.getByLabel("Model outlines").check();
    await page
      .locator(".leaflet-model-outlines-pane svg path")
      .first()
      .waitFor();
    await page.getByLabel("Model outlines").uncheck();
    assert.equal(
      await page.locator(".leaflet-model-outlines-pane path").count(),
      0,
    );
    await page.locator(".leaflet-popup-close-button").click();
    const mapBox = await page.locator("#map").boundingBox();
    assert.ok(mapBox);
    await page.mouse.move(
      mapBox.x + mapBox.width / 2,
      mapBox.y + mapBox.height / 2,
    );
    for (let i = 0; i < 8; i++) {
      await page.mouse.wheel(0, -100);
      await page.waitForTimeout(300);
    }
    await page
      .locator('.leaflet-satellite-pane img[src*="/23/"]')
      .first()
      .waitFor();
    await page.waitForFunction(() =>
      Array.from(
        document.querySelectorAll('.leaflet-satellite-pane img[src*="/23/"]'),
      ).some((tile) => tile.complete && tile.naturalWidth === 256),
    );
    assert.notEqual(firstLevel, "23");
    assert.equal(
      await page.locator(".leaflet-satellite-detail-pane canvas").count(),
      0,
    );
    await page.getByRole("button", { name: "Zoom out" }).click();
    await page.waitForTimeout(350);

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
    const plaza = parcels.find((p) => p.id.endsWith("/site-triangle-plaza"));
    assert.equal(plaza.boundary.match, "site-boundary");
    await page.goto("https://assets.mandatoryfun.org/map/?parcel=" + plaza.id);
    await paths.first().waitFor();
    await page.getByText(/Authored site boundary/).first().waitFor();
    assert.ok(requests.includes(plaza.boundary.url));
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});
