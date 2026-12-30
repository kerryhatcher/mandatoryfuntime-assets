//! 826 College Street: a cream wooden house of 1900 with a wide porch: four thick banded piers of brick painted white, steps in the middle between white cheeks, and a long low dormer with five windows over it.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0506"],
    address: "826 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White piers and base, cream boards, dark eaves, dormer, steps with iron rails, door between lights and tall windows, windows along the side",
            known: Known::Seen,
            from: "Photos in the packet of the design review of 2024",
        },
        Evidence {
            what: "Red piers before they were painted, bay at the side",
            known: Known::Seen,
            from: "Photo of the county assessor of 2023",
        },
        Evidence {
            what: "Gray roof with its ridge along the front and one to the back, vents",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 39 feet, porch of 11 feet, deck behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-898.3, 1043.4));

pub static HOME: Home = Home {
    at: [-905.69, 1031.44, 118.5],
    floor: 36.11,
    coat: Coat {
        wall: C(0xeadfb4),
        boards: Some(0.14),
        base: C(0xecebe6),
        trim: C(0xeeeeea),
        shutter: C(0x2a302e),
        roof: C(0x5c5f63),
        door: C(0x2b3034),
    },
    parts: &[
        Part::new([0.4, 4.2, 12.9, 17.2], 4.3, 0.35, Crown::Wide(7.3)),
        Part::new([0.4, 17.2, 12.9, 22.2], 3.6, 0.35, Crown::Deep(6.9)),
        Part::new([2.6, 10.0, 10.7, 19.0], 4.6, 0.2, Crown::Deep(6.9)).on(4.4),
        Part::new([3.6, 4.7, 9.6, 9.6], 6.0, 0.5, Crown::Shed(On::Back(0.0), 6.9)).on(4.3),
    ],
    walls: &[
        (On::Front(4.2), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.4),
            &[
                sash(&[5.83, 9.07, 12.32, 15.57], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.7], 0.36, [4.65, 5.75]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.9),
            &[
                sash(&[5.83, 9.07, 12.32, 15.57], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.7], 0.36, [4.65, 5.75]).panes([1, 1]),
            ],
        ),
        (
            On::Back(22.2),
            &[
                hole(Kind::Glazed, &[8.21], 0.45, [0.0, 2.1]),
                sash(&[1.96, 5.09, 11.34], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.65], 0.36, [3.95, 5.05]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[sash(&[18.45, 20.95], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.9),
            &[sash(&[18.45, 20.95], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Front(4.2),
            &[sash(&[2.6, 4.5, 8.7, 10.7], 0.5, [0.3, 2.6]).panes([1, 1])],
        ),
        (
            On::Front(4.7),
            &[sash(&[4.6, 5.6, 6.6, 7.6, 8.6], 0.42, [5.0, 5.8]).panes([3, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.5, 12.9, 4.2],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Brick(0.38),
            posts: &[
                [0.7, 0.8],
                [4.67, 0.8],
                [8.63, 0.8],
                [12.6, 0.8],
                [0.7, 4.1],
                [12.6, 4.1],
            ],
            steps: &[([6.6, 0.5], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.41, 22.2, 9.01, 23.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.21, 23.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.0], [6.6, -5.65]], 1.6)],
        shrubs: &[
            ([1.6, -0.6], 0.8, 0.8, Mat::DarkLeaf),
            ([11.6, -0.6], 0.8, 0.8, Mat::DarkLeaf),
        ],
        lot: &[[-891.6, 1057.7], [-884.3, 1043.0], [-904.5, 1033.2], [-912.0, 1047.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
