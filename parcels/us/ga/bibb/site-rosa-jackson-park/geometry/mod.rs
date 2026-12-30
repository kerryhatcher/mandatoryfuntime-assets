//! The park at the Rosa Jackson Center on Maynard Street: the splash pad with its two houses, a playground, a court for basketball and a lawn.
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
    address: "Rosa Jackson Park, 1121 Maynard Street",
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
    name: "Rosa Jackson Park",
    areas: &[
        Area(
            Mat::Asphalt,
            3,
            &[[44.8, -2806.8], [70.0, -2825.4], [82.2, -2808.2], [57.4, -2790.0]],
        ),
        Area(
            Mat::Concrete,
            3,
            &[[38.0, -2788.2], [47.8, -2797.2], [55.6, -2785.8], [44.8, -2778.0]],
        ),
        Area(
            Mat::PaleBlue,
            4,
            &[[39.4, -2789.0], [47.8, -2795.2], [53.8, -2786.6], [45.2, -2781.0]],
        ),
        Area(
            Mat::Buff,
            3,
            &[[49.4, -2777.4], [57.4, -2783.0], [69.8, -2765.6], [61.8, -2759.4]],
        ),
        Area(
            Mat::Lawn,
            2,
            &[[57.4, -2789.4], [82.8, -2807.6], [98.0, -2790.0], [71.8, -2767.6]],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [29.4, -2792.6],
                [31.8, -2793.4],
                [34.8, -2791.6],
                [34.8, -2790.0],
                [32.8, -2788.8],
                [30.0, -2789.6],
            ],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            1.7,
            &[
                [38.6, -2816.8],
                [44.0, -2819.0],
                [45.6, -2817.0],
                [44.8, -2814.6],
                [32.4, -2802.6],
                [30.4, -2799.6],
                [31.0, -2796.6],
                [35.0, -2791.8],
                [38.8, -2788.4],
                [40.6, -2783.0],
                [44.6, -2776.6],
            ],
        ),
        Walk(Mat::Concrete, 1.5, &[[34.0, -2822.0], [38.4, -2816.6], [58.0, -2828.0]]),
        Walk(
            Mat::Concrete,
            1.6,
            &[[32.4, -2774.0], [44.8, -2776.4], [50.0, -2773.0], [62.4, -2757.6]],
        ),
    ],
    nets: &[
        Net(
            3.0,
            Mat::Charcoal,
            &[
                [48.6, -2809.2],
                [70.0, -2825.8],
                [82.8, -2808.4],
                [57.2, -2789.6],
                [44.4, -2806.4],
            ],
        ),
        Net(1.5, Mat::Charcoal, &[[43.6, -2804.2], [56.0, -2785.6], [70.2, -2766.4]]),
        Net(1.5, Mat::Charcoal, &[[31.0, -2794.8], [22.6, -2790.0], [33.6, -2773.8]]),
    ],
    set: &[
        Fix(Set::Basket(27.6, 14.6), [63.5, -2807.7, -36.0]),
        Fix(Set::Hoop, [76.2, -2816.8, 144.0]),
        Fix(Set::Hoop, [51.0, -2798.2, -36.0]),
        Fix(Set::Swings(2, C(0xdfe0dc)), [56.9, -2776.0, 55.0]),
        Fix(
            Set::Tower(C(0x9a4038), C(0xd8c9a4), C(0xb02a34)),
            [61.0, -2768.2, 235.0],
        ),
        Fix(Set::Tower(C(0x9a4038), C(0xd8c9a4), C(0xb02a34)), [64.4, -2768.0, 65.0]),
        Fix(Set::Bench, [40.6, -2781.8, 235.0]),
        Fix(Set::Bin, [47.8, -2777.2, 0.0]),
        // What throws the water on the pad: posts with buckets, and hoops to run through.
        Fix(Set::Post(0.09, 3.2, C(0xb03a34)), [44.8, -2782.9, 0.0]),
        Fix(Set::Post(0.09, 3.2, C(0xe0b83a)), [46.1, -2782.9, 0.0]),
        Fix(Set::Post(0.09, 3.2, C(0xd0562c)), [45.8, -2781.7, 0.0]),
        Fix(Set::Post(0.09, 3.4, C(0x3c8a6a)), [50.0, -2788.9, 0.0]),
        Fix(Set::Post(0.09, 2.8, C(0xc85a4a)), [46.9, -2787.4, 0.0]),
        Fix(Set::Table, [31.5, -2790.9, 35.0]),
        Fix(Set::Sign(2.4, 0.9, "ROSA JACKSON|PARK"), [32.8, -2777.8, 235.0]),
        Fix(Set::Lamp(4.6, 1), [46.6, -2816.8, 90.0]),
        Fix(Set::Lamp(4.6, 1), [43.2, -2811.0, 90.0]),
        Fix(Set::Lamp(4.6, 1), [35.4, -2803.6, 90.0]),
        Fix(Set::Lamp(4.6, 1), [31.8, -2799.2, 90.0]),
        Fix(Set::Lamp(4.6, 1), [43.0, -2776.8, 270.0]),
        Fix(Set::Lamp(11.0, 2), [58.2, -2818.8, 55.0]),
    ],
    walk: ([48.0, -2779.0], [58.0, -2795.0], 42.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(57.0, -2795.0), true);
