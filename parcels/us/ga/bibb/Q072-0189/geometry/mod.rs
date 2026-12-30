//! 1069 Bond Street: a butter-yellow cottage of about 1856 with a gabled wing at its left that has a slanted bay, a green door between lights and a porch on square posts behind a clipped hedge.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0189"],
    address: "1069 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, wing with its bay and round vent, porch, square posts, green door, brick walk, hedge, bird bath, lawn",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Grey roof, brick court behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-878.5, -138.0));

pub static HOME: Home = Home {
    at: [-885.98, -127.76, 0.8],
    floor: 36.48,
    coat: Coat {
        wall: C(0xe8d6a6),
        boards: Some(0.14),
        base: C(0xd8caa2),
        trim: C(0xf2ecd8),
        shutter: C(0x2a302e),
        roof: C(0x76797c),
        door: C(0x5d7a5a),
    },
    parts: &[
        Part::new([2.8, 4.4, 12.8, 17.5], 3.9, 0.35, Crown::Hip(6.4)),
        Part::new([2.8, 1.6, 7.2, 4.4], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 10.4, 2.8, 17.5], 3.0, 0.35, Crown::Shed(On::Right(0.0), 3.9)),
        Part::new([2.6, 1.5, 7.4, 9.0], 3.9, 0.4, Crown::Deep(6.2)).on(3.6),
    ],
    turrets: &[Turret {
        middle: [5.0, 1.6],
        r: 1.5,
        sides: 8,
        from: None,
        eaves: 3.2,
        peak: 3.4,
        windows: &[(0, [0.7, 2.6]), (1, [0.7, 2.6]), (7, [0.7, 2.6])],
    }],
    walls: &[
        (On::Front(4.4), &[hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(17.5),
            &[
                hole(Kind::Glazed, &[7.8], 0.45, [0.0, 2.1]),
                sash(&[4.47, 11.13], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (On::Left(2.8), &[sash(&[5.85, 8.75], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Right(12.8),
            &[sash(&[6.04, 9.31, 12.59, 15.86], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Left(2.8), &[sash(&[3.0], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(7.2), &[sash(&[3.0], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Front(10.4), &[sash(&[1.4], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Back(17.5), &[sash(&[1.4], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Left(0.0),
            &[sash(&[12.18, 15.72], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (On::Front(4.4), &[sash(&[10.4, 12.2], 0.46, [0.2, 2.6]).panes([2, 2])]),
        (On::Front(1.5), &[hole(Kind::Arched(1), &[5.0], 0.25, [4.6, 4.65])]),
    ],
    porches: &[
        Porch {
            deck: [7.2, 1.0, 13.9, 4.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[7.5, 1.3], [10.55, 1.3], [13.6, 1.3], [13.6, 4.3]],
            steps: &[([8.4, 1.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.0, 17.5, 8.6, 18.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.8, 18.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [11.5, 8.3],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.4, -0.5], [8.4, -6.15]], 1.9)],
        shrubs: &[
            ([3.0, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([3.9, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([4.8, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([5.7, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([6.6, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([10.2, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([11.1, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([12.0, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([12.9, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([13.8, 0.2], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[[-878.5, -158.5, 7.0, 16.3]],
        lot: &[[-877.6, -158.7], [-895.9, -158.7], [-885.8, -123.6], [-867.6, -123.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "bond_st_1069",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.15, 4.4, 9.35, 17.5],
        }, // hall
        Section {
            level: 0,
            plan: [2.8, 4.4, 7.15, 8.05],
        }, // living
        Section {
            level: 0,
            plan: [2.8, 8.05, 7.15, 12.29],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.8, 12.29, 7.15, 14.14],
        }, // bath
        Section {
            level: 0,
            plan: [2.8, 14.14, 7.15, 17.5],
        }, // bed
        Section {
            level: 0,
            plan: [9.35, 4.4, 12.8, 8.62],
        }, // dining
        Section {
            level: 0,
            plan: [9.35, 8.62, 12.8, 13.28],
        }, // bed
        Section {
            level: 0,
            plan: [9.35, 13.28, 12.8, 15.16],
        }, // bath
        Section {
            level: 0,
            plan: [9.35, 15.16, 12.8, 17.5],
        }, // bath
        Section {
            level: 0,
            plan: [2.8, 1.6, 7.2, 4.4],
        }, // bed
    ],
};
