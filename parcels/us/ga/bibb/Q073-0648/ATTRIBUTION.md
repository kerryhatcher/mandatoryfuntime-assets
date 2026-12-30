# Washington Park pilot

The model and game data are derived from [Escape: The Moonlit Lab](https://github.com/kerryhatcher/mandatoryfuntime/tree/4efa1650847b3f1777ecf293fd1416aa99fdca5e), copyright 2026 Kerry Hatcher. Retain the included MIT notice. The footbridge uses the endpoints from crossings.rs and wall spacing and height from stonework.rs. The Rust geometry recipes adapt the game's Washington Park modules and drawing helpers. The deck, surface colors and static water approximate runtime visuals. The modeled pump house and object anchors describe game geometry. The game's reported horizontal precision for the crossing is about 0.3 m.

Credit Macon-Bibb County Government IT GIS for the parcel boundary and the original ground underlying the game's grid. See the [game source ledger](https://github.com/kerryhatcher/mandatoryfuntime/blob/4efa1650847b3f1777ecf293fd1416aa99fdca5e/ASSETS.md#map-data). The MIT notice covers project contributions. County data retains its source terms.

The raster, contours and standalone terrain mesh represent the game's baked one-metre base grid with its ground offset, before runtime road adjustments, stairs or basin cutouts. Heights are game Y in metres. Do not use these values as surveyed elevations. The footprint search found no intersecting buildings in the local assessor, OSM or Overture layers on 2026-12-29.
