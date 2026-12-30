//! 643 Orange St: a wide building of 1906 with a red roof and a tall white porch across its front, parted into flats around a curved walk.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0649", "Q073-0304"],
    address: "643 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red hipped roof, chimneys, white roof over the porch, stepped sides, curved walk, planting, drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Two storeys of porch, one over the other: worked out from the height of its roof",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of flats with 2 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-750.1, 681.6));

pub static HOME: Home = Home {
    at: [-730.59, 686.93, -104.5],
    floor: 36.52,
    coat: Coat {
        wall: C(0xe6dfce),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf4f1e8),
        shutter: C(0x2a302e),
        roof: C(0x9a4a3e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.7, 3.3, 17.4, 34.0], 7.8, 0.35, Crown::Hip(11.4)),
        Part::new([0.0, 3.3, 2.7, 13.1], 7.8, 0.12, Crown::Flat(0.0)),
        Part::new([17.4, 3.3, 19.2, 23.0], 7.8, 0.12, Crown::Flat(0.0)),
        Part::new([10.1, 34.0, 13.8, 36.4], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([13.8, 31.0, 20.4, 36.4], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([-0.1, 3.2, 8.0, 13.2], 7.8, 0.35, Crown::Wide(10.8)).on(7.4),
        Part::new([12.0, 3.2, 19.3, 13.2], 7.8, 0.35, Crown::Wide(10.8)).on(7.4),
    ],
    walls: &[
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[10.0], 0.48, [0.0, 2.15]),
                sash(&[4.17, 7.11, 12.99, 15.93], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.17, 7.11, 10.05, 12.99, 15.93], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(34.0),
            &[
                sash(&[4.5, 8.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.5, 8.1, 15.55], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.7),
            &[
                sash(&[14.59, 17.58, 20.56, 23.55, 26.54, 29.52, 32.51], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.59, 17.58, 20.56, 23.55, 26.54, 29.52, 32.51], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(17.4),
            &[
                sash(&[24.23, 26.9, 29.57], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[24.29, 27.06, 29.84, 32.61], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.3),
            &[
                sash(&[1.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.35], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(13.1),
            &[
                sash(&[1.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.35], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.93, 8.2, 11.47], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.93, 8.2, 11.47], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.3),
            &[
                sash(&[18.3], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[18.3], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.0),
            &[
                sash(&[18.3], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[18.3], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(19.2),
            &[
                sash(&[4.94, 8.22, 11.51, 14.79, 18.07, 21.36], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.94, 8.22, 11.51, 14.79, 18.07, 21.36], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(36.4),
            &[
                sash(&[11.95], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[11.95], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Left(10.1),
            &[
                sash(&[35.2], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[35.2], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (On::Right(13.8), &[sash(&[35.2], 0.46, [3.95, 5.7]).panes([1, 1])]),
        (On::Front(31.0), &[sash(&[18.9], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Back(36.4),
            &[
                hole(Kind::Glazed, &[18.75], 0.45, [0.0, 2.1]),
                sash(&[15.45], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (
            On::Right(20.4),
            &[sash(&[32.35, 35.05], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.7, 0.0, 17.2, 3.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [3.0, 0.3],
                [5.78, 0.3],
                [8.56, 0.3],
                [11.34, 0.3],
                [14.12, 0.3],
                [16.9, 0.3],
                [3.0, 3.2],
                [16.9, 3.2],
            ],
            rails: &[
                &[[3.2, 0.3], [5.58, 0.3]],
                &[[5.98, 0.3], [8.36, 0.3]],
                &[[11.54, 0.3], [13.92, 0.3]],
                &[[14.32, 0.3], [16.7, 0.3]],
                &[[3.0, 0.5], [3.0, 3.0]],
                &[[16.9, 0.5], [16.9, 3.0]],
            ],
            steps: &[([10.0, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.95, 36.4, 19.55, 37.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([18.75, 37.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.9, 6.8],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.0, 21.6],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [15.2, 19.4],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.6, 27.0],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[
            [8.6, -3.6],
            [11.4, -3.6],
            [12.2, -6.0],
            [11.2, -8.6],
            [8.8, -8.6],
            [7.8, -6.0],
        ]],
        paths: &[
            (
                Mat::Concrete,
                &[[10.0, -1.6], [8.0, -3.0], [6.8, -6.0], [7.8, -9.4], [10.0, -11.0]],
                1.3,
            ),
            (
                Mat::Concrete,
                &[[10.0, -1.6], [12.0, -3.0], [13.2, -6.0], [12.2, -9.4], [10.0, -11.0]],
                1.3,
            ),
        ],
        trees: &[
            [-721.5, 685.5, 5.5, 10.4],
            [-720.0, 680.5, 5.5, 9.8],
            [-744.5, 692.0, 3.0, 9.4],
            [-736.5, 693.5, 2.5, 7.6],
        ],
        lot: &[[-719.8, 675.5], [-752.3, 684.6], [-749.0, 697.0], [-716.1, 687.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_643",
    storeys: &[[0.0, 2.9]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [9.05, 3.3, 10.95, 34.0],
        }, // hall
        Section {
            level: 0,
            plan: [2.7, 3.3, 9.05, 12.02],
        }, // living
        Section {
            level: 0,
            plan: [2.7, 12.02, 9.05, 19.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.7, 19.7, 9.05, 22.88],
        }, // bath
        Section {
            level: 0,
            plan: [2.7, 22.88, 9.05, 30.51],
        }, // bed
        Section {
            level: 0,
            plan: [2.7, 30.51, 9.05, 34.0],
        }, // store
        Section {
            level: 0,
            plan: [10.95, 3.3, 17.4, 12.02],
        }, // living
        Section {
            level: 0,
            plan: [10.95, 12.02, 17.4, 19.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.95, 19.7, 17.4, 22.88],
        }, // bath
        Section {
            level: 0,
            plan: [10.95, 22.88, 17.4, 30.51],
        }, // bed
        Section {
            level: 0,
            plan: [10.95, 30.51, 17.4, 34.0],
        }, // store
        Section {
            level: 0,
            plan: [17.4, 3.3, 19.2, 23.0],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 3.3, 2.7, 13.1],
        }, // bed
        Section {
            level: 0,
            plan: [10.1, 34.0, 13.8, 36.4],
        }, // store
        Section {
            level: 0,
            plan: [17.4, 31.0, 20.4, 34.0],
        }, // nook
        Section {
            level: 0,
            plan: [13.8, 34.0, 20.4, 36.4],
        }, // back room
    ],
};
