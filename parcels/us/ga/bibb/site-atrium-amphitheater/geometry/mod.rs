//! The amphitheater on the mall's land, east of it, opened in 2024: a stage under a folded metal roof, seats in a
//! sunken bowl, a lawn behind them, and the suites at the back of the lawn.
//!
//! Places round the stage are a radius from the point that the rows of seats are drawn round, and an angle from the
//! map's x towards its z, in degrees. 180 is straight out from the stage. Heights are above the lab's floor, which
//! is 103.0 m above sea level.

mod plan;

use std::sync::LazyLock;

use glam::IVec2;

use crate::city::{
    world::{kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "Atrium Health Amphitheater",
    evidence: &[
        Evidence {
            what: "Arcs of the seats, lawn and suite building, and outlines of the roof and the buildings",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Floor of the bowl and the rise and fall of the lawn",
            known: Known::Measured,
            from: "Macon-Bibb County elevation model, which may have been flown before the work ended",
        },
        Evidence {
            what: "Sections of seats, the pit, the boxes, the nine suites and the two walks across the lawn",
            known: Known::Seen,
            from: "A seating chart of 2024 at rateyourseats.com, and the aerial photo",
        },
        Evidence {
            what: "Shape of the roof, its steel legs, the two storeys of the suite building and the colours",
            known: Known::Seen,
            from: "The county's design drawings of November 2022, at maconbibb.us",
        },
        Evidence {
            what: "Heights of everything that stands: roof, stage, buildings and gates",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms, counters, doors, stairs and gates, and the number of rows of seats",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: plan::MIDDLE,
    open_ground: true,

    cellars: || vec![(plan::bowl(), plan::PIT)],
    doors: Vec::new,

    tops: plan::tops,

    contents,
    ground,
};

pub static MODEL: LazyLock<Model> = LazyLock::new(plan::build);

fn contents(s: &mut Scene) {
    MODEL.draw(s);
}

fn ground(s: &mut Scene, tile: IVec2) {
    for piece in plan::paving() {
        s.paint_in(tile, Mat::Concrete, &piece, -1);
    }
}
