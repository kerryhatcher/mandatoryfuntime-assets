//! Highland Hills Baptist Church, 1370 Briarcliff Road: the brick sanctuary of 1967 with its
//! portico and steeple, inside too, and the wings round the courtyard behind it.
//!
//! The plan is from OpenStreetMap and the county's aerial photo, the heights are from the
//! county's lidar survey, and the doors, windows and trim are from photos. Places are given as
//! `a`, metres back from the front of the portico, and `b`, metres west of the sanctuary's
//! middle. Heights are above the ground at the portico. Sources are in
//! `docs/research/highland-hills-baptist-church.md`. The trail, the scout hut and the amphitheater are in `highland_hills_grounds`.

mod building;
mod equipment;
mod furniture;
mod grounds;
mod layout;
mod outside;
mod rooms;
mod sanctuary;

use crate::city::{
    world::parcel::{Detail, Evidence, Known, Parcel},
    *,
};
use layout::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R061-0086"],
    address: "1370 Briarcliff Rd",
    evidence: &[
        Evidence {
            what: "Plan of the walls",
            known: Known::Measured,
            from: "OpenStreetMap way 185895414 and the Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Heights of the eaves and ridges, except the south end, and of the steeple",
            known: Known::Measured,
            from: "Macon-Bibb County lidar survey",
        },
        Evidence {
            what: "Portico, columns and front doors",
            known: Known::Seen,
            from: "Two photos and highlandhillsbaptist.org",
        },
        Evidence {
            what: "Tower, balustrade, belfry and spire",
            known: Known::Seen,
            from: "Two photos and highlandhillsbaptist.org",
        },
        Evidence {
            what: "Colours of the brick, trim and roofs, except the family life building's roof",
            known: Known::Seen,
            from: "Two photos and highlandhillsbaptist.org",
        },
        Evidence {
            what: "Width of the sanctuary and where its front and back are",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018. OpenStreetMap has it about 1.7 m too wide",
        },
        Evidence {
            what: "Tall windows of the sanctuary: six on each side, 5.1 m apart, two panes wide and six high",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025, and the owner's photos of the inside, December 2026",
        },
        Evidence {
            what: "The nave, the platform and the choir: sizes to about 0.3 m, colours, doors, lamps, pews, organ, mesh screens and furniture",
            known: Known::Measured,
            from: "Eight photos by the owner, December 2026, solved together for the place of the camera and set to scale by the windows",
        },
        Evidence {
            what: "Vestibule: its height, colour and chandelier",
            known: Known::Seen,
            from: "The same photos, through the window over the doors",
        },
        Evidence {
            what: "Vestibule: its depth, the rooms beside it, which stay shut, and which doors lead where",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Passages beside the choir, but for the painted brick of the eastern one; the steps of the choir and how many pews it has",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walks, forecourt and courtyard paving: no note says what they were taken from",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places of the air conditioners and their wall, the lamps, benches and round tables",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Heights and make of the lamps and of that wall, the kind of the chairs, and which way the benches look",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Chimney behind the sanctuary",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The way in at the north-west door: landing, steps, ramp, rails, kerbs of brick, the walled corner with its gate, the door's frame and lanterns",
            known: Known::Seen,
            from: "Photos by the owner, December 2026",
        },
        Evidence {
            what: "Where the ramp, the walks, the walled corners, the lawn, the bark and the slides of the playground are",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025, and elevation model",
        },
        Evidence {
            what: "The playground: its fence and gate, swings, climbing frame, seesaw, bench, timber edges, and the door with its steps",
            known: Known::Seen,
            from: "Photos by the owner, December 2026",
        },
        Evidence {
            what: "Where exactly the swings, the seesaw, the bench, the fence and the round shrubs stand, and the sizes of the playground's things",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sunken yard of the sanctuary's machines: size, floor, wall and stairs; the retaining wall and the gap behind it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and Macon-Bibb County elevation model",
        },
        Evidence {
            what: "That the yard is a mechanical basement whose gate is at the stairs",
            known: Known::Seen,
            from: "The owner, 28 December 2026",
        },
        Evidence {
            what: "How that gate and the basement's door look, and the gate of the walled corner in the north-west",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Three flights of brick steps up to the side door, their rail and lamps, and the canopy",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025, elevation model, and a photo by the owner, January 2026",
        },
        Evidence {
            what: "The brick shed in the south: size, slopes and height of its roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The shed's doors, and the two machines behind a brick wall by the playground",
            known: Known::Seen,
            from: "Photos by the owner, December 2026, and Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Hedges and shrubs: where they are, and how tall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Low walls and railings at the ends of the forecourt",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Surrounds of the tall windows, as seen from outside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows, doors and canopy of the east wing",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which rooms the wings have on both floors, and how they are linked",
            known: Known::Seen,
            from: "Photos by the owner, December 2026",
        },
        Evidence {
            what: "Where the walls between the rooms are, how thick, and the heights of the ceilings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Height of the lower floor: that of the ground at the western doors",
            known: Known::Measured,
            from: "Macon-Bibb County elevation model",
        },
        Evidence {
            what: "Corridor of glass between the wings, along the courtyard",
            known: Known::Seen,
            from: "Photos by the owner, December 2026",
        },
        Evidence {
            what: "Windows, doors and canopy of the west wings, on both storeys",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors round the courtyard",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows on the long sides of the family life building",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The low south end of the family life building: its two roofs and its chimney",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, and photos by the owner, December 2026",
        },
        Evidence {
            what: "Doors and windows of that south end",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows in the front of the link behind the sanctuary",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colour of the family life building's roof",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1538.8, -2478.9),
    open_ground: false,

    doors: || sanctuary::doors().into_iter().chain(rooms::doors()).collect(),

    cellars: || {
        std::iter::once((sanctuary::SITE.plan([-8.0, 4.5, 8.0, 35.1]), sanctuary::level()))
            .chain(rooms::cellars())
            .chain(outside::cellars())
            .collect()
    },
    tops,

    contents: |s| {
        s.church();
        sanctuary::draw(s);

        equipment::draw(s);
        outside::draw(s);
    },
    ground: |s, tile| {
        s.church_ground(tile);
        outside::paint(s, tile);
    },
};

