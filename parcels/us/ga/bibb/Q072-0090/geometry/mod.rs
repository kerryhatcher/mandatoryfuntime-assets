//! 1087 Walnut Street: a house of 1890 with a gabled wing at its left and a flat white porch roof, now flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0090"],
    address: "1087 Walnut St",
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
            what: "Grey roof with gables, white porch roof, walk and shrubs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of a studio with one bath, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-931.1, -232.1));

pub static HOME: Home = Home {
    at: [-938.66, -224.83, -0.1],
    floor: 26.10,
    coat: Coat {
        wall: C(0xdcdacd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x84878a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.38, 0.0, 5.2, 14.6], 3.9, 0.35, Crown::Deep(7.2)),
        Part::new([5.2, 2.8, 13.23, 14.6], 3.9, 0.35, Crown::Wide(6.9)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[1.59, 4.0], 0.46, [0.65, 2.75]),
                sash(&[2.79], 0.36, [4.25, 5.35]),
            ],
        ),
        (
            On::Back(14.6),
            &[
                sash(&[1.59, 4.0], 0.46, [0.65, 2.75]),
                sash(&[2.79], 0.36, [4.25, 5.35]),
            ],
        ),
        (
            On::Left(0.38),
            &[sash(&[1.46, 4.38, 7.3, 10.22, 13.14], 0.46, [0.65, 2.75])],
        ),
        (On::Right(5.2), &[sash(&[1.3], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.8),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[9.21, 11.89], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(14.6),
            &[
                hole(Kind::Glazed, &[9.21], 0.45, [0.0, 2.1]),
                sash(&[6.54, 11.89], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(5.2), &[sash(&[8.7], 0.36, [4.25, 5.35])]),
        (
            On::Right(13.23),
            &[
                sash(&[4.28, 7.23, 10.18, 13.12], 0.46, [0.65, 2.75]),
                sash(&[8.7], 0.36, [4.25, 5.35]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.2, 0.0, 13.23, 2.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[5.5, 0.3], [8.05, 0.3], [10.45, 0.3], [12.93, 0.3], [12.93, 2.7]],
            rails: &[
                &[[8.25, 0.3], [10.25, 0.3]],
                &[[10.65, 0.3], [12.73, 0.3]],
                &[[12.93, 0.5], [12.93, 2.5]],
            ],
            steps: &[([7.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.41, 14.6, 10.02, 15.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.21, 15.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.3, 5.6],
        half: [0.5, 0.4],
        top: 8.0,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.5], [7.0, -5.4]], 1.4)],
        fences: &[(&[[0.2, 16.4], [9.9, 15.4]], 1.6, Fence::Boards)],
        trees: &[[-931.0, -254.0, 3.0, 22.5], [-930.5, -246.0, 3.5, 22.1]],
        lot: &[
            [-925.9, -259.7],
            [-940.5, -259.1],
            [-940.2, -245.4],
            [-943.0, -245.2],
            [-942.0, -227.0],
            [-925.8, -227.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1087",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.2, 2.8, 7.75, 14.6],
        }, // hall
        Section {
            level: 0,
            plan: [7.75, 2.8, 13.23, 9.51],
        }, // studio
        Section {
            level: 0,
            plan: [7.75, 9.51, 13.23, 14.6],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.38, 0.0, 5.2, 14.6],
        }, // laundry
    ],
};
