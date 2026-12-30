// True-resolution orthographic map tiles rendered from the same GLB scenes as
// the 3D preview. A single offscreen renderer serves all high-zoom tiles.
import * as T from "three";
import { loadGroup } from "./viewer.js";

const RADIUS = 6378137;
const WORLD = 2 * Math.PI * RADIUS;
const RAD = Math.PI / 180;
const light = new T.Vector3(-0.4, 0.8, 0.45);
const catalogPromise = fetch("/api/v1/catalog.json").then((response) => {
  if (!response.ok) throw Error("Missing scene catalog");
  return response.json();
});
const sceneCache = new Map();
const tileCache = new Map();
let renderer;

const east = (lon) => RADIUS * lon * RAD;
const north = (lat) => RADIUS * Math.asinh(Math.tan(lat * RAD));
const assetUrl = (url) =>
  import.meta.env.DEV
    ? "/__local-release/" + new URL(url).pathname.split("/").pop()
    : url;

function sceneResources(catalog, asset, resources = {}) {
  for (const dependency of asset.dependencies ?? []) {
    const key = dependency.parcel + "/" + dependency.asset;
    if (resources[key]) continue;
    const entry = catalog.parcels[dependency.parcel].assets[dependency.asset];
    resources[key] = assetUrl(entry.url);
    sceneResources(catalog, entry, resources);
  }
  return resources;
}

function unlit(material) {
  return new T.MeshBasicMaterial({
    color: material.color ?? 0xffffff,
    map: material.map ?? null,
    vertexColors: true,
    side: T.DoubleSide,
    alphaTest: material.alphaTest ?? 0,
    toneMapped: false,
  });
}

async function prepareScene(site) {
  const catalog = await catalogPromise;
  const asset = catalog.parcels[site.id]?.assets.scene;
  if (!asset) throw Error("Missing parcel scene " + site.id);
  const original = await loadGroup(
    assetUrl(asset.url),
    sceneResources(catalog, asset),
  );
  original.updateMatrixWorld(true);
  const [a, b, c, d, e, f] = site.imagery.geo_transform;
  const anchorEast = east(c);
  const anchorNorth = north(f);
  const group = new T.Group();
  const normal = new T.Vector3();
  let minY = Infinity,
    maxY = -Infinity;
  original.traverse((mesh) => {
    if (!mesh.isMesh) return;
    const geometry = mesh.geometry.index
      ? mesh.geometry.toNonIndexed()
      : mesh.geometry.clone();
    geometry.applyMatrix4(mesh.matrixWorld);
    geometry.computeVertexNormals();
    const positions = geometry.getAttribute("position");
    const normals = geometry.getAttribute("normal");
    const tint = geometry.getAttribute("color");
    const rgb = new Float32Array(positions.count * 3);
    for (let i = 0; i < positions.count; i++) {
      const x = positions.getX(i),
        y = positions.getY(i),
        z = positions.getZ(i);
      const shade =
        0.53 +
        0.65 * Math.max(0, normal.fromBufferAttribute(normals, i).dot(light));
      rgb[i * 3] = (tint ? tint.getX(i) : 1) * shade;
      rgb[i * 3 + 1] = (tint ? tint.getY(i) : 1) * shade;
      rgb[i * 3 + 2] = (tint ? tint.getZ(i) : 1) * shade;
      positions.setXYZ(
        i,
        east(a * x + b * z + c) - anchorEast,
        y,
        anchorNorth - north(d * x + e * z + f),
      );
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
    }
    positions.needsUpdate = true;
    geometry.setAttribute("color", new T.BufferAttribute(rgb, 3));
    geometry.computeBoundingBox();
    geometry.computeBoundingSphere();
    const material = Array.isArray(mesh.material)
      ? mesh.material.map(unlit)
      : unlit(mesh.material);
    group.add(new T.Mesh(geometry, material));
  });
  if (!group.children.length) throw Error("Empty parcel scene " + site.id);
  return { group, anchorEast, anchorNorth, minY, maxY };
}

function parcelScene(site) {
  if (!sceneCache.has(site.id)) {
    const entry = { promise: prepareScene(site), lastUsed: performance.now() };
    entry.promise.catch(() => {
      if (sceneCache.get(site.id) === entry) sceneCache.delete(site.id);
    });
    sceneCache.set(site.id, entry);
  }
  const entry = sceneCache.get(site.id);
  entry.lastUsed = performance.now();
  return entry.promise;
}

function trimScenes() {
  if (sceneCache.size <= 32) return;
  const oldest = [...sceneCache.entries()].sort(
    (a, b) => a[1].lastUsed - b[1].lastUsed,
  );
  for (const [id, entry] of oldest.slice(0, sceneCache.size - 32)) {
    sceneCache.delete(id);
    entry.promise
      .then(({ group }) =>
        group.traverse((obj) => {
          if (!obj.isMesh) return;
          obj.geometry.dispose();
          for (const material of Array.isArray(obj.material)
            ? obj.material
            : [obj.material]) {
            material.map?.dispose();
            material.dispose();
          }
        }),
      )
      .catch(() => {});
  }
}

export async function renderDetailTile(coords, sites, canvas) {
  const key = [coords.z, coords.x, coords.y, canvas.width].join("/");
  const previous = tileCache.get(key);
  if (previous) {
    tileCache.delete(key);
    tileCache.set(key, previous);
    canvas.getContext("2d").drawImage(previous, 0, 0);
    return;
  }
  const scenes = await Promise.all(sites.map(parcelScene));
  if (!canvas.isConnected) return;
  if (!renderer) {
    renderer = new T.WebGLRenderer({ antialias: true, alpha: false });
    renderer.setPixelRatio(1);
    renderer.setClearColor(0xe3e6dd, 1);
    renderer.toneMapping = T.NoToneMapping;
  }
  renderer.setSize(canvas.width, canvas.height, false);
  const width = WORLD / 2 ** coords.z;
  const centerEast = (coords.x + 0.5) * width - WORLD / 2;
  const centerNorth = WORLD / 2 - (coords.y + 0.5) * width;
  const world = new T.Scene();
  let minY = Infinity,
    maxY = -Infinity;
  for (const item of scenes) {
    item.group.position.set(
      item.anchorEast - centerEast,
      0,
      centerNorth - item.anchorNorth,
    );
    world.add(item.group);
    minY = Math.min(minY, item.minY);
    maxY = Math.max(maxY, item.maxY);
  }
  const camera = new T.OrthographicCamera(
    -width / 2,
    width / 2,
    width / 2,
    -width / 2,
    0.1,
    maxY - minY + 200,
  );
  camera.position.set(0, maxY + 100, 0);
  camera.up.set(0, 0, -1);
  camera.lookAt(0, minY, 0);
  renderer.render(world, camera);
  canvas.getContext("2d").drawImage(renderer.domElement, 0, 0);
  world.clear();
  tileCache.set(key, canvas);
  if (tileCache.size > 64) tileCache.delete(tileCache.keys().next().value);
  trimScenes();
}
