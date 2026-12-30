//! The University Center of Mercer University with Hawkins Arena: the long hall under its skylights, the food court with its terrace, the
//! gym with a track round it, the pool, and the arena with every row of its seats.
//!
//! The frame looks to the west: `u` runs south along the front from the north-western corner, and `v` in to the east. Heights are over
//! the main floor. The slope puts the floor of the arena level with the ground on the south side, and the lowest one with that on
//! the east. Sources are in `notes/mercer-tennis-golf-arena.md` in the research cache.

mod arena;
mod bowl;
mod center;
mod grounds;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::{beam, stands::words},
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        block, drum, quad, tri,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "University Center and Hawkins Arena, Mercer University",
    evidence: &[
        Evidence {
            what: "Outline, every roof with its height, towers, gables, skylights; the ground on all sides, which gives the three floors",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019) and the county aerial photo of 2025",
        },
        Evidence {
            what: "Arcade, towers with arched windows, round ones and spires, gables with half-round windows, bands of stone",
            known: Known::Seen,
            from: "Photo on the University Center's own page, and Google's 3D view",
        },
        Evidence {
            what: "Arena: maple floor, stands with orange seats on four sides, walk behind them, balcony on pillars with its board, low ways in at the corners, trusses, catwalks, lamps, the cube of screens, banners",
            known: Known::Seen,
            from: "Three photos on Mercer's pages, 2018 and later",
        },
        Evidence {
            what: "Three courts, a raised track, a pool of 75 feet with six lanes, weight rooms, a food court, offices of athletics on the lowest floor, lockers level with the arena's",
            known: Known::Seen,
            from: "Descriptions on Mercer's pages",
        },
        Evidence {
            what: "Number and size of the rows, where each room lies, stairs and furniture: no plan was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the north, east and south sides, by number and size",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The main floor above the lab's, and those under it over the main one: that of the arena, and the lowest.
const MAIN: f32 = 40.85;
const LOW: f32 = -6.1;
const LOWEST: f32 = -10.4;
const PLACE: [f32; 3] = [-1247.4, 1922.4, 104.2];

const BRICK: Ink = C(0x94523f);
const STONE: Ink = C(0xd9cfba);

const WHITE: Ink = C(0xecebe5);
const ORANGE: Ink = C(0xe8722a);
const DARK: Ink = C(0x23282c);
const COAT: Coat = Coat {
    wall: BRICK,
    boards: None,
    base: BRICK,
    trim: C(0xcfc8b8),
    shutter: DARK,
    roof: C(0xb9b6ad),
    door: C(0x3a3f43),
};

/// A place in the frame, and one with a height over the main floor.
fn at(u: f32, v: f32) -> Vec2 {
    center::HOME.site().at(u, v)
}
fn p3(u: f32, y: f32, v: f32) -> Vec3 {
    let p = at(u, v);
    Vec3::new(p.x, MAIN + y, p.y)
}
fn along() -> Vec3 {
    p3(1.0, 0.0, 0.0) - p3(0.0, 0.0, 0.0)
}
fn inward() -> Vec3 {
    p3(0.0, 0.0, 1.0) - p3(0.0, 0.0, 0.0)
}
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    wound(
        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
            .map(|[u, v]| at(u, v).into())
            .to_vec(),
    )
}
/// A block along the frame.
fn cuboid(s: &mut Scene, paint: Ink, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], [v0, v1]: [f32; 2]) {
    block(
        s,
        paint,
        p3((u0 + u1) / 2.0, (y0 + y1) / 2.0, (v0 + v1) / 2.0),
        along(),
        Vec3::new(u1 - u0, y1 - y0, v1 - v0),
    );
}

/// The ground along the walls stays under the floors.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let q = p - Vec2::new(PLACE[0], PLACE[1]);
    if q.length_squared() > 230.0 * 230.0 {
        return natural;
    }
    let (sin, cos) = 14.2_f32.to_radians().sin_cos();
    let (u, v) = (q.y * cos - q.x * sin, q.x * cos + q.y * sin);
    let within = |[a, b, c, d]: [f32; 4]| u > a && u < c && v > b && v < d;
    if within([-6.8, -11.0, 1.0, 38.0]) || within([115.0, 6.4, 176.5, 26.0]) {
        natural.min(MAIN - 0.06)
    } else {
        natural
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    bowl::build(&mut m);
    grounds::build(&mut m);
    m
});
static HOMES: [&Home; 2] = [&center::HOME, &arena::HOME];
static MODELS: LazyLock<[Model; 2]> = LazyLock::new(|| HOMES.map(|h| h.model()));
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    HOMES.into_iter().zip(MODELS.iter())
}

static DETAIL: Detail = Detail {
    at: Vec2::new(-1228.0, 1990.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).collect(),

    tops: || homes().flat_map(|(h, _)| h.tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        bowl::draw(s);
        grounds::draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
    },
    ground: |s, tile| {
        homes().for_each(|(h, _)| h.ground(s, tile));
        grounds::paint(s, tile);
    },
};
