//! 367 Orange St: a large house of 1885 in dark olive boards with many gables on its grey roof, a flat place in it for the air conditioners, and a porch with brackets that runs round its left side over red steps.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0004"],
    address: "367 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark olive-brown boards, porch round the left side, posts with brackets, red steps, door with a large pane, planted bank with a low wall and concrete steps, two trees",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Roofs, flat place with two machines, white blossom",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The upper windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a record tells of 4 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-901.5, 105.0));

pub static HOME: Home = Home {
    at: [-889.84, 111.04, -105.5],
    floor: 42.36,
    coat: Coat {
        wall: C(0x6b6550),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xcfc7a8),
        shutter: C(0x2a302e),
        roof: C(0x76797d),
        door: C(0x4a2f22),
    },
    parts: &[
        Part::new([4.4, 1.6, 14.8, 19.5], 7.3, 0.35, Crown::Hip(11.2)),
        Part::new([0.0, 12.4, 4.4, 19.5], 7.3, 0.35, Crown::Wide(10.2)),
        Part::new([2.7, 6.2, 4.4, 9.6], 7.3, 0.35, Crown::Hip(9.6)),
        Part::new([-2.06, 23.06, 1.75, 26.45], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([9.6, 1.5, 14.9, 8.0], 7.3, 0.4, Crown::Deep(10.8)).on(6.9),
        Part::new([10.6, 8.2, 15.2, 14.0], 7.3, 0.35, Crown::Wide(10.6)).on(6.9),
    ],
    walls: &[
        (
            On::Front(1.6),
            &[
                hole(Kind::Glazed, &[9.0], 0.48, [0.0, 2.15]),
                sash(&[6.13, 13.07], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Back(19.5),
            &[
                hole(Kind::Glazed, &[9.6], 0.45, [0.0, 2.1]),
                sash(&[6.13, 13.07], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.13, 9.6, 13.07], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Left(4.4),
            &[
                sash(&[3.8, 10.9], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.9], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Right(14.8),
            &[
                sash(&[3.09, 6.07, 9.06, 12.04, 15.02, 18.01], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.09, 6.07, 9.06, 12.04, 15.02, 18.01], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Front(12.4),
            &[
                sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.2], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Back(19.5),
            &[
                sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.2], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[14.18, 17.73], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.18, 17.73], 0.46, [4.4, 6.35]).panes([1, 1]),
                sash(&[15.95], 0.36, [7.65, 8.75]).panes([1, 1]),
            ],
        ),
        (On::Right(4.4), &[sash(&[15.95], 0.36, [7.65, 8.75]).panes([1, 1])]),
        (On::Front(6.2), &[sash(&[3.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(9.6),
            &[
                sash(&[3.55], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.55], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.7),
            &[
                sash(&[7.9], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[7.9], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (On::Front(23.06), &[hole(Kind::Garage, &[-0.16], 1.25, [-0.75, 1.4])]),
    ],
    porches: &[
        Porch {
            deck: [1.2, -0.6, 14.8, 1.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Turned(0.1),
            posts: &[
                [1.5, -0.3],
                [4.1, -0.3],
                [6.7, -0.3],
                [7.95, -0.3],
                [10.05, -0.3],
                [11.9, -0.3],
                [14.5, -0.3],
                [1.5, 1.5],
                [14.5, 1.5],
            ],
            rails: &[
                &[[1.7, -0.3], [3.9, -0.3]],
                &[[4.3, -0.3], [6.5, -0.3]],
                &[[6.9, -0.3], [7.75, -0.3]],
                &[[10.25, -0.3], [11.7, -0.3]],
                &[[12.1, -0.3], [14.3, -0.3]],
                &[[1.5, -0.1], [1.5, 1.3]],
                &[[14.5, -0.1], [14.5, 1.3]],
            ],
            steps: &[([9.0, -0.6], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.2, 1.6, 4.4, 6.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Turned(0.1),
            posts: &[[1.5, 1.9], [1.5, 4.0], [1.5, 6.1]],
            rails: &[&[[1.5, 2.1], [1.5, 3.8]], &[[1.5, 4.2], [1.5, 5.9]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.8, 19.5, 10.4, 20.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.6, 20.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.2, 8.4],
        half: [0.5, 0.4],
        top: 13.0,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[9.0, -2.1], [9.0, -7.5]], 1.4)],
        trees: &[
            [-920.5, 116.0, 5.0, 22.2],
            [-919.0, 100.0, 6.0, 20.5],
            [-919.0, 104.5, 5.5, 19.3],
            [-915.5, 113.5, 3.5, 18.9],
            [-911.0, 117.0, 1.5, 13.2],
            [-890.0, 111.0, 3.0, 8.0],
        ],
        lot: &[[-888.8, 89.5], [-926.0, 100.0], [-919.2, 121.6], [-882.4, 110.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_367",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.8, 1.6, 10.25, 19.5],
        }, // hall
        Section {
            level: 0,
            plan: [4.4, 1.6, 7.8, 8.19],
        }, // dining
        Section {
            level: 0,
            plan: [4.4, 8.19, 7.8, 13.85],
        }, // study
        Section {
            level: 0,
            plan: [4.4, 13.85, 7.8, 19.5],
        }, // study
        Section {
            level: 0,
            plan: [10.25, 1.6, 14.8, 8.39],
        }, // living
        Section {
            level: 0,
            plan: [10.25, 8.39, 14.8, 14.22],
        }, // study
        Section {
            level: 0,
            plan: [10.25, 14.22, 14.8, 19.5],
        }, // study
        Section {
            level: 0,
            plan: [0.0, 12.4, 4.4, 17.05],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.0, 17.05, 4.4, 19.5],
        }, // half
        Section {
            level: 0,
            plan: [2.7, 6.2, 4.4, 9.6],
        }, // laundry
        Section {
            level: 1,
            plan: [7.8, 1.6, 10.25, 17.3],
        }, // landing
        Section {
            level: 1,
            plan: [4.4, 1.6, 7.8, 4.94],
        }, // bath
        Section {
            level: 1,
            plan: [4.4, 4.94, 7.8, 11.56],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 11.56, 7.8, 16.47],
        }, // study
        Section {
            level: 1,
            plan: [4.4, 16.47, 7.8, 19.5],
        }, // store
        Section {
            level: 1,
            plan: [10.25, 1.6, 14.8, 8.37],
        }, // bed
        Section {
            level: 1,
            plan: [10.25, 8.37, 14.8, 12.73],
        }, // bath
        Section {
            level: 1,
            plan: [10.25, 12.73, 14.8, 19.5],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 12.4, 4.4, 19.5],
        }, // bed
        Section {
            level: 1,
            plan: [7.8, 17.3, 10.25, 19.5],
        }, // bath
    ],
};
