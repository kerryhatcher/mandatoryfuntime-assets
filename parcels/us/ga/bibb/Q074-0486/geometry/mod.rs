//! First Baptist Church, 595 New Street at Cotton Avenue: the brick church of 1897 with its tall spire at the corner, a
//! smaller tower beside the front gable, and the sanctuary behind them, which can be gone into.
//!
//! Its own axes have `u` to the north along New Street, from the middle of the nave, and `v` in from the front of the
//! tall tower to the west. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/first-baptist-church-new-st.md`. It is not First Baptist Church of Christ on High Place.

mod grounds;
mod outside;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, brickwork},
            house::Site,
            kit::Model,
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0486"],
    address: "595 New St",
    evidence: &[
        Evidence {
            what: "Plan of the nave, the towers and the steps; ridge, eaves, cornice and tips of the spires",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front and the side to Cotton Avenue: brick, buttresses, windows, louvres, doors, dormers, steps and the brick sign",
            known: Known::Seen,
            from: "Photos of 2006 on Flickr by the user 82642944@N00, and one of 2026 by The Telegraph at gpb.org",
        },
        Evidence {
            what: "Heights of the windows and of the church's floor, scaled from the measured roof",
            known: Known::Seen,
            from: "The same photos, to about 0.5 m",
        },
        Evidence {
            what: "The car park, its stalls, the lawns, shrubs, beds, walls, air conditioners and the back stair",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025; heights of the ground and the stair from the lidar survey",
        },
        Evidence {
            what: "Heights of the shrubs, and what the wall beside the sunken bed and the back stair are made of",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "That the sanctuary has a ceiling of wooden planks, a pipe organ, a chancel and its old wooden pews",
            known: Known::Seen,
            from: "Described in The Atlanta Journal-Constitution's story on the two First Baptist churches. No photo of it was found",
        },
        Evidence {
            what: "Every size, place and colour in the sanctuary and the vestibule, and how they join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The north side, drawn like the south one, the plain back, and the sides of the towers that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The basement and the rooms in the towers are left out: only close pictures of a hall were found, and no plan",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-362.0, 481.0),
    open_ground: false,

    cellars: || vec![(SITE.plan([SOUTH + WALL, DOOR_WALL, NORTH - WALL, REAR - WALL]), FLOOR)],
    doors: || outside::doors().into(),

    tops: || {
        vec![
            (SITE.plan([SOUTH, GABLE, NORTH, REAR]), RIDGE),
            (SITE.plan(TALL), 54.0),
            (SITE.plan(SMALL), 43.0),
            (SITE.plan([TALL[2], PORCH, SMALL[0], GABLE]), 25.7),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// The side walls of the nave, the middle between them, its front and its back.
const SOUTH: f32 = -9.1;
const NORTH: f32 = 8.9;
const MIDDLE: f32 = -0.1;
const GABLE: f32 = 5.0;
const REAR: f32 = 33.0;
/// How thick the walls of the nave are, and the front of the wall that its inner doorway is in.
const WALL: f32 = 0.45;
const DOOR_WALL: f32 = GABLE;
/// The two towers, as `[u0, v0, u1, v1]`, and the front of the vestibule between them.
const TALL: [f32; 4] = [-9.8, 0.0, -3.9, 5.9];
const SMALL: [f32; 4] = [3.0, 1.1, 8.7, 6.5];
const PORCH: f32 = 1.3;
/// The middle of the front door, and half its width.
const DOOR: f32 = -0.4;
const HALF: f32 = 0.85;

const FOOT: f32 = 13.6;
const FLOOR: f32 = 19.0;
const EAVES: f32 = 26.35;
const RIDGE: f32 = 39.9;
/// Where the spire of the tall tower starts, and the top of the small tower's wall.
const CORNICE: f32 = 42.2;
const PARAPET: f32 = 34.6;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-344.4, 481.1, -90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in outside::doors() {
        m.stops(&door, false);
    }
    outside::build(&mut m);

    grounds::build(&mut m);
    m
});
