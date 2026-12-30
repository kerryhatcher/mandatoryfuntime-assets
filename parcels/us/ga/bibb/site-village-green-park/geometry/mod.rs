//! Village Green Park: a wide lawn with a play ground and a shelter south of Village Green Drive, and the old courts north of it.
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
    address: "Village Green Park, 2785 Village Green Drive",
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
    name: "Village Green Park",
    areas: &[
        Area(
            Mat::Concrete,
            2,
            &[
                [-2847.3, 9620.5],
                [-2847.0, 9618.9],
                [-2844.5, 9619.3],
                [-2844.8, 9620.9],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[
                [-2872.3, 9456.7],
                [-2843.5, 9439.6],
                [-2824.7, 9459.2],
                [-2850.3, 9477.4],
                [-2857.8, 9478.2],
            ],
        ),
        Area(
            Mat::Dirt,
            2,
            &[
                [-2870.6, 9558.0],
                [-2855.7, 9556.9],
                [-2836.5, 9575.1],
                [-2823.7, 9590.0],
                [-2819.4, 9600.7],
                [-2825.8, 9607.1],
                [-2836.5, 9602.8],
                [-2845.0, 9581.5],
                [-2866.3, 9568.7],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-2804.5, 9587.9],
                [-2798.1, 9583.6],
                [-2790.6, 9592.1],
                [-2790.0, 9599.6],
                [-2797.0, 9601.7],
                [-2804.9, 9597.5],
            ],
        ),
    ],
    set: &[
        Fix(Set::Basket(24.0, 13.0), [-2848.2, 9458.4, 41.0]),
        Fix(
            Set::Tower(C(0x6a5a48), C(0x2c56a0), C(0x2c56a0)),
            [-2795.1, 9595.5, 70.0],
        ),
        Fix(Set::Swings(1, C(0x6a5a48)), [-2801.1, 9593.4, 95.0]),
        Fix(Set::Shelter(7.4, 6.4, 2.5, 4.0, C(0x2f5a48)), [-2804.5, 9576.8, 0.0]),
        Fix(Set::Table, [-2806.0, 9576.8, 90.0]),
        Fix(Set::Table, [-2802.8, 9576.8, 90.0]),
        Fix(Set::Table, [-2848.0, 9631.3, 115.0]),
    ],
    walk: ([-2827.9, 9611.3], [-2821.5, 9600.7], 62.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-2804.5, 9576.8), false);
