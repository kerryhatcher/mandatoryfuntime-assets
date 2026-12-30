//! 1073 Georgia Avenue: Bonnybrae, a white house of 1846 with tall columns round its front and side, on a lawn behind a retaining wall.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0039"],
    address: "1073 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls, columns of two storeys, cornice, dark door, the wall at the pavement, concrete steps with iron rails, brick walk, lawn",
            known: Known::Seen,
            from: "Photos of 1987 and 2025 in a county planning packet",
        },
        Evidence {
            what: "White roofs, panels on the roof, the house behind and its machines",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Windows of the sides and back, and the carriage house walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-822.1, 69.2)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-825.2, 112.7));

pub static HOME: Home = Home {
    at: [-828.54, 131.52, -35.5],
    floor: 39.66,
    coat: Coat {
        wall: C(0xf3f2ec),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf7f6f1),
        shutter: C(0x2a2d2c),
        roof: C(0xdcdcd8),
        door: C(0x1c1b1b),
    },
    parts: &[
        Part::new([2.81, 14.6, 25.42, 26.61], 7.98, 0.02, Crown::Bare),
        Part::new([2.81, 3.3, 22.2, 14.6], 7.98, 0.02, Crown::Bare),
        Part::new([2.81, 0.0, 25.42, 26.61], 8.0, 0.35, Crown::Hip(11.0)).on(7.6),
        Part::new([0.0, 14.34, 2.81, 26.6], 8.0, 0.12, Crown::Flat(0.0)),
        Part::new([25.42, 14.69, 28.39, 26.61], 8.0, 0.12, Crown::Flat(0.0)),
        Part::new([33.47, 43.22, 49.6, 51.19], 6.37, 0.35, Crown::Wide(8.16)),
        Part::new(
            [47.46, 42.28, 49.6, 43.22],
            6.04,
            0.35,
            Crown::Shed(On::Back(0.0), 7.11),
        ),
    ],
    walls: &[
        (On::Front(14.6), &[sash(&[23.81], 0.46, [0.65, 2.75]).shutters()]),
        (
            On::Back(26.61),
            &[
                hole(Kind::Glazed, &[14.12], 0.45, [0.0, 2.1]),
                sash(&[4.43, 7.66, 10.89, 17.35, 20.58, 23.81], 0.46, [0.65, 2.75]),
                sash(&[4.43, 7.66, 10.89, 14.12, 17.35, 20.58, 23.81], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[14.1], 0.48, [0.0, 2.15]),
                sash(&[4.43, 7.66, 10.89, 17.35, 20.58], 0.46, [0.65, 2.75]).shutters(),
            ],
        ),
        (
            On::Left(2.81),
            &[
                sash(&[5.1, 8.7, 12.3], 0.46, [0.65, 2.75]),
                sash(&[5.1, 8.7, 12.3], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(22.2),
            &[sash(&[4.71, 7.54, 10.36, 13.19], 0.46, [0.65, 2.75])],
        ),
        (
            On::Front(14.34),
            &[
                sash(&[1.41], 0.46, [0.65, 2.75]).shutters(),
                sash(&[1.41], 0.46, [4.5, 6.45]).shutters(),
            ],
        ),
        (
            On::Back(26.6),
            &[sash(&[1.41], 0.46, [0.65, 2.75]), sash(&[1.41], 0.46, [4.5, 6.45])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[15.87, 18.94, 22.0, 25.07], 0.46, [0.65, 2.75]),
                sash(&[15.87, 18.94, 22.0, 25.07], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Front(14.69),
            &[
                sash(&[26.91], 0.46, [0.65, 2.75]).shutters(),
                sash(&[26.91], 0.46, [4.5, 6.45]).shutters(),
            ],
        ),
        (
            On::Back(26.61),
            &[sash(&[26.91], 0.46, [0.65, 2.75]), sash(&[26.91], 0.46, [4.5, 6.45])],
        ),
        (
            On::Right(28.39),
            &[
                sash(&[16.18, 19.16, 22.14, 25.12], 0.46, [0.65, 2.75]),
                sash(&[16.18, 19.16, 22.14, 25.12], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Front(43.22),
            &[
                hole(Kind::Garage, &[35.49], 1.25, [-1.57, 0.58]),
                hole(Kind::Garage, &[39.52], 1.25, [-1.57, 0.58]),
                hole(Kind::Garage, &[43.55], 1.25, [-1.57, 0.58]),
                hole(Kind::Garage, &[47.58], 1.25, [-1.57, 0.58]),
            ],
        ),
        (On::Front(42.28), &[hole(Kind::Door, &[48.53], 0.42, [-1.57, 0.38])]),
    ],
    porches: &[
        Porch {
            deck: [2.81, 0.0, 25.42, 3.3],
            y: [-0.06, 7.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Corinthian(0.36),
            posts: &[
                [3.3, 0.3],
                [5.86, 0.3],
                [8.61, 0.3],
                [11.36, 0.3],
                [13.05, 0.3],
                [15.15, 0.3],
                [16.87, 0.3],
                [19.62, 0.3],
                [22.37, 0.3],
                [24.93, 0.3],
                [3.3, 3.2],
                [24.93, 3.2],
            ],
            steps: &[([14.1, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [22.2, 3.3, 25.42, 14.6],
            y: [-0.06, 7.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Corinthian(0.36),
            posts: &[
                [25.12, 3.6],
                [25.12, 6.32],
                [25.12, 9.05],
                [25.12, 11.78],
                [25.12, 14.5],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.32, 26.61, 14.92, 27.71],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.12, 27.71], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.4, 9.0],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [18.8, 9.0],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.4, 19.6],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [18.8, 19.6],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[14.1, -1.5], [14.1, -20.65]], 1.4)],
        walls: &[(&[[49.5, 34.1], [47.4, 0.0]], 0.3, 0.6, Mat::Concrete)],
        coolers: &[[47.3, 34.4], [40.1, 34.7]],
        trees: &[
            [-828.0, 133.0, 5.0, 20.4],
            [-825.5, 142.0, 7.0, 18.8],
            [-792.5, 125.5, 2.5, 6.1],
            [-843.5, 114.5, 3.0, 5.8],
            [-791.5, 117.0, 2.0, 3.7],
        ],
        lot: &[
            [-853.4, 100.4],
            [-820.8, 150.2],
            [-778.4, 118.1],
            [-814.2, 56.6],
            [-837.6, 71.6],
            [-831.2, 82.3],
            [-869.7, 106.9],
            [-868.7, 110.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_1073",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [12.9, 3.3, 15.3, 14.6],
        }, // hall
        Section {
            level: 0,
            plan: [2.81, 3.3, 12.9, 6.87],
        }, // living
        Section {
            level: 0,
            plan: [2.81, 6.87, 12.9, 11.23],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.81, 11.23, 12.9, 14.6],
        }, // bed
        Section {
            level: 0,
            plan: [15.3, 3.3, 22.2, 6.87],
        }, // living
        Section {
            level: 0,
            plan: [15.3, 6.87, 22.2, 11.23],
        }, // kitchen
        Section {
            level: 0,
            plan: [15.3, 11.23, 22.2, 14.6],
        }, // bed
        Section {
            level: 0,
            plan: [2.81, 14.6, 25.42, 26.61],
        }, // bed
        Section {
            level: 0,
            plan: [25.42, 14.69, 28.39, 26.61],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 14.34, 2.81, 26.6],
        }, // store
        Section {
            level: 1,
            plan: [12.9, 3.3, 15.3, 12.4],
        }, // landing
        Section {
            level: 1,
            plan: [2.81, 3.3, 12.9, 7.52],
        }, // living
        Section {
            level: 1,
            plan: [2.81, 7.52, 12.9, 11.23],
        }, // kitchen
        Section {
            level: 1,
            plan: [2.81, 11.23, 12.9, 14.6],
        }, // bed
        Section {
            level: 1,
            plan: [15.3, 3.3, 22.2, 7.52],
        }, // living
        Section {
            level: 1,
            plan: [15.3, 7.52, 22.2, 11.23],
        }, // kitchen
        Section {
            level: 1,
            plan: [15.3, 11.23, 22.2, 14.6],
        }, // bed
        Section {
            level: 1,
            plan: [2.81, 14.6, 25.42, 26.61],
        }, // bed
        Section {
            level: 1,
            plan: [25.42, 14.69, 28.39, 26.61],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 14.34, 2.81, 26.6],
        }, // bed
        Section {
            level: 1,
            plan: [12.9, 12.4, 15.3, 14.6],
        }, // store
    ],
};
