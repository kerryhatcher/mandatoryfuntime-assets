//! Serialize model selection, source exports and GLB reloads off the render thread.
use crate::{
    Args, Source,
    browser::Selection,
    models::{self, Item},
    parcels, store,
};
use anyhow::{Result, ensure};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    thread,
    time::{Duration, SystemTime},
};

type Stamps = BTreeMap<PathBuf, Option<SystemTime>>;

fn collect(path: &Path, stamps: &mut Stamps) {
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|t| !t.is_symlink()) {
                    collect(&entry.path(), stamps);
                }
            }
        }
    } else {
        stamps.insert(
            path.to_owned(),
            path.metadata().and_then(|m| m.modified()).ok(),
        );
    }
}

// Run only the exporters shipped with this checkout. An imported manifest
// must never be able to select a script, recipe path or command-line option.
#[derive(Default)]
struct Checkout {
    root: PathBuf,
    park: bool,
    roads: bool,
    streets: std::collections::BTreeSet<String>,
    regions: std::collections::BTreeSet<String>,
    railroads: std::collections::BTreeSet<String>,
    exteriors: std::collections::BTreeSet<String>,
}

impl Checkout {
    fn local() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .ok()?;
        Some(Self {
            root,
            ..Self::default()
        })
    }

    fn detect(files: &[Source]) -> Option<Self> {
        let mut checkout = Self::local()?;
        for file in files {
            checkout.include(&file.path);
        }
        (checkout.park
            || checkout.roads
            || !checkout.streets.is_empty()
            || !checkout.railroads.is_empty()
            || !checkout.regions.is_empty()
            || !checkout.exteriors.is_empty())
        .then_some(checkout)
    }

    fn include(&mut self, path: &Path) {
        let Ok(path) = path.canonicalize() else {
            return;
        };
        let Some(dir) = path.parent() else { return };
        let game = self.root.join("target/game");
        if let Some(id) = dir.file_name().and_then(|s| s.to_str())
            && region_target(&self.root, id).as_deref() == Some(dir)
        {
            self.regions.insert(id.into());
            return;
        }
        if let Ok(relative) = dir.strip_prefix(game.join("railroads"))
            && let Some(group) = relative.iter().next().and_then(|v| v.to_str())
            && rail_target(&self.root, group).is_some()
        {
            let id = dir.file_name().and_then(|s| s.to_str()).unwrap_or(group);
            let target = if rail_target(&self.root, id).as_deref() == Some(dir) {
                id
            } else {
                group
            };
            self.railroads.insert(target.to_owned());
            return;
        }
        if let Ok(relative) = dir.strip_prefix(game.join("roads"))
            && let Some(tile) = relative.iter().next().and_then(|v| v.to_str())
            && street_target(&self.root, tile).is_some()
        {
            self.streets.insert(tile.to_owned());
            return;
        }
        if dir.starts_with(game.join("poplar")) && self.root.join("tools/roads/export.py").is_file()
        {
            self.roads = true;
            return;
        }
        if dir == game {
            self.park = self.root.join("tools/export.py").is_file();
            return;
        }
        if dir.parent() != Some(&game) {
            return;
        }
        let Some(id) = dir.file_name().and_then(|s| s.to_str()) else {
            return;
        };
        self.include_parcel(id);
    }

    fn include_parcel(&mut self, id: &str) {
        if matches!(id, "Q073-0648" | "Q073-0248" | "Q073-0606") {
            self.park = self.root.join("tools/export.py").is_file();
        } else {
            self.include_exterior(id);
        }
    }

    fn include_exterior(&mut self, id: &str) {
        let pack = self.root.join("parcels/us/ga/bibb").join(id);
        if !id.starts_with('-')
            && self.root.join("tools/exteriors/export.py").is_file()
            && pack.join("geometry/mod.rs").is_file()
            && fs::read(pack.join("manifest.json"))
                .ok()
                .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
                .is_some_and(|meta| meta["module"].is_string())
        {
            self.exteriors.insert(id.into());
        }
    }

    fn inputs(&self) -> Stamps {
        let mut stamps = Stamps::new();
        let mut watch = |path: &str| collect(&self.root.join(path), &mut stamps);
        watch("shared");
        watch("tools/terrain.py");
        watch("tools/observations.py");
        watch("tools/site_boundary.py");
        if self.park {
            for path in [
                "parcels",
                "tools/export.py",
                "tools/park.py",
                "tools/shared.py",
                "tools/objects.py",
                "tools/materials.py",
                "surfaces",
                "tools/geometry/src",
                "tools/geometry/Cargo.toml",
                "tools/geometry/Cargo.lock",
            ] {
                watch(path);
            }
        }
        if self.roads || !self.streets.is_empty() {
            for path in [
                "roads",
                "intersections",
                "tools/roads/export.py",
                "tools/roads/network.py",
            ] {
                watch(path);
            }
        }
        if !self.railroads.is_empty() {
            watch("railroads");
            watch("tools/railroads/export.py");
            watch("tools/railroads/import_terminal.py");
            watch("parcels/us/ga/bibb/R073-0399");
            watch("parcels/us/ga/bibb/site-macon-bus-station");
        }
        if !self.regions.is_empty() {
            for path in ["buildings", "landcover", "tools/region"] {
                watch(path);
            }
        }
        if self.roads
            || !self.regions.is_empty()
            || !self.streets.is_empty()
            || !self.railroads.is_empty()
            || !self.exteriors.is_empty()
        {
            for path in [
                "tools/exteriors/export.py",
                "tools/exteriors/topography.py",
                "tools/exteriors/boundaries.geojson",
                "tools/exteriors/rust/Cargo.toml",
                "tools/exteriors/rust/Cargo.lock",
                "tools/exteriors/rust/build.rs",
                "tools/exteriors/rust/src",
                "tools/exteriors/rust/data",
            ] {
                watch(path);
            }
            if !self.park {
                for id in &self.exteriors {
                    watch(&format!("parcels/us/ga/bibb/{id}"));
                }
            }
        }
        stamps
    }

    fn export(&self) -> Result<()> {
        let run = |script: &str, packs: &[&str]| -> Result<()> {
            let output = Command::new("uv")
                .args(["run", "--project", "tools", "--locked", "python", script])
                .args(packs)
                .current_dir(&self.root)
                .output()?;
            ensure!(
                output.status.success(),
                "Export failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            Ok(())
        };
        if self.park {
            run("tools/export.py", &[])?;
        }
        if self.roads {
            run("tools/roads/export.py", &["poplar"])?;
        }
        if !self.streets.is_empty() {
            let ids: Vec<_> = self.streets.iter().map(String::as_str).collect();
            run("tools/roads/export.py", &ids)?;
        }
        if !self.railroads.is_empty() {
            let ids: Vec<_> = self.railroads.iter().map(String::as_str).collect();
            run("tools/railroads/export.py", &ids)?;
        }
        for id in &self.regions {
            run("tools/region/export.py", &[id.as_str()])?;
        }
        if !self.exteriors.is_empty() {
            let ids: Vec<_> = self.exteriors.iter().map(String::as_str).collect();
            run("tools/exteriors/export.py", &ids)?;
        }
        if self.park || !self.exteriors.is_empty() {
            parcels::import(&store::root()?, &self.root.join("target/game"))?;
        }
        Ok(())
    }
}

