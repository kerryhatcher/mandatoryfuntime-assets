//! The Macon-Bibb Emergency Operations Center, "the bunker": a concrete fallout shelter of the 1960s, built into the
//! slope between City Hall and D. T. Walton Sr. Way. Its roof is a car park level with the street, and its door is a
//! storey below, in the yard behind City Hall. The county opens it to the public on some First Fridays.
//!
//! Places are in the building's own axes: `u` runs from the street towards City Hall, and `v` from Poplar Street along
//! D. T. Walton Sr. Way. Sources are in `docs/research/emergency-operations-center.md`.

mod inside;
mod outside;

use std::sync::LazyLock;

use glam::Vec2;

use crate::{
    city::{
        world::{
            kit::{Frame, Model},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Emergency Operations Center, beside 700 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline of the roof, its parking stalls, the parapets, the metal shelter in the yard and the walls round the yard",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Heights of the roof, the street, the yard and the metal shelter",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's ground model",
        },
        Evidence {
            what: "The shed in the yard: its sloping roof, closet, end wall, post with a sign, and the work cart in it; the air conditioners beside it",
            known: Known::Seen,
            from: "Two Street View pictures of June 2023; the owner says that it still stands in December 2026",
        },
        Evidence {
            what: "Wall along the street, railings, steps, lattice with vines, bench, bin and red sign",
            known: Known::Seen,
            from: "The owner's Street View picture of 2022",
        },
        Evidence {
            what: "Entrance under the corner of the roof, the slim mast beside it, and the two signs by the door",
            known: Known::Seen,
            from: "County photo published in March 2020",
        },
        Evidence {
            what: "The tall red and white radio tower is gone",
            known: Known::Seen,
            from: "The owner, December 2026; it is not in the 2025 aerial",
        },
        Evidence {
            what: "Operations room: screens, projector screen, posts, tables, ceiling and carpet",
            known: Known::Seen,
            from: "County photos of 2015, 2020, 2022 and January 2026",
        },
        Evidence {
            what: "Radio room: desks, cupboards, screens and clock",
            known: Known::Seen,
            from: "Middle Georgia news photo of the open house of May 2026 (mymcr.net)",
        },
        Evidence {
            what: "Which rooms there are, where each is, the doors and windows between them, the entrance hall, the map of the county, and the covered way out with its ladder",
            known: Known::Seen,
            from: "The owner's drawing and notes, December 2026, from memory",
        },
        Evidence {
            what: "The generator, air conditioners, fences and walls at the far end, and the vent, steel frame, pad and units on the City Hall side",
            known: Known::Seen,
            from: "Two Street View pictures of 2023 from the owner, and the 2025 aerial photo",
        },
        Evidence {
            what: "All sizes inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The furniture outside the operations and radio rooms, the fittings of the bathrooms, kitchen and mechanical room, and the height of the slim mast",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-228.0, 392.0),
    open_ground: true,

    cellars: || {
        vec![
            (FRAME.rect(DECK_PARTS[0]), FLOOR),
            (FRAME.rect(DECK_PARTS[1]), FLOOR),
            (FRAME.rect(CORNER_END), YARD_AT_DOOR),
            (FRAME.rect(YARD), YARD_LEVELS.0),
            (FRAME.outline(&FORECOURT), YARD_AT_DOOR),
            (FRAME.outline(&CORNER), YARD_AT_DOOR),
            (FRAME.rect(ESCAPE), FLOOR),
        ]
    },
    doors: inside::doors,

    tops: || {
        vec![
            (FRAME.outline(&DECK), ROOF + 1.1),
            (FRAME.rect(outside::SHELTER), outside::SHELTER_TOP),
        ]
    },

    contents: |s| {
        MODEL.draw(s);

        outside::draw(s);
    },
    ground: |_, _| {},
};

const FRAME: Frame = Frame {
    origin: Vec2::new(-225.25, 377.0),
    u: Vec2::new(0.8267, 0.5626),
    v: Vec2::new(-0.5626, 0.8267),
};

/// The size of the building: from the street to the yard, and from end to end.
const DEEP: f32 = 14.3;
const LONG: f32 = 34.2;
/// The roof, with a square notch at the corner of Poplar Street and City Hall. The entrance is in a porch under that corner.
const DECK: [[f32; 2]; 6] = [
    [0.0, 0.0],
    [CORNER_U, 0.0],
    [CORNER_U, NOTCH_V],
    [DEEP, NOTCH_V],
    [DEEP, LONG],
    [0.0, LONG],
];
/// The roof again, as two convex parts, for what is cut out of the ground.
const DECK_PARTS: [[f32; 4]; 2] = [[0.0, 0.0, CORNER_U, NOTCH_V], [0.0, NOTCH_V, DEEP, LONG]];
/// Where the roof ends beside the notch, the wall of the outer door in the porch behind that, and how far the notch runs.
const CORNER_U: f32 = 13.3;
const NOTCH_U: f32 = 12.7;
const NOTCH_V: f32 = 3.6;
/// The way out beyond the far end, and where its roof ends and the ladder well begins.
const ESCAPE: [f32; 4] = [4.6, LONG, 12.9, 36.7];
const WELL: f32 = 10.05;
const ROOF: f32 = 12.95;
/// The floor inside, level with the yard at the door.
const FLOOR: f32 = 9.0;

const FOOT: f32 = 8.0;
/// The strip of yard along the wall, and its height at each end.
const YARD: [f32; 4] = [DEEP, 4.0, 18.8, 22.0];
const YARD_LEVELS: (f32, f32) = (9.0, 9.85);
/// The yard before the door, and the notch of the entrance. The survey blurs the drop from the plaza here.
const FORECOURT: [[f32; 2]; 5] = [[5.5, -6.15], [10.5, -9.2], [15.5, -6.0], [15.5, 0.0], [5.5, 0.0]];
const CORNER: [[f32; 2]; 4] = [[CORNER_U, 0.0], [15.5, 0.0], [15.5, NOTCH_V], [CORNER_U, NOTCH_V]];
/// The bit between the notch and the strip of yard along the wall.
const CORNER_END: [f32; 4] = [DEEP, NOTCH_V, 15.5, 4.2];
const YARD_AT_DOOR: f32 = 8.85;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});
