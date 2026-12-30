//! 484 First Street: the armory of the Macon Volunteers, of 1884, with a round tower at the corner of Poplar Street, shops
//! under it, and the soldiers' hall on the upper floor, where weddings are held today.
//!
//! Its own axes have `u` to the south along First Street, from the neighbour to Poplar Street, and `v` in from the street to
//! the east. Heights are above the lab's floor, 103.0 m above sea level. The stair, an office, the hall with its balcony and
//! the iron walk over the garden can be gone into. Sources are in `docs/research/first-st-484.md`.

mod front;
mod hall;
mod sides;

use std::{f32::consts::TAU, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0403"],
    address: "484 First St",
    evidence: &[
        Evidence {
            what: "Outline, sloping roof, tower and chimneys with their heights, and the walk over the garden",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front on First Street with its shops, doorway, windows and cornice, and the tower",
            known: Known::Seen,
            from: "Photos at theoverlookonfirst.com, 2025, and an office broker's photo of the corner, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Front on Poplar Street, and the arched windows and iron stair over the garden",
            known: Known::Seen,
            from: "The same photos, which show parts of them",
        },
        Evidence {
            what: "Hall: arched ceiling of boards on lattice trusses, balcony, windows, green panels, fireplaces, strings of lamps",
            known: Known::Seen,
            from: "Photos at theoverlookonfirst.com, 2025",
        },
        Evidence {
            what: "Office: colours, white mantel, brass lamps",
            known: Known::Seen,
            from: "An office broker's photos",
        },
        Evidence {
            what: "Width and length of the hall, the way up to it and to its balcony, where the office is, and how the iron stair runs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The shops, the other offices and the flats are left out, and so are the walls at the back that no photo shows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-110.0, 284.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || hall::doors().into(),

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, WIDE, 20.0]), 21.5),
            (SITE.plan([0.0, 20.0, WIDE, DEEP]), 19.5),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        sides::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 30.4;
const REAR: f32 = 32.6;
/// The wall behind the iron walk, and from where to where that goes.
const DEEP: f32 = 29.6;
const RECESS: [f32; 2] = [8.2, 21.6];
const FOOT: f32 = 3.0;
/// The floor behind the street door, that of the hall, and that of its balcony.
const FLOOR: f32 = 6.75;
const UPPER: f32 = 11.35;

/// The middle of the front.
const MIDDLE: f32 = 15.2;
/// The tower's middle.
const TOWER: [f32; 2] = [30.0, 1.95];
/// The height of the roof along `v`.
const ROOF: [[f32; 2]; 9] = [
    [0.3, 21.2],
    [5.8, 20.9],
    [12.8, 20.1],
    [20.8, 19.25],
    [24.8, 18.8],
    [26.8, 18.25],
    [28.8, 17.5],
    [30.8, 16.55],
    [REAR, 16.0],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-127.85, 268.75, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in hall::doors() {
        m.stops(&door, !door.id.ends_with("_n") && !door.id.ends_with("_s"));
    }

    m
});

const BRICK: Ink = C(0x99472f);
const BRICK_DARK: Ink = C(0x7f3a28);
const CLAY: Ink = C(0xa14a2c);
const CREAM: Ink = C(0xe6dcbc);
const BLUE: Ink = C(0x2f4c60);
const STONE: Ink = C(0xdcd8cf);
const WHITE: Ink = C(0xf1efe8);
const GLASS: Ink = C(0x5c6b74);
const SASH: Ink = C(0x5b3a36);

/// The roof's height at `v`.
fn roof_at(v: f32) -> f32 {
    ROOF.windows(2).find(|w| v <= w[1][0]).map_or(ROOF[8][1], |w| {
        w[0][1] + (w[1][1] - w[0][1]) * ((v - w[0][0]) / (w[1][0] - w[0][0])).max(0.0)
    })
}

/// A window in three parts laid on a wall, whose head may slope from one side to the other: `tops` are its heights at the
/// left and at the right.
fn three_part(s: &mut Scene, f: Face, [u, half]: [f32; 2], foot: f32, tops: [f32; 2], [frame, glass]: [Ink; 2]) {
    let (a, b) = (u - half, u + half);
    let top = |x: f32| tops[0] + (tops[1] - tops[0]) * (x - a) / (b - a);
    poly(s, frame, f, &[[a, foot], [b, foot], [b, tops[1]], [a, tops[0]]], 0.02);
    slab(s, frame, f, [a - 0.12, b + 0.12], [foot - 0.12, foot], [0.0, 0.12]);
    for (x0, x1) in [(-1.0, -0.56), (-0.44, 0.44), (0.56, 1.0)] {
        let (p, q) = (u + half * x0 + 0.05, u + half * x1 - 0.05);
        let low = foot + 0.07;
        poly(
            s,
            glass,
            f,
            &[[p, low], [q, low], [q, top(q) - 0.09], [p, top(p) - 0.09]],
            0.032,
        );
        let middle = low + (top(p).min(top(q)) - low) * 0.5;
        slab(s, frame, f, [p, q], [middle - 0.03, middle + 0.03], [0.02, 0.05]);
    }
    slab(
        s,
        frame,
        f,
        [u - 0.015, u + 0.015],
        [foot + 0.07, top(u) - 0.1],
        [0.02, 0.045],
    );
}
