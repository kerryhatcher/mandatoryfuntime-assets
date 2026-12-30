//! 337 Orange St: a pale house of about 1890 with two storeys under a hipped roof, a red door and a porch on round white columns, behind an oak and a clipped hedge.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0010"],
    address: "337 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale boards, porch, round columns, rail, red door, steps, low concrete wall, hedge, oak",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Chimney, roof, shed",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-916.5, 44.0));

pub static HOME: Home = Home {
    at: [-906.26, 47.41, -105.4],
    floor: 42.79,
    coat: Coat {
        wall: C(0xdedfda),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f4ef),
        shutter: C(0x2a302e),
        roof: C(0x7c7a76),
        door: C(0xa22c26),
    },
    parts: &[
        Part::new([0.8, 2.4, 9.8, 19.0], 7.0, 0.35, Crown::Hip(10.0)),
        Part::new([2.2, 19.0, 8.0, 21.7], 2.7, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
        Part::new([1.59, 25.83, 4.33, 32.79], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.3, 5.3], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Back(19.0),
            &[
                sash(&[8.9], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[2.3, 5.3, 8.3], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[4.06, 7.38, 10.7, 14.02, 17.34], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.06, 7.38, 10.7, 14.02, 17.34], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Right(9.8),
            &[
                sash(&[4.06, 7.38, 10.7, 14.02, 17.34], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.06, 7.38, 10.7, 14.02, 17.34], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Back(21.7),
            &[
                hole(Kind::Glazed, &[6.55], 0.45, [0.0, 2.1]),
                sash(&[3.65], 0.46, [0.65, 2.35]).panes([2, 2]),
            ],
        ),
        (On::Left(2.2), &[sash(&[20.35], 0.46, [0.65, 2.35]).panes([2, 2])]),
        (On::Right(8.0), &[sash(&[20.35], 0.46, [0.65, 2.35]).panes([2, 2])]),
        (On::Front(25.83), &[hole(Kind::Garage, &[2.96], 1.12, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.0, 10.6, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [1.1, 0.3],
                [4.17, 0.3],
                [6.55, 0.3],
                [8.65, 0.3],
                [10.3, 0.3],
                [1.1, 2.3],
                [10.3, 2.3],
            ],
            rails: &[
                &[[1.3, 0.3], [3.97, 0.3]],
                &[[4.37, 0.3], [6.35, 0.3]],
                &[[8.85, 0.3], [10.1, 0.3]],
                &[[1.1, 0.5], [1.1, 2.1]],
                &[[10.3, 0.5], [10.3, 2.1]],
            ],
            steps: &[([7.6, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.75, 21.7, 7.35, 22.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.55, 22.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.4, 7.0],
            half: [0.5, 0.4],
            top: 11.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [5.0, 14.6],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.6, -1.5], [7.6, -4.9]], 1.4)],
        trees: &[[-906.0, 37.0, 3.5, 16.6], [-940.0, 50.0, 2.5, 5.0]],
        lot: &[[-905.6, 35.0], [-948.9, 48.6], [-945.7, 59.1], [-902.4, 45.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
