//! 1004 Washington Avenue: a yellow wooden house with white cut-out woodwork on its porch, on a bank over the street.
//! Nothing shows its inside, so it stays shut.
//!
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1004.md`.

pub mod house;

use std::sync::LazyLock;

use self::house::{House, PORCH, climb, world};
use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    world::{
        house::Site,
        kit::Model,
        lot,
        outdoors::{handrail, shrub},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0504"],
    address: "1004 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its porch, wing and lean-to, their roofs, the small front gable and both chimneys, and the steps up the bank",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, windows, woodwork, posts and rails of the porch, door, steps with their pipe rail, wall at the pavement, and the eastern side near the front",
            known: Known::Seen,
            from: "Google Street View of 996 and 1004, June 2023",
        },
        Evidence {
            what: "Vents on the roof",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.8 m",
        },
        Evidence {
            what: "Western part of the front behind the cedar, the western side, the back, and the back door",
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
    at: Vec2::new(-654.0, 426.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || HOUSE.tops(&SITE),

    contents: draw,
    ground: |s, tile| s.lay(tile, Mat::Concrete, &SITE.plan([5.2, -4.9, 6.6, PORCH[1] - 1.2]), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-653.98, 417.04, 157.0));

static HOUSE: House = House {
    boards: [C(0xd8b564), C(0xb6954c)],
    door: C(0xbfd3dc),
    lower: &[1.35, 6.4],
    entry: 4.4,
    upper: [1.35, 4.1, 6.4],
    steps: 5.95,
    cheeks: false,
    pediment: None,
    chimneys: [[2.0, 8.0, 44.2], [4.35, 10.0, 44.2]],
    lean: [-1.7, 11.4],
    back: 18.4,
};

/// The steps up the bank: their middle, and the place and height of their foot and head.
const STAIR: f32 = 5.9;
const CLIMB: [[f32; 2]; 2] = [[-8.1, 29.4], [-4.9, 31.5]];
/// The concrete wall at the pavement, east and west of the steps.
const WALLS: [&[[f32; 2]]; 2] = [&[[-7.6, -8.4], [5.05, -8.2]], &[[6.75, -8.15], [8.6, -8.1]]];
/// Clipped shrubs before the porch, and wild ones west of the steps.
const SHRUBS: [([f32; 2], f32, Mat); 7] = [
    ([1.0, -0.7], 0.42, Mat::DarkLeaf),
    ([2.1, -0.75], 0.4, Mat::DarkLeaf),
    ([3.2, -0.7], 0.42, Mat::DarkLeaf),
    ([4.3, -0.75], 0.36, Mat::DarkLeaf),
    ([7.6, -6.4], 0.6, Mat::FreshLeaf),
    ([7.7, -5.0], 0.62, Mat::FreshLeaf),
    ([8.3, -3.8], 0.6, Mat::FreshLeaf),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = HOUSE.model(&SITE);
    climb(&mut m, &SITE, STAIR, 1.35, CLIMB, Mat::Concrete);
    let u = STAIR - 0.6;
    handrail(
        &mut m,
        SITE.at(u, CLIMB[0][0]),
        SITE.at(u, CLIMB[1][0]),
        [CLIMB[0][1], CLIMB[1][1]],
        Mat::Metal,
    );
    m
});

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    HOUSE.draw(s, &SITE);
    for line in WALLS {
        lot::retaining(s, Mat::Concrete, &world(&SITE, line), 0.3, 0.12);
    }
    for ([u, v], size, leaf) in SHRUBS {
        shrub(s, SITE.at(u, v), size, leaf);
    }
    vents(s, &[[-655.5, 421.9], [-654.8, 424.3]], 41.9);
    vents(s, &[[-651.9, 431.8]], 37.0);
}

/// Short pipes with a cap that come out of a roof, at places in the block's coordinates. `y` is below the roof there.
pub fn vents(s: &mut Scene, places: &[[f32; 2]], y: f32) {
    for &p in places {
        super::st_joseph_church::shapes::lathe(
            s,
            C(0x8e9294),
            p,
            &[(y, 0.07), (y + 1.0, 0.07), (y + 1.01, 0.12), (y + 1.1, 0.02)],
            8,
            0.0,
        );
    }
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -9.4],
        [-1.9, -7.6, 8.6, 20.0],
        &[
            ("the bank", [STAIR, -4.0], crate::map::ground(SITE.at(STAIR, -4.0))),
            ("the door", [4.4, 1.4], house::FLOOR),
            ("the back", [3.6, 19.2], map::ground(SITE.at(3.6, 19.2))),
        ],
    );
}