/// Only resolve local section IDs and tile names backed by checked-in recipes.
pub fn street_target(root: &Path, id: &str) -> Option<PathBuf> {
    if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return None;
    }
    if id.starts_with("streets-x") {
        let (x, z) = id.strip_prefix("streets-x")?.split_once("-z")?;
        x.parse::<i32>().ok()?;
        z.parse::<i32>().ok()?;
        return ["roads", "intersections"]
            .iter()
            .any(|kind| {
                root.join(format!("{kind}/us/ga/bibb/network/{id}.jsonl"))
                    .is_file()
            })
            .then(|| root.join("target/game/roads").join(id));
    }
    let (kind, key) = id.split_once('-')?;
    if !matches!(kind, "road" | "intersection") {
        return None;
    }
    let data = fs::read(root.join("roads/us/ga/bibb/network.json")).ok()?;
    let index: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let tile = index["assets"][id]["tile"].as_str()?;
    tile.starts_with("streets-x").then_some(())?;
    Some(street_target(root, tile)?.join(key))
}

/// Restrict automatic railroad exports to the reviewed corridor and its checked-in sections.
pub fn rail_target(root: &Path, id: &str) -> Option<PathBuf> {
    if !(id.starts_with("rail-")
        || id.starts_with("rails-x")
        || matches!(id, "terminal-station" | "terminal-station-site"))
        || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || !root.join("tools/railroads/export.py").is_file()
    {
        return None;
    }
    let base = root.join("railroads/us/ga/bibb");
    let dest = root.join("target/game/railroads");
    let data = fs::read(base.join("network.json")).ok()?;
    let index: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let assets = index["assets"].as_object()?;
    if matches!(id, "terminal-station" | "terminal-station-site") {
        return Some(dest.join(id));
    }
    if id.starts_with("rails-x") {
        return (assets.values().any(|m| m["tile"] == id)
            && base.join(format!("network/{id}.jsonl")).is_file())
        .then(|| dest.join(id));
    }
    assets
        .contains_key(id)
        .then(|| dest.join("terminal-station").join(id))
}

