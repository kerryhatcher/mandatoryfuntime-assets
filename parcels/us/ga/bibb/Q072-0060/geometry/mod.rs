//! 1043 Walnut Street: a house of 1890 with two storeys under a grey roof with gables.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0060"],
    address: "1043 Walnut St",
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
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-826.3, -236.5));

pub static HOME: Home = Home {
    at: [-832.25, -227.45, 1.5],
    floor: 22.63,
    coat: Coat {
        wall: C(0xdedacb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x83868a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.53, 1.25, 6.3, 15.1], 5.3, 0.35, Crown::Deep(7.8)),
        Part::new([6.3, 3.6, 12.1, 15.1], 5.3, 0.35, Crown::Hip(7.6)),
        Part::new([3.62, 15.1, 12.1, 17.47], 2.9, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
    ],
    walls: &[
        (
            On::Front(1.25),
            &[
                sash(&[1.97, 4.86], 0.42, [0.65, 2.25]),
                sash(&[1.97, 4.86], 0.42, [3.4, 4.85]),
                sash(&[3.42], 0.36, [5.65, 6.67]),
            ],
        ),
        (
            On::Back(15.1),
            &[
                sash(&[2.03], 0.42, [0.65, 2.25]),
                sash(&[2.03], 0.42, [3.4, 4.85]),
                sash(&[3.42], 0.36, [5.65, 6.67]),
            ],
        ),
        (
            On::Left(0.53),
            &[
                sash(&[2.98, 6.44, 9.91, 13.37], 0.42, [0.65, 2.25]),
                sash(&[2.98, 6.44, 9.91, 13.37], 0.42, [3.4, 4.85]),
            ],
        ),
        (On::Right(6.3), &[sash(&[2.35], 0.42, [0.65, 2.25])]),
        (
            On::Front(3.6),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[10.65], 0.42, [0.65, 2.25]),
            ],
        ),
        (
            On::Right(12.1),
            &[
                sash(&[5.04, 7.91, 10.79, 13.66], 0.42, [0.65, 2.25]),
                sash(&[5.04, 7.91, 10.79, 13.66], 0.42, [3.4, 4.85]),
            ],
        ),
        (
            On::Back(17.47),
            &[
                hole(Kind::Glazed, &[7.86], 0.45, [0.0, 2.1]),
                sash(&[5.03, 10.69], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(3.62), &[sash(&[16.29], 0.46, [0.65, 2.55])]),
        (On::Right(12.1), &[sash(&[16.29], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [6.3, 1.25, 12.1, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Turned(0.09),
            posts: &[[6.6, 1.55], [9.2, 1.55], [11.8, 1.55], [11.8, 3.5]],
            rails: &[&[[9.4, 1.55], [11.6, 1.55]], &[[11.8, 1.75], [11.8, 3.3]]],
            steps: &[([8.0, 1.25], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.06, 17.47, 8.66, 18.57],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.86, 18.57], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.9, 5.3],
            half: [0.5, 0.4],
            top: 8.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.2, 5.6],
            half: [0.5, 0.4],
            top: 8.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.0, -0.25], [8.0, -7.15]], 1.4)],
        trees: &[[-828.5, -252.5, 2.0, 3.4]],
        lot: &[[-823.2, -254.9], [-837.2, -254.2], [-836.5, -226.8], [-823.3, -226.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
