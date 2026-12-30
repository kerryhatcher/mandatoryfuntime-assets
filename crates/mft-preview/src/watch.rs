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

// Never execute a recipe from an imported pack. Only rebuild this checkout's export.
fn checkout(files: &[Source]) -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .ok()?;
    let game = root.join("target/game");
    (root.join("tools/export.py").is_file()
        && files.iter().any(|f| {
            f.path
                .canonicalize()
                .is_ok_and(|p| p.parent() == Some(&game))
        }))
    .then_some(root)
}

fn inputs(root: Option<&Path>) -> Stamps {
    let mut stamps = Stamps::new();
    if let Some(root) = root {
        for path in [
            "parcels",
            "tools/export.py",
            "tools/park.py",
            "tools/objects.py",
            "tools/geometry/src",
            "tools/geometry/Cargo.toml",
            "tools/geometry/Cargo.lock",
        ] {
            collect(&root.join(path), &mut stamps);
        }
    }
    stamps
}

fn export(root: &Path) -> Result<()> {
    let output = Command::new("uv")
        .args([
            "run",
            "--project",
            "tools",
            "--locked",
            "python",
            "tools/export.py",
        ])
        .current_dir(root)
        .output()?;
    ensure!(
        output.status.success(),
        "Export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    parcels::import(
        &store::root()?,
        &root.join("target/game").join(parcels::FILE),
    )?;
    Ok(())
}

pub enum Update {
    Building,
    Ready(Vec<Item>, Option<serde_json::Value>),
    Failed(anyhow::Error),
}

struct Active {
    files: Vec<Source>,
    node: Option<String>,
    root: Option<PathBuf>,
    sources: Stamps,
    models: Stamps,
}

impl Active {
    fn new(files: Vec<Source>, node: Option<String>) -> Self {
        let root = checkout(&files);
        let sources = inputs(root.as_deref());
        let mut active = Self {
            files,
            node,
            root,
            sources,
            models: Stamps::new(),
        };
        active.models = active.stamps();
        active
    }

    fn stamps(&self) -> Stamps {
        self.files
            .iter()
            .map(|f| {
                (
                    f.path.clone(),
                    f.path.metadata().and_then(|m| m.modified()).ok(),
                )
            })
            .collect()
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
        let current = inputs(self.root.as_deref());
        let changed = current != self.sources;
        if changed && let Some(root) = &self.root {
            thread::sleep(Duration::from_millis(250));
            self.sources = inputs(Some(root));
            tx.send(Update::Building).ok();
            export(root)?;
        }
        let stamps = self.stamps();
        if !changed && !force && stamps == self.models {
            return Ok(None);
        }
        self.models = stamps;
        Ok(Some(Update::Ready(
            models::load(&self.files, self.node.as_deref())?,
            None,
        )))
    }
}

pub fn start(
    files: Vec<Source>,
    args: Args,
) -> (mpsc::Sender<Option<Selection>>, mpsc::Receiver<Update>) {
    let (reload, signals) = mpsc::channel();
    let (updates, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut active = Active::new(files, args.node.clone());
        loop {
            let result = match signals.recv_timeout(Duration::from_millis(400)) {
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(Some(selection)) => active.select(&selection, &args).map(Some),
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
    fn detects_source_additions_and_removals_but_ignores_outputs() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let dir = root.join("parcels/example/geometry");
        fs::create_dir_all(&dir)?;
        let before = inputs(Some(root));
        fs::create_dir_all(root.join("target/game"))?;
        fs::write(root.join("target/game/scene.glb"), [])?;
        assert_eq!(inputs(Some(root)), before);
        let recipe = dir.join("trees.rs");
        fs::write(&recipe, "fn tree() {}")?;
        assert_ne!(inputs(Some(root)), before);
        fs::remove_file(recipe)?;
        assert_eq!(inputs(Some(root)), before);
        Ok(())
    }
}
