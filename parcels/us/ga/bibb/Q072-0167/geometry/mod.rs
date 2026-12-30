//! 1125 Bond Street: the house of 1890 where the guitarist Duane Allman lived upstairs with his family, in coral boards, with a slanted bay of two storeys, and a porch round its right side. A plaque tells of it.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0167"],
    address: "1125 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, dark red and green trim, bay, porch with round columns and turned rail, pale blue porch ceiling, green double door with red panels, steps with cheeks, back porch with screens over two garage doors, gate piers, brick path",
            known: Known::Seen,
            from: "Photos in a sales listing of 2024, looked at only",
        },
        Evidence {
            what: "Flat white middle of the roof, low roofs behind, long drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The words of the plaque",
            known: Known::Seen,
            from: "The same photos",
        },
        Evidence {
            what: "How the rooms lie in the house",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Hall with crimson walls, a stair that turns beside a window of coloured glass, beadboard rails and orange pine floors; living room with a bay and a bare brick chimney, open to the dining room; long kitchen with steel tables and tiles; white rooms with mantels; bath with a tub on feet; upstairs a bedroom with a dark blue ceiling and a room whose ceiling is papered with record sleeves, with records along the walls",
            known: Known::Seen,
            from: "Photos in a sales listing of 2024, looked at only",
        },
        Evidence {
            what: "The plan: photos show nearly every room, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-981.1, -122.2));

pub static HOME: Home = Home {
    at: [-985.78, -110.37, -17.5],
    floor: 33.97,
    coat: Coat {
        wall: C(0xdb8266),
        boards: Some(0.14),
        base: C(0x3c4a4c),
        trim: C(0xeadfc4),
        shutter: C(0x2a302e),
        roof: C(0x5a6570),
        door: C(0x24463e),
    },
    parts: &[
        Part::new(
            [0.7, 1.2, 13.0, 12.4],
            7.4,
            0.35,
            Crown::Deck([3.4, 3.4, 9.2, 7.8], 10.6),
        ),
        Part::new([0.7, 12.4, 13.0, 18.7], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([13.0, 10.6, 17.0, 18.7], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([4.2, 18.7, 11.6, 23.3], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([7.2, 1.1, 13.1, 8.0], 7.4, 0.4, Crown::Deep(10.2)).on(7.0),
    ],
    turrets: &[Turret {
        middle: [3.6, 1.6],
        r: 2.75,
        sides: 8,
        from: None,
        eaves: 7.5,
        peak: 8.3,
        windows: &[
            (0, [0.6, 2.9]),
            (1, [0.6, 2.9]),
            (7, [0.6, 2.9]),
            (0, [4.5, 6.8]),
            (1, [4.5, 6.8]),
            (7, [4.5, 6.8]),
        ],
    }],
    walls: &[
        (On::Front(1.2), &[hole(Kind::Glazed, &[7.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(12.4),
            &[sash(&[2.24, 5.31, 8.39, 11.46], 0.46, [4.45, 6.4]).panes([3, 2])],
        ),
        (
            On::Left(0.7),
            &[
                sash(&[2.6, 5.4, 8.2, 11.0], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[2.6, 5.4, 8.2, 11.0], 0.46, [4.45, 6.4]).panes([3, 2]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[2.73, 5.8, 8.87], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[11.0], 0.46, [4.45, 6.4]).panes([3, 2]),
            ],
        ),
        (On::Back(18.7), &[sash(&[2.4, 12.25], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Left(0.7),
            &[sash(&[13.97, 17.12], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (On::Front(10.6), &[sash(&[15.0], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Back(18.7), &[sash(&[15.0], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Right(17.0),
            &[sash(&[11.95, 14.65, 17.35], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Back(23.3),
            &[
                hole(Kind::Glazed, &[9.75], 0.45, [0.0, 2.1]),
                sash(&[6.05], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (On::Left(4.2), &[sash(&[21.0], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Right(11.6), &[sash(&[21.0], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Front(1.2),
            &[
                sash(&[10.6], 0.5, [0.1, 2.7]).panes([3, 2]),
                sash(&[8.0, 11.0], 0.46, [4.5, 6.6]).panes([3, 2]),
            ],
        ),
    ],
    // The plaque beside the door. Its words are in `data/inscriptions.txt`.
    signs: &[Plate {
        on: On::Front(1.2),
        at: [8.75, 1.55],
        text: "",
        dot: 0.01,
        mat: Mat::Trim,
        board: Plank::Flat(0.26, 0.36, C(0x4a3a2a)),
    }],
    porches: &[
        Porch {
            deck: [7.0, -1.2, 14.8, 1.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.13),
            posts: &[
                [7.3, -0.9],
                [9.7, -0.9],
                [12.1, -0.9],
                [14.5, -0.9],
                [7.3, 1.1],
                [14.5, 1.1],
            ],
            rails: &[
                &[[9.9, -0.9], [11.9, -0.9]],
                &[[12.3, -0.9], [14.3, -0.9]],
                &[[7.3, -0.7], [7.3, 0.9]],
                &[[14.5, -0.7], [14.5, 0.9]],
            ],
            steps: &[([7.8, -1.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.0, 1.2, 14.8, 9.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.13),
            posts: &[[14.5, 1.5], [14.5, 4.17], [14.5, 6.83], [14.5, 9.5], [13.3, 9.3]],
            rails: &[
                &[[14.5, 1.7], [14.5, 3.97]],
                &[[14.5, 4.37], [14.5, 6.63]],
                &[[14.5, 7.03], [14.5, 9.3]],
                &[[13.5, 9.3], [14.3, 9.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.95, 23.3, 10.55, 24.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.75, 24.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.6, 5.2],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.6, 9.6],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        shrubs: &[
            ([1.0, -2.2], 0.9, 1.3, Mat::DarkLeaf),
            ([2.6, -2.6], 1.0, 1.4, Mat::DarkLeaf),
            ([4.4, -2.6], 0.9, 1.2, Mat::DarkLeaf),
            ([10.4, -2.0], 0.6, 0.8, Mat::DarkLeaf),
            ([12.4, -2.0], 0.6, 0.8, Mat::DarkLeaf),
        ],
        walls: &[(&[[0.0, 33.7], [0.1, 19.5]], 0.3, 0.6, Mat::Concrete)],
        trees: &[[-976.5, -137.5, 2.5, 6.0], [-992.5, -141.5, 2.5, 2.8]],
        lot: &[[-978.6, -147.6], [-996.0, -142.2], [-985.0, -109.0], [-967.6, -114.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "bond_st_1125",
    storeys: &[[0.0, 3.6], [3.95, 6.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.5, 1.2, 9.1, 12.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.7, 1.2, 6.5, 6.35],
        }, // living
        Section {
            level: 0,
            plan: [0.7, 6.35, 6.5, 10.32],
        }, // dining
        Section {
            level: 0,
            plan: [0.7, 10.32, 6.5, 12.4],
        }, // half
        Section {
            level: 0,
            plan: [9.1, 1.2, 13.0, 6.49],
        }, // parlor
        Section {
            level: 0,
            plan: [9.1, 6.49, 13.0, 8.18],
        }, // bath
        Section {
            level: 0,
            plan: [9.1, 8.18, 13.0, 12.4],
        }, // bed
        Section {
            level: 0,
            plan: [0.7, 12.4, 13.0, 18.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [13.0, 10.6, 17.0, 18.7],
        }, // laundry
        Section {
            level: 1,
            plan: [6.5, 1.2, 9.1, 10.2],
        }, // landing
        Section {
            level: 1,
            plan: [0.7, 1.2, 6.5, 4.72],
        }, // bed
        Section {
            level: 1,
            plan: [0.7, 4.72, 6.5, 6.89],
        }, // bath
        Section {
            level: 1,
            plan: [0.7, 6.89, 6.5, 12.4],
        }, // studio
        Section {
            level: 1,
            plan: [9.1, 1.2, 13.0, 6.8],
        }, // bed
        Section {
            level: 1,
            plan: [9.1, 6.8, 13.0, 12.4],
        }, // bed
        Section {
            level: 1,
            plan: [6.5, 10.2, 9.1, 12.4],
        }, // bath
    ],
};
