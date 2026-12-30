mod browser;
mod diagnostics;
mod feedback;
mod mcp;
mod models;
mod navigation;
mod parcels;
mod session;
mod store;
mod viewer;
mod watch;

use anyhow::{Context, Result, ensure};
use clap::Parser;
use mft_assets::{Asset, AssetClient, Options};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Inspect local GLBs, named objects or a whole parcel without launching the game.
#[derive(Parser, Debug, Clone)]
#[command(version, arg_required_else_help = true)]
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
    /// Dedicated cache directory for catalog downloads.
    #[arg(long, default_value = "target/preview-cache")]
    cache: PathBuf,
    /// Require cached files for catalog lookups.
    #[arg(long, requires = "catalog")]
    offline: bool,
    /// Inspect just this named glTF node and its descendants.
    #[arg(long)]
    node: Option<String>,
    /// Report model bounds and triangle counts without opening a window.
    #[arg(long)]
    check: bool,
}

#[derive(Clone)]
struct Source {
    label: String,
    path: PathBuf,
    _handle: Option<Asset>,
}

fn local_dir(args: &Args) -> Result<PathBuf> {
    if let Some(parcel) = &args.parcel
        && Path::new(parcel).is_dir()
    {
        ensure!(
            args.dir.is_none(),
            "choose either a parcel directory or --dir"
        );
        return Ok(parcel.into());
    }
    let dir = args.dir.clone().unwrap_or_else(|| {
        if Path::new("target/game/scene.glb").exists() {
            "target/game".into()
        } else {
            "dist".into()
        }
    });
    if let Some(parcel) = &args.parcel {
        let manifest = dir.join("manifest.json");
        let id = if manifest.exists() {
            let meta: serde_json::Value = serde_json::from_slice(&fs::read(manifest)?)?;
            meta["id"].as_str().context("missing parcel id")?.to_owned()
        } else if dir.join("catalog.json").exists() {
            let meta: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("catalog.json"))?)?;
            let map = meta["parcels"].as_object().context("missing parcels")?;
            ensure!(map.len() == 1, "select the parcel using --catalog");
            map.keys().next().context("empty catalog")?.clone()
        } else {
            anyhow::bail!("unidentified parcel directory. Pass its path directly to --parcel")
        };
        ensure!(
            parcel == &id || id.rsplit('/').next() == Some(parcel),
            "expected parcel {id}, received {parcel}"
        );
    }
    Ok(dir)
}

fn sources(args: &Args, index_root: Option<&Path>) -> Result<Vec<Source>> {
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
    if let (Some(file), Some(parcel)) = (&args.catalog, &args.parcel) {
        let opts = Options {
            offline: args.offline,
            ..Options::default()
        };
        let catalog = fs::read(file)?;
        let client = AssetClient::with_options(&catalog, &args.cache, opts)?;
        let rt = tokio::runtime::Runtime::new()?;
        if let Some(root) = index_root {
            let meta: serde_json::Value = serde_json::from_slice(&catalog)?;
            for key in meta["parcels"]
                .as_object()
                .context("missing parcels")?
                .keys()
            {
                match rt.block_on(client.fetch(key, "parcel-index")) {
                    Ok(asset) => parcels::try_import(root, asset.path()),
                    Err(mft_assets::Error::Missing(_)) => (),
                    Err(err) => log::warn!("Unable to fetch parcel index for {key}: {err}"),
                }
            }
        }
        return targets
            .into_iter()
            .map(|(label, _)| {
                let handle = rt.block_on(client.fetch(parcel, &label))?;
                Ok(Source {
                    path: handle.path().into(),
                    label,
                    _handle: Some(handle),
                })
            })
            .collect();
    }
    let dir = local_dir(args)?;
    targets
        .into_iter()
        .map(|(name, base)| {
            let explicit = base.join(&name);
            let path = if explicit.is_file() || explicit.extension().is_some() {
                explicit
            } else {
                dir.join(format!("{name}.glb"))
            };
            ensure!(
                path.is_file(),
                "{} is missing. Build the local pack with just export or pass a GLB path",
                path.display()
            );
            Ok(Source {
                label: path
                    .file_stem()
                    .context("missing filename")?
                    .to_string_lossy()
                    .into_owned(),
                path,
                _handle: None,
            })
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
    session::init();
    if let Some(path) = args.import_parcels {
        let count = parcels::import(&store::root()?, &path)?;
        println!("Imported {count} parcels");
        return Ok(());
    }
    if let Some(query) = args.search_parcels {
        let root = store::root()?;
        parcels::initialize(&root)?;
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
        parcels::local(&root);
        if args.feedback_server {
            mcp::start(root, 7880, None)?
                .join()
                .map_err(|_| anyhow::anyhow!("MCP server stopped unexpectedly"))??;
            return Ok(());
        }
        Some(root)
    };
    let files = sources(&args, data.as_deref())?;
    let items = models::load(&files, args.node.as_deref())?;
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
    log::info!("Opening preview for {}", context["assets"]);
    viewer::run(items, files, args, context, commands)
}