/// Only checked-in tiles and exact regional feature keys may invoke the exporter.
pub fn region_target(root: &Path, id: &str) -> Option<PathBuf> {
    if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || !root.join("tools/region/export.py").is_file()
    {
        return None;
    }
    let game = root.join("target/game");
    if id == "region-downtown" {
        return Some(game.join(id));
    }
    let (prefix, key) = id.split_once('-')?;
    let layer = match prefix {
        "buildings" | "landcover" => prefix,
        "cover" | "building" if key.len() == 16 && key.bytes().all(|c| c.is_ascii_hexdigit()) => {
            let group = if prefix == "cover" {
                "landcover"
            } else {
                "buildings"
            };
            return Some(game.join(group).join(id));
        }
        _ => return None,
    };
    let index = root.join(layer).join("us/ga/bibb/index.json");
    let data: serde_json::Value = serde_json::from_slice(&fs::read(index).ok()?).ok()?;
    let active = data["tiles"][id]["active"].as_u64()?;
    (layer == "landcover" || active > 0).then(|| game.join(layer).join(id))
}

/// On first preview, build a missing parcel or street corridor only in the source checkout.
/// Resolve aliases against local manifests before passing the directory name to uv.
pub fn build_missing(parcel: &str) -> Result<bool> {
    let Some(mut checkout) = Checkout::local() else {
        return Ok(false);
    };
    if std::env::current_dir()? != checkout.root {
        return Ok(false);
    }
    if region_target(&checkout.root, parcel).is_some() {
        checkout.regions.insert(parcel.to_owned());
        checkout.export()?;
        return Ok(true);
    }
    if rail_target(&checkout.root, parcel).is_some() {
        checkout.railroads.insert(parcel.to_owned());
        checkout.export()?;
        return Ok(true);
    }
    if street_target(&checkout.root, parcel).is_some() {
        checkout.streets.insert(parcel.to_owned());
        checkout.export()?;
        return Ok(true);
    }
    if matches!(parcel, "poplar" | "us/ga/bibb/poplar")
        && checkout.root.join("tools/roads/export.py").is_file()
    {
        checkout.roads = true;
        checkout.export()?;
        return Ok(true);
    }
    let packs = checkout.root.join("parcels/us/ga/bibb");
    if packs.is_dir()
        && let Some((pack, _)) = crate::find_site(&packs, parcel)?
        && let Some(id) = pack.file_name().and_then(|name| name.to_str())
    {
        checkout.include_parcel(id);
        if checkout.park || !checkout.exteriors.is_empty() {
            checkout.export()?;
            return Ok(true);
        }
    }
    Ok(false)
}

