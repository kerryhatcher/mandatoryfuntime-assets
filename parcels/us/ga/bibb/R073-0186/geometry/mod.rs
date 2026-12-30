//! 563 Mulberry Street: the parking deck of 2004, which enlarges that of the Fickling Building next door
//! (`mulberry_st_577`). It has a brick front with window openings on Mulberry Street, and cars on every
//! level, the ground floor too. There are no shops. The back and the east side are open concrete.

mod building;

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0186"],
    address: "563 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan of the deck and the stair tower, and heights of the roof and parapets",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Lot that it stands on",
            known: Known::Measured,
            from: "Lot lines on the county's map",
        },
        Evidence {
            what: "Parking on every level, and no shops",
            known: Known::Seen,
            from: "The county's photo of R073-0186, May 2026",
        },
        Evidence {
            what: "Open back and east side: bands, columns, and the space between them",
            known: Known::Seen,
            from: "The county's photo of R073-0186, May 2026, fitted to the corners of the tower next door",
        },
        Evidence {
            what: "Brick front: openings, sills, awnings and cornice",
            known: Known::Seen,
            from: "A street photo of Mulberry Street, and the Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Stair tower's walls",
            known: Known::Seen,
            from: "A street photo from 2nd Street",
        },
        Evidence {
            what: "Stall lines and lamps on the roof",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Middle row of openings in the front, which trees hide",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Length of the brick on the east side, and whether it has openings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Columns inside, ramps between the levels, and the stair tower's door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which bay on the back is the way in, and which cars are parked where",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(100.0, -90.0),
    open_ground: false,
    doors: Vec::new,
    cellars: Vec::new,
    tops,
    contents: building::contents,
    ground: building::ground,
};

/// The deck: lowest x and z, highest x and z.
const DECK: [f32; 4] = [79.6, -115.4, 127.2, -57.0];
const STAIRS: [f32; 4] = [102.3, -121.3, 105.6, -111.5];
/// Where the brick on the east side ends.
const BRICK_END: f32 = -75.7;
/// The top of the parapet, and of the cornice's raised middle, and of the stair tower.
const PARAPET: f32 = 12.35;
const CREST: f32 = 14.3;
const STAIRS_TOP: f32 = 14.0;

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    rect(x0, z0, x1, z1).to_vec()
}

fn post(x: f32, z: f32) -> [f32; 4] {
    [x - 0.45, z - 0.45, x + 0.45, z + 0.45]
}

/// The columns: along the back, down the east side, and inside.
fn columns() -> impl Iterator<Item = [f32; 4]> {
    let across = |z: f32| [80.05, 91.5, 103.4, 115.3, 126.75].map(|x| post(x, z));
    across(-114.95)
        .into_iter()
        .chain(across(-95.5))
        .chain(across(BRICK_END))
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (outline(DECK), PARAPET),
        (outline([99.0, DECK[3] - 0.5, 108.5, DECK[3]]), CREST),
        (outline(STAIRS), STAIRS_TOP),
    ]
}
