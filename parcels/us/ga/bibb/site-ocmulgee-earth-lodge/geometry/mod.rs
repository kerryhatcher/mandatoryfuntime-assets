//! The Earth Lodge at Ocmulgee Mounds: a round council chamber of about the year 1015, under the mound of earth that the Civilian
//! Conservation Corps built over it in 1937. One goes in by the log passage and looks at the old clay floor from behind glass.
//!
//! All of it is in the places of `LODGE`, from the middle of the room: `u` goes out along the passage, and `v` to the side where the
//! walk comes from. Heights are above the lab's floor. Sources are in `docs/research/ocmulgee-mounds.md`.

mod grounds;
mod room;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::{
    batch::contains,
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::Dice,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Earth Lodge, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The mound: its place, height and slopes, and the way that the passage points",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the county's aerial photo of 2025 and the drawings of 1936 and 1974 in the National Park Service's Historic Structure Report",
        },
        Evidence {
            what: "The size of the room, the passage, the posts, the clay platform, the seats and the fire basin",
            known: Known::Measured,
            from: "Drawings and descriptions in the Historic Structure Report",
        },
        Evidence {
            what: "The logs, the cane, the colours, the glass and the entrance",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, 1937 to 2016",
        },
        Evidence {
            what: "The exact outline of the clay bird, the height of the passage's ceiling, and the floor's height above the sea to about 0.2 m",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1557.3, -1550.7),
    open_ground: true,

    cellars: || room::cuts().into_iter().map(|(plan, y)| (plan, y - 0.05)).collect(),
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::{level, tuft};

static LODGE: LazyLock<Site> = LazyLock::new(|| Site::new(1557.3, -1550.7, -22.25));
static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let m = Model::default();

    m
});

/// The floor of the passage and of the place behind the glass, and the clay of a thousand years ago.
const FLOOR: f32 = 6.42;
const CLAY: f32 = FLOOR - 0.15;
/// How far out the earth ends over the passage, and how far the walls of the passage are from its middle.
const MOUTH: f32 = 14.2;

/// Where a place of the block is in those of the lodge.
fn within(p: Vec2) -> Vec2 {
    let o = LODGE.at(0.0, 0.0);
    vec2((p - o).dot(LODGE.at(1.0, 0.0) - o), (p - o).dot(LODGE.at(0.0, 1.0) - o))
}
