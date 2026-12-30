use mft_assets::{AssetClient, Error, Options};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

const PARK: &str = "us/ga/bibb/Q073-0648";

fn catalog(url: &str) -> Vec<u8> {
    let entry = |bytes: &[u8]| json!({"url":url,"format":"glb","bytes":bytes.len(),"sha256":format!("{:x}",Sha256::digest(bytes))});
    json!({"schema":1,"parcels":{(PARK):{"version":"0.1.0","bounds":[-83.64,32.83,-83.63,32.84],"assets":{"bridge-01":entry(b"bridge"),"scene":entry(b"scenic")}}}}).to_string().into_bytes()
}

fn server(body: &'static str) -> Vec<u8> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/bridge.glb", listener.local_addr().unwrap());
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0; 4096];
        let n = stream.read(&mut buf).unwrap();
        assert!(buf[..n].starts_with(b"GET /bridge.glb "));
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    catalog(&url)
}

#[tokio::test]
async fn single_get_then_offline_restart() {
    let dir = tempfile::tempdir().unwrap();
    let json = server("bridge");
    let client = AssetClient::open(&json, dir.path()).unwrap();
    let mut progress = 0;
    let (one, two) = tokio::join!(
        client.fetch_with_progress(PARK, "bridge-01", |n, _| progress = n),
        client.fetch(PARK, "bridge-01")
    );
    let handle = one.unwrap();
    assert_eq!(handle.path(), two.unwrap().path());
    assert_eq!(std::fs::read(handle.path()).unwrap(), b"bridge");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    drop(client);
    let client = AssetClient::with_options(
        &json,
        dir.path(),
        Options {
            offline: true,
            ..Options::default()
        },
    )
    .unwrap();
    assert_eq!(
        client
            .prefetch([-84., 32., -83., 33.], "bridge-01")
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        client
            .prefetch([0., 0., 1., 1.], "bridge-01")
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        client.fetch(PARK, "scene").await,
        Err(Error::Offline)
    ));
    assert!(matches!(
        client.fetch(PARK, "absent").await,
        Err(Error::Missing(_))
    ));
    std::fs::write(handle.path(), b"broken").unwrap();
    assert!(matches!(
        client.fetch(PARK, "bridge-01").await,
        Err(Error::Offline)
    ));
}

#[tokio::test]
async fn malformed_response_never_committed() {
    for body in ["bad", "broken", "too many"] {
        let dir = tempfile::tempdir().unwrap();
        let client = AssetClient::open(&server(body), dir.path()).unwrap();
        assert!(matches!(
            client.fetch(PARK, "bridge-01").await,
            Err(Error::Integrity)
        ));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

#[tokio::test]
async fn budget_and_catalog_validation() {
    let dir = tempfile::tempdir().unwrap();
    for bad in [
        vec![],
        vec![0xff],
        catalog("file:///tmp/test"),
        catalog("http://example.org"),
    ] {
        assert!(AssetClient::open(&bad, dir.path()).is_err());
    }
    let client = AssetClient::with_options(
        &catalog("https://example.org"),
        dir.path(),
        Options {
            cache_bytes: 5,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(matches!(
        client.fetch(PARK, "bridge-01").await,
        Err(Error::Capacity)
    ));
}

#[tokio::test]
async fn active_and_pinned_files_survive_eviction() {
    let dir = tempfile::tempdir().unwrap();
    let name = format!("{:x}.glb", Sha256::digest(b"bridge"));
    let path = dir.path().join(&name);
    std::fs::write(&path, b"bridge").unwrap();
    for pinned in [true, false] {
        let mut opts = Options {
            cache_bytes: 6,
            ..Options::default()
        };
        if pinned {
            opts.pinned.insert(name.clone());
        }
        let client = AssetClient::with_options(&server("scenic"), dir.path(), opts).unwrap();
        let handle = client.fetch(PARK, "bridge-01").await.unwrap();
        let _keep = (!pinned).then_some(handle);
        assert!(matches!(
            client.fetch(PARK, "scene").await,
            Err(Error::Capacity)
        ));
        assert!(path.is_file());
    }
    let opts = Options {
        cache_bytes: 6,
        ..Options::default()
    };
    let client = AssetClient::with_options(&server("scenic"), dir.path(), opts).unwrap();
    let scene = client.fetch(PARK, "scene").await.unwrap();
    assert!(scene.path().is_file());
    assert!(!path.exists());
}

#[tokio::test]
async fn bundled_asset_with_no_network() {
    let dir = tempfile::tempdir().unwrap();
    let name = format!("{:x}.glb", Sha256::digest(b"bridge"));
    let path = dir.path().join(&name);
    std::fs::write(&path, b"bridge").unwrap();
    let opts = Options {
        bundled: Some(dir.path().to_owned()),
        offline: true,
        ..Options::default()
    };
    let client = AssetClient::with_options(
        &catalog("https://example.org"),
        dir.path().join("cache"),
        opts,
    )
    .unwrap();
    let handle = client.fetch(PARK, "bridge-01").await.unwrap();
    assert_eq!(handle.path(), path);
    #[cfg(feature = "bevy")]
    {
        assert_eq!(client.bevy_sources().unwrap().len(), 2);
        assert_eq!(
            client.bevy_path(&handle).unwrap().to_string(),
            format!("mft-bundle://{name}")
        );
    }
}
