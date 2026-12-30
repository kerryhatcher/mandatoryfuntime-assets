//! The Macon bus station, on 5th Street beside and below Terminal Station: a waiting room, a long flat canopy
//! along the street, the painted wall behind it that holds up a lawn, and the Poplar Street underpass beneath
//! the railroad, with its painted west end.
//!
//! The plan is from the county's aerial photo, the heights are from the USGS lidar survey, and the paintings
//! are from street photos, drawn simply. The underpass's mural is "Spirit of Macon II" by Abraham Abebe, 2022. Places are in the block coordinates of the map.

mod building;
mod underpass;

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "5th Street at Poplar Street",
    evidence: &[
        Evidence {
            what: "Plan of the canopy, waiting room, lawn and walls",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Length of the underpass, and the heights of its road and deck",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Heights of the canopy and waiting room",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Canopy, wall, underpass arches and what the paintings show, drawn much more simply than they are",
            known: Known::Seen,
            from: "Google Street View, from the owner",
        },
        Evidence {
            what: "Benches, bins, signs, fence, trees on the lawn and the waiting room's windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Round arches in the walls inside the underpass",
            known: Known::Seen,
            from: "Photo of the west portal, Modern Cities, 2022",
        },
        Evidence {
            what: "Inside the underpass: the spacing of its arches, its lamps, its headroom and its east face; also the sizes of its openings and the end wall on its south side",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    open_ground: false,

    at: Vec2::new(570.0, 260.0),

    cellars,
    doors: Vec::new,

    tops,

    contents: Scene::bus_station,
    ground: |_, _| {},
};

/// The canopy, from west to east and north to south, in this many steps down the street.
const CANOPY: [f32; 4] = [559.6, 193.0, 565.0, 312.0];
const STEPS: usize = 5;
const ROOM: [f32; 4] = [564.6, 188.5, 572.6, 229.0];
/// The painted wall behind the canopy, and the lawn that it holds up.
const WALL: [f32; 4] = [564.7, 229.0, 565.5, 312.0];
const LAWN: [f32; 4] = [565.5, 229.0, 578.4, 312.0];
/// The painted walls each side of the underpass, from the street's end to the underpass's.
const NORTH_END: (Vec2, Vec2) = (Vec2::new(565.0, 312.0), Vec2::new(578.6, 316.2));
const SOUTH_END: (Vec2, Vec2) = (Vec2::new(578.6, 339.8), Vec2::new(570.0, 340.4));
/// Where the underpass goes in, its middle along z, and its piers as distances south of that.
const PORTAL: (f32, f32) = (578.8, underpass::MIDDLE);
const PIERS: [[f32; 2]; 4] = [[-12.0, -10.8], [-8.2, -7.2], [-0.5, 0.5], [7.2, 8.2]];
const LAST_PIER: [f32; 2] = [10.8, 12.0];

/// The height of the sidewalk at this z.
fn street(z: f32) -> f32 {
    map::ground(Vec2::new(558.0, z))
}

/// The height of the lawn at this z, which the game's ground already has: a storey above the street.
fn lawn(z: f32) -> f32 {
    [567.0, 572.0, 577.0]
        .into_iter()
        .map(|x| map::ground(Vec2::new(x, z)))
        .fold(street(z) + 3.0, f32::max)
        + 0.05
}

/// The north and south ends of a step of the canopy, or of the wall behind.
fn step(i: usize) -> (f32, f32) {
    let long = (CANOPY[3] - CANOPY[1]) / STEPS as f32;
    let north = CANOPY[1] + i as f32 * long;
    (north, north + long)
}

const PLATFORM_EDGE: f32 = 561.0;

/// The platform beside the painted wall, in pieces short enough to follow the street down. The game's ground
/// slopes down to it from the lawn, so it is cut away there, as for a cellar: each piece and its height.
fn platform() -> impl Iterator<Item = ([f32; 4], f32)> {
    const PIECES: usize = 24;
    let long = (WALL[3] - CANOPY[1]) / PIECES as f32;
    (0..PIECES).map(move |i| {
        let z = CANOPY[1] + i as f32 * long;
        ([PLATFORM_EDGE, z, 566.0, z + long], street(z + long / 2.0))
    })
}

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    platform()
        .chain(underpass::cellars())
        .map(|(plan, y)| (outline(plan), y))
        .collect()
}

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// The outline of a wall 0.7 m thick, behind the line from one place to another.
fn behind((from, to): (Vec2, Vec2)) -> Vec<[f32; 2]> {
    let back = (from - to).normalize().perp() * 0.7;
    [from, to, to + back, from + back].map(Into::into).to_vec()
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops = vec![(outline(ROOM), street(208.0) + 4.4)];
    tops.extend((0..STEPS).map(|i| {
        let (z0, z1) = step(i);
        (outline([CANOPY[0], z0, CANOPY[2], z1]), street((z0 + z1) / 2.0) + 4.7)
    }));
    tops.push((outline(LAWN), lawn(270.0)));
    tops
}
