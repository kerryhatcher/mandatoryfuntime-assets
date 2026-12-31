"""Compose local review scenes without changing any package or its terrain."""

import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import inventory as inv
import numpy as np
import pack
import shapely as sh
import verify
from regional import OUT, coords, select
from shapely.affinity import affine_transform, translate

CIVIC = ("Q073-0648", "Q073-0248", "Q073-0606")
SITES = (
    *CIVIC,
    "R073-0283",
    "site-triangle-plaza",
    "site-att-georgia-ave",
    "site-poplar-park-first-st",
    "R073-0399",
    "site-macon-bus-station",
)


def mask(key):
    # Match the original three exporters' fitted transforms, including their
    # deliberate cutouts. Never fill behind their own water or stair geometry.
    folder = inv.PARCELS / key
    meta = json.loads((folder / "manifest.json").read_bytes())
    if "site_boundary" in meta:
        from site_boundary import read_site

        shape, _ = read_site(folder, meta, (-180, -90, 180, 90))
    elif key in CIVIC:
        shape = sh.union_all(
            sh.get_parts(sh.from_geojson((folder / "parcel.geojson").read_bytes()))
        )
    else:
        return None
    if key in CIVIC:
        import park

        _, _, _, transform = park.grid(folder, meta)
        return affine_transform(
            park.project_geometry(shape, park.TO_STATE.transform),
            (~transform).to_shapely(),
        )
    return affine_transform(shape, (~inv.GAME_TO_WGS).to_shapely())


def clip(arrays, cut):
    """Cut only intersecting faces, interpolating heights on the original triangles."""
    points, normals, colors, faces = arrays
    xy = points[:, [0, 2]].astype(float)
    triangles = xy[faces]
    lo, hi = triangles.min(axis=1), triangles.max(axis=1)
    a, b, c, d = cut.bounds
    hit = (hi[:, 0] >= a) & (hi[:, 1] >= b) & (lo[:, 0] <= c) & (lo[:, 1] <= d)
    if not hit.any():
        return arrays
    sh.prepare(cut)
    polys = sh.polygons(triangles[hit])
    hit[hit] = sh.intersects(cut, polys)
    if not hit.any():
        return arrays
    polys = sh.polygons(triangles[hit])
    edge = ~sh.covers(cut, polys)
    if not edge.any():
        return points, normals, colors, faces[~hit]
    source = faces[hit][edge]
    pieces, parents = sh.get_parts(sh.difference(polys[edge], cut), return_index=True)
    keep = sh.area(pieces) > 1e-10
    parts, ids = sh.get_parts(
        sh.constrained_delaunay_triangles(pieces[keep]), return_index=True
    )
    if not len(parts):
        return points, normals, colors, faces[~hit]
    new = sh.get_coordinates(parts).reshape(-1, 4, 2)[:, :3].copy()
    # Projected winding is clockwise for a +Y normal.
    new[sh.is_ccw(sh.get_exterior_ring(parts))] = new[
        sh.is_ccw(sh.get_exterior_ring(parts)), ::-1
    ]
    new = new.reshape(-1, 2)
    base = np.repeat(source[parents[keep][ids]], 3, axis=0)
    ref = xy[base]
    axes = ref[:, 1:] - ref[:, :1]
    uv = np.linalg.solve(axes.transpose(0, 2, 1), (new - ref[:, 0])[:, :, None])[
        :, :, 0
    ]
    weights = np.column_stack((1 - uv.sum(axis=1), uv))
    vertices = np.einsum("ij,ijk->ik", weights, points[base]).astype("<f4")
    indices = np.arange(len(vertices), dtype="<u4").reshape(-1, 3) + len(points)
    return (
        np.vstack([points, vertices]),
        np.vstack([normals, normals[base[:, 0]]]),
        np.vstack([colors, colors[base[:, 0]]]),
        np.vstack([faces[~hit], indices]),
    )


