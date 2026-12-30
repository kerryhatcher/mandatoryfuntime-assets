//! 2715 Cherokee Avenue: the Hillyer-Kernaghan House of 1910 by Neel Reid: a villa of faded pink stucco with two storeys under deep eaves, three round arches with pale blue-green doors, chimneys with clay pots and a trellised glass room at its right. It stands empty with some windows boarded up.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O074-0258"],
    address: "2715 Cherokee Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, eaves on small brackets, arches, doors, iron grille, windows, two hoods, boards over some windows, white pipes, terrace with brick edge and steps, glass room, lawn, drive",
            known: Known::Seen,
            from: "Photo of the Historic Macon Foundation of 2024, looked at only",
        },
        Evidence {
            what: "Grey hipped roof, chimneys, drive, garden walks",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Architect, year, empty since a fire of 2024",
            known: Known::Seen,
            from: "News of September 2024",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: the news told of 5 bedrooms and 3 bathrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2933.6, 1992.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2903.4, 1989.0));

pub static HOME: Home = Home {
    at: [-2909.18, 2002.35, -33.5],
    floor: 53.75,
    coat: Coat {
        wall: C(0xdba9a0),
        boards: None,
        base: C(0xc99a90),
        trim: C(0xc9dbd6),
        shutter: C(0x2a302e),
        roof: C(0x9ba1a5),
        door: C(0xb9d3cd),
    },
    parts: &[
        Part::new([0.0, 2.7, 18.5, 13.4], 6.9, 0.8, Crown::Hip(9.6)).brackets(),
        Part::new([7.0, 13.4, 18.5, 18.2], 6.7, 0.8, Crown::Hip(8.6)).brackets(),
        Part::new([18.5, 5.0, 26.2, 9.3], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([18.5, 0.0, 21.4, 5.0], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new(
            [-21.42, 18.71, -8.82, 26.99],
            2.19,
            0.8,
            Crown::Shed(On::Front(0.0), 4.11),
        ),
    ],
    skins: &[
        Skin(On::Front(2.7), [2.45, 3.55], [0.4, 2.7], 0.05, C(0xc9a86a)),
        Skin(On::Front(2.7), [6.5, 7.5], [4.35, 6.15], 0.05, C(0xc9a86a)),
        Skin(On::Front(2.7), [8.7, 9.7], [4.35, 5.3], 0.05, C(0xc9a86a)),
    ],
    walls: &[
        (On::Front(2.7), &[hole(Kind::Glazed, &[9.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.4),
            &[
                sash(&[1.7, 5.1], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[1.7, 5.1], 0.46, [4.2, 6.15]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.48, 8.05, 11.62], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[4.48, 8.05, 11.62], 0.46, [4.2, 6.15]).panes([3, 2]),
            ],
        ),
        (
            On::Right(18.5),
            &[
                sash(&[11.35], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[4.48, 8.05, 11.62], 0.46, [4.2, 6.15]).panes([3, 2]),
            ],
        ),
        (
            On::Back(18.2),
            &[
                hole(Kind::Glazed, &[14.19], 0.45, [0.0, 2.1]),
                sash(&[8.44, 11.31, 17.06], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[8.44, 11.31, 14.19, 17.06], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Left(7.0),
            &[
                sash(&[14.6, 17.0], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[14.6, 17.0], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Right(18.5),
            &[
                sash(&[14.6, 17.0], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[14.6, 17.0], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Front(5.0),
            &[sash(&[22.52, 24.97], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Back(9.3),
            &[sash(&[20.43, 24.27], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (On::Right(26.2), &[sash(&[7.15], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Left(18.5), &[sash(&[1.3], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Right(21.4),
            &[sash(&[1.25, 3.75], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(18.71),
            &[
                hole(Kind::Garage, &[-19.32], 1.25, [-0.73, 1.42]),
                hole(Kind::Garage, &[-15.12], 1.25, [-0.73, 1.42]),
                hole(Kind::Garage, &[-10.92], 1.25, [-0.73, 1.42]),
            ],
        ),
        (
            On::Front(2.7),
            &[
                hole(Kind::Arched(2), &[7.0, 11.4], 0.62, [0.05, 2.75]),
                sash(&[3.0, 15.6], 0.5, [0.5, 2.6]).panes([3, 2]),
                sash(&[3.0, 7.0, 9.2, 11.4, 15.6], 0.48, [4.4, 6.1]).panes([3, 2]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Fixed([4, 4]), &[19.9], 1.1, [0.3, 2.7])]),
    ],
    porches: &[
        Porch {
            deck: [13.39, 18.2, 14.99, 19.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.19, 19.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.0, 0.8, 17.8, 2.7],
            y: [-0.06, -0.02],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            steps: &[([9.2, 0.8], On::Front(0.0), 5.0, Mat::RedBrick)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 8.6],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0xb4614a),
        },
        Stack {
            at: [9.4, 9.4],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0xb4614a),
        },
        Stack {
            at: [17.6, 7.6],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0xb4614a),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        shrubs: &[
            ([2.2, -0.4], 0.7, 0.9, Mat::DarkLeaf),
            ([15.6, -0.4], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-2876.0, 1970.5, 7.0, 19.9],
            [-2923.5, 1978.5, 3.5, 18.8],
            [-2939.0, 1987.0, 3.0, 18.8],
            [-2895.0, 2017.0, 7.0, 15.1],
            [-2908.0, 1968.5, 7.0, 14.5],
            [-2926.5, 2010.0, 4.0, 11.1],
            [-2930.0, 1983.0, 5.3, 10.9],
            [-2919.5, 2024.0, 4.5, 10.1],
            [-2867.5, 2002.5, 5.0, 9.5],
            [-2876.0, 2007.0, 3.0, 9.7],
            [-2918.0, 1987.5, 2.5, 8.3],
            [-2884.5, 1989.5, 4.0, 8.0],
            [-2890.5, 2000.0, 4.5, 6.4],
            [-2921.0, 1994.5, 3.0, 6.1],
            [-2912.0, 2007.0, 3.5, 4.7],
            [-2860.5, 1999.0, 3.0, 4.4],
        ],
        lot: &[
            [-2904.5, 1963.3],
            [-2944.9, 1989.7],
            [-2914.9, 2036.0],
            [-2854.5, 1996.1],
            [-2875.0, 1964.8],
            [-2890.4, 1975.5],
            [-2896.7, 1974.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherokee_ave_2715",
    storeys: &[[0.0, 3.3], [3.65, 6.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.0, 2.7, 10.4, 13.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.7, 8.0, 7.39],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 7.39, 8.0, 9.34],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 9.34, 8.0, 13.4],
        }, // study
        Section {
            level: 0,
            plan: [10.4, 2.7, 18.5, 8.92],
        }, // living
        Section {
            level: 0,
            plan: [10.4, 8.92, 18.5, 13.4],
        }, // study
        Section {
            level: 0,
            plan: [9.3, 13.4, 18.5, 18.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.0, 13.4, 9.3, 18.2],
        }, // laundry
        Section {
            level: 0,
            plan: [18.5, 5.0, 26.2, 9.3],
        }, // bed
        Section {
            level: 0,
            plan: [18.5, 0.0, 21.4, 5.0],
        }, // family
        Section {
            level: 1,
            plan: [8.0, 2.7, 10.4, 11.2],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 2.7, 8.0, 7.4],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 7.4, 8.0, 10.6],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 10.6, 8.0, 13.4],
        }, // bath
        Section {
            level: 1,
            plan: [10.4, 2.7, 18.5, 8.7],
        }, // bed
        Section {
            level: 1,
            plan: [10.4, 8.7, 18.5, 13.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 13.4, 18.5, 18.2],
        }, // bed
        Section {
            level: 1,
            plan: [8.0, 11.2, 10.4, 13.4],
        }, // bath
    ],
};
