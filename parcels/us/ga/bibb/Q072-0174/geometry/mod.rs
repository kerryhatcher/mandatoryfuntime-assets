//! 1125 Walnut Street: a house of 1890 with two storeys at the corner of Orange Street, now an office, with a small car park.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0174"],
    address: "1125 Walnut St",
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
            what: "Grey roof with wings, the walk with steps, the concrete car park with its lines",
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

crate::home_detail!(Vec2::new(-997.0, -232.8));

pub static HOME: Home = Home {
    at: [-1005.41, -224.27, -17.0],
    floor: 25.64,
    coat: Coat {
        wall: C(0xe2decf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86898b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.45, 2.6, 12.2, 8.39], 4.9, 0.35, Crown::Wide(7.2)),
        Part::new([12.2, 0.76, 17.75, 12.54], 5.0, 0.35, Crown::Deep(8.0)),
        Part::new([7.19, 8.39, 12.2, 12.54], 4.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[1.92, 4.86, 10.73], 0.42, [0.65, 2.05]),
            ],
        ),
        (
            On::Back(8.39),
            &[
                sash(&[2.1, 5.4], 0.42, [0.65, 2.05]),
                sash(&[2.1, 5.4], 0.42, [3.2, 4.45]),
            ],
        ),
        (
            On::Left(0.45),
            &[
                sash(&[4.05, 6.94], 0.42, [0.65, 2.05]),
                sash(&[4.05, 6.94], 0.42, [3.2, 4.45]),
                sash(&[5.5], 0.36, [5.25, 6.17]),
            ],
        ),
        (On::Right(12.2), &[sash(&[5.5], 0.36, [5.25, 6.17])]),
        (
            On::Front(0.76),
            &[
                sash(&[13.59, 16.36], 0.42, [0.65, 2.1]),
                sash(&[13.59, 16.36], 0.42, [3.25, 4.55]),
                sash(&[14.97], 0.36, [5.35, 6.45]),
            ],
        ),
        (
            On::Back(12.54),
            &[
                hole(Kind::Glazed, &[16.36], 0.45, [0.0, 2.1]),
                sash(&[13.59], 0.42, [0.65, 2.1]),
                sash(&[13.59, 16.36], 0.42, [3.25, 4.55]),
                sash(&[14.97], 0.36, [5.35, 6.45]),
            ],
        ),
        (On::Left(12.2), &[sash(&[1.56], 0.42, [0.65, 2.1])]),
        (
            On::Right(17.75),
            &[
                sash(&[2.23, 5.18, 8.12, 11.07], 0.42, [0.65, 2.1]),
                sash(&[2.23, 5.18, 8.12, 11.07], 0.42, [3.25, 4.55]),
            ],
        ),
        (On::Back(12.54), &[sash(&[8.44, 10.95], 0.46, [0.65, 2.75])]),
        (On::Left(7.19), &[sash(&[10.46], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.45, 0.5, 12.2, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.4),
            post: Post::Square(0.14),
            posts: &[
                [0.75, 0.8],
                [3.54, 0.8],
                [6.32, 0.8],
                [9.11, 0.8],
                [11.9, 0.8],
                [0.75, 2.5],
            ],
            rails: &[
                &[[0.95, 0.8], [3.34, 0.8]],
                &[[3.74, 0.8], [6.12, 0.8]],
                &[[9.31, 0.8], [11.7, 0.8]],
                &[[0.75, 1.0], [0.75, 2.3]],
            ],
            steps: &[([8.0, 0.5], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [15.56, 12.54, 17.16, 13.64],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[15.62, 12.59], [15.62, 13.58], [17.1, 13.58], [17.1, 12.59]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Concrete,
            &[[18.6, -8.4], [25.4, -9.2], [25.4, 4.6], [20.6, 4.6], [18.6, 0.4]],
        )],
        paths: &[(Mat::Concrete, &[[8.0, -1.0], [8.0, -12.15]], 1.4)],
        fences: &[(&[[-4.4, -7.1], [1.3, -8.0]], 1.6, Fence::Mesh)],
        lot: &[[-984.1, -243.7], [-1023.9, -231.7], [-1018.8, -213.0], [-978.1, -221.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
