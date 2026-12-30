//! 1012 Washington Avenue: a grey-blue wooden house, built like its neighbour 1004, on a bank over the street.
//! Nothing shows its inside, so it stays shut.
//!
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1012.md`.

use std::sync::LazyLock;

use super::{
    st_joseph_church::shapes::Ink::C,
    washington_ave_1004::house::{House, PORCH, climb, world},
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::Model,
            lot,
            outdoors::{boulder, handrail, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0505"],
    address: "1012 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its porch and wing, their roofs, the small front gable and both chimneys",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, windows, woodwork, posts and rails of the porch, small gable over the door, brick beside the steps, steps up the bank with two pipe rails, brick wall at the pavement, stones",
            known: Known::Seen,
            from: "Google Street View of 1004 and 1020, June 2023",
        },
        Evidence {
            what: "Place of the steps up the bank, to about 1 m",
            known: Known::Seen,
            from: "Google Street View of 1020, June 2023, set against the lidar",
        },
        Evidence {
            what: "Both sides, the back, and the back door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-664.0, 431.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || HOUSE.tops(&SITE),

    contents: draw,
    ground: |s, tile| s.lay(tile, Mat::Concrete, &SITE.plan([5.65, -5.2, 7.05, PORCH[1] - 1.2]), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-663.65, 421.23, 157.0));

static HOUSE: House = House {
    boards: [C(0x68717f), C(0x515965)],
    door: C(0x23262b),
    lower: &[1.35, 3.6],
    entry: 6.1,
    upper: [1.35, 3.7, 6.2],
    steps: 6.35,
    cheeks: true,
    pediment: Some(6.3),
    chimneys: [[2.4, 7.9, 44.5], [4.2, 10.9, 44.8]],
    lean: [-0.1, 13.0],
    back: 18.9,
};

/// The steps up the bank: their middle, and the place and height of their foot and head.
const STAIR: f32 = 6.35;
const CLIMB: [[f32; 2]; 2] = [[-8.2, 29.65], [-5.2, 31.65]];
/// The old brick wall at the pavement, on both sides of the steps.
const WALLS: [&[[f32; 2]]; 2] = [&[[-1.85, -8.0], [5.45, -8.2]], &[[7.25, -8.2], [8.7, -8.2]]];
/// The leafy bush west of the steps: its place and size.
const SHRUB: (f32, f32, f32) = (8.6, -6.6, 0.7);
/// Rough stones that lie on the bank above the wall.
const STONES: [([f32; 2], f32); 4] = [
    ([-0.6, -7.3], 0.3),
    ([0.0, -7.1], 0.22),
    ([2.6, -7.2], 0.26),
    ([3.4, -7.35], 0.2),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = HOUSE.model(&SITE);
    climb(&mut m, &SITE, STAIR, 1.45, CLIMB, Mat::Concrete);
    for u in [STAIR - 0.65, STAIR + 0.65] {
        handrail(
            &mut m,
            SITE.at(u, CLIMB[0][0]),
            SITE.at(u, CLIMB[1][0]),
            [CLIMB[0][1], CLIMB[1][1]],
            Mat::Metal,
        );
    }
    m
});

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    HOUSE.draw(s, &SITE);
    for line in WALLS {
        lot::retaining(s, Mat::RedBrick, &world(&SITE, line), 0.35, 0.05);
    }
    for ([u, v], size) in STONES {
        let p = SITE.at(u, v);
        boulder(s, p, map::ground(p) + size * 0.3, size);
    }
    shrub(s, SITE.at(SHRUB.0, SHRUB.1), SHRUB.2, Mat::FreshLeaf);
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -9.4],
        [-1.0, -7.6, 8.6, 20.4],
        &[
            ("the bank", [STAIR, -4.2], map::ground(SITE.at(STAIR, -4.2))),
            ("the door", [6.1, 1.4], super::washington_ave_1004::house::FLOOR),
            ("the back", [3.6, 19.8], map::ground(SITE.at(3.6, 19.8))),
        ],
    );
}
