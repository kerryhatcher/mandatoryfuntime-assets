//! Mercer Music at Capricorn: the Capricorn Sound Studios of 1969, in four old buildings that were joined into one.
//!
//! From north to south they are numbers 530, 536, 540 and 548 of Martin Luther King Jr. Boulevard. They stand on the
//! same parcel as `mlk_blvd_520`, which has the number. The axes have `u` to the south along the boulevard, and `v`
//! in from there. Sources are in `docs/research/mlk-blvd-530.md`.

mod front;
mod ground;
mod roof;

mod yard;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    mlk_blvd_520::panels,
    st_joseph_church::shapes::{
        Ink::{C, M},
        *,
    },
};
use crate::city::{
    world::{furniture::turned, house::Site, kit::Model, outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "530 Martin Luther King Jr Blvd",
    evidence: &[
        Evidence {
            what: "Outline of the four buildings, and the shapes and heights of their roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Rooms, walls, doorways, stairs and lift on both floors",
            known: Known::Seen,
            from: "Two small floor plans on the designer's board in a photo at den.mercer.edu, October 2019, scaled to the lidar survey, to about 0.4 m",
        },
        Evidence {
            what: "Fronts on the boulevard",
            known: Known::Seen,
            from: "Photos in The Jaxson, September 2022",
        },
        Evidence {
            what: "Back walls with the mural, the arched window, and the court with the fire bowl",
            known: Known::Seen,
            from: "Photos and panoramas at loftsatcapricorn.com",
        },
        Evidence {
            what: "Lobby and bar, both studios, control room, museum and lounge: finishes and furniture",
            known: Known::Seen,
            from: "Photos at capricorn.mercer.edu and loftsatcapricorn.com, 2019 to 2025",
        },
        Evidence {
            what: "Heights of the floors and ceilings, scaled from the windows in the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which way the two stairs behind numbers 536 and 540 climb",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Furniture of the rehearsal rooms, offices, meeting rooms and restrooms",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "South side, and the windows of the back wall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Lines of the mural and all the pictures: only like them, not copies",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(400.0, 398.0),
    open_ground: false,

    cellars: || GROUND.iter().map(|&r| (SITE.plan(r), F1)).collect(),
    doors: ground::doors,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, NORTH, SHORT]), 7.3),
            (SITE.plan([NORTH, 0.0, LONG, DEEP]), 5.2),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        roof::draw(s);
        yard::draw(s);
    },
    ground: yard::ground,
};

const FOOT: f32 = -6.6;
/// The two floors, and the ceiling of the lower one.
const F1: f32 = -4.55;

/// Where the four buildings meet, and how deep they are. Number 530 is shorter than the others.
const NORTH: f32 = 8.2;
const MIDDLE: f32 = 22.0;
const SOUTH: f32 = 28.35;
const LONG: f32 = 36.85;
const DEEP: f32 = 28.1;
const SHORT: f32 = 16.9;

/// The floor inside at the ground.
const GROUND: [[f32; 4]; 2] = [[0.1, 0.0, NORTH, SHORT - 0.1], [NORTH, 0.1, LONG - 0.1, DEEP - 0.1]];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(390.0, 380.6, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    front::build(&mut m);
    yard::build(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}
