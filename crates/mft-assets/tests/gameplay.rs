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

fn inside(plan: &[[f32; 2]], [x, z]: [f32; 2]) -> bool {
    let mut inside = false;
    let mut a = plan[plan.len() - 1];
    for &b in plan {
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        a = b;
    }
    inside
}

fn wall_at(data: &Gameplay, p: [f32; 2], feet: f32) -> bool {
    data.walls
        .iter()
        .any(|w| w.low < feet + 1.7 && w.high > feet + 0.2 && inside(&w.plan, p))
}

fn read_site(parcel: &str) -> Gameplay {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/gameplay-examples")
        .join(parcel)
        .join("gameplay.json");
    let data =
        Gameplay::parse(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{parcel}: {e}"));
    assert_eq!(data.parcel, format!("us/ga/bibb/{parcel}"));
    data
}

fn along(a: [f32; 2], b: [f32; 2]) -> impl Iterator<Item = [f32; 2]> {
    (1_u8..20).map(move |i| {
        let t = f32::from(i) / 20.;
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    })
}

#[test]
#[ignore = "just gameplay-check generates the four public recipes first"]
fn public_packages() {
    use mft_assets::gameplay::Light;
    let park = read_site("Q073-0648");
    assert!(
        park.motions
            .iter()
            .any(|m| matches!(m,Motion::Water{speed,..} if *speed>1.))
    );
    let bridge = &park.floors[park
        .surfaces
        .iter()
        .find(|s| s.kind == "bridge")
        .unwrap()
        .first];
    for p in along([-855.45, 387.85], [-854., 389.05]) {
        assert!(inside(&bridge.plan, p));
        assert!(
            !wall_at(&park, p, bridge.height(p)),
            "blocked bridge at {p:?}"
        );
    }
    // Follow the centreline of the brick walk to the foot of the west stair.
    for pair in park.paths[0].windows(2) {
        for p in along(pair[0], pair[1]) {
            assert!(
                !park.solids.iter().any(|plan| inside(plan, p)),
                "blocked path at {p:?}"
            );
        }
    }
    // The side of this bridge is 0.92 m from its centreline.
    let mid = [f32::midpoint(-855.45, -854.), f32::midpoint(387.85, 389.05)];
    let side = 0.92 / 1.45_f32.hypot(1.2);
    assert!(wall_at(
        &park,
        [mid[0] - side * 1.2, mid[1] + side * 1.45],
        bridge.height(mid)
    ));
    let library = read_site("Q073-0248");
    assert!(
        library
            .lamps
            .iter()
            .any(|(_, lumens, reach)| *lumens > 0. && *reach > 0.)
    );
    assert!(
        library
            .lights
            .iter()
            .any(|l| matches!(l, Light::Window { .. }))
    );
    let d = library
        .doors
        .iter()
        .find(|d| d.id == "library_main_1")
        .unwrap();
    let [a, b] = d.obstacle(d.open, d.hinge[1]).unwrap();
    let offset = |by: f32| {
        [
            f32::midpoint(a[0], b[0]) + d.into[0] * by,
            f32::midpoint(a[1], b[1]) + d.into[1] * by,
        ]
    };
    assert!(d.obstacle(true, d.hinge[1]).is_none());
    for p in along(offset(-0.5), offset(0.5)) {
        assert!(
            !wall_at(&library, p, d.hinge[1]),
            "blocked open doorway at {p:?}"
        );
    }
    let mut rise = 0.;
    for flight in library.surfaces.iter().filter(|s| s.kind == "stairs") {
        let f = &library.floors[flight.first];
        let axis = [f.at[0], f.at[2]];
        let far = *f
            .plan
            .iter()
            .max_by(|a, b| f.height(**a).total_cmp(&f.height(**b)))
            .unwrap();
        let dy = f.height(far) - f.at[1];
        let run = dy / (f.slope[0] * f.slope[0] + f.slope[1] * f.slope[1]);
        let top = [axis[0] + f.slope[0] * run, axis[1] + f.slope[1] * run];
        let mut previous = f.at[1];
        for p in along(axis, top) {
            assert!(inside(&f.plan, p) && f.height(p) > previous);
            assert!(!wall_at(&library, p, f.height(p)), "blocked stair at {p:?}");
            previous = f.height(p);
        }
        rise += dy;
    }
    assert!((rise - (41.9 - 34.35)).abs() < 0.01);
    let house = read_site("P074-0577");
    assert!(house.doors.is_empty() && house.missing.iter().any(|s| s == "interior"));
    assert!(!house.solids.is_empty() && house.surfaces.iter().any(|s| s.kind == "stairs"));
    assert!(!read_site("Q073-0606").doors.is_empty());
}
