//! 651 Mulberry Street: the Grand Opera House. A seven-storey office block of 1905 in tan brick fronts Mulberry
//! Street. Behind it are the auditorium and the stage house, which began in 1884 as the Academy of Music, with a
//! basement of green room and dressing rooms under the stage.
//!
//! Places are in the block coordinates of the map, so `x` runs along Mulberry and First Street is on the `-x`
//! side. Heights are above the lab's floor, which is 103.0 m above sea level. The stage and the lobby are at
//! `STAGE`, the basement at `BASEMENT`, which is the ground of the alley behind.
//!
//! The plan is from the lidar survey and, inside, from the county's renovation drawings of 2025, of which only
//! sizes were taken. They leave out the lobby, the balconies and everything upstairs: see
//! `docs/research/grand-opera-house.md`, and `evidence` below for what is guessed.

mod back;
mod house;
mod outside;

use std::sync::LazyLock;

use crate::city::{
    world::{kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    // The county's parcel number has not been looked up.
    numbers: &[],
    address: "651 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline of the front block, auditorium and stage house, and the heights of their roofs",
            known: Known::Measured,
            from: "Lidar flown 2019 to 2020",
        },
        Evidence {
            what: "Ground round it, falling from Mulberry Street to the alley",
            known: Known::Measured,
            from: "Macon-Bibb County elevation model",
        },
        Evidence {
            what: "Plan of the stage, proscenium, pit, dressing rooms, basement, stairs below the stage, and the orchestra's side doors",
            known: Known::Measured,
            from: "Sizes from the county's existing-conditions sheets EX1.1 and EX1.2, June 2025",
        },
        Evidence {
            what: "Proscenium 37 ft 6 in by 33 ft, grid at 71 ft 6 in, pit, fly gallery, battens and loading lift",
            known: Known::Measured,
            from: "The theatre's technical information package",
        },
        Evidence {
            what: "Windows, doors and fire stairs of the First Street side and the back, and the stepped gable",
            known: Known::Measured,
            from: "Sizes from the county's elevation sheets A3.1 and A3.2, June 2025",
        },
        Evidence {
            what: "Front: tan brick, stone lintels, arched top windows, cornice, marquee and oval sign, shop windows",
            known: Known::Seen,
            from: "Wikimedia Commons photo by Bubba73, 2025, and the venue's marquee photo of 2020",
        },
        Evidence {
            what: "Auditorium: burnt orange walls, two balconies with gilded fronts and bulbs, cream columns, ring lamps, booth",
            known: Known::Seen,
            from: "The venue's photo from the stage, 2018",
        },
        Evidence {
            what: "Three tiers of paired boxes each side, the pilasters and the curved pit",
            known: Known::Seen,
            from: "The venue's photo of the 1970 opening night and a 1905 view",
        },
        Evidence {
            what: "Rows A to T downstairs and A to N in the first balcony, in three sections, with boxes",
            known: Known::Seen,
            from: "The venue's seating charts, 2024",
        },
        Evidence {
            what: "Ticket lobby with a vault, gilded bands, marble floor and chandeliers; reception rooms with red carpet and wood",
            known: Known::Seen,
            from: "The venue's photos of 2018",
        },
        Evidence {
            what: "A stair at the end of the inner lobby, rising over a door",
            known: Known::Seen,
            from: "The venue's photo of the inner lobby, 1970",
        },
        Evidence {
            what: "The second balcony was where Black patrons had to sit until integration; it still has its steep wooden benches",
            known: Known::Seen,
            from: "GPB News and Macon Magazine, and a frame of GPB's video of 2018",
        },
        Evidence {
            what: "That balcony's separate way in: its door on First Street, its stairwell and its flights. No source read describes it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the balconies, their rows and slope, and of the ceiling",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes and places of the ticket lobby, box office, reception rooms, restrooms and stair to the first balcony",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Ways into the boxes, and from the auditorium to the stage",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the front block's back and of its side towards the courthouse, and the colour of the old brick behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Furnishings backstage, the walkway along First Street, and the rooms under the stage east of what is drawn",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The office floors above the lobby and any basement under the front block: left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(XC, -88.0),
    open_ground: true,

    cellars,
    doors,

    tops,

    contents,
    ground: outside::ground,
};

/// The middle of the front, of the stage and of the auditorium.
pub(super) const XC: f32 = -61.7;
/// The front block, and the auditorium with the stage house behind it: from and to along x and z, outside.
pub(super) const FRONT: [f32; 4] = [-77.5, -74.6, -45.5, -54.7];
pub(super) const HALL: [f32; 4] = [-75.9, -98.9, -47.5, -74.6];
pub(super) const STAGE_HOUSE: [f32; 4] = [-75.9, -116.7, -47.5, -98.9];
/// The lobby and the stage, the basement, and the floor of the pit.
pub(super) const STAGE: f32 = -1.55;
pub(super) const BASEMENT: f32 = -5.05;
pub(super) const PIT: f32 = -3.95;
/// The sidewalk on Mulberry at the front doors.
pub(super) const SIDEWALK: f32 = -1.65;
/// The roof of the front block, and the top of its parapet.
pub(super) const ROOF: f32 = 28.1;
pub(super) const PARAPET: f32 = 29.55;

pub(super) fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A wall along x, with its middle at `z`. Each opening is from and to along x, and the heights of its foot and top.
pub(super) fn along_x(
    m: &mut Model,
    mat: Mat,
    z: f32,
    (x0, x1): (f32, f32),
    thick: f32,
    (low, high): (f32, f32),
    openings: &[[f32; 4]],
) {
    let gaps: Vec<_> = openings
        .iter()
        .map(|&[a, b, foot, top]| [a - x0, b - x0, foot, top])
        .collect();
    m.wall(mat, Vec2::new(x0, z), Vec2::new(x1, z), thick, low, high, &gaps);
}

/// The same along z, with its middle at `x`.
pub(super) fn along_z(
    m: &mut Model,
    mat: Mat,
    x: f32,
    (z0, z1): (f32, f32),
    thick: f32,
    (low, high): (f32, f32),
    openings: &[[f32; 4]],
) {
    let gaps: Vec<_> = openings
        .iter()
        .map(|&[a, b, foot, top]| [a - z0, b - z0, foot, top])
        .collect();
    m.wall(mat, Vec2::new(x, z0), Vec2::new(x, z1), thick, low, high, &gaps);
}

/// A handrail along a line that climbs from `y0` at `a` to `y1` at `b`, which stops a player.
pub(super) fn rail(m: &mut Model, mat: Mat, a: Vec2, b: Vec2, y0: f32, y1: f32) {
    let count = (a.distance(b) / 0.8).ceil().max(1.0) as usize;
    for i in 0..count {
        let (s, t) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
        let (low, high) = (y0 + (y1 - y0) * s, y0 + (y1 - y0) * t);
        m.solid(
            mat,
            Model::band(a.lerp(b, s), a.lerp(b, t), 0.06),
            low.min(high) - 0.05,
            low.max(high) + 1.0,
        );
    }
}

/// A flight of stairs, `wide` across, from `a` at the height `y0` to `b` at `y1`.
pub(super) fn flight(m: &mut Model, a: Vec2, b: Vec2, wide: f32, (y0, y1): (f32, f32), top: Mat) {
    m.ramp(a, b, wide, y0, y1, 0.25, top, Mat::Cream);
    // The treads, which are only seen.
    let steps = ((y1 - y0).abs() / 0.18).ceil() as usize;
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let (at, y) = (a.lerp(b, t), y0 + (y1 - y0) * t);
        let along = (b - a).normalize() * 0.04;
        m.show(
            Mat::Gold,
            Model::band(
                at - along.perp() * (wide / 0.08),
                at + along.perp() * (wide / 0.08),
                0.06,
            ),
            y - 0.01,
            y + 0.025,
        );
    }
}