pub enum Request {
    Reload,
    Interiors,
    Select(Selection),
}

pub enum Update {
    Building,
    Ready(Vec<Item>, Option<serde_json::Value>),
    Failed(anyhow::Error),
}

struct Active {
    files: Vec<Source>,
    node: Option<String>,
    checkout: Option<Checkout>,
    sources: Stamps,
    models: Stamps,
}

impl Active {
    fn new(files: Vec<Source>, node: Option<String>) -> Self {
        let checkout = Checkout::detect(&files);
        let sources = checkout.as_ref().map(Checkout::inputs).unwrap_or_default();
        let mut active = Self {
            files,
            node,
            checkout,
            sources,
            models: Stamps::new(),
        };
        active.models = active.stamps();
        active
    }

    fn stamps(&self) -> Stamps {
        self.files
            .iter()
            .flat_map(|f| {
                std::iter::once(&f.path)
                    .chain(f.layers.iter().map(|l| &l.path))
                    .chain(f.layout.manifests.iter())
                    .chain(f.layout.parts.iter().map(|p| &p.path))
            })
            .map(|path| {
                (
                    path.clone(),
                    path.metadata().and_then(|m| m.modified()).ok(),
                )
            })
            .collect()
    }

    fn toggle(&mut self, args: &Args) -> Result<Update> {
        let mut files = self.files.clone();
        if files.iter().any(|file| !file.layers.is_empty()) {
            for file in &mut files {
                file.layers.clear();
            }
        } else {
            crate::interiors::enable(&mut files, args, self.node.as_deref())?;
        }
        let items = models::load(&files, self.node.as_deref())?;
        self.files = files;
        self.models = self.stamps();
        Ok(Update::Ready(items, None))
    }

    fn select(&mut self, selection: &Selection, args: &Args) -> Result<Update> {
        let (file, node) = selection.resolve(args)?;
        let next = Self::new(vec![file], node);
        let items = models::load(&next.files, next.node.as_deref())?;
        let file = &next.files[0];
        let context = serde_json::json!({"parcel":selection.parcel,
            "node":(selection.node!="scene").then_some(&selection.node),
            "assets":[{"id":file.label,"path":file.path}],"version":env!("CARGO_PKG_VERSION")});
        *self = next;
        Ok(Update::Ready(items, Some(context)))
    }

    fn tick(&mut self, force: bool, tx: &mpsc::Sender<Update>) -> Result<Option<Update>> {
        let current = self
            .checkout
            .as_ref()
            .map(Checkout::inputs)
            .unwrap_or_default();
        let changed = current != self.sources;
        if changed && let Some(checkout) = &self.checkout {
            thread::sleep(Duration::from_millis(250));
            self.sources = checkout.inputs();
            tx.send(Update::Building).ok();
            checkout.export()?;
        }
        let stamps = self.stamps();
        if !changed && !force && stamps == self.models {
            return Ok(None);
        }
        let mut files = self.files.clone();
        for file in &mut files {
            if file.parcel.is_none() {
                crate::groups::prepare(file, self.node.as_deref(), None)?;
            }
        }
        let items = models::load(&files, self.node.as_deref())?;
        self.files = files;
        self.models = self.stamps();
        Ok(Some(Update::Ready(items, None)))
    }
}

