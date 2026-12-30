# Writing a parcel wiki

Keep one editable `wiki.md` beside each parcel's `manifest.json`. The full parcel ID binds the article to its scene. One model can span several tax parcels. Put additional tax IDs, former names and common spellings in `aliases`.

The exterior converter creates a starter file for a new directory. When refreshing geometry, carry the edited wiki and any credited images forward from the old directory. Exports read the wiki without rewriting it.

## Example

```markdown
---
schema: 1
parcel: "us/ga/bibb/Q073-0648"
title: "Washington Park"
address: "College Street and Washington Avenue"
aliases: ["The Wesleyan Slide", "Q073-0648"]
tags: ["park", "terraces", "fountain"]
kind: "article"
sources:
  - title: "Macon Magazine · Places of Peace"
    url: https://maconmagazine.com/places-of-peace/
images: []
---

Terraces and stone stairs lead downhill to the reflecting pool.

## History

The slope was once known as the Wesleyan Slide.
```

All fields are required. Keep at least one source with a descriptive title and HTTPS link. Use `kind: model` for descriptions based on the game. Use `kind: article` once you have checked the history against published sources. Write in your own words. Separate documented facts from inferred dimensions, approximate dates and artistic choices. Use level-two headings for sections. The site supplies the page title, sources and image credits.

## Images

Only include images with documented public-domain status or a CC0 dedication. For a government image, check the specific work and record evidence of its status. Link to the source page when rights are unclear. Keep existing game texture licenses separate from wiki images.

Place the original image beside `wiki.md`. Use lowercase letters, numbers, hyphens and underscores with a jpg, jpeg, png or webp extension. Replace the illustrative values below with verified credits. Accepted rights values are `CC0-1.0`, `public-domain` and `government-public-domain`.

```yaml
images:
  - file: facade.jpg
    alt: "The main entrance and steps viewed from across the street"
    creator: "Photographer or credited institution"
    source: https://example.org/collection/item
    rights: CC0-1.0
    proof: https://example.org/collection/item/rights
```

The site checks metadata and copies declared local files. Contributors must verify the evidence themselves. Raw HTML is escaped and inline Markdown images are disabled. Wiki images are website illustrations. The game pack carries the Markdown and credits.

## Preview and check changes

From the checkout, reopen the preview and press **F3**. Search for a phrase such as `Wesleyan Slide`. Results include excerpts and point to the parcel scene. Opening a scene requires its geometry to be available. The CLI and MCP tool `search_parcels` also accept SQLite FTS5 queries.

```sh
just preview --search-parcels 'wiki:Bellamy'
just preview --search-parcels 'wiki:"Wesleyan Slide"'
```

To refresh a standalone installation, import a directory containing both `parcel-index.json` and `wiki.md` with `--import-parcels DIRECTORY`. A release catalog can also provide the separate checksummed asset named `wiki`.

Follow the [registry setup](../web/README.md), then run `npm run build && npm test` in `web/`. Visit `/wiki/` for the searchable directory. For parcels with a published scene, the directory links directly to the asset page. The article appears below the viewer at `#about`, and `/wiki/<parcel-id>/` redirects there. Parcels without a published scene keep their standalone article until a scene is available.
