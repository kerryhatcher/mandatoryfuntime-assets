mod appearance;
mod browser;
mod diagnostics;
mod feedback;
mod groups;
mod interiors;
mod mcp;
mod models;
mod navigation;
mod parcels;
mod session;
mod store;
mod surfaces;
mod viewer;
mod watch;
mod wiki;

use anyhow::{Context, Result, ensure};
use clap::Parser;
use mft_assets::{Asset, AssetClient, Options};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Inspect local assets. Run without a target in the checkout to pick a parcel on the map.
#[expect(clippy::struct_excessive_bools, reason = "independent CLI flags")]
#[derive(Parser, Debug, Clone)]
#[command(version)]
struct Args {
    /// Serve saved feedback over loopback HTTP without opening a viewer.
    #[arg(long, exclusive = true)]
    feedback_server: bool,
    /// Copy reports from an older .mft-feedback directory to the XDG store.
    #[arg(long, exclusive = true)]
    import_feedback: Option<PathBuf>,
    /// Import a parcel-index.json or a directory tree of parcel indexes.
    #[arg(long, exclusive = true)]
    import_parcels: Option<PathBuf>,
    /// Search indexed parcels and scene nodes using SQLite FTS5 syntax.
    #[arg(long, exclusive = true)]
    search_parcels: Option<String>,
    /// Loopback MCP port for a window. Defaults to 7880.
    #[arg(long)]
    mcp_port: Option<u16>,
    /// Paths or asset IDs, separated by spaces.
    targets: Vec<String>,
    /// Additional targets, one per line. Paths are relative to the list.
    #[arg(long)]
    list: Option<PathBuf>,
    /// Parcel ID (or local game pack directory). Defaults to the entire scene.
    #[arg(long)]
    parcel: Option<String>,
    /// Directory for local asset IDs. Defaults to target/game, then dist.
    #[arg(long, conflicts_with = "catalog")]
    dir: Option<PathBuf>,
    /// Download named assets using the pinned release catalog.
    #[arg(long, requires = "parcel")]
    catalog: Option<PathBuf>,
    /// Optional appearance directory or separate pinned catalog with signed URLs.
    #[arg(long, conflicts_with = "plain")]
    appearance: Option<PathBuf>,
    /// Hide optional parcel signage and artwork.
    #[arg(long)]
    plain: bool,
    /// Dedicated cache directory for catalog downloads.
    #[arg(long, default_value = "target/preview-cache")]
    cache: PathBuf,
    /// Require cached files for catalog lookups.
    #[arg(long)]
    offline: bool,
    /// Inspect just this named glTF node and its descendants.
    #[arg(long)]
    node: Option<String>,
    /// Load all optional interiors for the selected building or scene.
    #[arg(long)]
    interiors: bool,
    /// Report model bounds and triangle counts without opening a window.
    #[arg(long)]
    check: bool,
}

impl Args {
    fn pick_parcel(&self) -> bool {
        self.targets.is_empty()
            && self.list.is_none()
            && self.parcel.is_none()
            && self.dir.is_none()
            && self.node.is_none()
            && !self.check
            && !self.interiors
    }
}

#[derive(Clone)]
struct Source {
    label: String,
    path: PathBuf,
    _handle: Option<Asset>,
    parcel: Option<String>,
    catalog_exteriors: Vec<String>,
    layout: groups::Layout,
    layers: Vec<interiors::Layer>,
}

fn matches_site(id: &str, meta: &serde_json::Value, parcel: &str) -> bool {
    let (scope, short) = id.rsplit_once('/').unwrap_or(("", id));
    if id == parcel || short == parcel {
        return true;
    }
    meta["parcel_ids"].as_array().is_some_and(|ids| {
        ids.iter()
            .filter_map(serde_json::Value::as_str)
            .any(|alias| parcel == alias || parcel == format!("{scope}/{alias}"))
    })
}

fn local_dir(args: &Args) -> Result<(PathBuf, String)> {
    if let Some(parcel) = &args.parcel
        && Path::new(parcel).is_dir()
    {
        ensure!(
            args.dir.is_none(),
            "choose either a parcel directory or --dir"
        );
        return Ok((parcel.into(), String::new()));
    }
    let game = Path::new("target/game");
    let dist = Path::new("dist");
    let Some(parcel) = &args.parcel else {
        let default = if game.join("scene.json").is_file() {
            game
        } else {
            dist
        };
        return Ok((
            args.dir.clone().unwrap_or_else(|| default.into()),
            String::new(),
        ));
    };
    if let Some(dir) = &args.dir {
        return find_site(dir, parcel)?
            .with_context(|| format!("parcel {parcel} not found in {}", dir.display()));
    }
    default_site(game, dist, parcel)
}

