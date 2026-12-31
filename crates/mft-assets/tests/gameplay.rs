use mft_assets::{
    AssetClient, Options,
    gameplay::{Gameplay, Motion},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn example() -> Value {
    json!({
        "schema":"mft-gameplay/1","units":"m","axes":"Y-up","parcel":"test",
        "area":[0,0,10,10],"origin_game_xz":[5,5],
        "ground":{"asset":"game-height","first_xz":[0,0],"step":1,"diagonal":"right-down","nodata":-9999},
        "solids":[],"walls":[],"cellars":[],"lamps":[],"tops":[],"lights":[],"paths":[],"grades":[],"missing":[],
        "motions":[{"kind":"future","fallback":"static"}],
        "floors":[{"plan":[[0,0],[4,0],[4,2],[0,2]],"at":[0,1,0],"slope":[0.5,0],"thick":0.2}],
        "surfaces":[{"first":0,"count":1,"kind":"stairs"}],
        "doors":[{"id":"front","label":"Front","hinge":[4,3,0],"along":[0,1],"into":[1,0],
            "width":1,"height":2,"open":false,"panes":1,"paint":"Trim","motion":"hinge",
            "swing_rad":1.6,"ease_per_s":5,"thickness":0.05,"closed_blocks":"passage","feet_tolerance":1.9}]
    })
}

#[test]
fn climb_and_open() {
    let data = Gameplay::parse(example().to_string().as_bytes()).unwrap();
    assert!(matches!(data.motions[0], Motion::Static));
    let floor = &data.floors[0];
    let door = &data.doors[0];
    for i in 0_u8..=16 {
        let x = f32::from(i) * 0.25;
        assert!((floor.height([x, 0.5]) - (1. + 0.5 * x)).abs() < 1e-5);
    }
    assert_eq!(door.obstacle(door.open, 3.), Some([[4., 0.], [4., 1.]]));
    assert!(door.obstacle(true, 3.).is_none());
    assert!(door.obstacle(false, 6.).is_none());
}

#[test]
fn reject_broken_geometry_and_references() {
    for (pointer, value) in [
        ("/schema", json!("mft-gameplay/2")),
        ("/axes", json!("Z-up")),
        ("/floors/0/plan", json!([])),
        ("/surfaces/0/count", json!(u64::MAX)),
        ("/doors/0/along", json!([0, 0])),
        ("/doors/0/width", json!(-1)),
        (
            "/walls",
            json!([{"plan":[[1,0],[0,1],[1,1]],"low":2,"high":1}]),
        ),
    ] {
        let mut doc = example();
        *doc.pointer_mut(pointer).unwrap() = value;
        assert!(
            Gameplay::parse(doc.to_string().as_bytes()).is_err(),
            "{pointer}"
        );
    }
}

#[tokio::test]
async fn optional_verified_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let data = example().to_string();
    let hash = format!("{:x}", Sha256::digest(&data));
    std::fs::write(dir.path().join(format!("{hash}.json")), &data).unwrap();
    let entry = |format| json!({"format":format,"url":"https://example.org/example","bytes":data.len(),"sha256":hash});
    let site = |assets: Value| json!({"version":"1","bounds":[0,0,1,1],"assets":assets});
    let assets = json!({"gameplay":entry("json"),"game-height":entry("tif")});
    let catalog = json!({"schema":1,"parcels":{"test":site(assets.clone()),"wrong":site(assets),"old":site(json!({}))}});
    let options = Options {
        bundled: Some(dir.path().to_owned()),
        offline: true,
        ..Options::default()
    };
    let client = AssetClient::with_options(
        catalog.to_string().as_bytes(),
        dir.path().join("cache"),
        options,
    )
    .unwrap();
    assert!(client.gameplay("old").await.unwrap().is_none());
    assert!(client.gameplay("wrong").await.is_err());
    assert_eq!(
        client.gameplay("test").await.unwrap().unwrap().parcel,
        "test"
    );
}
