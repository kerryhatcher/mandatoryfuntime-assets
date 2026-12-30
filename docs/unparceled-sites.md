# Unparceled sites

Proposed first case: Triangle Plaza in downtown Macon.

Use the existing exterior site as the unit of authoring, download and preview. Give it an explicit polygon that defines which ground it covers in the game. A site can contain a park, buildings, paths and individual props. Its identity survives changes to the contents or the surrounding streets.

[Poplar Park First St](../parcels/us/ga/bibb/site-poplar-park-first-st/manifest.json) already has a stable site ID and an empty `parcel_ids` list. Today [footprint()](../tools/exteriors/topography.py) falls back to a rectangle around the meshes when county geometry is unavailable. A rectangular envelope includes the corners outside a triangle and changes when a model moves. An empty parcel list alone tells us nothing about whether the site needs a custom boundary.

## 1. Define the boundary contract

- Keep `parcels/us/ga/bibb/site-triangle-plaza/`, the usual manifest, Rust recipe, index and wiki. Leave `parcel_ids` empty. Use a proposed optional manifest field `site_boundary: "site-boundary.geojson"` to opt in.
- Store one WGS84 GeoJSON Feature with the full site ID, a Polygon or MultiPolygon, source credits, trace date and notes identifying the neighboring street edges. Allow holes for excluded ground. Treat this as an authored game boundary. Preserve the county dataset unchanged.
- For the first release, reject declarations with both a site boundary and county IDs. Fail the build on a missing declared file, wrong ID, invalid geometry, empty area or misplaced footprint. Undeclared sites retain the existing county and model extent behavior. Review any later county match explicitly before changing the boundary source.
- Use the same game transform as county polygons. Derive the terrain mesh, height mask, contours and map outline from the polygon. Keep rectangular bounds for indexing and camera framing only. Check modeled surfaces separately since terrain clipping alone cannot trim a paving batch or remove a duplicate bench.

## 2. Trace Triangle Plaza and assign the seams

Confirm the exact plaza and check for an existing recipe under another name before creating the ID. Overlay county boundaries, aerial imagery and fitted street surfaces in game coordinates. Trace the ground left inside the surrounding sidewalks. Use the actual street mesh edges, including corner cuts and ramps. TIGER centerlines and road pack bounding boxes cannot establish the seam. If a surrounding street is still missing, record the provisional edge and revisit it when that street is built.

| Feature | Responsible pack |
| --- | --- |
| Travel lanes, curb, perimeter sidewalk, street ramps and crossings | Road or intersection |
| Interior paving, lawn, paths, planting beds and plaza furniture | Site |
| Building or pavilion on the site | Site recipe with separately addressable nodes |
| Shared entrance or path meeting the sidewalk | Each pack ends at the same edge and samples the same graded height |

Keep a simple traffic island in its street pack. Create a site when the space needs independent scenery, buildings or maintenance. If street geometry already fills the interior, split that surface at the agreed edge and assign each fixture once. Review overhangs separately from ground coverage. Leave incidental slivers as diagnostic findings until reviewed.

## 3. Integrate and verify

1. Add a small triangular fixture before tracing the real site. Test a point inside the rectangle but outside the triangle, a hole, a malformed declaration and a moved prop. Verify the footprint stays fixed, excluded raster samples are NoData and terrain triangles and contours stay inside. Regression-test a county parcel and an undeclared site.
2. Pass the manifest declaration through the exterior exporter to the footprint resolver. Publish the polygon as a distinct `site-boundary` GIS asset. Update release verification, catalog, website map and native picker to recognize it and label it **Authored site boundary**. Keep existing parcel commands, search and download paths working. Verify selection inside the triangle and rejection in its empty corners.
3. Register the plaza recipe and build it with `just exteriors site-triangle-plaza`. Check the standalone scene with `just preview --check --parcel site-triangle-plaza`. Build a combined preview with the actual adjacent street and intersection packs. Inspect every entrance on foot and from above.
4. In a bounded review area, compare ground surfaces against the traced plaza and street edges. Report uncovered strips, overlapping finished surfaces and height steps along the seam in metres or square metres. Exclude underlying terrain and intentional elevated geometry. Resolve visible cracks, duplicate props, flicker and unintended movement barriers. Save the combined view and seam checks as regression evidence.
5. Run `just build` and `just terrain-verify`. Confirm the released boundary and standalone scene agree with the combined preview. Then try one Poplar Street median and one standalone building before extending the approach to more sites.

Future gap detection can subtract verified ground coverage from a reviewed block and highlight candidates for tracing. Missing data, unbuilt streets and mapping errors also produce gaps, so keep site creation deliberate.
