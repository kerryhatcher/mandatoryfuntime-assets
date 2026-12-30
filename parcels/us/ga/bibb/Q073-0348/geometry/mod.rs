//! 685 Arlington Place: a house of 1875 at the corner of Forsyth Street, with a long slope of roof over its porch, a ramp, and a car park behind.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0348"],
    address: "685 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of 4 bedrooms and 3 or 4 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1021.4, 805.1));

pub static HOME: Home = Home {
    at: [-1008.39, 809.30, -104.2],
    floor: 33.99,
    coat: Coat {
        wall: C(0xe5e0d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7f776f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.8, 2.4, 14.2, 10.6], 3.46, 0.02, Crown::Bare),
        Part::new([2.8, 0.0, 14.2, 10.6], 3.48, 0.35, Crown::Wide(6.27)).on(3.08),
        Part::new([2.8, 10.6, 14.2, 16.8], 3.54, 0.35, Crown::Shed(On::Front(0.0), 4.63)),
        Part::new([0.0, 12.2, 2.8, 16.8], 4.05, 0.35, Crown::Shed(On::Right(0.0), 5.18)),
        Part::new([0.0, 16.8, 6.4, 22.1], 2.79, 0.35, Crown::Shed(On::Left(0.0), 5.47)),
        Part::new([14.2, 10.6, 16.7, 16.8], 3.29, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[4.22, 9.92, 12.77], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(2.8), &[sash(&[3.77, 6.5, 9.23], 0.46, [0.65, 2.75])]),
        (On::Right(14.2), &[sash(&[3.77, 6.5, 9.23], 0.46, [0.65, 2.75])]),
        (On::Back(16.8), &[sash(&[7.7, 10.3, 12.9], 0.46, [0.65, 2.75])]),
        (On::Left(2.8), &[sash(&[11.3], 0.46, [0.65, 2.75])]),
        (On::Front(12.2), &[sash(&[1.4], 0.46, [0.65, 2.75])]),
        (On::Left(0.0), &[sash(&[14.5], 0.46, [0.65, 2.75])]),
        (
            On::Back(22.1),
            &[
                hole(Kind::Glazed, &[4.8], 0.45, [0.0, 2.1]),
                sash(&[1.6], 0.46, [0.65, 2.44]),
            ],
        ),
        (On::Left(0.0), &[sash(&[18.12, 20.78], 0.46, [0.65, 2.44])]),
        (On::Right(6.4), &[sash(&[18.12, 20.78], 0.46, [0.65, 2.44])]),
        (On::Front(10.6), &[sash(&[15.45], 0.46, [0.65, 2.55])]),
        (On::Back(16.8), &[sash(&[15.45], 0.46, [0.65, 2.55])]),
        (On::Right(16.7), &[sash(&[12.15, 15.25], 0.46, [0.65, 2.55])]),
        (On::Left(2.8), &[sash(&[5.3], 0.36, [3.83, 4.93])]),
        (On::Right(14.2), &[sash(&[5.3], 0.36, [3.83, 4.93])]),
    ],
    porches: &[
        Porch {
            deck: [2.8, 0.0, 14.2, 2.4],
            y: [-0.06, 3.08],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[
                [3.1, 0.3],
                [5.8, 0.3],
                [6.95, 0.3],
                [9.05, 0.3],
                [11.2, 0.3],
                [13.9, 0.3],
                [3.1, 2.3],
                [13.9, 2.3],
            ],
            rails: &[
                &[[3.3, 0.3], [5.6, 0.3]],
                &[[6.0, 0.3], [6.75, 0.3]],
                &[[9.25, 0.3], [11.0, 0.3]],
                &[[11.4, 0.3], [13.7, 0.3]],
                &[[3.1, 0.5], [3.1, 2.1]],
                &[[13.9, 0.5], [13.9, 2.1]],
            ],
            steps: &[([8.0, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.0, 22.1, 5.6, 23.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.8, 23.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.29, 6.76],
        half: [0.5, 0.4],
        top: 8.27,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [17.4, -3.2],
                [18.8, -3.2],
                [18.4, 33.0],
                [-6.8, 33.4],
                [-6.0, 23.4],
                [17.2, 23.4],
            ],
        )],
        paths: &[
            (Mat::RedPaver, &[[8.0, -1.5], [8.0, -8.9]], 1.4),
            (Mat::WhitePaint, &[[-5.4, 32.8], [-5.4, 28.0]], 0.1),
            (Mat::WhitePaint, &[[-2.87, 32.78], [-2.87, 27.98]], 0.1),
            (Mat::WhitePaint, &[[-0.33, 32.76], [-0.33, 27.96]], 0.1),
            (Mat::WhitePaint, &[[2.2, 32.73], [2.2, 27.93]], 0.1),
            (Mat::WhitePaint, &[[4.73, 32.71], [4.73, 27.91]], 0.1),
            (Mat::WhitePaint, &[[7.27, 32.69], [7.27, 27.89]], 0.1),
            (Mat::WhitePaint, &[[9.8, 32.67], [9.8, 27.87]], 0.1),
            (Mat::WhitePaint, &[[12.33, 32.64], [12.33, 27.84]], 0.1),
            (Mat::WhitePaint, &[[14.87, 32.62], [14.87, 27.82]], 0.1),
            (Mat::WhitePaint, &[[17.4, 32.6], [17.4, 27.8]], 0.1),
        ],
        shrubs: &[
            ([3.6, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([5.2, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([6.6, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([9.6, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([11.2, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([12.8, -0.8], 0.45, 0.8, Mat::DarkLeaf),
        ],
        fences: &[(&[[-0.3, 10.0], [-0.2, 0.2]], 1.6, Fence::Boards)],
        trees: &[
            [-1006.5, 819.5, 3.5, 11.4],
            [-1023.5, 818.0, 2.5, 9.2],
            [-1039.5, 823.0, 5.0, 8.3],
        ],
        lot: &[[-1040.0, 824.9], [-1000.8, 823.7], [-1009.7, 790.0], [-1045.6, 799.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "arlington_pl_685",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.05, 2.4, 8.95, 10.6],
        }, // hall
        Section {
            level: 0,
            plan: [2.8, 2.4, 7.05, 7.15],
        }, // dining
        Section {
            level: 0,
            plan: [2.8, 7.15, 7.05, 10.6],
        }, // bed
        Section {
            level: 0,
            plan: [8.95, 2.4, 14.2, 7.16],
        }, // living
        Section {
            level: 0,
            plan: [8.95, 7.16, 14.2, 10.6],
        }, // bed
        Section {
            level: 0,
            plan: [5.1, 10.6, 14.2, 16.8],
        }, // bed
        Section {
            level: 0,
            plan: [2.8, 10.6, 5.1, 16.8],
        }, // bath
        Section {
            level: 0,
            plan: [14.2, 10.6, 16.7, 14.5],
        }, // bed
        Section {
            level: 0,
            plan: [14.2, 14.5, 16.7, 16.8],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 12.2, 2.8, 16.8],
        }, // kitchen
    ],
};
