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

#[test]
fn interior_links_are_optional_and_use_the_requested_root() {
    let dir = tempfile::tempdir().unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&catalog("https://example.org/model.glb")).unwrap();
    let site = &mut data["parcels"][PARK];
    site["parcel_ids"] = json!(["Q073-0257"]);
    site["assets"]["scene"]["interiors"] = json!([{
        "parcel": "us/ga/bibb/Q073-0248",
        "asset": "library-interior",
        "exterior": "library",
        "translation_m": [9.0, 32.5, 82.0]
    }]);
    let client = AssetClient::open(&serde_json::to_vec(&data).unwrap(), dir.path()).unwrap();
    let [layer] = client.interiors("us/ga/bibb/Q073-0257", "scene").unwrap() else {
        panic!("Expected one interior");
    };
    assert_eq!(layer.asset, "library-interior");
    assert_eq!(layer.exterior, "library");
    assert_eq!(layer.parcel, "us/ga/bibb/Q073-0248");
    assert!((layer.translation_m[1] - 32.5).abs() < f32::EPSILON);
    assert!(client.interiors(PARK, "bridge-01").unwrap().is_empty());
    assert!(client.interiors(PARK, "missing").is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn group_reads_only_manifest_and_rejects_invalid_members() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = json!({"schema":"mft-group/1","kind":"parcel","parcel":PARK,
        "game_xz_origin":[-840,400],"members":[{"parcel":PARK,"node":"bridge-01","asset":"bridge-01",
        "matrix":[[1,0,0,12],[0,1,0,0],[0,0,1,-3],[0,0,0,1]]}]});
    let bytes = doc.to_string();
    let digest = format!("{:x}", Sha256::digest(bytes.as_bytes()));
    std::fs::write(dir.path().join(format!("{digest}.json")), &bytes).unwrap();
    let mut lock: serde_json::Value =
        serde_json::from_slice(&catalog("https://example.com/bridge.glb")).unwrap();
    lock["parcels"][PARK]["assets"]["scene"] = json!({"format":"json","sha256":digest,"bytes":bytes.len(),"url":"https://example.com/scene.json"});
    let client = AssetClient::with_options(
        lock.to_string().as_bytes(),
        dir.path(),
        Options {
            offline: true,
            ..Options::default()
        },
    )
    .unwrap();
    let group = client.group(PARK, "scene").await.unwrap();
    assert_eq!(group.members[0].asset, "bridge-01");
    assert!(matches!(
        client.fetch(PARK, "bridge-01").await,
        Err(Error::Offline)
    ));
    doc["members"][0]["asset"] = json!("../outside");
    assert!(matches!(
        mft_assets::Group::parse(doc.to_string().as_bytes()),
        Err(Error::Invalid)
    ));
}

#[tokio::test]
async fn runtime_pins_verified_textures_beside_the_model() {
    let bundle = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let model = format!("{:x}", Sha256::digest(b"model"));
    let image = format!("{:x}", Sha256::digest(b"image"));
    let image_name = format!("{image}.jpg");
    let model_name = format!("{model}.glb");
    let mut doc: serde_json::Value =
        serde_json::from_slice(&catalog("https://example.org")).unwrap();
    let entries = &mut doc["parcels"][PARK]["assets"];
    entries["bridge-01"]["runtime"] = json!("bridge-01-shared");
    entries["bridge-01-shared"] = json!({"url":"https://example.org/a.glb","format":"glb",
        "sha256":model,"bytes":5,"dependencies":[{"parcel":PARK,"asset":image}]});
    entries[&image] =
        json!({"url":"https://example.org/a.jpg","format":"jpg","sha256":image,"bytes":5});
    let other = format!("{:x}", Sha256::digest(b"other"));
    entries["other"] = json!({"url":"https://example.org/other.glb","format":"glb","sha256":other,
        "bytes":5,"dependencies":[{"parcel":PARK,"asset":image}]});
    std::fs::write(bundle.path().join(format!("{other}.glb")), b"other").unwrap();
    std::fs::write(bundle.path().join(&model_name), b"model").unwrap();
    std::fs::write(cache.path().join(&image_name), b"image").unwrap();
    let opts = Options {
        offline: true,
        bundled: Some(bundle.path().to_owned()),
        cache_bytes: 10,
        ..Options::default()
    };
    let client = AssetClient::with_options(doc.to_string().as_bytes(), cache.path(), opts).unwrap();
    let asset = client.fetch_runtime(PARK, "bridge-01").await.unwrap();
    assert_eq!(asset.path(), cache.path().join(&model_name));
    assert_eq!(
        asset.textures().next().unwrap(),
        asset.path().with_file_name(&image_name)
    );
    // A partially bundled model must be staged beside its cached image.
    // A second model cannot evict either file during an import.
    assert!(matches!(
        client.fetch_runtime(PARK, "other").await,
        Err(Error::Capacity)
    ));
    drop(asset);
    std::fs::write(cache.path().join(&image_name), b"wrong").unwrap();
    assert!(matches!(
        client.fetch_runtime(PARK, "bridge-01").await,
        Err(Error::Offline)
    ));
}

#[tokio::test]
async fn appearance_uses_exact_parcels_and_only_optional_members() {
    let root = tempfile::tempdir().unwrap();
    let mut data: serde_json::Value = serde_json::from_slice(&server("bridge")).unwrap();
    let parcel = &mut data["parcels"][PARK];
    parcel["parcel_ids"] = json!(["alias"]);
    let assets = &mut parcel["assets"];
    assets["signage"] = assets["bridge-01"].clone();
    assets["names"] = assets["bridge-01"].clone();
    let client = AssetClient::open(&serde_json::to_vec(&data).unwrap(), root.path()).unwrap();
    assert!(
        client
            .fetch_appearance("us/ga/bibb/alias", "signage")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        client
            .fetch_appearance(PARK, "artwork")
            .await
            .unwrap()
            .is_none()
    );
    for key in ["scene", "bridge-01", "names"] {
        assert!(matches!(
            client.fetch_appearance(PARK, key).await,
            Err(Error::Invalid)
        ));
    }
    let file = client
        .fetch_appearance(PARK, "signage")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(std::fs::read(file.path()).unwrap(), b"bridge");
}
