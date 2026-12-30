//! The building site behind City Hall: "The Walton", 552 D.T. Walton Sr. Way, homes round a parking deck. The deck stands, the homes are half done,
//! and a tower crane is over them. No photo shows just that: the crane is of the winter of 2026, the rest of October and December. The owner chose to have
//! them together. The finished building can grow from the same plans.
//!
//! Nobody gets in: all within the fence is one solid. Heights are above the lab's floor. Sources are in `notes/walton-lofts-site.md` in the research cache.

mod deck;
mod homes;
mod site;

use glam::{Vec2, Vec3, vec2, vec3};

use super::st_joseph_church::shapes::{
    Face,
    Ink::{self, C, M},
    panel, slab,
};
use crate::{
    city::{
        world::{kit::Model, outdoors, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0459", "Q074-0462", "Q074-0464", "Q074-0465"],
    address: "552 D T Walton Sr Way",
    evidence: &[
        Evidence {
            what: "Outline, courtyards, columns of the deck, heights of the floors, places of the windows",
            known: Known::Measured,
            from: "Plans of 15 May 2024 in the planning packet of 26 August 2024, not issued for construction, placed by the lot's corners on the survey in it",
        },
        Evidence {
            what: "The deck in bare concrete, with one open row of bays to the lane and a closed stair part; white wrap on the homes, windows that are cut in it, gray below, shop fronts shut with boards",
            known: Known::Seen,
            from: "Photos in the planning packet of 15 October 2026, and the owner's of 28 December 2026",
        },
        Evidence {
            what: "Where the crane stands, which way its arm points, how long the arm is",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, winter of 2026",
        },
        Evidence {
            what: "The height of the crane, from its shadow, give or take 4 m, and its heap of earth",
            known: Known::Measured,
            from: "The same photo",
        },
        Evidence {
            what: "Fence panels, blue skip, green dumpsters, toilet, barrels, gas meter and fire connections beside the deck, within some metres",
            known: Known::Seen,
            from: "The owner's photos of 28 December 2026",
        },
        Evidence {
            what: "How far each floor has got, the crane together with the deck, its make and what hangs from it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The line of the fence on D.T. Walton Sr. Way and Plum Street, the stacks behind it and the signs",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-234.0, 450.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(outdoors::rect(DECK), deck::TOP), (HOMES.to_vec(), FLOORS[6])],

    contents: |s| {
        deck::draw(s);
        homes::draw(s);
        site::draw(s);
    },
    ground: |_, _| {},
};

/// The parking deck.
const DECK: [f32; 4] = [-252.2, 424.8, -215.1, 474.8];
/// The homes, round two courtyards: the wing on D.T. Walton Sr. Way in the northwest, the one on Plum Street in the south.
const HOMES: [[f32; 2]; 19] = [
    [-257.3, 424.1],
    [-252.4, 424.1],
    [-252.4, 460.0],
    [-259.2, 460.0],
    [-259.2, 464.1],
    [-271.3, 464.1],
    [-275.3, 470.0],
    [-275.3, 477.5],
    [-252.3, 477.5],
    [-252.3, 474.8],
    [-246.6, 474.8],
    [-246.6, 484.8],
    [-234.6, 484.8],
    [-234.6, 474.8],
    [-215.1, 474.8],
    [-215.1, 495.6],
    [-277.3, 495.6],
    [-277.3, 478.0],
    [-294.6, 478.0],
];
/// The fence: 0.8 m from the deck on the lane, 1.6 m from the homes, so that the pavements stay open. In the corner it runs along the old building.
const FENCE: [[f32; 2]; 9] = [
    [-258.6, 423.4],
    [-252.6, 424.0],
    [-213.9, 424.0],
    [-213.9, 497.2],
    [-280.4, 497.2],
    [-280.4, 480.7],
    [-296.2, 480.7],
    [-295.9, 477.1],
    [-276.9, 449.7],
];
/// The way the walls on D.T. Walton Sr. Way look.
const WALTON: Vec2 = vec2(-0.8223, -0.569);
/// The floors of the homes: the terrace on Plum Street, the first to the sixth, and where the roof will lie.
const FLOORS: [f32; 8] = [11.24, 14.44, 18.86, 22.14, 25.41, 28.69, 31.97, 34.74];
/// Below the ground everywhere here.
const FOOT: f32 = 8.0;

const CONCRETE: Ink = C(0x8f8e88);
const PALE: Ink = C(0xa9a8a1);
const WRAP: Ink = C(0xeef0f1);
const DARK: Ink = C(0x15171a);
const GRAY: Ink = C(0x6d7278);
const WOOD: Ink = C(0xc79f66);
const BOARD: Ink = C(0xb98a48);

fn up(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}

/// The outside of a wall, from its left end as one looks at it. Heights are above the lab's floor.
fn face(left: [f32; 2], out: Vec2) -> Face {
    Face::new(vec3(left[0], 0.0, left[1]), vec3(out.x, 0.0, out.y))
}

/// A beam from one point to another.
fn beam(s: &mut Scene, mat: Mat, a: Vec3, b: Vec3, thick: f32) {
    let along = (b - a).normalize();
    let above = if along.y.abs() > 0.95 {
        Vec3::X
    } else {
        (Vec3::Y - along * along.y).normalize()
    };
    s.mat(mat)
        .tilted_block((a + b) / 2.0, along, above, vec3(a.distance(b), thick, thick));
}