def add_leaf(folder, dest, roots, cut=None, omit_ground=False):
    scene = json.loads((folder / "scene.json").read_bytes())
    if scene["kind"] == "intersection":
        for m in scene["members"]:
            add_leaf(folder / m["parcel"].split("/")[-1], dest, roots)
        return
    name = scene["parcel"].split("/")[-1]
    if name in roots:
        raise ValueError(f"Duplicate review child {name}")
    child = dest / name
    child.mkdir()
    kept = []
    for m in scene["members"]:
        if omit_ground and m["node"] == "terrain":
            continue
        key = m["asset"].removesuffix("-shared")
        src = folder / (key + ".glb")
        out = child / (key + ".glb")
        m["asset"] = key
        if cut is not None:
            px, pz = scene["game_xz_origin"]
            px += m["matrix"][0][3]
            pz += m["matrix"][2][3]
            arrays = verify.arrays(src.read_bytes())
            low, high = pack.bounds(arrays[0])
            if cut.intersects(
                sh.box(low[0] + px, low[2] + pz, high[0] + px, high[2] + pz)
            ):
                clipped = clip(arrays, translate(cut, -px, -pz))
                if not len(clipped[3]):
                    continue
                geometry = pack.geometry([clipped])
                if geometry is None:
                    continue
                pack.glb(out, key, geometry)
        if not out.exists():
            shutil.copyfile(src, out)
        kept.append(m)
    if not kept:
        return
    scene["members"] = kept
    pack.save(child / "scene.json", scene)
    roots[name] = dict(
        parcel=scene["parcel"],
        node=name,
        asset="scene",
        matrix=pack.matrix(*scene["game_xz_origin"]),
    )


def downtown(tiles, layers=("buildings", "landcover", "sites", "streets", "rail")):
    def ensure(dir, script, *args):
        if not (dir / "scene.json").is_file():
            subprocess.run(
                [sys.executable, inv.ROOT / "tools" / script, *args],
                check=True,
                cwd=inv.ROOT,
            )
        return dir

    chosen = [n for n in select(tiles, None, [], False) if coords(n)[0] in layers]
    missing = [
        n for n in chosen if not (OUT / coords(n)[0] / n / "scene.json").is_file()
    ]
    if missing:
        pack.build(inv.binary(), tiles, missing)
    with TemporaryDirectory(dir=OUT) as tmp:
        dest = Path(tmp) / "pack"
        dest.mkdir()
        children = {}
        masks = []
        if "sites" in layers:
            for key in SITES:
                site = (
                    ensure(OUT if key == CIVIC[0] else OUT / key, "export.py")
                    if key in CIVIC
                    else ensure(OUT / key, "exteriors/export.py", key)
                )
                area = mask(key)
                if area is not None:
                    masks.append(area)
                add_leaf(
                    site,
                    dest,
                    children,
                    omit_ground=area is None and "landcover" in layers,
                )
        if "rail" in layers:
            add_leaf(
                ensure(
                    OUT / "railroads/terminal-station",
                    "railroads/export.py",
                    "terminal-station",
                ),
                dest,
                children,
            )
        if "streets" in layers:
            add_leaf(
                ensure(OUT / "poplar", "roads/export.py", "poplar"), dest, children
            )
        cut = sh.union_all(masks) if masks else None
        for name in chosen:
            layer = coords(name)[0]
            add_leaf(
                OUT / layer / name,
                dest,
                children,
                cut if layer == "landcover" else None,
            )
        key = inv.SCOPE + "/region-downtown"
        pack.save(
            dest / "scene.json",
            dict(
                schema="mft-group/1",
                kind="intersection",
                parcel=key,
                game_xz_origin=[0, 0],
                members=list(children.values()),
            ),
        )
        pack.save(
            dest / "manifest.json",
            dict(
                id=key,
                name="Downtown review",
                origin_game_xz=[0, 0],
                layers=layers,
                credits=inv.CREDITS,
            ),
        )
        pack.replace_folder(dest, OUT / "region-downtown")
