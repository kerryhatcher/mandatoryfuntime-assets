//! 306 College Street: a white house of 1878 behind four square columns two storeys high.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0015"],
    address: "306 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, the building behind, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: boards, columns, windows with black shutters, bay window, door with side lights, brick steps, shrubs",
            known: Known::Seen,
            from: "Photo of 2019, University of North Florida, George Lansing Taylor Jr.",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and the walls of the building behind",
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
    also: &[Vec2::new(-965.0, 9.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-997.0, 14.0));

pub static HOME: Home = Home {
    at: [-1009.37, 8.90, 75.3],
    floor: 40.5,
    coat: Coat {
        wall: C(0xeceae4),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf2f0ea),
        shutter: C(0x22252a),
        roof: C(0x4e4f51),
        door: C(0xeeece6),
    },
    parts: &[
        Part::new([0.6, 4.2, 10.6, 13.8], 7.5, 0.35, Crown::Hip(11.3)),
        Part::new(
            [2.5, 6.2, 15.2, 18.9],
            7.5,
            0.35,
            Crown::Deck([4.9, 9.4, 12.7, 16.4], 9.8),
        ),
        Part::new([0.1, 13.8, 2.5, 18.9], 3.2, 0.2, Crown::Shed(On::Right(0.0), 4.2)),
        Part::new([0.2, 18.9, 6.4, 24.4], 3.0, 0.3, Crown::Hip(4.2)),
        Part::new([15.2, 11.3, 17.4, 14.4], 2.9, 0.15, Crown::Flat(0.0)),
        // The building behind.
        Part::new([9.4, 37.5, 17.6, 46.7], 2.6, 0.3, Crown::Deep(3.9)),
        Part::new([6.0, 44.2, 9.4, 46.7], 2.4, 0.2, Crown::Shed(On::Right(0.0), 2.9)),
    ],
    turrets: &[
        Turret {
            middle: [4.5, 4.4],
            r: 1.6,
            sides: 8,
            from: None,
            eaves: 3.3,
            peak: 3.6,
            windows: &[(7, [0.4, 2.7]), (0, [0.4, 2.7]), (6, [0.4, 2.7])],
        },
        Turret {
            middle: [15.2, 8.6],
            r: 1.7,
            sides: 8,
            from: None,
            eaves: 7.3,
            peak: 8.1,
            windows: &[(1, [0.6, 2.6]), (0, [0.6, 2.6]), (2, [0.6, 2.6])],
        },
    ],
    walls: &[
        (
            On::Front(4.2),
            &[
                hole(Kind::Entrance, &[8.9], 0.5, [0.0, 2.2]),
                sash(&[3.1, 5.9, 9.6], 0.48, [4.5, 6.4]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Front(6.2),
            &[
                sash(&[12.2, 14.2], 0.48, [0.5, 2.5]).panes([3, 2]).shutters(),
                sash(&[14.0], 0.48, [4.5, 6.4]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[6.4, 9.0, 11.8], 0.48, [0.5, 2.5]).panes([3, 2]).shutters(),
                sash(&[6.4, 9.0, 11.8], 0.48, [4.5, 6.4]).panes([3, 2]).shutters(),
            ],
        ),
        (On::Left(0.1), &[sash(&[16.4], 0.45, [0.8, 2.3])]),
        (
            On::Right(15.2),
            &[
                sash(&[16.6], 0.48, [0.6, 2.5]).panes([3, 2]),
                sash(&[12.8, 16.6], 0.48, [4.5, 6.4]).panes([3, 2]),
            ],
        ),
        (
            On::Back(18.9),
            &[
                sash(&[8.4, 13.4], 0.48, [0.7, 2.5]).panes([3, 2]),
                hole(Kind::Glazed, &[10.8], 0.45, [0.0, 2.1]),
                sash(&[4.6, 7.6, 10.6, 13.4], 0.48, [4.5, 6.4]).panes([3, 2]),
            ],
        ),
        (On::Back(24.4), &[sash(&[1.8, 4.8], 0.45, [0.8, 2.2])]),
        (
            On::Front(37.5),
            &[hole(Kind::Garage, &[11.4, 15.4], 1.25, [-0.75, 1.5])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.1, 10.8, 4.2],
            y: [-0.06, 6.75],
            beam: 0.8,
            over: 0.2,
            post: Post::Square(0.26),
            posts: &[[1.2, 0.5], [4.25, 0.5], [7.3, 0.5], [10.4, 0.5]],
            steps: &[([8.9, 0.1], On::Front(0.0), 2.6, Mat::RedBrick)],
            floor: Mat::RedPaver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.8, 3.2, 15.2, 6.2],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            floor: Mat::RedPaver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.8, 18.9, 11.8, 20.2],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            steps: &[([10.8, 20.2], On::Back(0.0), 1.2, Mat::RedBrick)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.1, 8.0],
            half: [0.35, 0.55],
            top: 10.4,
            ink: C(0x8c4a38),
        },
        Stack {
            at: [7.4, 11.6],
            half: [0.6, 0.45],
            top: 12.0,
            ink: C(0x8c4a38),
        },
        Stack {
            at: [14.6, 13.4],
            half: [0.35, 0.5],
            top: 9.6,
            ink: C(0x8c4a38),
        },
    ],
    yard: Yard {
        beds: &[
            &[[0.6, -2.2], [7.4, -2.2], [7.4, 0.0], [0.6, 0.0]],
            &[
                [10.4, -2.2],
                [15.4, -2.2],
                [15.4, 3.1],
                [10.9, 3.1],
                [10.9, 0.0],
                [10.4, 0.0],
            ],
        ],
        paved: &[(Mat::Dirt, &[[-1.6, 25.2], [17.4, 25.2], [17.4, 37.0], [-1.6, 37.0]])],
        paths: &[(Mat::Concrete, &[[8.9, -1.4], [8.9, -9.0]], 1.9)],
        shrubs: &[
            ([1.6, -1.2], 0.6, 0.9, Mat::FreshLeaf),
            ([3.0, -1.2], 0.6, 0.9, Mat::FreshLeaf),
            ([4.4, -1.2], 0.6, 0.9, Mat::FreshLeaf),
            ([5.8, -1.2], 0.6, 0.9, Mat::FreshLeaf),
            ([0.4, -0.8], 0.8, 2.6, Mat::FreshLeaf),
        ],
        hedges: &[
            (&[[11.4, 1.0], [15.2, 1.0]], 0.7, 0.7),
            (&[[0.8, -3.6], [7.2, -3.6]], 0.45, 0.35),
            (&[[10.6, -3.6], [16.0, -3.6]], 0.45, 0.35),
        ],
        // The white fence along the drive of 312 stands with that house.
        trees: &[
            [-1007.5, 25.5, 6.0, 21.4],
            [-969.5, -4.5, 6.0, 17.7],
            [-983.6, 19.4, 4.0, 13.5],
            [-992.0, 0.6, 2.5, 8.9],
        ],
        lot: &[[-965.0, -7.7], [-1015.5, 7.7], [-1008.9, 29.2], [-959.4, 14.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
