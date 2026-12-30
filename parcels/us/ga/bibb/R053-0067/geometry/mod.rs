//! 1855 Twin Pines Drive: a rambling house of 1958 with one storey under low gables, walls of brick and tall windows, round a gravel court in the woods.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R053-0067"],
    address: "1855 Twin Pines Dr",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick wall and pier, full-height windows in thin dark frames",
            known: Known::Seen,
            from: "Photo of the living room, of a prize given in 2017, looked at only",
        },
        Evidence {
            what: "Grey-brown roofs, dark panels on one, gap with machines, gravel court and drive, red maple, straw beds",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The look of every outer wall and the door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Living room with windows up to the ceiling in thin dark frames, a red brick pier and wall, pale wood floor, long low black sofa, white rug",
            known: Known::Seen,
            from: "Photo of a prize given in 2017, looked at only",
        },
        Evidence {
            what: "The rooms: only the living room was seen, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2228.8, -3166.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2216.7, -3149.9));

pub static HOME: Home = Home {
    at: [-2231.89, -3174.18, 115.7],
    floor: 42.81,
    coat: Coat {
        wall: C(0x94523f),
        boards: None,
        base: C(0x8a4a3a),
        trim: C(0x3a3634),
        shutter: C(0x2a302e),
        roof: C(0x6d6459),
        door: C(0x6a4a2e),
    },
    parts: &[
        Part::new([3.8, 20.4, 30.4, 28.6], 2.8, 0.8, Crown::Wide(4.4)),
        Part::new([2.6, 13.1, 11.1, 20.4], 2.8, 0.8, Crown::Deep(4.0)),
        Part::new([23.3, 15.8, 31.5, 20.4], 2.8, 0.8, Crown::Deep(4.0)),
        Part::new([3.5, 1.8, 9.4, 10.1], 2.8, 0.8, Crown::Deep(4.0)),
        Part::new([9.1, 28.6, 15.4, 29.8], 2.8, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(20.4), &[hole(Kind::Glazed, &[17.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(28.6),
            &[sash(&[5.1, 7.7, 16.9, 19.9, 22.9, 25.9, 28.9], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Left(3.8),
            &[sash(&[21.77, 24.5, 27.23], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Right(30.4),
            &[sash(&[21.77, 24.5, 27.23], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Front(13.1),
            &[sash(&[4.02, 6.85, 9.68], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Left(2.6),
            &[sash(&[14.92, 18.57], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Right(11.1),
            &[sash(&[14.92, 18.57], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Front(15.8),
            &[sash(&[24.67, 27.4, 30.13], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (On::Left(23.3), &[sash(&[18.1], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (On::Right(31.5), &[sash(&[18.1], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (On::Front(1.8), &[sash(&[4.97, 7.93], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (On::Back(10.1), &[sash(&[4.97, 7.93], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (
            On::Left(3.5),
            &[sash(&[3.18, 5.95, 8.72], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Right(9.4),
            &[sash(&[3.18, 5.95, 8.72], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Back(29.8),
            &[
                hole(Kind::Glazed, &[13.82], 0.45, [0.0, 2.1]),
                sash(&[10.68], 0.46, [0.65, 2.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(20.4),
            &[hole(Kind::Fixed([1, 2]), &[12.6, 14.4, 19.2, 21.0], 0.8, [0.15, 2.5])],
        ),
    ],
    porches: &[
        Porch {
            deck: [16.2, 19.3, 17.8, 20.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([17.0, 19.3], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.02, 29.8, 14.62, 30.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.82, 30.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.6, 25.2],
        half: [0.5, 0.4],
        top: 5.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(
            Mat::Dirt,
            &[
                [12.4, 4.0],
                [15.0, 9.8],
                [19.6, 10.0],
                [23.6, 6.8],
                [24.4, 2.0],
                [27.0, -4.0],
            ],
            3.2,
        )],
        shrubs: &[([12.1, 18.7], 0.5, 1.41, Mat::DarkLeaf)],
        coolers: &[[7.2, 12.2]],
        trees: &[
            [-2168.0, -3140.5, 7.0, 35.0],
            [-2193.5, -3172.0, 7.0, 33.9],
            [-2193.0, -3138.0, 7.0, 31.7],
            [-2195.5, -3124.5, 5.5, 31.3],
            [-2182.5, -3153.5, 7.0, 30.9],
            [-2201.5, -3172.5, 7.0, 29.9],
            [-2177.0, -3131.5, 7.0, 29.8],
            [-2210.5, -3125.0, 7.0, 29.3],
            [-2184.0, -3136.0, 7.0, 28.7],
            [-2188.5, -3156.0, 7.0, 28.8],
            [-2248.5, -3150.0, 7.0, 28.7],
            [-2236.5, -3137.5, 7.0, 28.3],
            [-2210.5, -3178.0, 7.0, 27.6],
            [-2237.0, -3152.0, 7.0, 27.4],
            [-2242.5, -3154.5, 7.0, 27.1],
            [-2237.0, -3129.0, 7.0, 26.5],
        ],
        lot: &[
            [-2203.6, -3183.4],
            [-2254.8, -3163.1],
            [-2243.7, -3134.2],
            [-2234.2, -3107.7],
            [-2156.5, -3135.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "twin_pines_dr_1855",
    storeys: &[[0.0, 2.7]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [16.05, 20.4, 17.95, 28.6],
        }, // hall
        Section {
            level: 0,
            plan: [3.8, 20.4, 16.05, 23.59],
        }, // dining
        Section {
            level: 0,
            plan: [3.8, 23.59, 16.05, 26.53],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.8, 26.53, 16.05, 28.6],
        }, // bath
        Section {
            level: 0,
            plan: [17.95, 20.4, 30.4, 25.16],
        }, // living
        Section {
            level: 0,
            plan: [17.95, 25.16, 30.4, 28.6],
        }, // bed
        Section {
            level: 0,
            plan: [2.6, 13.1, 11.1, 20.4],
        }, // bed
        Section {
            level: 0,
            plan: [23.3, 15.8, 29.2, 20.4],
        }, // bed
        Section {
            level: 0,
            plan: [29.2, 15.8, 31.5, 20.4],
        }, // bath
    ],
};
