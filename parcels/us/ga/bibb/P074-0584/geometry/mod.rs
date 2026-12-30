//! 1268 Johnson Avenue: a dark blue-grey house of 1900 with a round window in its gable, two red chimneys and a porch on round columns that turns its north corner, behind a white picket fence.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0584"],
    address: "1268 Johnson Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, gable, round window, chimneys, porch, columns on pedestals, rail, toothed frieze, dark door with an oval pane, shutters, steps, picket fence, spiky plants, lamp post",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Grey roof with several gables, path to a round of paving with a bowl, hedge",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1459.3, 1524.7));

pub static HOME: Home = Home {
    at: [-1470.13, 1518.50, 88.2],
    floor: 35.61,
    coat: Coat {
        wall: C(0x4b5765),
        boards: Some(0.14),
        base: C(0x35383d),
        trim: C(0xf5f4f0),
        shutter: C(0x23272c),
        roof: C(0x767a7e),
        door: C(0x2a2422),
    },
    parts: &[
        Part::new([1.3, 2.6, 12.5, 20.0], 4.1, 0.35, Crown::Hip(7.8)),
        Part::new([1.3, 20.0, 9.5, 22.2], 2.9, 0.35, Crown::Shed(On::Front(0.0), 3.6)),
        Part::new([0.0, 7.8, 1.3, 13.5], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([4.2, 2.0, 9.4, 8.0], 4.3, 0.4, Crown::Deep(7.4)).on(4.0),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15])]),
        (On::Back(20.0), &[sash(&[11.0], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(1.3),
            &[sash(&[3.85, 6.35, 15.05, 18.35], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.5),
            &[sash(&[4.05, 6.95, 9.85, 12.75, 15.65, 18.55], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(22.2),
            &[
                hole(Kind::Glazed, &[5.4], 0.45, [0.0, 2.1]),
                sash(&[2.67, 8.13], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (On::Left(1.3), &[sash(&[21.1], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(9.5), &[sash(&[21.1], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(7.8),
            &[sash(&[0.65], 0.46, [0.65, 2.75]).panes([1, 1]).shutters()],
        ),
        (On::Back(13.5), &[sash(&[0.65], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(0.0), &[sash(&[9.22, 12.07], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(2.6), &[sash(&[3.6, 9.8], 0.5, [0.3, 2.6]).shutters()]),
        (On::Front(2.0), &[hole(Kind::Arched(1), &[6.8], 0.3, [5.6, 5.65])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.0, 12.5, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Raised(0.12, 0.8),
            posts: &[
                [0.5, 0.3],
                [3.42, 0.3],
                [5.75, 0.3],
                [7.85, 0.3],
                [9.27, 0.3],
                [12.2, 0.3],
                [0.5, 2.5],
                [12.2, 2.5],
            ],
            rails: &[
                &[[0.7, 0.3], [3.22, 0.3]],
                &[[3.62, 0.3], [5.55, 0.3]],
                &[[8.05, 0.3], [9.07, 0.3]],
                &[[9.47, 0.3], [12.0, 0.3]],
                &[[0.5, 0.5], [0.5, 2.3]],
                &[[12.2, 0.5], [12.2, 2.3]],
            ],
            steps: &[([6.8, 0.0], On::Front(0.0), 1.8, Mat::Charcoal)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 2.6, 1.3, 7.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Raised(0.12, 0.8),
            posts: &[[0.5, 2.9], [0.5, 5.2], [0.5, 7.5]],
            rails: &[&[[0.5, 3.1], [0.5, 5.0]], &[[0.5, 5.4], [0.5, 7.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 22.2, 6.2, 23.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 23.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.0, 8.6],
            half: [0.5, 0.4],
            top: 8.8,
            ink: C(0xa4543c),
        },
        Stack {
            at: [10.4, 9.2],
            half: [0.5, 0.4],
            top: 8.8,
            ink: C(0xa4543c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.8, -1.5], [6.8, -5.4]], 1.3)],
        shrubs: &[
            ([2.2, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([4.0, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([9.6, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([11.4, -0.9], 0.6, 0.9, Mat::DarkLeaf),
        ],
        walls: &[(&[[2.3, 39.9], [6.3, 38.8], [13.6, 41.3]], 0.3, 0.6, Mat::Concrete)],
        coolers: &[[8.2, 23.4]],
        trees: &[[-1475.0, 1532.5, 3.0, 2.8]],
        lot: &[
            [-1475.2, 1517.4],
            [-1475.1, 1532.6],
            [-1424.8, 1532.7],
            [-1425.0, 1517.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "johnson_ave_1268",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.85, 2.6, 7.75, 20.0],
        }, // hall
        Section {
            level: 0,
            plan: [1.3, 2.6, 5.85, 7.54],
        }, // dining
        Section {
            level: 0,
            plan: [1.3, 7.54, 5.85, 12.71],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.3, 12.71, 5.85, 15.7],
        }, // bath
        Section {
            level: 0,
            plan: [1.3, 15.7, 5.85, 20.0],
        }, // bed
        Section {
            level: 0,
            plan: [7.75, 2.6, 12.5, 8.32],
        }, // living
        Section {
            level: 0,
            plan: [7.75, 8.32, 12.5, 13.4],
        }, // bed
        Section {
            level: 0,
            plan: [7.75, 13.4, 12.5, 14.97],
        }, // bath
        Section {
            level: 0,
            plan: [7.75, 14.97, 12.5, 20.0],
        }, // bed
    ],
};