fn default_site(game: &Path, dist: &Path, parcel: &str) -> Result<(PathBuf, String)> {
    if game == Path::new("target/game")
        && let Some(dir) = watch::street_target(Path::new("."), parcel)
            .or_else(|| watch::rail_target(Path::new("."), parcel))
            .or_else(|| watch::region_target(Path::new("."), parcel))
    {
        if !dir.join("scene.json").is_file() {
            watch::build_missing(parcel)?;
        }
        ensure!(
            dir.join("scene.json").is_file(),
            "missing network scene for {parcel}"
        );
        return Ok((dir, String::new()));
    }
    // An independently built site does not require the park at the root.
    for dir in [game, dist] {
        if dir.is_dir()
            && let Some(site) = find_site(dir, parcel)?
        {
            return Ok(site);
        }
    }
    if game == Path::new("target/game")
        && watch::build_missing(parcel)?
        && let Some(site) = find_site(game, parcel)?
    {
        return Ok(site);
    }
    anyhow::bail!(
        "parcel {parcel} not found in {} or {}. Run just export to build local parcels",
        game.display(),
        dist.display()
    )
}

fn find_site(dir: &Path, parcel: &str) -> Result<Option<(PathBuf, String)>> {
    if dir.join("catalog.json").is_file() && !dir.join("manifest.json").is_file() {
        let catalog: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("catalog.json"))?)?;
        let map = catalog["parcels"].as_object().context("missing parcels")?;
        for (id, meta) in map {
            if matches_site(id, meta, parcel) {
                let prefix = meta["file_prefix"].as_str().unwrap_or_default();
                ensure!(
                    prefix
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-'),
                    "invalid file prefix"
                );
                return Ok(Some((dir.to_owned(), prefix.to_string())));
            }
        }
    } else {
        let mut dirs = vec![dir.to_owned()];
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() && entry.path().join("manifest.json").is_file() {
                dirs.push(entry.path());
            }
        }
        for path in dirs {
            let manifest = path.join("manifest.json");
            if !manifest.is_file() {
                continue;
            }
            let meta: serde_json::Value = serde_json::from_slice(&fs::read(manifest)?)?;
            if matches_site(
                meta["id"].as_str().context("missing parcel id")?,
                &meta,
                parcel,
            ) {
                return Ok(Some((path, String::new())));
            }
        }
    }
    Ok(None)
}

fn targets(args: &Args) -> Result<Vec<(String, PathBuf)>> {
    let mut targets: Vec<_> = args
        .targets
        .iter()
        .map(|s| (s.clone(), PathBuf::new()))
        .collect();
    if let Some(list) = &args.list {
        for line in fs::read_to_string(list)?
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            targets.push((
                line.to_owned(),
                list.parent().unwrap_or(Path::new("")).to_owned(),
            ));
        }
        ensure!(!targets.is_empty(), "empty asset list");
    }
    if targets.is_empty() {
        ensure!(args.parcel.is_some(), "provide a model, list or --parcel");
        targets.push(("scene".to_owned(), PathBuf::new()));
    }
    Ok(targets)
}

fn sources(args: &Args, index_root: Option<&Path>) -> Result<Vec<Source>> {
    let targets = targets(args)?;
    if let (Some(file), Some(parcel)) = (&args.catalog, &args.parcel) {
        let opts = Options {
            offline: args.offline,
            ..Options::default()
        };
        let catalog = fs::read(file)?;
        let client = AssetClient::with_options(&catalog, &args.cache, opts)?;
        let rt = tokio::runtime::Runtime::new()?;
        if let Some(root) = index_root {
            parcels::catalog(root, &catalog, &client, &rt)?;
        }
        return targets
            .into_iter()
            .map(|(label, _)| {
                let handle = rt.block_on(client.fetch_runtime(parcel, &label))?;
                let mut source = Source {
                    path: handle.path().into(),
                    catalog_exteriors: client
                        .interiors(parcel, &label)?
                        .iter()
                        .map(|l| l.exterior.clone())
                        .collect(),
                    label,
                    _handle: Some(handle),
                    parcel: Some(parcel.clone()),
                    layout: groups::Layout::default(),
                    layers: vec![],
                };
                groups::prepare(&mut source, args.node.as_deref(), Some((&client, &rt)))?;
                Ok(source)
            })
            .collect();
    }
    let (dir, prefix) = local_dir(args)?;
    targets
        .into_iter()
        .map(|(name, base)| {
            let explicit = base.join(&name);
            let path = if explicit.is_file() || explicit.extension().is_some() {
                explicit
            } else {
                let ext = if matches!(name.as_str(), "scene" | "intersection") {
                    "json"
                } else {
                    "glb"
                };
                dir.join(format!("{prefix}{name}.{ext}"))
            };
            ensure!(
                path.is_file(),
                "{} is missing. Build the local pack with just export or pass a GLB path",
                path.display()
            );
            let mut source = Source {
                label: path
                    .file_stem()
                    .context("missing filename")?
                    .to_string_lossy()
                    .into_owned(),
                path,
                _handle: None,
                parcel: None,
                catalog_exteriors: vec![],
                layout: groups::Layout::default(),
                layers: vec![],
            };
            groups::prepare(&mut source, args.node.as_deref(), None)?;
            Ok(source)
        })
        .collect()
}

