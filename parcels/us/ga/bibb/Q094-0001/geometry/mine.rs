//! The clay mine by Tuft Springs Road: the shop, open at the front, and the shed in which dynamite was kept.

use super::{
    buildings::{MINE, MINES},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["RS10-0008", "RS10-0007"],
    address: "Tuft Springs Road",
    evidence: &[
        Evidence {
            what: "The place, the size and the roof of both sheds, and the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.4 m",
        },
        Evidence {
            what: "The walls and the chimney of the dynamite shed",
            known: Known::Seen,
            from: "Photos of 2001 in the National Register nomination",
        },
        Evidence {
            what: "The walls of the shop, and what is in it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(3410.0, 3910.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(3370.0, 4100.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || MINES.iter().map(|shed| (shed.plan(), shed.ridge())).collect(),

    contents: |s| {
        MODEL.draw(s);
        for shed in &MINES {
            shed.draw(s);
        }
        for [u, v] in POSTS {
            let p = SITES[SHOP].at(u, v);
            beam(
                s,
                STEEL,
                Vec3::new(p.x, map::ground(p) - 0.3, p.y),
                Vec3::new(p.x, if v < 1.0 { -13.55 } else { -13.8 }, p.y),
                [0.18, 0.18],
            );
        }
    },
    ground: |s, tile| s.lay(tile, Mat::Dirt, &area(&SITES[SHOP], [-8.0, -14.0, 44.0, 30.0]), 1),
};

const SHOP: usize = 11;
const POSTS: [[f32; 2]; 6] = [
    [2.8, 0.2],
    [11.0, 0.2],
    [19.6, 0.2],
    [28.2, 0.2],
    [28.2, 13.0],
    [28.2, 21.2],
];

/// The ground at the shop: it stands on level ground, and the county's model has a heap of it there.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if contains(&area(&SITES[SHOP], [2.0, -3.0, 32.0, 22.0]), p) {
        natural.min(MINE)
    } else {
        natural
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let site = &SITES[SHOP];
    for (r, high, mat) in [
        ([4.0, 19.8, 12.0, 20.8], 0.95, Mat::Pine),
        ([14.0, 19.9, 20.0, 20.8], 1.9, Mat::Steel),
        ([4.0, 9.0, 5.0, 15.0], 1.7, Mat::Steel),
    ] {
        m.solid(mat, area(site, r), MINE - 0.4, MINE + high);
    }
    m.light(site.at(15.0, 12.0), -13.4, 40_000.0, 20.0);
    m
});
