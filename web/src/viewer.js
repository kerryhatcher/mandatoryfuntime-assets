import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
// Resolve only catalog URLs supplied by the static page. Members carry
// row-major transforms relative to the containing group.
export async function loadGroup(url, resources, btn = null) {
  const scene = new T.Group();
  const pending = [];
  async function collect(url, parent, expected) {
    const response = await fetch(url);
    if (!response.ok) throw new Error("Missing group");
    const group = await response.json();
    if (group.schema !== "mft-group/1" || (expected && group.kind !== expected))
      throw new Error("Invalid group");
    for (const member of group.members) {
      const source = resources[member.parcel + "/" + member.asset];
      if (!source) throw new Error("Missing member");
      const matrix = parent
        .clone()
        .multiply(new T.Matrix4().set(...member.matrix.flat()));
      if (group.kind === "intersection") {
        await collect(source, matrix, "parcel");
      } else {
        pending.push({ source, matrix, name: member.node });
      }
    }
  }
  await collect(url, new T.Matrix4());
  const total = pending.length;
  let done = 0;
  const materials = new Map();
  async function worker() {
    const loader = new GLTFLoader();
    while (pending.length) {
      const { source, matrix, name } = pending.shift();
      const { scene: part } = await loader.loadAsync(source);
      part.name = name;
      part.applyMatrix4(matrix);
      // Identical MFT recipes share one GPU material across standalone files.
      part.traverse((obj) => {
        const mat = obj.material;
        if (!mat?.userData?.mft) return;
        if (materials.has(mat.name)) obj.material = materials.get(mat.name);
        else materials.set(mat.name, mat);
      });
      scene.add(part);
      done++;
      if (btn) btn.textContent = "Loading " + done + " / " + total;
    }
  }
  // Three shares in-flight image decodes by resolved URL across GLTFLoader instances.
  const previous = T.Cache.enabled;
  T.Cache.enabled = true;
  try {
    await Promise.all(Array.from({ length: Math.min(total, 4) }, worker));
  } finally {
    if (!previous) {
      T.Cache.clear();
      T.Cache.enabled = false;
    }
  }
  return scene;
}

export async function show(panel, btn) {
  const scene = panel.dataset.resources
    ? await loadGroup(
        panel.dataset.model,
        JSON.parse(panel.dataset.resources),
        btn,
      )
    : (
        await new GLTFLoader().loadAsync(panel.dataset.model, (e) => {
          if (e.total)
            btn.textContent =
              "Loading " + Math.round((100 * e.loaded) / e.total) + "%";
        })
      ).scene;
  const world = new T.Scene();
  world.add(scene);
  const renderer = new T.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  const box = new T.Box3().setFromObject(scene);
  const sphere = box.getBoundingSphere(new T.Sphere());
  const r = sphere.radius;
  const camera = new T.PerspectiveCamera(42, 1, r / 1000, r * 100);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.target.copy(sphere.center);
  controls.minDistance = r / 100;
  controls.maxDistance = r * 25;
  const reset = () => {
    camera.position
      .set(-0.85, 0.78, 1)
      .normalize()
      .multiplyScalar((2.85 * r) / Math.min(camera.aspect, 1))
      .add(sphere.center);
    controls.target.copy(sphere.center);
    controls.update();
  };
  const sun = new T.DirectionalLight(0xfff5da, 2.4);
  sun.position.set(-3, 6, 4);
  world.add(sun, new T.HemisphereLight(0xffffff, 0xbfd4de, 1.95));
  panel.replaceChildren(renderer.domElement, btn);
  btn.textContent = "Reset view";
  btn.disabled = false;
  btn.onclick = reset;
  const draw = () => renderer.render(world, camera);
  for (const row of document.querySelectorAll("[data-layer]")) {
    const layer = JSON.parse(row.dataset.layer);
    const shell = scene.getObjectByName(layer.exterior) ?? scene;
    const toggle = row.querySelector("button");
    const hide = row.querySelector("input");
    const status = row.querySelector("small");
    let inside;
    toggle.disabled = false;
    status.hidden = true;
    hide.onchange = () => {
      shell.visible = !hide.checked;
      draw();
    };
    toggle.onclick = async () => {
      toggle.disabled = true;
      status.hidden = true;
      try {
        if (!inside) {
          toggle.textContent = "Loading…";
          inside = (await new GLTFLoader().loadAsync(layer.url)).scene;
          inside.position.fromArray(layer.translation_m);
          inside.visible = false;
          world.add(inside);
        }
        inside.visible = !inside.visible;
        if (!inside.visible) {
          hide.checked = false;
          shell.visible = true;
        }
        hide.parentElement.hidden = !inside.visible;
        toggle.setAttribute("aria-pressed", String(inside.visible));
        toggle.textContent = inside.visible ? "Hide interior" : "Show interior";
        draw();
      } catch {
        status.hidden = false;
        status.textContent = "Interior unavailable. Try again.";
        toggle.textContent = "Show interior";
      } finally {
        toggle.disabled = false;
      }
    };
  }
  controls.addEventListener("change", draw);
  const resize = () => {
    camera.aspect = panel.clientWidth / panel.clientHeight;
    camera.updateProjectionMatrix();
    renderer.setSize(panel.clientWidth, panel.clientHeight);
    draw();
  };
  resize();
  reset();
  draw();
  new ResizeObserver(resize).observe(panel);
  document.querySelector("#hint").textContent =
    "Drag to orbit · Scroll to zoom · Right-drag to pan · Static PBR preview";
}
