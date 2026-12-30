//! 619 College Street: the guest house behind the McCaw-Massee House: one floor of red brick with a maroon foot, under a gray hipped roof, with a porch of seven posts along its front and a green door.
//!
//! Sources are in `notes/college-street-619.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "619 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Porch with seven posts, tall windows, green door, brick over a painted foot, roof, shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Side with its steps, one room with a kitchen along the wall, white tiled bath",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "Place and size",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Its back, and how its rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: photos of a listing show one room with a kitchen along its wall and a tiled bath, but no plan was found, so how they join is our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-927.2, 663.7));

pub static HOME: Home = Home {
    at: [-932.12, 668.19, -15.3],
    floor: 37.40,
    coat: Coat {
        wall: C(0xa1523a),
        boards: None,
        base: C(0x7a2f38),
        trim: C(0xe9dfc2),
        shutter: C(0x2a302e),
        roof: C(0x8e9296),
        door: C(0x1f6b5c),
    },
    parts: &[Part::new([0.0, 2.0, 11.5, 7.6], 3.3, 0.35, Crown::Hip(5.3))],
    walls: &[
        (On::Front(2.0), &[hole(Kind::Glazed, &[4.85], 0.48, [0.0, 2.15])]),
        (
            On::Back(7.6),
            &[
                hole(Kind::Glazed, &[5.75], 0.45, [0.0, 2.1]),
                sash(&[1.92, 9.58], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.8], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(11.5), &[sash(&[4.8], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(2.0),
            &[
                sash(&[3.2, 6.8, 9.2], 0.55, [0.15, 2.6]).panes([1, 1]),
                sash(&[1.6], 0.42, [0.8, 2.5]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [0.0, 0.0, 11.5, 2.0],
        y: [-0.06, 2.95],
        beam: 0.35,
        over: 0.35,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.1),
        posts: &[
            [0.3, 0.3],
            [2.12, 0.3],
            [3.93, 0.3],
            [5.75, 0.3],
            [7.57, 0.3],
            [9.38, 0.3],
            [11.2, 0.3],
        ],
        steps: &[([4.85, 0.0], On::Front(0.0), 1.3, Mat::OakFloor)],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.85, -1.5], [4.85, -3.2]], 1.2)],
        shrubs: &[
            ([0.8, -1.05], 0.7, 0.8, Mat::DarkLeaf),
            ([2.0, -1.05], 0.7, 0.8, Mat::DarkLeaf),
            ([3.2, -1.05], 0.7, 0.8, Mat::DarkLeaf),
            ([6.6, -1.05], 0.7, 0.8, Mat::DarkLeaf),
            ([8.4, -1.05], 0.7, 0.8, Mat::DarkLeaf),
            ([10.4, -1.05], 0.7, 0.8, Mat::DarkLeaf),
        ],
        lot: &[[-869.8, 646.2], [-955.8, 668.5], [-947.6, 700.1], [-861.4, 678.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_619_guest_house",
    storeys: &[[0.0, 2.9]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 2.0, 7.55, 7.6],
        }, // living
        Section {
            level: 0,
            plan: [7.55, 2.0, 11.5, 5.45],
        }, // bed
        Section {
            level: 0,
            plan: [7.55, 5.45, 11.5, 7.6],
        }, // bath
    ],
};
