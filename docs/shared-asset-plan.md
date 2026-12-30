# Shared exterior assets

Work on the content branch. Keep the game checkout read-only and existing interior layers unchanged. Preserve the current game-space geometry, colours and self-contained downloads. Use the slatted bench as the model for named, individually selectable placements.

## Delivery sequence

1. **Vehicles and USPS.** Share the passenger car recipe between both Rust exporters. Select paint on the parent scene and retain heading and slope. Give the 23 cars, eight mail vans, three dock trucks and garage truck separate IDs in Q073-0606. Move the four short box trucks and two buses at 321 Poplar to shared variants. Keep the positions in the owning parcels.
2. **Exterior props.** Register reusable landscape and yard objects, park furniture, and cobble and log benches. Separate drawing from the parcel's placement and ground work. Preserve existing bench IDs when adding new families.
3. **Streets.** Carry the same model IDs through both street exporters, manifests, indexes, bundles and preview. Keep markings, road surfaces, connected wires and bridge geometry with their sections. Reuse identical meshes within a pack where possible. Avoid a separate download per lamp.
4. **Verification and rollout.** Compare generated geometry against the original, including bounds, paint, sloped cars and the USPS fleet. Rebuild tracked parcel indexes. Test individual nodes, complete packs, archives and the preview. Verify all street tiles, run local CI, and leave the commits on content.

## Audit baseline

The starting snapshot is b3ad688d. There are 4,903 passenger car placements across the two exporters, including 4,590 street cars. The street recipes contain 29,987 simple lamps, 2,034 county lights, 4,201 hydrants, 593 utility poles and 569 covers. Other candidates include 1,424 clipped shrubs, 486 air conditioners, 75 lanterns, 36 bollards, 24 twin-head masts, 18 cobble benches and nine log benches. The 86 existing slatted benches already have model IDs.

Use stable domain/family/variant IDs in shared/catalog.json. A shared procedural definition and a placement are different things. Preserve the ability to identify a specific object even when two placements share their mesh.
