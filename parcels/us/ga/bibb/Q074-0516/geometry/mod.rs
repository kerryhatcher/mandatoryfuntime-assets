//! The Sidney Lanier Cottage at 935 High Street, where the poet was born in 1842: a white wooden cottage of about 1840 with
//! a steep gable in the middle and a porch along its whole front.
//!
//! It is turned on the block, so places are in a frame of its own: metres to the right along its front, and metres back from
//! its front wall. Heights are above the lab's floor, 103.0 m above sea level. The rooms below can be walked
//! through, with the furniture that photos show, and so can plain rooms upstairs. Sources are in
//! `docs/research/sidney-lanier-cottage.md`.

mod furniture;
mod grounds;
mod house;
mod rooms;

use std::{borrow::Cow, sync::LazyLock};

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            facade::{Gap, brickwork},
            house::Site,
            kit::{Frame, Model},
            outdoors::{self, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0516"],
    address: "935 High Street",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges and the parts at the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m; trees hide the east side from above",
        },
        Evidence {
            what: "Front, porch, dormers and walk",
            known: Known::Seen,
            from: "Three photos on Wikimedia Commons",
        },
        Evidence {
            what: "West side with its chimneys",
            known: Known::Seen,
            from: "National Register of Historic Places, 72000365, photos of 1971",
        },
        Evidence {
            what: "Places of the three chimneys on the west",
            known: Known::Measured,
            from: "The county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Hall, stair, parlour, dining room, double room, shop and the room at the back: their colours, mantels, doors, floors, curtains, and each piece of furniture with what stands on it",
            known: Known::Seen,
            from: "Photos of February 2021, when the contents were sold, and National Register photos of 1970 and 1971. So this is the house as it was until then",
        },
        Evidence {
            what: "How the rooms lie next to one another",
            known: Known::Seen,
            from: "The same photos, which look from room to room. No plan was found: the sizes of the rooms follow from the windows and chimneys, to about 0.5 m",
        },
        Evidence {
            what: "Which room at the back the photos show with narrow boards, washstand and red sofa. Its place is a guess",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "East side, back, and the windows of the parts behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the chimneys, and of the ceilings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms upstairs, which are left plain and empty. The rest of the part of two storeys is closed",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-595.7, 460.9),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS[4..]);
        house::draw(s);

        grounds::MODEL.draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

fn site() -> Site {
    Site(HOUSE)
}

const WHITE: Ink = C(0xeeeeea);
const LINE: Ink = C(0xd3d4d0);
const SHINGLE: Ink = C(0x8b7f70);
const DARK_ROOF: Ink = C(0x55565a);
const TIN: Ink = C(0xa3a8ab);
const BLACK: Ink = C(0x1d2022);
const FOOT: f32 = 31.5;

/// Along the front to the right, and back from the front wall. Its origin is the middle of the front wall.
static HOUSE: Frame = Frame {
    origin: Vec2::new(-593.70, 465.43),
    u: Vec2::new(0.914_349, -0.404_926),
    v: Vec2::new(-0.404_926, -0.914_349),
};

/// Each part as its left and front, then its right and back.
const MAIN: [f32; 4] = [-6.8, 0.0, 6.8, 10.9];
const LOW: [f32; 4] = [-6.8, 10.9, 2.5, 16.1];
const REAR: [f32; 4] = [2.5, 10.9, 8.2, 18.2];
/// The glazed shop. Photos show it beside the porch, with a chimney in it.
const EAST: [f32; 4] = [6.8, 1.2, 9.2, 5.3];
const STOOP: [f32; 4] = [0.4, 16.1, 2.5, 18.1];

const FRONT_EAVE: f32 = 38.2;
const RIDGE: f32 = 42.05;
/// How far back the ridge is.
const RIDGE_AT: f32 = 5.3;
const BACK_EAVE: f32 = 40.3;

/// The parts as blocks, for a view from afar. Only the last, the stoop, is drawn and felt as one.
static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let parts = [
        (MAIN, FRONT_EAVE),
        (LOW, 37.4),
        (REAR, 40.8),
        (EAST, 37.6),
        (STOOP, 37.0),
    ];
    parts
        .into_iter()
        .map(|(part, top)| Block {
            plan: Cow::Owned(HOUSE.rect(part)),
            foot: FOOT,
            top,
            wall: WHITE,
            look: Look::Blank,
        })
        .collect()
});

/// The way that a wall looks.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Street,
    Back,
    West,
    East,
}

/// A wall of a part, seen from outside, and how to turn a place in the frame of the house into one along that wall.
fn side([u0, b0, u1, b1]: [f32; 4], way: Way) -> (Face, impl Fn(f32) -> f32) {
    let (u, b) = ((u0 + u1) / 2.0, (b0 + b1) / 2.0);
    let (at, out, middle, sign) = match way {
        Way::Street => (HOUSE.at(u, b0), -HOUSE.v, u, 1.0),
        Way::Back => (HOUSE.at(u, b1), HOUSE.v, u, -1.0),
        Way::West => (HOUSE.at(u0, b), -HOUSE.u, b, -1.0),
        Way::East => (HOUSE.at(u1, b), HOUSE.u, b, 1.0),
    };
    (
        Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(out.x, 0.0, out.y)),
        move |place| (place - middle) * sign,
    )
}

/// A place in the frame of the house at a height.
fn at(u: f32, y: f32, b: f32) -> Vec3 {
    let p = HOUSE.at(u, b);
    Vec3::new(p.x, y, p.y)
}

/// A sheet of a roof, facing up.
fn sheet(s: &mut Scene, paint: Ink, corners: &[Vec3]) {
    sheet3(s, paint, corners, at(0.0, 400.0, 5.0));
}

/// A box between two corners in the frame of the house.
fn cuboid(s: &mut Scene, paint: Ink, [u0, u1]: [f32; 2], y: [f32; 2], [b0, b1]: [f32; 2]) {
    let (f, _) = side([u0, b0, u1, b1], Way::Street);
    slab(s, paint, f, [(u0 - u1) / 2.0, (u1 - u0) / 2.0], y, [b0 - b1, 0.0]);
}
