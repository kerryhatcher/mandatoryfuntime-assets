//! 1019 Walnut Street: a tall house of 1890 under a grey hip roof, with low wings behind and a red brick court for cars in front.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0065"],
    address: "1019 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The red brick court and the wooden deck behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-728.8, -239.9));

pub static HOME: Home = Home {
    at: [-732.22, -230.52, -0.3],
    floor: 15.98,
    coat: Coat {
        wall: C(0xd9d4c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86888a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.41, 0.0, 8.16, 10.45], 6.6, 0.35, Crown::Hip(9.7)),
        Part::new([0.41, 10.45, 8.16, 13.28], 2.6, 0.35, Crown::Shed(On::Left(0.0), 4.4)),
        Part::new([0.1, 13.28, 6.61, 16.48], 2.6, 0.35, Crown::Shed(On::Left(0.0), 4.2)),
        Part::new([0.1, 16.48, 4.63, 18.9], 2.6, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[2.35], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.41),
            &[
                sash(&[1.74, 5.22, 8.71], 0.46, [0.65, 2.55]),
                sash(&[1.74, 5.22, 8.71], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(8.16),
            &[
                sash(&[1.74, 5.22, 8.71], 0.46, [0.65, 2.55]),
                sash(&[1.74, 5.22, 8.71], 0.46, [4.05, 5.8]),
            ],
        ),
        (On::Back(13.28), &[sash(&[7.39], 0.42, [0.65, 2.25])]),
        (On::Left(0.41), &[sash(&[11.86], 0.42, [0.65, 2.25])]),
        (On::Right(8.16), &[sash(&[11.86], 0.42, [0.65, 2.25])]),
        (On::Back(16.48), &[sash(&[5.56], 0.42, [0.65, 2.25])]),
        (On::Left(0.1), &[sash(&[14.88], 0.42, [0.65, 2.25])]),
        (On::Right(6.61), &[sash(&[14.88], 0.42, [0.65, 2.25])]),
        (On::Back(18.9), &[hole(Kind::Glazed, &[2.37], 0.45, [0.0, 2.1])]),
        (On::Left(0.1), &[sash(&[17.69], 0.42, [0.65, 2.25])]),
        (On::Right(4.63), &[sash(&[17.69], 0.42, [0.65, 2.25])]),
    ],
    porches: &[
        Porch {
            deck: [1.0, -1.6, 7.4, 0.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(3.7),
            post: Post::Turned(0.09),
            posts: &[[1.3, -1.3], [4.2, -1.3], [7.1, -1.3], [1.3, -0.1], [7.1, -0.1]],
            rails: &[
                &[[1.5, -1.3], [4.0, -1.3]],
                &[[1.3, -1.1], [1.3, -0.3]],
                &[[7.1, -1.1], [7.1, -0.3]],
            ],
            steps: &[([5.4, -1.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.57, 18.9, 3.17, 20.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.37, 20.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[-0.6, -10.4], [7.4, -10.4], [7.4, -3.2], [-0.6, -3.2]])],
        paths: &[(Mat::Concrete, &[[5.4, -3.1], [5.4, -10.75]], 1.4)],
        trees: &[
            [-734.5, -253.5, 7.0, 18.4],
            [-735.0, -237.5, 4.0, 13.6],
            [-735.5, -245.0, 4.0, 13.8],
        ],
        lot: &[
            [-726.5, -254.3],
            [-737.7, -254.3],
            [-738.1, -229.3],
            [-726.5, -228.9],
            [-726.8, -234.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