/// The height of the lower floor from the upper one, and the way to the back of the building.
pub use layout::BACK;

fn place(a: f32, b: f32) -> Vec2 {
    FRONT + BACK * a + BACK.perp() * b
}

/// The height of the ground at the portico.
fn floor() -> f32 {
    map::ground(place(-1.0, 0.0))
}

/// A point at a height above the portico's ground.
fn spot(a: f32, b: f32, height: f32) -> Vec3 {
    let p = place(a, b);
    Vec3::new(p.x, floor() + height, p.y)
}

fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// The outline of a box, the right way round for `edges` and `triangulate`.
fn outline([a0, a1, b0, b1]: [f32; 4]) -> Vec<[f32; 2]> {
    [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]
        .map(|(a, b)| place(a, b).into())
        .to_vec()
}

impl Mass {
    /// The plan of its walls.
    fn walls(&self) -> Vec<[f32; 2]> {
        outline([self.a.0, self.a.1 - self.porch, self.b.0, self.b.1])
    }
}

/// The plan and the highest point of each part, above the lab's floor.
fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops: Vec<_> = MASSES.iter().map(|mass| (mass.walls(), floor() + mass.top)).collect();
    tops.extend(FLATS.iter().map(|&(plan, top)| (outline(plan), floor() + top)));
    let (a, b) = STEEPLE;
    tops.push((outline([a - 2.3, a + 2.3, b - 2.3, b + 2.3]), floor() + 18.7));
    tops.push((outline([a - 1.2, a + 1.2, b - 1.2, b + 1.2]), floor() + 28.7));
    tops
}

/// The two posts on the outer side of a canopy.
fn canopy_posts([a0, a1, b0, b1]: [f32; 4]) -> [(f32, f32); 2] {
    let outer = if b0 < 0.0 { b0 + 0.4 } else { b1 - 0.4 };
    [(a0 + 0.4, outer), (a1 - 0.4, outer)]
}
