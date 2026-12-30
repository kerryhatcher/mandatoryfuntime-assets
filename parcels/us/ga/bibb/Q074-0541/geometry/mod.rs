//! 827 to 841 Forsyth Street: four old shops side by side, of which 835 is Bear's Books.
//!
//! Its own axes have `u` to the east along Forsyth Street, from the western corner of number 841, and `v` in from the street
//! to the north-west. Heights are above the lab's floor, 103.0 m above sea level. The bookstore can be gone into, the others
//! are closed. Sources are in `docs/research/forsyth-st-835.md`.

mod books;
mod front;
mod grounds;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{facade::*, house::Site, kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0541", "Q074-0542", "Q074-0540", "Q074-0539"],
    address: "835 Forsyth St",
    evidence: &[
        Evidence {
            what: "Outlines and roofs of all four, and the slope of the pavement",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Fronts of 827, 835 and 839: brick, paint, shop windows, doors, cornices, landing with its rail",
            known: Known::Seen,
            from: "Photos in the planning packet of October 2023, with sizes scaled from the lidar",
        },
        Evidence {
            what: "Bookstore: green shelves, green counter with a wooden top, pale walls, shelf and pictures for children, name on the wall",
            known: Known::Seen,
            from: "Photos in The Telegraph, 2024, The Macon Melody, 2026, and CanvasRebel, 2025",
        },
        Evidence {
            what: "How large the room of the bookstore is, and where shelves and counter stand",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Machines and vents on the roofs, parking and its lines, bed, skip, bench, covers in the pavement",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Poles with wires and a transformer, hydrant",
            known: Known::Seen,
            from: "Lidar survey GA_Central_5_2018 for two of the poles, and the photo in the planning packet of October 2023",
        },
        Evidence {
            what: "The front of 841, all sides and backs. The other insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-401.0, 560.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(books::FLOORED), FLOOR)],
    doors: || front::doors().into(),

    tops: || HOUSES.iter().map(|h| (SITE.outline(h.plan), h.roof + 0.4)).collect(),

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        grounds::draw(s);
    },
    ground: grounds::ground,
};

/// One of the four: its outline from the western corner at the street on, its roof, and the top of its front.
struct House {
    plan: &'static [[f32; 2]],
    roof: f32,
    top: f32,
    wall: Ink,
}

const BLUE: Ink = C(0x24475a);
const BRICK: Ink = C(0x9a5038);
const RED: Ink = C(0xa8443c);
const GREY: Ink = C(0x8f8d86);
const PALE: Ink = C(0xd9d5c6);
const CREAM: Ink = C(0xe6e1d0);
const GREEN: Ink = C(0x3f5b56);
const GLASS: Ink = C(0x39434c);

static HOUSES: [House; 4] = [
    House {
        plan: &[[0.75, 0.0], [7.3, 0.0], [7.3, 16.2], [0.75, 10.2]],
        roof: 24.1,
        top: 24.9,
        wall: GREY,
    },
    House {
        plan: &[[7.3, 0.0], [14.75, 0.0], [14.75, 13.3], [7.3, 13.3]],
        roof: 21.1,
        top: 22.45,
        wall: BLUE,
    },
    House {
        plan: &[
            [14.75, 0.0],
            [22.55, 0.0],
            [22.55, 28.9],
            [18.2, 32.0],
            [15.9, 29.0],
            [15.9, 14.7],
            [14.75, 14.7],
        ],
        roof: 25.0,
        top: 26.3,
        wall: BRICK,
    },
    House {
        plan: &[[22.55, 0.0], [28.7, 0.0], [28.7, 10.2], [22.55, 10.2]],
        roof: 23.8,
        top: 25.0,
        wall: RED,
    },
];

const FOOT: f32 = 15.9;
/// The floor of the bookstore and the landing before it.
const FLOOR: f32 = 16.98;

/// The landing: from and to along the street, where the ramp from it ends, and its outer edge.
const LANDING: [f32; 3] = [14.6, 22.7, 28.9];
const EDGE: f32 = -1.4;
/// The way in: from and to along the street, and how wide each leaf is.
const WAY: [f32; 2] = [17.28, 18.88];
const LEAF: f32 = 0.76;
const LINTEL: f32 = FLOOR + 2.55;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-407.79, 576.72, -38.5));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in front::doors() {
        m.stops(&door, false);
    }
    front::landing(&mut m);
    m
});
