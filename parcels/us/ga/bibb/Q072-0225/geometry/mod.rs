//! 261 College Street: a house in the Italian manner from about 1854, far back behind its lawn, under a low red metal roof.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0225"],
    address: "261 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Uneven front with a gabled part that stands out, balcony over the arched front door, brackets in pairs under deep eaves, sashes in pairs with two panes, bay window at the back of the south side, one home again since 2003",
            known: Known::Seen,
            from: "Description in Macon Magazine, and the edge of a photo of the house next door, 2019, University of North Florida",
        },
        Evidence {
            what: "The places and sizes of doors and windows, and the colours: no photo of the front was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: the county lists one dwelling, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1093.0, -36.5));

pub static HOME: Home = Home {
    at: [-1079.30, -31.97, -105.8],
    floor: 37.75,
    coat: Coat {
        wall: C(0xe8e5da),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2f4438),
        roof: C(0x8e3b32),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.0, 4.5, 14.9, 17.5],
            8.35,
            0.7,
            Crown::Deck([3.0, 7.4, 11.6, 14.4], 10.05),
        )
        .brackets(),
        Part::new([4.4, 0.1, 9.7, 4.5], 8.35, 0.7, Crown::Deep(9.75)).brackets(),
        Part::new([9.7, 1.1, 14.8, 4.5], 8.15, 0.6, Crown::Flat(0.0)),
        Part::new([14.9, 8.8, 17.0, 15.5], 8.15, 0.5, Crown::Shed(On::Left(0.0), 8.75)),
        Part::new([5.9, 17.5, 11.1, 18.1], 7.95, 0.2, Crown::Flat(0.0)),
        Part::new([11.1, 17.5, 16.5, 23.9], 3.05, 0.35, Crown::Hip(4.05)),
    ],
    // The bay window at the back of the south side.
    turrets: &[Turret {
        middle: [0.0, 13.6],
        r: 1.5,
        sides: 8,
        from: None,
        eaves: 3.05,
        peak: 3.45,
        windows: &[(5, [0.6, 2.7]), (6, [0.6, 2.7]), (7, [0.6, 2.7])],
    }],
    walls: &[
        (
            On::Front(0.1),
            &[
                hole(Kind::Arched(2), &[7.05], 0.62, [0.0, 2.3]).head(Head::Hood),
                hole(Kind::Glazed, &[7.05], 0.55, [4.55, 6.9]).head(Head::Cornice),
            ],
        ),
        (
            On::Front(4.5),
            &[
                sash(&[1.6, 2.8], 0.45, [0.4, 3.0]).panes([2, 1]).head(Head::Cornice),
                sash(&[1.6, 2.8], 0.45, [4.9, 7.2]).panes([2, 1]).head(Head::Cornice),
            ],
        ),
        (
            On::Front(1.1),
            &[
                sash(&[11.6, 12.8], 0.45, [0.4, 3.0]).panes([2, 1]).head(Head::Cornice),
                sash(&[11.6, 12.8], 0.45, [4.9, 7.2]).panes([2, 1]).head(Head::Cornice),
            ],
        ),
        (
            On::Right(14.9),
            &[
                sash(&[5.8, 7.4], 0.48, [0.5, 2.9]).panes([2, 1]),
                sash(&[5.8, 7.4], 0.48, [4.9, 7.1]).panes([2, 1]),
            ],
        ),
        (
            On::Right(17.0),
            &[
                sash(&[10.37, 12.3, 14.23], 0.48, [0.5, 2.9]).panes([2, 1]),
                sash(&[10.37, 12.3, 14.23], 0.48, [4.9, 7.1]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[6.47, 9.43, 12.38, 15.33], 0.48, [4.9, 7.1]).panes([2, 1]),
                sash(&[6.4, 9.2], 0.48, [0.5, 2.9]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.5),
            &[
                sash(&[1.8, 4.2], 0.48, [0.6, 2.8]).panes([2, 1]),
                sash(&[1.8, 4.2], 0.48, [4.9, 7.1]).panes([2, 1]),
            ],
        ),
        (
            On::Back(18.1),
            &[
                sash(&[7.5, 9.7], 0.48, [4.9, 7.1]).panes([2, 1]),
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.1]),
            ],
        ),
        (On::Right(16.5), &[sash(&[19.65, 22.15], 0.48, [0.7, 2.6])]),
        (On::Back(23.9), &[sash(&[12.7, 14.9], 0.48, [0.7, 2.6])]),
    ],
    porches: &[
        Porch {
            deck: [5.0, -1.5, 9.1, 0.1],
            y: [-0.06, 3.4],
            beam: 0.45,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.16),
            posts: &[[5.3, -1.2], [8.8, -1.2]],
            crest: &[&[[5.2, 0.0], [5.2, -1.3], [8.9, -1.3], [8.9, 0.0]]],
            steps: &[([7.05, -1.5], On::Front(0.0), 2.2, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.4, 1.6, 4.4, 4.5],
            y: [-0.06, 3.27],
            beam: 0.45,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.16),
            posts: &[[0.7, 1.9], [2.4, 1.9], [4.1, 1.9]],
            rails: &[
                &[[0.7, 4.4], [0.7, 2.1]],
                &[[0.9, 1.9], [2.2, 1.9]],
                &[[2.6, 1.9], [3.9, 1.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.9, 18.1, 9.9, 20.0],
            y: [-0.06, 2.6],
            beam: 0.3,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.1),
            posts: &[[7.1, 19.8], [9.7, 19.8]],
            steps: &[([8.4, 20.0], On::Back(0.0), 1.5, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.6, 9.6],
            half: [0.4, 0.6],
            top: 11.25,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.4, 12.0],
            half: [0.4, 0.6],
            top: 11.25,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[0.4, 0.2], [4.2, 0.2], [4.2, 1.5], [0.4, 1.5]],
            &[[10.0, -0.4], [14.6, -0.4], [14.6, 1.0], [10.0, 1.0]],
        ],
        paths: &[(
            Mat::Concrete,
            &[
                [21.6, -14.6],
                [18.4, -8.6],
                [12.6, -5.2],
                [7.0, -4.2],
                [1.4, -5.2],
                [-3.4, -8.4],
                [-6.4, -14.0],
            ],
            3.0,
        )],
        hedges: &[
            (&[[0.8, 0.9], [4.0, 0.9]], 0.7, 0.7),
            (&[[10.4, 0.3], [14.4, 0.3]], 0.7, 0.7),
        ],
        fences: &[
            (&[[23.4, 25.6], [21.2, 24.0], [17.0, 23.7]], 1.8, Fence::Boards),
            (&[[23.6, 54.0], [22.5, 51.5], [22.3, 42.4]], 1.8, Fence::Boards),
        ],
        coolers: &[[17.6, 18.4]],
        trees: &[
            [-1101.0, -24.4, 5.0, 22.0],
            [-1107.0, -29.0, 6.0, 25.2],
            [-1121.5, -31.0, 7.0, 25.3],
            [-1068.8, -40.8, 6.0, 24.3],
            [-1071.3, -29.8, 6.0, 20.4],
            [-1133.0, -29.5, 2.5, 21.0],
            [-1113.0, -36.5, 5.0, 23.3],
            [-1126.0, -41.5, 3.5, 21.0],
            [-1127.5, -35.6, 5.0, 20.7],
            [-1132.0, -21.0, 3.5, 20.9],
            [-1116.0, -20.0, 3.0, 18.5],
            [-1126.5, -15.5, 4.5, 17.9],
        ],
        lot: &[[-1070.2, -58.0], [-1138.4, -41.0], [-1131.7, -11.6], [-1062.7, -28.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_261",
    storeys: &[[0.0, 3.7], [4.1, 7.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.85, 4.5, 8.25, 17.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 4.5, 5.85, 10.26],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 10.26, 5.85, 12.56],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 12.56, 5.85, 17.5],
        }, // study
        Section {
            level: 0,
            plan: [8.25, 4.5, 14.9, 11.41],
        }, // living
        Section {
            level: 0,
            plan: [8.25, 11.41, 14.9, 17.5],
        }, // kitchen
        Section {
            level: 0,
            plan: [4.4, 0.1, 9.7, 4.5],
        }, // family
        Section {
            level: 0,
            plan: [9.7, 1.1, 14.8, 4.5],
        }, // study
        Section {
            level: 0,
            plan: [14.9, 8.8, 17.0, 15.5],
        }, // laundry
        Section {
            level: 1,
            plan: [5.85, 4.5, 8.25, 15.3],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 4.5, 5.85, 8.07],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 8.07, 5.85, 13.07],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 13.07, 5.85, 17.5],
        }, // study
        Section {
            level: 1,
            plan: [8.25, 4.5, 14.9, 8.07],
        }, // bath
        Section {
            level: 1,
            plan: [8.25, 8.07, 14.9, 13.07],
        }, // bed
        Section {
            level: 1,
            plan: [8.25, 13.07, 14.9, 17.5],
        }, // study
        Section {
            level: 1,
            plan: [4.4, 0.1, 9.7, 4.5],
        }, // bed
        Section {
            level: 1,
            plan: [9.7, 1.1, 14.8, 4.5],
        }, // bed
        Section {
            level: 1,
            plan: [5.85, 15.3, 8.25, 17.5],
        }, // bath
    ],
};
