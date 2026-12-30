//! 633 College Street: a house of 1890 in rough tan stucco with three flats: a wide arch to its porch under a low gable, a blue door at the right, and over it a tall arched window with an iron balcony.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0329"],
    address: "633 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Rough stucco, porch with its arch, blue door, arched window with a small iron balcony, two small windows, brackets, brick steps, clipped shrubs; gray house in the yard with an arched carport, blue door and steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Roofs, chimney",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 28 feet; house in the yard",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Which way the house in the yard looks. The arch between the piers is drawn as a deep beam",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-916.6, 698.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-887.7, 692.6));

pub static HOME: Home = Home {
    at: [-876.38, 692.49, -105.4],
    floor: 39.81,
    coat: Coat {
        wall: C(0xb9a282),
        boards: None,
        base: C(0xa99476),
        trim: C(0xf3f1ea),
        shutter: C(0x2a302e),
        roof: C(0x6c6f73),
        door: C(0x2f648c),
    },
    parts: &[
        Part::new([-0.9, 2.9, 8.1, 20.6], 6.4, 0.35, Crown::Hip(8.9)).brackets(),
        Part::new([0.34, 35.93, 9.6, 44.54], 2.2, 0.35, Crown::Hip(3.9)).ink(C(0x9aa0a6)),
    ],
    walls: &[
        (
            On::Back(20.6),
            &[
                hole(Kind::Glazed, &[3.6], 0.45, [0.0, 2.1]),
                sash(&[0.6, 6.6], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[0.6, 3.6, 6.6], 0.46, [3.95, 5.7]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.9),
            &[
                sash(&[4.38, 7.33, 10.28, 13.23, 16.18, 19.13], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.38, 7.33, 10.28, 13.23, 16.18, 19.13], 0.46, [3.95, 5.7]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.1),
            &[
                sash(&[4.38, 7.33, 10.28, 13.23, 16.18, 19.13], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.38, 7.33, 10.28, 13.23, 16.18, 19.13], 0.46, [3.95, 5.7]).panes([3, 2]),
            ],
        ),
        (
            On::Front(35.93),
            &[
                hole(Kind::Garage, &[2.65], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[7.29], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(2.9),
            &[
                sash(&[1.1, 2.0, 2.9], 0.42, [0.6, 2.5]).panes([2, 3]),
                hole(Kind::Door, &[6.5], 0.55, [0.0, 2.3]),
                hole(Kind::Arched(3), &[6.5], 0.5, [3.9, 5.9]),
                sash(&[0.7, 3.7], 0.36, [4.6, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Back(44.54),
            &[
                hole(Kind::Garage, &[7.6], 1.5, [-1.45, 1.0]),
                hole(Kind::Door, &[3.4], 0.45, [-0.6, 1.4]),
                sash(&[1.6], 0.4, [0.3, 1.2]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [-0.9, 0.1, 4.9, 2.9],
            y: [-0.06, 2.6],
            beam: 0.9,
            over: 0.35,
            roof: Crown::Deep(4.7),
            post: Post::Brick(0.45),
            posts: &[[-0.6, 0.4], [4.6, 0.4], [-0.6, 2.8], [4.6, 2.8]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.8, 20.6, 4.4, 21.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.6, 21.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.2, 1.3, 7.8, 2.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.5, 1.3], On::Front(0.0), 2.4, Mat::RedBrick)],
            floor: Mat::RedBrick,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.6, 12.0],
        half: [0.5, 0.4],
        top: 10.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.5, -0.6], [6.5, -15.0]], 1.4)],
        shrubs: &[
            ([-0.6, -0.7], 0.8, 1.2, Mat::DarkLeaf),
            ([0.9, -0.7], 0.8, 1.2, Mat::DarkLeaf),
            ([2.4, -0.7], 0.8, 1.2, Mat::DarkLeaf),
            ([3.9, -0.7], 0.8, 1.2, Mat::DarkLeaf),
            ([9.0, -0.4], 0.8, 1.1, Mat::DarkLeaf),
        ],
        trees: &[[-904.5, 700.0, 5.5, 20.6], [-903.5, 693.5, 6.5, 16.3]],
        lot: &[[-925.9, 698.0], [-923.6, 707.4], [-858.5, 691.2], [-861.0, 681.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
