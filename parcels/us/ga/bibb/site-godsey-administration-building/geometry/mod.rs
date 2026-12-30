//! The Godsey Administration Building at Mercer University, finished in 1874: Victorian Gothic in brick, with two towers that
//! don't match, a round stair turret, and a roof full of gables.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. The three lower floors have rooms, in `rooms.rs`, and the stair
//! in the turret is in `stairs.rs`. Sources are in `docs/research/mercer-administration-building.md`.

mod grounds;
mod porches;
mod roofs;
mod rooms;
mod stairs;
mod towers;
mod walls;

use std::{
    borrow::Cow,
    f32::consts::{FRAC_PI_4, FRAC_PI_8},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    batch::contains,
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, rect, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Godsey Administration Building, Mercer University",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges and flat roof, and the towers up to their upper stages",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "South front, with the round turret",
            known: Known::Seen,
            from: "SAH Archipedia, GA-01-021-0027, second photo, and The Macon Newsroom, 2022",
        },
        Evidence {
            what: "Middle of the north front, with the door",
            known: Known::Seen,
            from: "SAH Archipedia, GA-01-021-0027, first photo",
        },
        Evidence {
            what: "Tall tower and east side",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Macon (23271576471).jpg",
        },
        Evidence {
            what: "North-west wing and west side",
            known: Known::Seen,
            from: "Photos of the 1910s and of about 2024 in The Den, Mercer University",
        },
        Evidence {
            what: "Heights of the spires, scaled from a photo taken from the air in The Den",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Lower windows that trees hide on the north and east, and the steps at the north door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grand stair from the north door with a side stair down on each hand, long hall with arches and chandeliers, curved stair in the turret, yellow walls",
            known: Known::Seen,
            from: "SAH Archipedia, GA-01-021-0027, fourth and fifth photo, and the National Register nomination of 1971",
        },
        Evidence {
            what: "The other rooms, their doors and all furniture; the floor under the roof and the stair up to it are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1130.0, 1624.0),
    open_ground: false,

    cellars: || HOME.cellars().into_iter().chain([(stairs::floor(), CELLAR)]).collect(),
    doors: || HOME.doors().into_iter().chain(stairs::doors()).collect(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        roofs::draw(s);
        towers::draw(s);
        porches::draw(s);
        grounds::MODEL.draw(s);
        HOME.draw(s, &HOME_MODEL);
        stairs::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const BRICK: Ink = C(0xa56a4c);
const DARK_BRICK: Ink = C(0x7c4a35);
const WHITE: Ink = C(0xf0eee6);
const SLATE: Ink = C(0x565c66);
const FOOT: f32 = 34.5;
/// The lowest floor, and the height over which there are no rooms.
const CELLAR: f32 = 36.0;
const OVER: f32 = 50.1;

/// Each part as its lowest x and z and its highest. The three wings end in gables.
const NORTH_WEST: [f32; 4] = [-1144.0, 1613.7, -1136.4, 1627.0];
const SOUTH_WEST: [f32; 4] = [-1142.4, 1627.0, -1134.6, 1634.5];
const SOUTH_EAST: [f32; 4] = [-1123.1, 1620.8, -1115.1, 1634.5];
const MIDDLE: [f32; 4] = [-1136.4, 1615.3, -1120.8, 1632.6];
const NORTH_BAY: [f32; 4] = [-1132.1, 1613.9, -1126.5, 1615.3];
const TALL_TOWER: [f32; 4] = [-1120.8, 1614.0, -1114.0, 1620.8];
const SMALL_TOWER: [f32; 4] = [-1146.3, 1624.2, -1141.0, 1629.6];
const WEST_BAY: [f32; 4] = [-1146.1, 1621.2, -1144.0, 1624.2];
/// The low part round the foot of the turret, with the south door.
const SOUTH_LOW: [f32; 4] = [-1133.2, 1632.6, -1125.6, 1635.8];
/// The middle of the turret, and how far its flat sides are from it.
const TURRET: ([f32; 2], f32) = ([-1128.7, 1632.3], 2.85);

/// The white belt over the lowest floor.
const BELT: f32 = 39.75;
const EAVES: f32 = 50.4;
const TOWER_BRICK: f32 = 56.3;
const TURRET_BRICK: f32 = 52.9;
const DECK: f32 = 57.0;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 8] = [
    corners(NORTH_WEST),
    corners(SOUTH_WEST),
    corners(SOUTH_EAST),
    corners(MIDDLE),
    corners(NORTH_BAY),
    corners(TALL_TOWER),
    corners(SMALL_TOWER),
    corners(WEST_BAY),
];
const NORTH_WEST_EAVES: f32 = 54.0;

fn octagon([x, z]: [f32; 2], flat: f32) -> Vec<[f32; 2]> {
    let r = flat / FRAC_PI_8.cos();
    (0..8)
        .map(|i| FRAC_PI_8 + i as f32 * FRAC_PI_4)
        .map(|a| [x + r * a.cos(), z - r * a.sin()])
        .collect()
}

const fn block(plan: &'static [[f32; 2]], foot: f32, top: f32) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot,
        top,
        wall: BRICK,
        look: Look::Blank,
    }
}

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

/// The low part round the foot of the turret, which has no rooms.
static LOW: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let [x0, z0, x1, z1] = SOUTH_LOW;
    let ring = octagon(TURRET.0, TURRET.1);
    let mut round: Vec<_> = ring.into_iter().filter(|p| p[1] > z0).collect();
    round.sort_by(|a, b| b[0].total_cmp(&a[0]));
    let [a, b, c, d] = [round[0], round[1], round[2], round[3]];
    let plans = [
        vec![[a[0], z0], a, [x1, a[1]], [x1, z0]],
        vec![a, b, [b[0], z1], [x1, z1], [x1, a[1]]],
        vec![b, c, [c[0], z1], [b[0], z1]],
        vec![c, d, [x0, d[1]], [x0, z1], [c[0], z1]],
        vec![d, [d[0], z0], [x0, z0], [x0, d[1]]],
    ];
    plans
        .map(|plan| Block {
            plan: Cow::Owned(crate::city::world::kit::wound(plan)),
            foot: FOOT,
            top: 39.3,
            wall: BRICK,
            look: Look::Blank,
        })
        .into()
});
/// What is over the floors with rooms, and the low part.
static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let tops = [
        NORTH_WEST_EAVES,
        EAVES,
        EAVES,
        EAVES,
        EAVES,
        TOWER_BRICK,
        TOWER_BRICK,
        NORTH_WEST_EAVES,
    ];
    let turret = Block {
        plan: Cow::Owned(octagon(TURRET.0, TURRET.1)),
        foot: OVER,
        top: TURRET_BRICK,
        wall: BRICK,
        look: Look::Blank,
    };
    PLANS
        .iter()
        .zip(tops)
        .map(|(plan, top)| block(plan, OVER, top))
        .chain([turret])
        .chain(LOW.iter().cloned())
        .collect()
});

/// A wall of a part, seen from outside, with its middle at zero.
fn side([x0, z0, x1, z1]: [f32; 4], out: Vec3) -> Face {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let at = match out {
        Vec3::NEG_Z => [x, z0],
        Vec3::Z => [x, z1],
        Vec3::NEG_X => [x0, z],
        _ => [x1, z],
    };
    Face::new(Vec3::new(at[0], 0.0, at[1]), out)
}
