//! 824 Cherry St: a grey raised cottage with a steep roof, a wide dormer of four small windows and a long white stair up to a porch across half its front.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0717"],
    address: "824 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Grey boards, dormer, porch with square posts and pickets, closed bay with a pair of windows, white stair, brick base, brick landing, young trees",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-391.4, 170.0));

pub static HOME: Home = Home {
    at: [-386.87, 162.22, -179.4],
    floor: 8.40,
    coat: Coat {
        wall: C(0x9a9fa1),
        boards: Some(0.14),
        base: C(0x8a4b3b),
        trim: C(0xf5f5f1),
        shutter: C(0x2a302e),
        roof: C(0x43474b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.6, 9.4, 14.9], 3.38, 0.02, Crown::Bare),
        Part::new([4.6, 0.0, 9.4, 2.6], 3.38, 0.02, Crown::Bare),
        Part::new([0.0, 0.0, 9.4, 14.9], 3.4, 0.4, Crown::Wide(9.4)).on(3.0),
        Part::new([1.0, 2.0, 8.4, 7.0], 6.9, 0.25, Crown::Shed(On::Back(0.0), 8.4)).on(4.6),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[2.3], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.9),
            &[
                hole(Kind::Glazed, &[4.7], 0.45, [0.0, 2.1]),
                sash(&[1.57, 7.83], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.14, 7.21, 10.29, 13.36], 0.46, [0.65, 2.55])]),
        (On::Right(9.4), &[sash(&[4.14, 7.21, 10.29, 13.36], 0.46, [0.65, 2.55])]),
        (On::Left(4.6), &[sash(&[1.3], 0.46, [0.65, 2.55])]),
        (On::Right(9.4), &[sash(&[1.3], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[7.45], 0.36, [3.75, 4.85])]),
        (On::Right(9.4), &[sash(&[7.45], 0.36, [3.75, 4.85])]),
        (On::Front(0.0), &[sash(&[6.5, 7.5], 0.45, [0.6, 2.4])]),
        (On::Front(2.0), &[sash(&[2.2, 3.9, 5.6, 7.3], 0.4, [5.5, 6.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 4.6, 2.6],
            y: [-0.06, 3.0],
            beam: 0.35,
            over: 0.4,
            roof: Crown::Bare,
            post: Post::Square(0.11),
            posts: &[[0.3, 0.3], [4.3, 0.3], [0.3, 2.5]],
            rails: &[&[[0.3, 0.5], [0.3, 2.3]]],
            steps: &[([2.3, 0.0], On::Front(0.0), 1.8, Mat::WhitePaint)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.9, 14.9, 5.5, 16.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.7, 16.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.3, -1.5], [2.3, -4.9]], 1.4)],
        shrubs: &[
            ([5.4, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([6.6, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([7.8, -0.7], 0.5, 0.8, Mat::DarkLeaf),
        ],
        lot: &[[-386.6, 159.4], [-398.9, 159.6], [-399.0, 178.5], [-386.6, 178.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