/// The building, and what is in the way without being drawn, such as a row of seats as a whole.
static MODEL: LazyLock<(Model, Model)> = LazyLock::new(|| {
    let (mut m, mut unseen) = (Model::default(), Model::default());
    outside::build(&mut m);
    house::build(&mut m, &mut unseen);
    back::build(&mut m);
    (m, unseen)
});

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    [FRONT, HALL, STAGE_HOUSE].map(|r| (rect(r), BASEMENT)).to_vec()
}

fn doors() -> Vec<Door> {
    let leaf =
        |id, label, x: f32, z: f32, floor: f32, along: Vec2, into: Vec2, width: f32, height: f32, mat, panes, open| {
            Door {
                id,
                label,
                hinge: Vec3::new(x, floor + 0.01, z),
                along,
                into,
                width,
                height,
                mat,
                panes,
                open,
            }
        };
    let [east, west, north] = [Vec2::X, Vec2::NEG_X, Vec2::NEG_Y];
    let front = "Front doors of the Grand Opera House";
    let mut doors = Vec::new();
    for (ids, x) in [
        (["goh-front-1", "goh-front-2"], XC - 2.9),
        (["goh-front-3", "goh-front-4"], XC + 0.9),
    ] {
        doors.push(leaf(
            ids[0],
            front,
            x,
            -54.95,
            STAGE,
            east,
            north,
            1.0,
            2.5,
            Mat::Metal,
            2,
            false,
        ));
        doors.push(leaf(
            ids[1],
            front,
            x + 2.0,
            -54.95,
            STAGE,
            west,
            north,
            1.0,
            2.5,
            Mat::Metal,
            2,
            false,
        ));
    }
    let down = Vec2::Y;
    doors.push(leaf(
        "goh-reception",
        "Door of the reception room",
        XC - 4.0,
        -62.4,
        STAGE,
        down,
        west,
        1.6,
        2.4,
        Mat::Metal,
        2,
        true,
    ));
    doors.push(leaf(
        "goh-encore",
        "Door of the Encore Room",
        XC + 4.0,
        -62.4,
        STAGE,
        down,
        east,
        1.6,
        2.4,
        Mat::Metal,
        2,
        true,
    ));
    doors.push(leaf(
        "goh-men",
        "Restroom door",
        XC + 9.1,
        -68.9,
        STAGE,
        down,
        east,
        1.1,
        2.2,
        Mat::Teal,
        0,
        false,
    ));
    doors.push(leaf(
        "goh-women",
        "Restroom door",
        XC + 9.1,
        -73.4,
        STAGE,
        down,
        east,
        1.1,
        2.2,
        Mat::Teal,
        0,
        false,
    ));
    doors.push(leaf(
        "goh-gallery",
        "Door on First Street to the second balcony",
        -77.25,
        -74.35,
        outside::GALLERY_DOOR,
        down,
        east,
        1.0,
        2.3,
        Mat::Maroon,
        0,
        false,
    ));
    for (ids, x) in [
        (["goh-alley-1", "goh-alley-2"], -69.6),
        (["goh-alley-3", "goh-alley-4"], -55.6),
    ] {
        let label = "Basement doors on the alley";
        doors.push(leaf(
            ids[0],
            label,
            x,
            -116.4,
            BASEMENT,
            east,
            north,
            1.0,
            2.2,
            Mat::Metal,
            0,
            false,
        ));
        doors.push(leaf(
            ids[1],
            label,
            x + 2.0,
            -116.4,
            BASEMENT,
            west,
            north,
            1.0,
            2.2,
            Mat::Metal,
            0,
            false,
        ));
    }
    doors.extend(back::doors().into_iter().map(|(id, x, z, floor, along, into)| {
        leaf(id, "Door", x, z, floor, along, into, 1.0, 2.2, Mat::Cream, 0, true)
    }));
    doors
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (rect(FRONT), PARAPET),
        (rect([-70.0, -69.0, -61.0, -62.0]), 33.4),
        (rect(HALL), 20.4),
        (rect([-71.5, -116.7, -52.0, -98.9]), 25.0),
        (rect(STAGE_HOUSE), 16.0),
    ]
}

fn contents(s: &mut Scene) {
    MODEL.0.draw(s);
    outside::draw(s);
    house::draw(s);
    back::draw(s);
}
