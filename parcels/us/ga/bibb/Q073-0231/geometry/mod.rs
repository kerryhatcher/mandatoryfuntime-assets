//! 596 Arlington Place: a yellow cottage of 1880 at the corner of Tinsley Place, with a gabled wing at its left and a porch at its right.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0231"],
    address: "596 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, gables with diamond vents, hood and small balcony of the front window, porch and its rail, brick steps and walk, hedge, low brick wall, side and back windows, back door under an awning",
            known: Known::Seen,
            from: "Photos of 2023 in a packet of the planning commission",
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

crate::home_detail!(Vec2::new(-1010.0, 630.4));

pub static HOME: Home = Home {
    at: [-1023.37, 625.39, 76.1],
    floor: 33.60,
    coat: Coat {
        wall: C(0xeed68e),
        boards: Some(0.14),
        base: C(0x2f4a38),
        trim: C(0xf4f1e8),
        shutter: C(0x20242a),
        roof: C(0x4d5650),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.2, 0.0, 7.8, 15.4], 4.3, 0.45, Crown::Deep(6.9)),
        Part::new([7.8, 5.2, 14.3, 15.4], 4.18, 0.02, Crown::Bare),
        Part::new([7.8, 2.4, 14.3, 15.4], 4.2, 0.45, Crown::Deep(6.4)).on(3.8),
        Part::new([1.2, 15.4, 14.3, 19.8], 3.4, 0.45, Crown::Shed(On::Front(0.0), 4.4)),
    ],
    // The hood and the small balcony of the front window.
    lumps: &[
        ([3.5, -0.55, 5.5, 0.05], 3.0, 3.3, C(0x4d5650)),
        ([3.6, -0.4, 5.4, 0.05], -0.1, 0.05, C(0xf4f1e8)),
        ([3.6, -0.4, 5.4, -0.34], 0.05, 0.6, C(0xf4f1e8)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[4.5], 0.46, [0.65, 2.75]).panes([3, 2]).shutters(),
                sash(&[4.5], 0.36, [4.65, 5.73]).panes([3, 2]),
            ],
        ),
        (On::Back(15.4), &[sash(&[4.5], 0.36, [4.65, 5.73]).panes([3, 2])]),
        (
            On::Left(1.2),
            &[sash(&[1.54, 4.62, 7.7, 10.78, 13.86], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (On::Right(7.8), &[sash(&[1.25, 3.75], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Front(5.2),
            &[
                hole(Kind::Glazed, &[8.9], 0.48, [0.0, 2.15]),
                sash(&[12.68], 0.46, [0.65, 2.75]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Right(14.3),
            &[sash(&[6.9, 10.3, 13.7], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Back(19.8),
            &[
                hole(Kind::Glazed, &[9.39], 0.45, [0.0, 2.1]),
                sash(&[2.84, 6.11, 12.66], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (On::Left(1.2), &[sash(&[17.6], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Right(14.3), &[sash(&[17.6], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Front(2.4), &[sash(&[11.05], 0.36, [4.55, 5.41]).panes([3, 2])]),
        (On::Back(15.4), &[sash(&[11.05], 0.36, [4.55, 5.41]).panes([3, 2])]),
    ],
    porches: &[
        Porch {
            deck: [7.8, 2.4, 14.3, 5.2],
            y: [-0.06, 3.8],
            beam: 0.35,
            over: 0.45,
            roof: Crown::Bare,
            post: Post::Square(0.13),
            posts: &[[8.1, 2.7], [11.05, 2.7], [14.0, 2.7], [14.0, 5.1]],
            rails: &[&[[11.25, 2.7], [13.8, 2.7]], &[[14.0, 2.9], [14.0, 4.9]]],
            steps: &[([8.9, 2.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.59, 19.8, 10.19, 20.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.39, 20.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.9, 11.5],
        half: [0.5, 0.4],
        top: 8.3,
        ink: C(0xa8432f),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.9, 0.9], [8.9, -7.75]], 1.4)],
        trees: &[
            [-980.5, 630.0, 3.0, 14.8],
            [-983.5, 611.0, 2.5, 7.1],
            [-999.0, 636.5, 1.5, 8.8],
            [-1015.0, 619.0, 2.0, 6.0],
            [-996.0, 616.0, 2.0, 4.4],
            [-992.5, 616.0, 2.0, 3.5],
            [-989.5, 614.0, 1.5, 4.7],
        ],
        lot: &[[-981.5, 609.9], [-1020.2, 620.3], [-1014.2, 641.4], [-976.0, 631.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
