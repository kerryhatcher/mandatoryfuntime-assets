//! Async, content-addressed game assets. Use one client per dedicated cache directory.
//! Fetches require a Tokio runtime. Dropping a fetch future cancels the request.
pub mod gameplay;
mod group;
mod protected;
pub use group::{Group, GroupKind, Member};
pub use protected::{AssetSession, Attachment, Fetched, ProtectedAsset};
use reqwest::{Client, Url};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncWriteExt},
    sync::{Mutex, Semaphore},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid catalog: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("invalid asset metadata or configuration")]
    Invalid,
    #[error("asset absent from catalog: {0}")]
    Missing(String),
    #[error("not available offline")]
    Offline,
    #[error("protected asset authorization denied")]
    Denied,
    #[error("asset length or SHA-256 mismatch")]
    Integrity,
    #[error("cache budget exhausted")]
    Capacity,
    #[error("asset I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("asset request: {0}")]
    Http(#[from] reqwest::Error),
}

#[derive(Deserialize)]
struct Catalog {
    schema: u32,
    parcels: HashMap<String, Parcel>,
}
#[derive(Deserialize)]
struct Parcel {
    #[serde(default, rename = "parcel_ids")]
    numbers: Vec<String>,
    version: String,
    bounds: [f64; 4],
    assets: HashMap<String, Entry>,
}
/// Optional building contents. Fetch by parcel and asset only when needed.
/// Apply the translation in the requested model's local Y-up coordinate frame.
#[derive(Clone, Debug, Deserialize)]
pub struct Interior {
    pub parcel: String,
    pub asset: String,
    pub exterior: String,
    pub translation_m: [f32; 3],
}

#[derive(Deserialize)]
struct Dependency {
    parcel: String,
    asset: String,
}
#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    dependencies: Vec<Dependency>,
    runtime: Option<String>,
    #[serde(default)]
    interiors: Vec<Interior>,
    url: String,
    sha256: String,
    bytes: u64,
    format: String,
}
fn valid_size_digest(bytes: u64, digest: &str) -> bool {
    bytes > 0
        && digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl Entry {
    fn name(&self) -> String {
        format!("{}.{}", self.sha256, self.format)
    }
    fn valid(&self) -> bool {
        valid_size_digest(self.bytes, &self.sha256)
            && (1..=12).contains(&self.format.len())
            && self.format.bytes().all(|b| b.is_ascii_alphanumeric())
            && Url::parse(&self.url).is_ok_and(|u| {
                u.scheme() == "https" || (u.scheme() == "http" && u.host_str() == Some("127.0.0.1"))
            })
    }
}

/// Retain this handle until the engine has finished reading the file.
#[derive(Clone, Debug)]
pub struct Asset {
    file: Arc<PathBuf>,
    textures: Vec<Arc<PathBuf>>,
}
impl Asset {
    #[must_use]
    pub fn path(&self) -> &Path {
        self.file.as_path()
    }

    /// Verified sibling images held in the cache for the lifetime of this handle.
    pub fn textures(&self) -> impl Iterator<Item = &Path> {
        self.textures.iter().map(|p| p.as_path())
    }
}

#[derive(Clone)]
pub struct Options {
    pub offline: bool,
    pub cache_bytes: u64,
    pub parallel: usize,
    /// Filenames (digest.extension) to preserve across client restarts.
    pub pinned: HashSet<String>,
    /// Optional directory of preinstalled files named by digest.extension.
    pub bundled: Option<PathBuf>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            offline: false,
            cache_bytes: 1024 * 1024 * 1024,
            parallel: 4,
            pinned: HashSet::new(),
            bundled: None,
        }
    }
}

struct Slot {
    gate: Mutex<()>,
    path: Arc<PathBuf>,
}

pub struct AssetClient {
    catalog: Catalog,
    cache: PathBuf,
    options: Options,
    http: Client,
    slots: HashMap<String, Slot>,
    requests: Semaphore,
    commit: Mutex<()>,
}