pub fn start(files: Vec<Source>, args: Args) -> (mpsc::Sender<Request>, mpsc::Receiver<Update>) {
    let (reload, signals) = mpsc::channel();
    let (updates, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut active = Active::new(files, args.node.clone());
        loop {
            let result = match signals.recv_timeout(Duration::from_millis(400)) {
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(Request::Interiors) => active.toggle(&args).map(Some),
                Ok(Request::Select(selection)) => active.select(&selection, &args).map(Some),
                request => active.tick(request.is_ok(), &updates),
            };
            let update = match result {
                Ok(None) => continue,
                Ok(Some(update)) => update,
                Err(error) => Update::Failed(error),
            };
            if updates.send(update).is_err() {
                break;
            }
        }
    });
    (reload, receive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires just export"]
    fn map_selection_loads_exported_scenes_and_replaces_watcher() -> Result<()> {
        use clap::Parser;
        let mut args = Args::parse_from(["preview"]);
        args.dir = Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/game"));
        let mut active = Active::new(vec![], None);
        for id in ["us/ga/bibb/Q073-0485", "us/ga/bibb/Q073-0248"] {
            let update = active.select(&Selection::checkout_scene(id), &args)?;
            let Update::Ready(items, Some(context)) = update else {
                anyhow::bail!("expected a framed scene");
            };
            assert_eq!(context["parcel"], id);
            assert_eq!(items.len(), 1);
            assert!(items[0].count > 0);
            assert!(active.node.is_none() && active.checkout.is_some());
            assert_eq!(active.files[0].label, "scene");
            assert!(active.files[0].layers.is_empty());
        }
        Ok(())
    }

    #[test]
    fn detects_source_additions_and_removals_but_ignores_outputs() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let dir = root.join("parcels/example/geometry");
        let shared = root.join("shared/vegetation");
        fs::create_dir_all(&dir)?;
        fs::create_dir_all(&shared)?;
        let checkout = Checkout {
            root: root.into(),
            park: true,
            ..Checkout::default()
        };
        let before = checkout.inputs();
        fs::create_dir_all(root.join("target/game"))?;
        fs::write(root.join("target/game/scene.json"), [])?;
        assert_eq!(checkout.inputs(), before);
        for recipe in [dir.join("planting.rs"), shared.join("trees.rs")] {
            fs::write(&recipe, "fn tree() {}")?;
            assert_ne!(checkout.inputs(), before);
            fs::remove_file(recipe)?;
            assert_eq!(checkout.inputs(), before);
        }
        Ok(())
    }

    #[test]
    fn first_preview_of_any_park_site_uses_the_intersection_exporter() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for id in ["Q073-0648", "Q073-0248", "Q073-0257", "Q073-0606"] {
            let (path, _) = crate::find_site(&root.join("parcels/us/ga/bibb"), id)?.unwrap();
            let mut checkout = Checkout {
                root: root.clone(),
                ..Checkout::default()
            };
            checkout.include_parcel(path.file_name().unwrap().to_str().unwrap());
            assert!(checkout.park && checkout.exteriors.is_empty());
        }
        Ok(())
    }

    #[test]
    fn regional_targets_are_scoped_to_the_checkout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (layer, key) in [
            ("buildings", "buildings-x-1-z0"),
            ("landcover", "landcover-x-11-z10"),
        ] {
            assert_eq!(
                region_target(&root, key),
                Some(root.join("target/game").join(layer).join(key))
            );
        }
        for bad in [
            "--all",
            "buildings-x99-z1",
            "landcover-x1-z0/../../bad",
            "building-abc",
        ] {
            assert!(region_target(&root, bad).is_none());
        }
    }

    #[test]
    fn only_reviewed_rail_scenes_enable_local_exports() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let base = root.join("railroads/us/ga/bibb");
        fs::create_dir_all(base.join("network"))?;
        fs::create_dir_all(root.join("tools/railroads"))?;
        fs::write(root.join("tools/railroads/export.py"), [])?;
        fs::write(
            base.join("network.json"),
            r#"{"assets":{"rail-terminal-7":{"tile":"rails-x0-z-1"}}}"#,
        )?;
        fs::write(base.join("network/rails-x0-z-1.jsonl"), [])?;
        let mut checkout = Checkout {
            root: root.clone(),
            ..Checkout::default()
        };
        for id in [
            "terminal-station",
            "terminal-station-site",
            "rails-x0-z-1",
            "rail-terminal-7",
        ] {
            let dir = rail_target(&root, id).unwrap();
            fs::create_dir_all(&dir)?;
            let scene = dir.join("scene.json");
            fs::write(&scene, [])?;
            checkout.include(&scene);
            assert!(checkout.railroads.contains(id));
        }
        assert_eq!(checkout.railroads.len(), 4);
        for bad in [
            "rail-unknown",
            "rails-x0-z9",
            "rail-../abc",
            "--bundle",
            "terminal-station/..",
        ] {
            assert!(rail_target(&root, bad).is_none());
        }
        assert!(checkout.inputs().contains_key(&base.join("network.json")));
        Ok(())
    }

    #[test]
    fn road_scenes_watch_both_kinds_of_recipe_in_the_checkout_only() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let mut checkout = Checkout {
            root: root.clone(),
            ..Checkout::default()
        };
        for relative in [
            "tools/roads/export.py",
            "downloads/poplar/scene.json",
            "target/game/poplar/81061810/scene.json",
            "target/game/poplar/scene.json",
        ] {
            let file = root.join(relative);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, [])?;
        }
        checkout.include(&root.join("downloads/poplar/scene.json"));
        assert!(!checkout.roads);
        for path in [
            "target/game/poplar/81061810/scene.json",
            "target/game/poplar/scene.json",
        ] {
            checkout.roads = false;
            checkout.include(&root.join(path));
            assert!(checkout.roads && !checkout.park && checkout.exteriors.is_empty());
        }
        for folder in ["roads", "intersections"] {
            let before = checkout.inputs();
            fs::create_dir_all(root.join(folder))?;
            fs::write(root.join(folder).join("example.rs"), [])?;
            assert_ne!(checkout.inputs(), before);
        }
        Ok(())
    }

    #[test]
    fn street_preview_only_resolves_indexed_sections_in_local_tiles() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let base = root.join("roads/us/ga/bibb");
        fs::create_dir_all(base.join("network"))?;
        fs::write(
            base.join("network.json"),
            r#"{"assets":{"road-42":{"tile":"streets-x-1-z0"},"road-43":{"tile":"../escape"}}}"#,
        )?;
        assert!(street_target(&root, "road-42").is_none());
        fs::write(base.join("network/streets-x-1-z0.jsonl"), [])?;
        let dir = root.join("target/game/roads/streets-x-1-z0");
        assert_eq!(street_target(&root, "road-42"), Some(dir.join("42")));
        for bad in [
            "road-43",
            "road-44",
            "road-../42",
            "streets-x-1-z0/..",
            "--bundle",
        ] {
            assert!(street_target(&root, bad).is_none());
        }
        fs::create_dir_all(dir.join("42"))?;
        let scene = dir.join("42/scene.json");
        fs::write(&scene, [])?;
        let mut checkout = Checkout {
            root,
            ..Checkout::default()
        };
        checkout.include(&scene);
        assert!(checkout.streets.contains("streets-x-1-z0"));
        assert!(!checkout.roads);
        Ok(())
    }

    #[test]
    fn only_local_exterior_sources_trigger_rebuilds() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let mut checkout = Checkout {
            root: root.clone(),
            ..Checkout::default()
        };
        for relative in [
            "target/game/Q074-0171/scene.json",
            "target/game/Q074-0171/terrain.glb",
            "imports/Q074-0171/scene.json",
            "tools/exteriors/export.py",
            "parcels/us/ga/bibb/Q074-0171/geometry/mod.rs",
        ] {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, [])?;
        }
        fs::write(
            root.join("parcels/us/ga/bibb/Q074-0171/manifest.json"),
            r#"{"module":"church"}"#,
        )?;
        checkout.include(&root.join("imports/Q074-0171/scene.json"));
        assert!(checkout.exteriors.is_empty());
        checkout.include(&root.join("target/game/Q074-0171/scene.json"));
        assert!(!checkout.park);
        assert!(checkout.exteriors.contains("Q074-0171"));
        let before = checkout.inputs();
        fs::write(root.join("target/game/Q074-0171/bench-01.glb"), [])?;
        assert_eq!(checkout.inputs(), before);
        fs::write(
            root.join("parcels/us/ga/bibb/Q074-0171/geometry/tower.rs"),
            [],
        )?;
        assert_ne!(checkout.inputs(), before);
        Ok(())
    }
}
