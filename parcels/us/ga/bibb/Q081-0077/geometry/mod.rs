//! 984 Spring Street: a sage-grey cottage of about 1880 on red brick, with a gabled wing at its left, a porch with a sawn rail and an iron fence with an arched gate. Its front looks away from Spring Street.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0077"],
    address: "984 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, cream trim, dark green sashes, wing with tall windows, porch, square posts, brackets, sawn rail, tall door, brick steps, iron fence and gate, gravel, crape myrtles, drive",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Pale metal roof on its middle, wing behind, boardwalk",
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

crate::home_detail!(Vec2::new(-547.8, 1129.2));

pub static HOME: Home = Home {
    at: [-554.30, 1118.37, 115.4],
    floor: 38.44,
    coat: Coat {
        wall: C(0xb3b8a6),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xeee6cf),
        shutter: C(0x2a302e),
        roof: C(0x5e6266),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.4, 3.2, 11.9, 13.6],
            4.2,
            0.35,
            Crown::Deck([2.6, 5.4, 9.8, 9.6], 7.4),
        ),
        Part::new([0.6, 0.6, 5.2, 3.2], 4.2, 0.12, Crown::Flat(0.0)),
        Part::new([4.9, 13.6, 13.8, 21.2], 3.8, 0.35, Crown::Hip(5.8)),
        Part::new([0.5, 0.5, 5.3, 8.0], 4.2, 0.4, Crown::Deep(7.0)).on(3.9),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (On::Back(13.6), &[sash(&[2.6], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(0.4),
            &[sash(&[4.93, 8.4, 11.87], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(11.9),
            &[sash(&[4.93, 8.4, 11.87], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Left(0.6), &[sash(&[1.9], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(5.2), &[sash(&[1.9], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Front(13.6), &[sash(&[12.85], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(21.2),
            &[
                hole(Kind::Glazed, &[9.35], 0.45, [0.0, 2.1]),
                sash(&[6.38, 12.32], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (On::Left(4.9), &[sash(&[15.5, 19.3], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Right(13.8),
            &[sash(&[15.5, 19.3], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Front(3.2), &[sash(&[9.0, 10.4], 0.42, [0.4, 2.7]).panes([3, 2])]),
        (On::Front(0.6), &[sash(&[2.0, 3.8], 0.46, [0.4, 2.9]).panes([2, 2])]),
    ],
    porches: &[
        Porch {
            deck: [5.2, 0.6, 11.9, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.11),
            posts: &[[5.5, 0.9], [8.55, 0.9], [11.6, 0.9], [11.6, 3.1]],
            rails: &[&[[8.75, 0.9], [11.4, 0.9]], &[[11.6, 1.1], [11.6, 2.9]]],
            steps: &[([6.6, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.55, 21.2, 10.15, 22.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.35, 22.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.6, 9.8],
        half: [0.5, 0.4],
        top: 8.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.6, -0.9], [6.6, -6.3]], 1.3)],
        trees: &[[-539.0, 1126.5, 2.0, 14.8], [-545.0, 1120.0, 3.5, 10.5]],
        lot: &[[-532.1, 1124.1], [-552.7, 1114.6], [-561.5, 1134.0], [-540.6, 1142.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
