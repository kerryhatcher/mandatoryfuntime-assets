//! Riverside Cemetery, 1301 Riverside Drive: laid out from 1887 as a park with winding drives, by Calvert Vaux's firm of landscape
//! architects, on the hills above the Ocmulgee. The gate house is of 1897, the Macon Public Mausoleum of 1918 and the
//! Camellia Mausoleum of 1999.
//!
//! The thousands of stones and trees are in `data/riverside-cemetery.bin`, as `graves` reads them. Each stands where the county's photo
//! has it, with its size and its tone, but none has a name on it. Heights are above the lab's floor. Sources are in
//! `docs/research/riverside-cemetery.md`.

mod camellia;
mod gate;
mod grounds;
mod lines;
mod office;
mod public;

use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    batch::contains,
    city::{
        world::{
            graves,
            house::{self, Site},
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::{Dice, Fill, Hole, Kind, Leaf, Run, Side},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Riverside Cemetery, 1301 Riverside Drive",
    evidence: &[
        Evidence {
            what: "The places, sizes and tones of 6,274 stones, the lots' kerbs, the covers in the ground, and the outlines of the houses",
            known: Known::Measured,
            from: "The county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The ground, the roofs and 2,932 trees with their heights, and the heights of the larger stones",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018, flown to February 2020",
        },
        Evidence {
            what: "The gate house, both mausoleums, the domed tomb and the office from outside",
            known: Known::Seen,
            from: "Photos by the cemetery and by visitors on Wikimedia Commons and Google Maps, 2013 to 2024",
        },
        Evidence {
            what: "The hall of the public mausoleum, the veranda of the Camellia Mausoleum and the reception room with its ceiling",
            known: Known::Seen,
            from: "Photos by the cemetery, looked at in 2026",
        },
        Evidence {
            what: "The shapes of the smaller stones, by their outline, and their heights under trees",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms in the north-east wing of the gate house, and the back of the public mausoleum",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The windows and the door of the office at 1 Madison Street",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-1335.0, -377.0),
        Vec2::new(-1808.0, -579.5),
        Vec2::new(-1283.0, -420.0),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1599.0, -712.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || RUNS.iter().flat_map(Run::doors).collect(),

    tops: || masses().into_iter().map(|(plan, _, top)| (plan, top)).collect(),

    contents: |s| {
        MODEL.draw(s);
        for run in RUNS.iter() {
            run.draw(s);
        }
        gate::draw(s);
        public::draw(s);
        camellia::draw(s);
        office::draw(s);
        grounds::draw(s);
    },
    ground: |s, tile| {
        gate::paint(s, tile);
        office::paint(s, tile);
        grounds::paint(s, tile);
    },
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    gate::build(&mut m);
    public::build(&mut m);
    camellia::build(&mut m);
    grounds::build(&mut m);
    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    gate::runs()
        .into_iter()
        .chain(gate::glass())
        .chain(public::runs())
        .collect()
});

/// The corner that the table counts from, and how many stones and trees it has.
const CORNER: Vec2 = Vec2::new(-2020.15, -1057.97);
const STONES: usize = 6274;
const TREE_COUNT: usize = 2932;

static BYTES: &[u8; STONES * graves::STONE + TREE_COUNT * graves::TREE] = include_bytes!("riverside-cemetery.bin");

fn all_stones() -> impl Iterator<Item = graves::Stone> {
    graves::stones(BYTES, CORNER, STONES)
}

fn inside(p: Vec2) -> bool {
    p.x > -2130.0 && p.x < -1300.0 && p.y > -1000.0 && p.y < -365.0 && contains(lines::LOT, p)
}

fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [
        gate::masses(),
        public::masses(),
        camellia::masses(),
        office::masses(),
        grounds::masses(),
    ]
    .concat()
}

/// A wall between two places `[u, v]`, the left and the right end of its front. An opening is its middle, counted from the left end,
/// its width, its foot and top over the floor inside, and what is in it.
type Opening = (f32, f32, [f32; 2], Fill);

fn wall(
    site: &Site,
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    thick: f32,
    [foot, high]: [f32; 2],
    holes: Vec<Opening>,
) -> Run {
    let floor = sides.iter().find_map(|side| side.floor).unwrap_or(gate::FLOOR);
    let holes = holes
        .into_iter()
        .map(|(at, wide, y, fill)| Hole {
            at: [at - wide / 2.0, at + wide / 2.0],
            y: y.map(|y| y + floor),
            fill,
        })
        .collect();
    Run {
        a: site.at(a[0], a[1]),
        b: site.at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
        foot,
        high,
        crown: vec![],
        lights: vec![],
        base: None,
        holes,
    }
}
