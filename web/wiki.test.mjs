import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { articles, parseWiki } from "./wiki.mjs";
import { sceneLinks } from "./src/data.js";
const id = "us/ga/bibb/Q073-0248";
const raw = readFileSync("../parcels/" + id + "/wiki.md", "utf8");

test("each parcel has one article and its original Markdown", () => {
  const all = articles();
  assert.ok(all.some((a) => a.parcel === id && a.search.includes("bellamy")));
  for (const a of all) {
    const scene = sceneLinks.get(a.parcel);
    const original = readFileSync("dist" + a.href + "index.html", "utf8");
    if (scene) {
      assert.ok(original.includes(scene));
      assert.ok(!original.includes('class="prose"'));
    }
    const page = scene
      ? readFileSync("dist" + scene + "index.html", "utf8")
      : original;
    assert.ok(page.includes('class="prose"'));
    assert.ok(page.includes(a.sources[0].url.replaceAll("&", "&amp;")));
    assert.deepEqual(
      readFileSync("dist/parcel-notes/" + a.parcel + "/wiki.md"),
      readFileSync("../parcels/" + a.parcel + "/wiki.md"),
    );
  }
});

test("validate parcel identity, source links and image evidence", () => {
  assert.throws(() => parseWiki(raw, "other"));
  assert.throws(() => parseWiki(raw.replace("https:", "javascript:"), id));
  assert.throws(() =>
    parseWiki(raw + "\n![photo](https://example.org/a.jpg)", id),
  );
  assert.ok(
    !parseWiki(
      raw + "\n<img src='https://example.org/a.jpg'>",
      id,
    ).html.includes("<img"),
  );
  const photo = {
    file: "photo.png",
    alt: "Facade",
    creator: "Archive",
    rights: "CC0-1.0",
    source: "https://example.org/a",
    proof: "https://example.org/b",
  };
  const parse = (overrides) =>
    parseWiki(
      raw.replace(
        "images: []",
        "images: " + JSON.stringify([{ ...photo, ...overrides }]),
      ),
      id,
    );
  assert.equal(parse({}).images.length, 1);
  for (const overrides of [
    { file: "../photo.png" },
    { proof: "" },
    { rights: "government" },
    { rights: "all rights reserved" },
  ])
    assert.throws(() => parse(overrides));
});

test("parcel IDs link to their county qPublic record", () => {
  const parcel = "us/ga/bibb/Q073-0250";
  const path = sceneLinks.get(parcel) ?? "/wiki/" + parcel + "/";
  const html = readFileSync("dist" + path + "index.html", "utf8");
  assert.ok(
    html.includes(
      "https://qpublic.schneidercorp.com/Application.aspx?AppID=702&amp;LayerID=11410&amp;PageTypeID=4&amp;PageID=4868&amp;KeyValue=Q0730250",
    ),
  );
  assert.match(html, /KeyValue=Q0730250"[^>]*>Q073-0250/);
});