impl AssetClient {
    /// Open a trusted, application-pinned JSON catalog without network access.
    /// # Errors
    /// Returns an error for invalid entries or HTTP client initialization failure.
    pub fn open(json: &[u8], cache: impl Into<PathBuf>) -> Result<Self, Error> {
        Self::with_options(json, cache, Options::default())
    }
    /// Configure disk usage, concurrency and offline behavior.
    /// # Errors
    /// Rejects malformed catalogs, unsafe filenames and invalid parallelism.
    pub fn with_options(
        json: &[u8],
        cache: impl Into<PathBuf>,
        options: Options,
    ) -> Result<Self, Error> {
        let catalog: Catalog = serde_json::from_slice(json)?;
        if catalog.schema != 1 || !(1..=128).contains(&options.parallel) {
            return Err(Error::Invalid);
        }
        let cache = cache.into();
        let mut slots = HashMap::new();
        for parcel in catalog.parcels.values() {
            let [w, s, e, n] = parcel.bounds;
            if parcel.version.is_empty()
                || w > e
                || s > n
                || w < -180.
                || e > 180.
                || s < -90.
                || n > 90.
            {
                return Err(Error::Invalid);
            }
            for entry in parcel.assets.values() {
                if !entry.valid() {
                    return Err(Error::Invalid);
                }
                slots.entry(entry.name()).or_insert_with(|| Slot {
                    gate: Mutex::new(()),
                    path: Arc::new(cache.join(entry.name())),
                });
            }
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(120))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() < 8 && attempt.url().scheme() == "https" {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()?;
        Ok(Self {
            catalog,
            cache,
            slots,
            http,
            requests: Semaphore::new(options.parallel),
            options,
            commit: Mutex::new(()),
        })
    }

    fn parcel(&self, parcel: &str) -> Option<(&String, &Parcel)> {
        self.catalog.parcels.get_key_value(parcel).or_else(|| {
            let (scope, number) = parcel.rsplit_once('/')?;
            self.catalog.parcels.iter().find(|(key, site)| {
                key.rsplit_once('/')
                    .is_some_and(|(region, _)| scope == region)
                    && site.numbers.iter().any(|alias| alias == number)
            })
        })
    }

    fn entry(&self, parcel: &str, id: &str) -> Result<&Entry, Error> {
        self.parcel(parcel)
            .and_then(|(_, p)| p.assets.get(id))
            .ok_or_else(|| Error::Missing(format!("{parcel}/{id}")))
    }

    /// Look up one optional file in a separate appearance catalog. Only exact parcel
    /// IDs are eligible. Missing layers allow the caller to use the public member.
    /// # Errors
    /// Returns an error for other asset kinds, mismatched formats or failed downloads.
    pub async fn fetch_appearance(
        &self,
        parcel: &str,
        layer: &str,
    ) -> Result<Option<Asset>, Error> {
        let format = match layer {
            "artwork" | "signage" => "glb",
            "names" => "json",
            _ => return Err(Error::Invalid),
        };
        let Some(entry) = self
            .catalog
            .parcels
            .get(parcel)
            .and_then(|p| p.assets.get(layer))
        else {
            return Ok(None);
        };
        if entry.format != format
            || !entry.dependencies.is_empty()
            || !entry.interiors.is_empty()
            || entry.runtime.is_some()
        {
            return Err(Error::Invalid);
        }
        self.fetch(parcel, layer).await.map(Some)
    }

    /// Discover optional interiors without downloading any files.
    /// Older catalogs and assets without interiors return an empty slice.
    /// # Errors
    /// Returns a lookup error for an unknown parcel or asset.
    pub fn interiors(&self, parcel: &str, id: &str) -> Result<&[Interior], Error> {
        Ok(&self.entry(parcel, id)?.interiors)
    }

    /// Prefer the shared-texture variant when the requested asset has one.
    /// Other asset types and older catalogs use the original file.
    /// # Errors
    /// Same as [`Self::fetch`].
    pub async fn fetch_runtime(&self, parcel: &str, id: &str) -> Result<Asset, Error> {
        let target = self.entry(parcel, id)?.runtime.as_deref().unwrap_or(id);
        self.fetch(parcel, target).await
    }

    /// Fetch one file. Runtime GLBs also pin their shared textures.
    /// Group manifests remain lazy. Cached bytes are verified even when offline.
    /// # Errors
    /// Returns a lookup, network, integrity, capacity or filesystem error.
    pub async fn fetch(&self, parcel: &str, id: &str) -> Result<Asset, Error> {
        self.fetch_with_progress(parcel, id, |_, _| {}).await
    }
    /// Report cumulative bytes received and expected for each download attempt.
    /// # Errors
    /// Same as [`Self::fetch`].
    pub async fn fetch_with_progress(
        &self,
        parcel: &str,
        id: &str,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<Asset, Error> {
        let entry = self.entry(parcel, id)?;
        let mut images = Vec::new();
        if entry.format == "glb" {
            for link in &entry.dependencies {
                let image = self.entry(&link.parcel, &link.asset)?;
                if !matches!(image.format.as_str(), "jpg" | "png") || link.asset != image.sha256 {
                    return Err(Error::Invalid);
                }
                images.push(image);
            }
        }
        // Engines resolve glTF image URIs beside the GLB. Use a complete
        // bundle in place, or stage missing siblings in the writable cache.
        if let Some(dir) = &self.options.bundled {
            let file = dir.join(entry.name());
            if verified(&file, entry).await? {
                let mut textures = Vec::new();
                for image in &images {
                    let path = dir.join(image.name());
                    if !verified(&path, image).await? {
                        break;
                    }
                    textures.push(Arc::new(path));
                }
                if textures.len() == images.len() {
                    return Ok(Asset {
                        file: Arc::new(file),
                        textures,
                    });
                }
            }
        }
        let file = self.cached(entry, &mut progress).await?;
        let mut textures = Vec::new();
        for image in images {
            textures.push(self.cached(image, &mut progress).await?);
        }
        Ok(Asset { file, textures })
    }

    async fn cached(
        &self,
        entry: &Entry,
        progress: &mut impl FnMut(u64, u64),
    ) -> Result<Arc<PathBuf>, Error> {
        let slot = self.slots.get(&entry.name()).ok_or(Error::Invalid)?;
        let _gate = slot.gate.lock().await;
        if verified(&slot.path, entry).await? {
            if let Ok(file) = fs::File::open(slot.path.as_ref()).await {
                let _ = file
                    .into_std()
                    .await
                    .set_modified(std::time::SystemTime::now());
            }
            return Ok(slot.path.clone());
        }
        if let Some(dir) = &self.options.bundled {
            let path = dir.join(entry.name());
            if verified(&path, entry).await? {
                fs::create_dir_all(&self.cache).await?;
                let temp = tempfile::NamedTempFile::new_in(&self.cache)?.into_temp_path();
                fs::copy(path, &temp).await?;
                if !verified(&temp, entry).await? {
                    return Err(Error::Integrity);
                }
                let _commit = self.commit.lock().await;
                self.make_room(entry).await?;
                temp.persist(slot.path.as_ref()).map_err(|e| e.error)?;
                return Ok(slot.path.clone());
            }
        }
        if self.options.offline {
            return Err(Error::Offline);
        }
        if entry.bytes > self.options.cache_bytes {
            return Err(Error::Capacity);
        }
        let _permit = self.requests.acquire().await.map_err(|_| Error::Invalid)?;
        fs::create_dir_all(&self.cache).await?;
        for attempt in 0..=2 {
            match self.download(entry, progress).await {
                Ok(temp) => {
                    let _commit = self.commit.lock().await;
                    self.make_room(entry).await?;
                    temp.persist(slot.path.as_ref()).map_err(|e| e.error)?;
                    return Ok(slot.path.clone());
                }
                Err(Error::Http(e))
                    if attempt < 2
                        && (e.is_connect()
                            || e.is_timeout()
                            || e.is_body()
                            || e.status().is_some_and(|s| s.is_server_error())) =>
                {
                    tokio::time::sleep(Duration::from_millis(200 << attempt)).await;
                }
                Err(e) => return Err(e),
            }
        }
        Err(Error::Invalid)
    }

    /// Prefetch one asset role in every intersecting parcel, in west/south/east/north degrees.
    /// # Errors
    /// Stops at the first failed fetch. Parcels without the requested role are skipped.
    pub async fn prefetch(
        &self,
        [west, south, east, north]: [f64; 4],
        id: &str,
    ) -> Result<Vec<Asset>, Error> {
        let mut assets = Vec::new();
        for (key, parcel) in &self.catalog.parcels {
            let [w, s, e, n] = parcel.bounds;
            if w <= east && e >= west && s <= north && n >= south && parcel.assets.contains_key(id)
            {
                assets.push(self.fetch(key, id).await?);
            }
        }
        Ok(assets)
    }

    async fn download(
        &self,
        entry: &Entry,
        progress: &mut impl FnMut(u64, u64),
    ) -> Result<tempfile::TempPath, Error> {
        let response = self.http.get(&entry.url).send().await?.error_for_status()?;
        let (file, path) = tempfile::NamedTempFile::new_in(&self.cache)?.into_parts();
        let mut file = fs::File::from_std(file);
        receive(response, entry.bytes, &entry.sha256, &mut file, progress).await?;
        file.flush().await?;
        file.sync_all().await?;
        Ok(path)
    }

    // Commits serialize. Never wait for a slot here, as a downloader may hold it.
    async fn make_room(&self, entry: &Entry) -> Result<(), Error> {
        let mut files = fs::read_dir(&self.cache).await?;
        let mut total = entry.bytes;
        let mut old = vec![];
        while let Some(file) = files.next_entry().await? {
            let name = file.file_name().to_string_lossy().into_owned();
            if name == entry.name()
                || !name
                    .split_once('.')
                    .is_some_and(|(h, _)| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
                || !file.file_type().await?.is_file()
            {
                continue;
            }
            let meta = file.metadata().await?;
            total = total.saturating_add(meta.len());
            if !self.options.pinned.contains(&name) {
                old.push((meta.modified()?, name, meta.len()));
            }
        }
        old.sort_unstable();
        for (_, name, len) in old {
            if total <= self.options.cache_bytes {
                break;
            }
            let _guard = if let Some(slot) = self.slots.get(&name) {
                let Ok(lock) = slot.gate.try_lock() else {
                    continue;
                };
                if Arc::strong_count(&slot.path) > 1 {
                    continue;
                }
                Some(lock)
            } else {
                None
            };
            fs::remove_file(self.cache.join(name)).await?;
            total = total.saturating_sub(len);
        }
        if total > self.options.cache_bytes {
            return Err(Error::Capacity);
        }
        Ok(())
    }
}

async fn receive(
    mut response: reqwest::Response,
    bytes: u64,
    digest: &str,
    output: &mut (impl tokio::io::AsyncWrite + Unpin),
    progress: &mut impl FnMut(u64, u64),
) -> Result<(), Error> {
    if !response.status().is_success() || response.content_length().is_some_and(|n| n != bytes) {
        return Err(Error::Integrity);
    }
    let mut hash = Sha256::new();
    let mut size = 0;
    while let Some(chunk) = response.chunk().await? {
        size += chunk.len() as u64;
        if size > bytes {
            return Err(Error::Integrity);
        }
        hash.update(&chunk);
        output.write_all(&chunk).await?;
        progress(size, bytes);
    }
    if size != bytes || format!("{:x}", hash.finalize()) != digest {
        return Err(Error::Integrity);
    }
    Ok(())
}

async fn verified(path: &Path, entry: &Entry) -> Result<bool, Error> {
    let mut file = match fs::File::open(path).await {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        other => other?,
    };
    if file.metadata().await?.len() != entry.bytes {
        return Ok(false);
    }
    let mut hash = Sha256::new();
    let mut buf = vec![0; 65536];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()) == entry.sha256)
}

/// Native Bevy asset sources. Register before adding the engine's asset plugin.
#[cfg(feature = "bevy")]
pub mod bevy {
    use super::{Asset, AssetClient, Error};
    use bevy_asset::{AssetPath, io::AssetSourceBuilder};

