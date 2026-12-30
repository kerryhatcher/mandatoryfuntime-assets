//! James Williams Park along Pansy Avenue: a play ground and a green shelter in a fence, an old infield, and lawn on both sides of a ditch.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "James Williams Park, 596 Pansy Avenue",
    evidence: &[
        Evidence {
            what: "Courts, walks, play grounds, fences and what stands in them: places and sizes",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "The ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Colours, and what kind of thing each is",
            known: Known::Seen,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Heights, and the make of the play sets, tables, benches and fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub static PARK: Park = Park {
    name: "James Williams Park",
    areas: &[
        Area(
            Mat::Mulch,
            3,
            &[
                [-2232.4, 3332.4],
                [-2221.2, 3327.7],
                [-2216.5, 3336.1],
                [-2212.2, 3344.5],
                [-2221.2, 3350.1],
                [-2225.9, 3338.0],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-2294.0, 3369.7],
                [-2290.3, 3363.2],
                [-2287.5, 3366.0],
                [-2289.3, 3372.5],
                [-2274.4, 3399.6],
                [-2260.4, 3422.9],
                [-2265.1, 3422.0],
                [-2279.1, 3400.5],
                [-2288.4, 3384.7],
            ],
        ),
    ],
    nets: &[
        Net(
            1.5,
            Mat::Charcoal,
            &[[-2219.3, 3377.2], [-2194.1, 3365.1], [-2179.2, 3392.1]],
        ),
        Net(
            1.5,
            Mat::Charcoal,
            &[
                [-2219.3, 3306.3],
                [-2191.3, 3345.5],
                [-2162.4, 3388.0],
                [-2179.2, 3392.1],
                [-2196.9, 3397.4],
                [-2210.0, 3391.2],
                [-2217.1, 3383.7],
                [-2221.2, 3370.7],
            ],
        ),
        Net(
            1.5,
            Mat::Charcoal,
            &[
                [-2221.2, 3370.7],
                [-2230.5, 3345.5],
                [-2235.8, 3329.0],
                [-2228.7, 3317.5],
                [-2221.2, 3307.4],
            ],
        ),
        Net(
            1.5,
            Mat::Charcoal,
            &[
                [-2275.7, 3321.2],
                [-2264.1, 3338.9],
                [-2305.2, 3365.6],
                [-2271.6, 3414.5],
                [-2239.9, 3468.3],
                [-2219.3, 3457.5],
            ],
        ),
    ],
    set: &[
        Fix(
            Set::Tower(C(0x3a3f42), C(0xd8b02c), C(0x3a3f42)),
            [-2220.8, 3341.4, 15.0],
        ),
        Fix(Set::Swings(2, C(0x6a5f52)), [-2226.1, 3332.0, -20.0]),
        Fix(Set::Shelter(7.6, 7.6, 2.6, 4.3, C(0x2f5a48)), [-2215.6, 3354.8, 30.0]),
        Fix(Set::Table, [-2217.1, 3354.1, 30.0]),
        Fix(Set::Table, [-2213.7, 3355.7, 30.0]),
        Fix(Set::Grill, [-2214.9, 3348.5, 0.0]),
    ],
    walk: ([-2206.3, 3347.3], [-2215.6, 3352.9], 60.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-2215.6, 3354.8), false);
