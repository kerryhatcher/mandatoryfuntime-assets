//! The mall at 3661 Eisenhower Parkway, as it stands in 2026: two levels, with four large stores round a concourse.
//! The wing that ran east of the fourth store has been pulled down, and the amphitheater stands near where it was.
//!
//! Places here are `[u, v]`, in metres: `u` runs along the concourse towards the amphitheater, roughly east, and `v`
//! runs towards Eisenhower Parkway, roughly south. The lower floor is 103.0 m above sea level. The ground falls from
//! south to north, so the south doors are on the upper floor and the north doors on the lower one, but not all of
//! them.

mod plan;

use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use crate::city::{
    world::{
        kit::{Frame, Model},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "3661 Eisenhower Pkwy",
    evidence: &[
        Evidence {
            what: "Outline of the outside walls and of each roof",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Heights of the roofs, the domes and the raised boxes",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Heights of the two floors",
            known: Known::Seen,
            from: "Ground at the doors in the county's elevation model, against the roof",
        },
        Evidence {
            what: "Which store was in which of the four large blocks",
            known: Known::Seen,
            from: "A photo of the mall's directory map, about 2010, at skycity2.blogspot.com",
        },
        Evidence {
            what: "Courts, side passages, stairs, escalators, food court and public doors",
            known: Known::Seen,
            from: "The same directory map",
        },
        Evidence {
            what: "Floor tile, fountains, railings, columns, ceilings and skylights inside",
            known: Known::Seen,
            from: "Photos of 2010 at skycity2.blogspot.com",
        },
        Evidence {
            what: "Burlington, the elections office, the courtrooms, the library annex and the pickleball courts are where they are",
            known: Known::Seen,
            from: "maconbibb.us and rhythmandrally.com, 2025 and 2026",
        },
        Evidence {
            what: "Sizes and places of the shops along the concourse, and their names, which are mostly from about 2010",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Every room, counter, court, rack and seat inside the large stores and offices",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places and widths of the stairs, wells and doors, to better than about 10 m",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours of the outside walls, and their windows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-3712.0, 5335.0),
    open_ground: false,

    cellars,
    doors: Vec::new,

    tops,

    contents,
    ground,
};

/// The mall's axes: `u` is 42 degrees from the map's x, towards -z.
pub const FRAME: Frame = Frame {
    origin: Vec2::new(-3712.0, 5335.0),
    u: Vec2::new(0.743_145, -0.669_131),
    v: Vec2::new(0.669_131, 0.743_145),
};

pub static MODEL: LazyLock<Model> = LazyLock::new(plan::build);

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let inside = plan::ROOFS.iter().map(|roof| (FRAME.rect(roof.plan), plan::LOWER));
    inside
        .chain(plan::aprons().map(|apron| (apron.plan, apron.from.min(apron.to))))
        .collect()
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    plan::ROOFS
        .iter()
        .map(|roof| (FRAME.rect(roof.plan), roof.top))
        .collect()
}

fn contents(s: &mut Scene) {
    MODEL.draw(s);

    for apron in plan::aprons() {
        apron.close_cut(s.mat(Mat::Concrete));
    }
}

/// The walks outside the public doors are part of the model, since they slope.
fn ground(_: &mut Scene, _: IVec2) {}