static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn stopping() -> bool {
    STOP.load(std::sync::atomic::Ordering::Relaxed)
}
fn shutdown() {
    STOP.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn main() -> Result<()> {
    let args = Args::parse();
    appearance::init(args.appearance.as_deref(), args.plain, args.offline)?;
    session::init();
    if let Some(path) = args.import_parcels {
        let count = parcels::import(&store::root()?, &path)?;
        println!("Imported {count} parcels");
        return Ok(());
    }
    if let Some(query) = args.search_parcels {
        let root = store::root()?;
        parcels::initialize(&root)?;
        parcels::local(&root);
        println!(
            "{}",
            serde_json::to_string_pretty(&parcels::search(&root, &query)?)?
        );
        return Ok(());
    }
    if let Some(legacy) = args.import_feedback {
        let root = store::root()?;
        let count = store::import(&root, &legacy)?;
        println!("Imported {count} reports into {}", root.display());
        return Ok(());
    }
    let data = if args.check {
        None
    } else {
        ctrlc::set_handler(shutdown)?;
        let root = store::root()?;
        store::initialize(&root)?;
        parcels::initialize(&root)?;
        if args.feedback_server || args.catalog.is_some() {
            parcels::local(&root);
        }
        if args.feedback_server {
            mcp::start(root, 7880, None)?
                .join()
                .map_err(|_| anyhow::anyhow!("MCP server stopped unexpectedly"))??;
            return Ok(());
        }
        Some(root)
    };
    let picking = args.pick_parcel();
    let mut files = if picking {
        vec![]
    } else {
        sources(&args, data.as_deref())?
    };
    if args.interiors {
        interiors::enable(&mut files, &args, args.node.as_deref())?;
    }
    let items = if picking {
        vec![]
    } else {
        models::load(&files, args.node.as_deref())?
    };
    for item in &items {
        let s = item.bounds.size();
        println!(
            "{}  {:.2} × {:.2} × {:.2} m  {} triangles",
            item.label, s.x, s.y, s.z, item.count
        );
    }
    let Some(root) = data else {
        return Ok(());
    };
    if args.catalog.is_none() {
        let indexes: std::collections::BTreeSet<_> = files
            .iter()
            .filter_map(|file| file.path.parent())
            .map(|dir| dir.join(parcels::FILE))
            .filter(|path| path.is_file())
            .collect();
        for path in indexes {
            parcels::try_import(&root, &path);
        }
        // Prefer edited checkout articles over previously exported copies.
        parcels::local(&root);
    }
    let (sender, commands) = std::sync::mpsc::sync_channel(16);
    let port = args.mcp_port.unwrap_or(7880);
    if let Err(err) = mcp::start(root, port, Some(sender)) {
        log::warn!(
            "Could not start preview MCP on port {port} ({err}). Feedback will still save locally."
        );
    }
    let context = serde_json::json!({
        "parcel":args.parcel,"node":args.node,
        "assets":files.iter().map(|file|serde_json::json!({"id":file.label,"path":file.path})).collect::<Vec<_>>(),
        "version":env!("CARGO_PKG_VERSION"),
    });
    if picking {
        log::info!("Opening parcel map");
    } else {
        log::info!("Opening preview for {}", context["assets"]);
    }
    viewer::run(items, files, args, context, commands)
}

#[cfg(test)]
mod site_tests {
    use super::*;

    #[test]
    fn map_only_starts_for_interactive_untargeted_preview() {
        assert!(Args::parse_from(["preview"]).pick_parcel());
        assert!(Args::parse_from(["preview", "--mcp-port", "7891"]).pick_parcel());
        for input in [
            "--check",
            "--parcel poplar",
            "file.glb",
            "--list paths",
            "--dir dist",
            "--node bridge",
        ] {
            assert!(
                !Args::parse_from(std::iter::once("preview").chain(input.split_whitespace()))
                    .pick_parcel()
            );
        }
    }

    #[test]
    fn independent_parcel_without_root_scene() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let game = tmp.path().join("game");
        let dist = tmp.path().join("dist");
        let church = game.join("Q074-0171");
        fs::create_dir_all(&church)?;
        fs::write(
            church.join("manifest.json"),
            r#"{"id":"us/ga/bibb/Q074-0171"}"#,
        )?;
        assert_eq!(default_site(&game, &dist, "Q074-0171")?.0, church);
        fs::create_dir(&dist)?;
        fs::write(dist.join("manifest.json"), r#"{"id":"us/ga/bibb/other"}"#)?;
        assert_eq!(default_site(&game, &dist, "other")?.0, dist);
        Ok(())
    }
}
