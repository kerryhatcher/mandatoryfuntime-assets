//! 690 Poplar Street: the Newman Building of 1891 at the corner of First Street, three storeys of brick with a turret.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 686 to the corner, and `v` in from the street to the
//! south, along First Street. Heights are above the lab's floor, 103.0 m above sea level. Every floor and the
//! basement can be walked, and stand empty as in the survey of 2017. Sources are in `docs/research/poplar-st-690.md`.

mod cellar;
mod floors;
mod shops;
mod street;

mod walls;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0442"],
    address: "690 Poplar St",
    evidence: &[
        Evidence {
            what: "Place, heights of the windows, the cornice, the roof and the turret",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, and the assessor's photos fitted to it, to about 0.3 m",
        },
        Evidence {
            what: "All floors: walls, rooms, stairs, doors and windows, and the walls outside",
            known: Known::Measured,
            from: "Survey drawings of 11 December 2017 in the application to Macon-Bibb County Planning & Zoning for the hearing of 11 April 2022",
        },
        Evidence {
            what: "Brick, stone, iron and paint of the two street fronts",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 2 May 2024, and a photo of 2011 at the University of North Florida",
        },
        Evidence {
            what: "That nothing was rebuilt since the survey: the photos of 2024 show the outside as it was drawn",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours, floors, ceilings, lamps and mantels inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The basement: its three cellars, their stairs, and the double doors to the yard",
            known: Known::Measured,
            from: "The same drawings",
        },
        Evidence {
            what: "Brick of the basement, its lamps, the thin floor over the eastern cellar, and that the doors to the yard are shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-126.0, 370.0),
    open_ground: false,

    cellars,
    doors: || street::doors().into(),

    tops: || {
        vec![
            (SITE.plan([-0.1, -0.7, WIDE + 0.8, REAR]), 23.2),
            (SITE.plan([WIDE - 0.8, -1.0, WIDE + 1.0, 0.8]), 25.8),
            (SITE.plan([5.2, -0.1, 11.0, 0.5]), 24.3),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        walls::draw(s);
        street::draw(s);
        shops::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 16.25;
const REAR: f32 = 31.55;
/// How thick the walls are.
const THICK: f32 = 0.32;
const FOOT: f32 = 4.2;
/// The basement, 9 ft under the ground floor.
const BASE: f32 = 4.21;
/// The floors, from the street up. The shop in the east lies lower.
const FIRST: f32 = 6.95;
const EASTERN: f32 = 6.3;
const SECOND: f32 = 11.8;
const THIRD: f32 = 16.4;
const CEILING: f32 = 20.6;
/// How thick a floor is.
const DEEP: f32 = 0.3;
/// The walls of the light well in the east, and the whole outline.
const WELL: [[f32; 2]; 4] = [[0.0, 19.5], [2.98, 21.94], [2.98, 23.88], [0.0, 26.2]];

/// The corner entrance cuts the corner off between these places, one on each street.
const CUT: [[f32; 2]; 2] = [[14.46, 0.0], [WIDE, 1.89]];
/// The wall between the two shops on Poplar Street, and the two beside the stair.
const PARTY: f32 = 8.1;
const HALL: [f32; 2] = [20.34, 22.4];

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let of = |corners: &[[f32; 2]]| (SITE.outline(corners), BASE);
    vec![
        of(&[
            [PARTY, 0.03],
            CUT[0],
            CUT[1],
            [WIDE - 0.03, REAR - 0.1],
            [PARTY, REAR - 0.1],
        ]),
        of(&[
            [2.98, HALL[1]],
            [PARTY, HALL[1]],
            [PARTY, REAR - 0.1],
            [2.98, REAR - 0.1],
        ]),
        of(&[[2.98, 23.9], [2.98, REAR - 0.1], [0.1, REAR - 0.1], [0.1, 26.3]]),
        of(&[[0.1, 0.03], [PARTY, 0.03], [PARTY, 19.5], [0.1, 19.5]]),
        of(&[
            [0.1, 19.5],
            [PARTY, 19.5],
            [PARTY, HALL[1]],
            [2.98, HALL[1]],
            [2.98, 21.94],
        ]),
    ]
}

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-117.9, 353.6, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in street::doors() {
        m.stops(&door, false);
    }
    shops::build(&mut m);
    floors::build(&mut m);
    m
});

/// A thin wall across the building at `v`, or along it at `u`, from and to, with doorways that are `tall`.
enum Line {
    At(f32),
    Along(f32),
}

fn partition(m: &mut Model, line: Line, [from, to]: [f32; 2], [low, high]: [f32; 2], tall: f32, ways: &[[f32; 2]]) {
    let (a, b) = match line {
        Line::At(v) => (SITE.at(from, v), SITE.at(to, v)),
        Line::Along(u) => (SITE.at(u, from), SITE.at(u, to)),
    };
    let ways: Vec<_> = ways
        .iter()
        .map(|w| [w[0] - from, w[1] - from, low - 1.0, low + tall])
        .collect();
    m.wall(Mat::Trim, a, b, 0.12, low - 0.02, high + 0.02, &ways);
}

/// A flight of wooden steps that people can also walk under, `wide` across.
fn flight(m: &mut Model, foot: [f32; 2], head: [f32; 2], wide: f32, [low, high]: [f32; 2]) {
    let (foot, head) = (SITE.at(foot[0], foot[1]), SITE.at(head[0], head[1]));
    m.ramp(foot, head, wide, low, high, 0.05, Mat::Pine, Mat::Pine);
    let count = ((high - low) / 0.18).round() as usize;
    let level = |i: usize| low + (high - low) * i as f32 / count as f32;
    for i in 0..count {
        let at = |i: usize| foot.lerp(head, i as f32 / count as f32);
        m.show(
            Mat::Pine,
            Model::band(at(i), at(i + 1), wide),
            (level(i) - 0.16).max(low - 0.02),
            level(i + 1),
        );
    }
}
