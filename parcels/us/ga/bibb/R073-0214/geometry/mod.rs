//! The Bibb County Courthouse, 617 Mulberry Street: a red brick courthouse rebuilt in 1922 to 1924 round the one of
//! 1870, with a green copper dome and a clock on each side of it. Concrete work of about 1980 joins it to the
//! Grand Opera House.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! Mulberry Street is on the `+z` side and Second Street on the `+x` side. The inside is not modelled. Sources are in
//! `docs/research/bibb-county-courthouse.md`.

mod fronts;
mod link;
mod tower;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0214"],
    address: "617 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline, roofs, penthouses, tower, dome and the parts at the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Mulberry Street front and the tower: storeys, windows, columns, cornices, clock and lantern",
            known: Known::Measured,
            from: "Sizes from the elevation in the county's roof and window drawings of 2023, matched to the lidar",
        },
        Evidence {
            what: "Second Street front has the same columns, arch and steps, and an extra street door under an awning",
            known: Known::Seen,
            from: "Photos by Calvin Beale of 2010 and later on courthouses.co",
        },
        Evidence {
            what: "Concrete link of about 1980 with three curved bands of dark glass, its name over the door, and three flagpoles",
            known: Known::Seen,
            from: "Photos on courthouses.co, 2018",
        },
        Evidence {
            what: "Colours of brick, stone, copper and clock faces",
            known: Known::Seen,
            from: "County photos of 2017 to 2020",
        },
        Evidence {
            what: "Windows of the north end, the back and the inner court, and the walls of the low west block",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Curve and height of each band of glass in the link, and what is behind it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Hedges and shrubs one by one",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside: not modelled, and the doors do not open",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(MIDDLE.x, MIDDLE.y),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        MASSES
            .iter()
            .map(|m| (rect(m.plan), m.top))
            .chain([(rect(tower::PLAN), tower::TOP)])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        fronts::draw(s);
        tower::draw(s);
        link::draw(s);
    },
    ground: |_, _| {},
};

/// The middle of the tower, which both columned fronts are centred on.
const MIDDLE: Vec2 = Vec2::new(-16.5, -86.5);

const BRICKS: Ink = C(0x8b4a3b);
const STONE: Ink = C(0xcfc2a6);
/// The stone's shaded parts, such as the soffits and joints.
const DUSK: Ink = C(0xaa9d84);
const CONCRETE: Ink = C(0xbcb8ac);
const ROOFING: Ink = C(0x8b8f8e);
const FRAME: Ink = C(0xd9d6c6);

/// Heights on both fronts, from the elevation: top of the stone foot, the belt over the ground storey, the foot of the
/// stone beam, its top, and the top of the brick above it.
const PLINTH: f32 = 0.3;
const BELT: [f32; 2] = [5.3, 6.1];
const BEAM: [f32; 2] = [14.55, 16.45];
const PARAPET: f32 = 20.95;
const FOOT: f32 = -6.6;

/// A block of the building: `plan` is x and z from and to.
struct Mass {
    plan: [f32; 4],
    low: f32,
    top: f32,
    ink: Ink,
}

const FRONT: [f32; 4] = [-31.6, -80.0, -1.5, -60.2];
const WING: [f32; 4] = [-15.0, -99.3, 2.8, -75.0];
const NORTH: [f32; 4] = [-31.6, -115.0, -1.5, -92.0];
const COURT: [f32; 4] = [-31.6, -92.0, -15.0, -80.0];

static MASSES: [Mass; 13] = [
    Mass {
        plan: FRONT,
        low: FOOT,
        top: PARAPET,
        ink: BRICKS,
    },
    Mass {
        plan: WING,
        low: FOOT,
        top: PARAPET,
        ink: BRICKS,
    },
    Mass {
        plan: NORTH,
        low: FOOT,
        top: 21.2,
        ink: BRICKS,
    },
    Mass {
        plan: COURT,
        low: FOOT,
        top: 20.2,
        ink: BRICKS,
    },
    Mass {
        plan: [-24.0, -120.5, -9.6, -115.0],
        low: FOOT,
        top: 21.0,
        ink: BRICKS,
    },
    Mass {
        plan: [-35.0, -120.5, -31.0, -114.0],
        low: FOOT,
        top: 18.4,
        ink: BRICKS,
    },
    // The work of about 1980.
    Mass {
        plan: [-47.4, -120.0, -31.6, -89.0],
        low: FOOT,
        top: 14.3,
        ink: CONCRETE,
    },
    Mass {
        plan: [-47.4, -89.0, -31.6, -70.0],
        low: FOOT,
        top: 20.8,
        ink: CONCRETE,
    },
    Mass {
        plan: [-45.4, -70.0, -31.6, link::GLASS_BACK],
        low: FOOT,
        top: link::TOP,
        ink: CONCRETE,
    },
    // Penthouses.
    Mass {
        plan: [-14.4, -98.0, -7.4, -88.5],
        low: 20.0,
        top: 23.5,
        ink: BRICKS,
    },
    Mass {
        plan: [-14.4, -82.5, -7.9, -76.5],
        low: 20.0,
        top: 23.5,
        ink: BRICKS,
    },
    Mass {
        plan: [-45.0, -86.5, -41.0, -81.0],
        low: 20.0,
        top: 24.4,
        ink: CONCRETE,
    },
    Mass {
        plan: [-39.8, -96.5, -36.4, -93.0],
        low: 14.0,
        top: 26.2,
        ink: CONCRETE,
    },
];

fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    fronts::build(&mut m);
    link::build(&mut m);
    m
});
