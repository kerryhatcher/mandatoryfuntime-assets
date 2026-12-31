use super::{AssetClient, Attachment, Error, Fetched, ProtectedAsset};
use crate::Options;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    io::{Read, Write},
    net::TcpListener,
    thread,
};

fn serve(path: &'static str, status: u16, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", listener.local_addr().unwrap());
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0; 4096];
        let n = stream.read(&mut buf).unwrap();
        assert!(buf[..n].starts_with(format!("GET /{path} ").as_bytes()));
        write!(
            stream,
            "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    base
}

fn catalog(base: &str) -> Vec<u8> {
    json!({"schema":1,"parcels":{"test/site":{"version":"1","bounds":[0,0,1,1],"parcel_ids":["alias"],
        "assets":{"shell":{"url":format!("{base}shell"),"format":"glb","bytes":4,"sha256":format!("{:x}",Sha256::digest(b"base"))}}
    }}}).to_string().into_bytes()
}

fn room() -> ProtectedAsset {
    ProtectedAsset {
        parcel: "test/site".into(),
        asset: "room".into(),
        object: "opaque".into(),
        bytes: 4,
        sha256: format!("{:x}", Sha256::digest(b"room")),
        attachments: vec![Attachment {
            parcel: "test/site".into(),
            asset: "shell".into(),
            exterior: "building".into(),
            translation_m: [0.; 3],
        }],
    }
}

#[tokio::test]
async fn routes_by_alias_and_only_caches_public_files() {
    let dir = tempfile::tempdir().unwrap();
    let client = AssetClient::open(&catalog(&serve("shell", 200, "base")), dir.path()).unwrap();
    let bucket = serve("opaque?sig=x%2Fy", 200, "room");
    let calls = Cell::new(0);
    let session = client
        .with_protected(&bucket, [room()], |object| {
            calls.set(calls.get() + 1);
            std::future::ready(Some(format!("{bucket}{object}?sig=x%2Fy")))
        })
        .unwrap();
    let links = session.interiors("test/alias", "shell").unwrap();
    assert_eq!(links[0].asset, "room");
    assert!(client.interiors("test/site", "shell").unwrap().is_empty());
    let Fetched::Public(asset) = session.fetch("test/alias", "shell").await.unwrap() else {
        panic!()
    };
    assert_eq!(std::fs::read(asset.path()).unwrap(), b"base");
    assert_eq!(calls.get(), 0);
    let Fetched::Protected(bytes) = session.fetch_runtime("test/alias", "room").await.unwrap()
    else {
        panic!()
    };
    assert_eq!(bytes, b"room");
    assert_eq!(calls.get(), 1);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn rejects_collisions_denial_offline_and_misdirected_urls() {
    let dir = tempfile::tempdir().unwrap();
    let bucket = "https://example.org/bucket/";
    let json = catalog(bucket);
    let client = AssetClient::open(&json, dir.path()).unwrap();
    let mut duplicate = room();
    duplicate.parcel = "test/alias".into();
    duplicate.asset = "shell".into();
    assert!(
        client
            .with_protected(bucket, [duplicate], |_| async { None })
            .is_err()
    );
    let denied = client
        .with_protected(bucket, [room()], |_| async { None })
        .unwrap();
    assert!(matches!(
        denied.fetch("test/site", "room").await,
        Err(Error::Denied)
    ));
    for url in [
        "https://example.org/other/opaque?sig=x",
        "https://other.org/bucket/opaque?sig=x",
        "https://example.org/bucket/opaque",
    ] {
        let session = client
            .with_protected(bucket, [room()], |_| async { Some(url.into()) })
            .unwrap();
        assert!(matches!(
            session.fetch("test/site", "room").await,
            Err(Error::Invalid)
        ));
    }
    let offline = AssetClient::with_options(
        &json,
        dir.path(),
        Options {
            offline: true,
            ..Options::default()
        },
    )
    .unwrap();
    let session = offline
        .with_protected(bucket, [room()], |_| async { panic!() })
        .unwrap();
    assert!(matches!(
        session.fetch("test/site", "room").await,
        Err(Error::Offline)
    ));
}

#[tokio::test]
async fn rejects_corruption_and_redacts_signed_urls() {
    let dir = tempfile::tempdir().unwrap();
    let client = AssetClient::open(&catalog("https://example.org/"), dir.path()).unwrap();
    for (status, body) in [(200, "fake"), (200, "oversize"), (403, "denied")] {
        let bucket = serve("opaque?sig=secret", status, body);
        let session = client
            .with_protected(&bucket, [room()], |_| async {
                Some(format!("{bucket}opaque?sig=secret"))
            })
            .unwrap();
        match session.fetch("test/site", "room").await {
            Err(Error::Http(e)) if status == 403 => assert!(!format!("{e:?}").contains("secret")),
            Err(Error::Integrity) if status == 200 => (),
            _ => panic!(),
        }
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn appearance_replaces_only_the_exact_public_parcel() {
    let dir = tempfile::tempdir().unwrap();
    let mut json: serde_json::Value =
        serde_json::from_slice(&catalog(&serve("shell", 200, "base"))).unwrap();
    let assets = &mut json["parcels"]["test/site"]["assets"];
    assets["signage"] = assets["shell"].clone();
    let client = AssetClient::open(&serde_json::to_vec(&json).unwrap(), dir.path()).unwrap();
    let mut sign = room();
    sign.asset = "signage".into();
    sign.attachments.clear();
    let bucket = serve("opaque?sig=x", 200, "room");
    let session = client
        .with_protected(&bucket, [sign], |_| async {
            Some(format!("{bucket}opaque?sig=x"))
        })
        .unwrap();
    assert!(matches!(
        session.fetch_runtime("test/site", "signage").await,
        Ok(Fetched::Protected(_))
    ));
    assert!(matches!(
        session.fetch("test/alias", "signage").await,
        Ok(Fetched::Public(_))
    ));
}
