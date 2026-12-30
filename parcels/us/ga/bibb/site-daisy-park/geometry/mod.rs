//! Daisy Park, with its court for basketball between Oglethorpe Street and the hospital.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Daisy Park, 970 Daisy Park",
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
    name: "Daisy Park",
    areas: &[
        Area(
            Mat::Asphalt,
            3,
            &[[-670.0, 705.4], [-639.0, 691.2], [-631.3, 707.0], [-663.0, 719.6]],
        ),
        Area(
            Mat::Concrete,
            4,
            &[[-670.0, 705.4], [-668.6, 704.8], [-661.8, 719.1], [-663.0, 719.6]],
        ),
        Area(
            Mat::Concrete,
            4,
            &[[-639.2, 691.4], [-637.6, 690.9], [-631.3, 706.0], [-632.6, 706.9]],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-645.6, 680.9],
                [-637.0, 677.4],
                [-630.0, 689.6],
                [-638.8, 691.2],
                [-641.2, 690.4],
            ],
        ),
        Area(
            Mat::Mulch,
            2,
            &[
                [-604.5, 681.0],
                [-572.5, 681.0],
                [-576.0, 687.0],
                [-588.0, 694.0],
                [-604.5, 699.0],
            ],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            1.3,
            &[
                [-653.4, 671.0],
                [-653.4, 674.5],
                [-651.8, 678.4],
                [-649.0, 680.8],
                [-645.6, 680.4],
            ],
        ),
        Walk(Mat::Concrete, 1.9, &[[-644.6, 680.4], [-632.4, 674.6], [-632.2, 670.8]]),
    ],
    nets: &[
        Net(3.0, Mat::Charcoal, &[[-641.4, 691.6], [-670.2, 705.2], [-663.2, 720.2]]),
        Net(3.0, Mat::Charcoal, &[[-637.0, 691.2], [-630.6, 706.6]]),
    ],
    lows: &[Low(0.35, 0.45, Mat::Concrete, &[[-645.8, 681.2], [-641.4, 690.2]])],
    set: &[
        Fix(Set::Basket(25.6, 14.0), [-650.6, 706.8, -23.5]),
        Fix(Set::Hoop, [-663.4, 712.1, -23.5]),
        Fix(Set::Hoop, [-637.9, 700.9, 156.5]),
        Fix(Set::Table, [-626.2, 684.6, 80.0]),
        Fix(Set::Bin, [-663.6, 718.0, 0.0]),
        Fix(Set::Sign(1.6, 0.9, "DAISY PARK"), [-636.0, 679.4, 10.0]),
    ],
    walk: ([-645.0, 675.0], [-650.0, 698.0], 32.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-650.6, 700.0), true);
