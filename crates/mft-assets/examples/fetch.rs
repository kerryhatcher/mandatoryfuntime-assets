//! Fetch one file from a release catalog. Use --offline for a cache-only lookup.
use mft_assets::{AssetClient, Options};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [catalog, cache, parcel, id, flags @ ..] = args.as_slice() else {
        return Err("usage: fetch CATALOG CACHE PARCEL ASSET [--offline]".into());
    };
    let options = Options {
        offline: flags.iter().any(|s| s == "--offline"),
        ..Options::default()
    };
    let client = AssetClient::with_options(&std::fs::read(catalog)?, cache, options)?;
    let file = client.fetch(parcel, id).await?;
    println!("{}", file.path().display());
    Ok(())
}