    impl AssetClient {
        /// Register each returned pair with `App::register_asset_source`.
        /// # Errors
        /// Fails for an inaccessible cache or missing bundle directory.
        pub fn bevy_sources(&self) -> Result<Vec<(&'static str, AssetSourceBuilder)>, Error> {
            std::fs::create_dir_all(&self.cache)?;
            let mut sources = Vec::new();
            for (name, path) in [
                ("mft", &self.cache),
                (
                    "mft-bundle",
                    self.options.bundled.as_ref().unwrap_or(&self.cache),
                ),
            ] {
                let absolute = path.canonicalize()?;
                sources.push((
                    name,
                    AssetSourceBuilder::platform_default(
                        absolute.to_str().ok_or(Error::Invalid)?,
                        None,
                    ),
                ));
            }
            Ok(sources)
        }
        /// Resolve a fetched asset for `AssetServer::load`.
        /// # Errors
        /// Returns an error if this asset belongs to a different cache or bundle.
        pub fn bevy_path(&self, asset: &Asset) -> Result<AssetPath<'static>, Error> {
            let parent = asset.path().parent().ok_or(Error::Invalid)?;
            let name = if parent == self.cache {
                "mft"
            } else if Some(parent) == self.options.bundled.as_deref() {
                "mft-bundle"
            } else {
                return Err(Error::Invalid);
            };
            Ok(
                AssetPath::from_path_buf(asset.path().file_name().ok_or(Error::Invalid)?.into())
                    .with_source(name),
            )
        }
    }
}
