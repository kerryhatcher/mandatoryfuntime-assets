//! 1408 Forsyth St: the cleared lot at the corner of Monroe Street.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0373"],
    address: "1408 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cleared site, gravel, old asphalt and concrete walk",
            known: Known::Seen,
            from: "Macon-Bibb planning packet, November 2025",
        },
        Evidence {
            what: "Extent of the remaining paving and bare soil",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1172.725, 864.0));

pub static HOME: Home = Home {
    at: [-1156.61, 874.79, -103.8],
    floor: 19.48,
    yard: Yard {
        paths: &[(Mat::Concrete, &[[16.0, 1.8], [16.0, 18.0]], 1.5)],
        paved: &[(Mat::Dirt, &[[2.0, 1.0], [30.0, 3.0], [33.0, 20.0], [4.0, 17.0]])],
        lot: &[[-1166.6, 845.5], [-1186.4, 846.3], [-1174.9, 875.8], [-1156.6, 874.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
