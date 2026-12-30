import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { articles, parseWiki } from "./wiki.mjs";
const id = "us/ga/bibb/Q073-0248";
const raw = readFileSync("../parcels/" + id + "/wiki.md", "utf8");

test("each parcel has a static wiki page and its original Markdown", () => {
  const all = articles();
  assert.ok(all.some((a) => a.parcel === id && a.search.includes("bellamy")));
  for (const a of all) {
    assert.ok(
      readFileSync("dist" + a.href + "index.html", "utf8").includes(
        a.sources[0].url.replaceAll("&", "&amp;"),
      ),
    );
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
