//! 265 Orange St: a large house of 1880 in taupe boards with dark red sashes, a two-storey bay with slanted sides under a high gable, and a porch with arched brackets, a frieze of spindles and a red sunburst over its steps.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0180"],
    address: "265 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, bay, gable with its vent, brackets, porch, turned posts, rail of squares, sunburst, windows, door, brick steps, box hedge, mailbox, lantern",
            known: Known::Seen,
            from: "Photos of 1986 and 2025 in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "Brick walk, white flat top of the roof, pale metal roof behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 4 and a half baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-953.3, -71.7));

pub static HOME: Home = Home {
    at: [-940.07, -66.57, -105.6],
    floor: 37.56,
    coat: Coat {
        wall: C(0xb3a699),
        boards: Some(0.14),
        base: C(0x86493a),
        trim: C(0xf1ece0),
        shutter: C(0x2a302e),
        roof: C(0x4b4e54),
        door: C(0x8c3a2e),
    },
    parts: &[
        Part::new(
            [0.5, 3.4, 15.0, 14.9],
            8.1,
            0.35,
            Crown::Deck([2.2, 3.8, 10.8, 9.4], 12.7),
        ),
        Part::new([10.6, 0.9, 14.6, 3.4], 8.1, 0.12, Crown::Flat(0.0)),
        Part::new([0.5, 14.9, 15.0, 20.8], 3.2, 0.35, Crown::Shed(On::Front(0.0), 5.0)),
        Part::new([8.2, 20.8, 15.7, 26.7], 3.1, 0.35, Crown::Deep(4.8)),
        Part::new([4.5, 26.8, 15.7, 31.7], 2.6, 0.35, Crown::Wide(3.5)),
        Part::new([15.0, 12.0, 17.9, 18.6], 2.6, 0.35, Crown::Shed(On::Left(0.0), 3.4)),
        Part::new([10.2, 0.8, 15.1, 9.0], 8.1, 0.45, Crown::Deep(13.3)).on(7.7),
    ],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[8.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.5),
            &[
                sash(&[4.84, 7.71, 10.59, 13.46], 0.46, [0.65, 2.75]).panes([1, 2]),
                sash(&[4.84, 7.71, 10.59, 13.46], 0.46, [4.5, 6.45]).panes([1, 2]),
            ],
        ),
        (
            On::Right(15.0),
            &[
                sash(&[4.8, 7.6, 10.4], 0.46, [0.65, 2.75]).panes([1, 2]),
                sash(&[4.84, 7.71, 10.59, 13.46], 0.46, [4.5, 6.45]).panes([1, 2]),
            ],
        ),
        (On::Left(10.6), &[sash(&[2.15], 0.46, [0.65, 2.75]).panes([1, 2])]),
        (On::Back(20.8), &[sash(&[2.4, 6.2], 0.46, [0.65, 2.55]).panes([1, 2])]),
        (
            On::Left(0.5),
            &[sash(&[16.38, 19.33], 0.46, [0.65, 2.55]).panes([1, 2])],
        ),
        (On::Right(15.0), &[sash(&[19.65], 0.46, [0.65, 2.55]).panes([1, 2])]),
        (
            On::Left(8.2),
            &[sash(&[22.27, 25.23], 0.46, [0.65, 2.55]).panes([1, 2])],
        ),
        (
            On::Right(15.7),
            &[sash(&[22.27, 25.23], 0.46, [0.65, 2.55]).panes([1, 2])],
        ),
        (On::Front(26.8), &[sash(&[6.3], 0.42, [0.65, 2.25]).panes([1, 2])]),
        (
            On::Back(31.7),
            &[
                hole(Kind::Glazed, &[11.5], 0.45, [0.0, 2.1]),
                sash(&[5.9, 8.7, 14.3], 0.42, [0.65, 2.25]).panes([1, 2]),
            ],
        ),
        (
            On::Left(4.5),
            &[sash(&[28.02, 30.48], 0.42, [0.65, 2.25]).panes([1, 2])],
        ),
        (
            On::Right(15.7),
            &[sash(&[28.02, 30.48], 0.42, [0.65, 2.25]).panes([1, 2])],
        ),
        (On::Front(12.0), &[sash(&[16.45], 0.42, [0.65, 2.25]).panes([1, 2])]),
        (On::Back(18.6), &[sash(&[16.45], 0.42, [0.65, 2.25]).panes([1, 2])]),
        (
            On::Right(17.9),
            &[sash(&[13.65, 16.95], 0.42, [0.65, 2.25]).panes([1, 2])],
        ),
        (
            On::Front(3.4),
            &[
                sash(&[2.2, 5.2], 0.42, [0.2, 2.6]).panes([1, 2]),
                sash(&[2.0, 4.7, 8.6], 0.42, [4.5, 6.5]).panes([1, 2]),
            ],
        ),
        (
            On::Front(0.9),
            &[
                sash(&[11.9, 13.3], 0.48, [0.5, 2.9]).panes([1, 2]),
                sash(&[11.9, 13.3], 0.48, [4.5, 6.6]).panes([1, 2]),
                hole(Kind::Louvre, &[12.6], 0.3, [10.6, 11.2]),
            ],
        ),
        (On::Left(10.6), &[sash(&[2.1], 0.4, [4.5, 6.5]).panes([1, 2])]),
        (
            On::Right(14.6),
            &[
                sash(&[2.1], 0.4, [0.5, 2.9]).panes([1, 2]),
                sash(&[2.1], 0.4, [4.5, 6.5]).panes([1, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.6, 10.6, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.5),
            post: Post::Turned(0.09),
            posts: &[
                [0.8, 0.9],
                [3.18, 0.9],
                [5.55, 0.9],
                [7.55, 0.9],
                [9.65, 0.9],
                [10.3, 0.9],
                [0.8, 3.3],
            ],
            rails: &[
                &[[1.0, 0.9], [2.97, 0.9]],
                &[[3.38, 0.9], [5.35, 0.9]],
                &[[5.75, 0.9], [7.35, 0.9]],
                &[[0.8, 1.1], [0.8, 3.1]],
            ],
            steps: &[([8.6, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.7, 31.7, 12.3, 32.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.5, 32.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.6, 9.0],
        half: [0.5, 0.4],
        top: 14.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.6, -0.9], [8.6, -6.55]], 2.0)],
        shrubs: &[
            ([1.2, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([2.4, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([3.6, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([4.8, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([6.0, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([11.4, -0.2], 0.55, 1.5, Mat::DarkLeaf),
            ([12.6, -0.4], 0.6, 1.0, Mat::DarkLeaf),
            ([13.8, -0.4], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, -0.2], 0.9, 2.4, Mat::DarkLeaf),
        ],
        lot: &[[-945.3, -90.0], [-977.8, -79.2], [-972.8, -61.9], [-939.4, -72.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_265",
    storeys: &[[0.0, 3.7], [4.05, 6.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.4, 3.4, 9.8, 14.9],
        }, // hall
        Section {
            level: 0,
            plan: [0.5, 3.4, 7.4, 9.52],
        }, // living
        Section {
            level: 0,
            plan: [0.5, 9.52, 7.4, 14.9],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.8, 3.4, 15.0, 8.49],
        }, // dining
        Section {
            level: 0,
            plan: [9.8, 8.49, 15.0, 11.08],
        }, // half
        Section {
            level: 0,
            plan: [9.8, 11.08, 15.0, 14.9],
        }, // study
        Section {
            level: 0,
            plan: [10.6, 0.9, 14.6, 3.4],
        }, // study
        Section {
            level: 1,
            plan: [7.4, 3.4, 9.8, 12.7],
        }, // landing
        Section {
            level: 1,
            plan: [0.5, 3.4, 7.4, 8.36],
        }, // bed
        Section {
            level: 1,
            plan: [0.5, 8.36, 7.4, 9.89],
        }, // bath
        Section {
            level: 1,
            plan: [0.5, 9.89, 7.4, 14.9],
        }, // bed
        Section {
            level: 1,
            plan: [9.8, 3.4, 15.0, 8.88],
        }, // bed
        Section {
            level: 1,
            plan: [9.8, 8.88, 15.0, 11.89],
        }, // bath
        Section {
            level: 1,
            plan: [9.8, 11.89, 15.0, 14.9],
        }, // bath
        Section {
            level: 1,
            plan: [10.6, 0.9, 14.6, 3.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.4, 12.7, 9.8, 14.9],
        }, // bath
    ],
};
