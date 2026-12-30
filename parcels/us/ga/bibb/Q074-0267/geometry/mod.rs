//! 1015 Magnolia Street: a low rose red wooden house of 1918 on a high base of rough white blocks. Its white porch has square posts and a turned rail, and its stairs run along the front from the left, under a roof of their own.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0267"],
    address: "1015 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Rose walls, porch on square posts with a turned rail, base of rough white blocks, stairs along the front, small gable on the roof, clipped hedge",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Brick walk and steps at the left, planting before the base",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "White roof of the porch, dark roof, hedge",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Main part with a cut corner at the back",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Openings on sides hidden from view",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-697.8, 261.8));

pub static HOME: Home = Home {
    at: [-696.99, 276.60, -32.6],
    floor: 19.20,
    coat: Coat {
        wall: C(0x8c4a48),
        boards: Some(0.14),
        base: C(0xdcdad3),
        trim: C(0xf2f0ea),
        shutter: C(0x2a302e),
        roof: C(0x54575b),
        door: C(0xece8de),
    },
    parts: &[
        Part::new([0.0, 5.6, 12.4, 13.6], 3.9, 0.35, Crown::Wide(5.6)),
        Part::new([0.0, 13.6, 3.8, 18.2], 3.3, 0.12, Crown::Flat(0.0)),
        Part::new([3.8, 13.6, 5.6, 22.8], 3.3, 0.12, Crown::Flat(0.0)),
        Part::new([5.6, 13.6, 12.4, 22.8], 3.4, 0.35, Crown::Deep(5.3)),
        Part::new([6.4, 6.0, 10.4, 9.8], 4.3, 0.25, Crown::Deep(5.6)).on(4.1),
    ],
    walls: &[
        (
            On::Left(0.0),
            &[sash(&[6.93, 9.6, 12.27], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.4),
            &[sash(&[6.93, 9.6, 12.27], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(18.2), &[sash(&[1.9], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Left(0.0), &[sash(&[15.9], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Back(22.8), &[sash(&[4.7], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Left(3.8), &[sash(&[20.5], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[10.7], 0.45, [0.0, 2.1]),
                sash(&[7.3], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.4),
            &[sash(&[15.13, 18.2, 21.27], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Front(5.6),
            &[
                sash(&[1.9], 0.65, [0.4, 2.6]).panes([1, 1]),
                sash(&[6.0, 10.8], 0.6, [0.4, 2.6]).panes([1, 1]),
                hole(Kind::Entrance, &[8.4], 0.8, [0.0, 2.35]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [9.9, 22.8, 11.5, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.7, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.0, 1.6, 12.4, 5.6],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[4.2, 1.85], [6.2, 1.85], [8.2, 1.85], [10.2, 1.85], [12.2, 1.85]],
            rails: &[
                &[[4.4, 1.85], [6.0, 1.85]],
                &[[6.4, 1.85], [8.0, 1.85]],
                &[[8.4, 1.85], [10.0, 1.85]],
                &[[10.4, 1.85], [12.0, 1.85]],
                &[[12.2, 2.05], [12.2, 5.5]],
                &[[4.2, 3.6], [4.2, 5.5]],
            ],
            steps: &[([4.0, 2.75], On::Left(0.0), 1.3, Mat::WhitePaint)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.1, 1.6, 4.0, 5.6],
            y: [-1.95, 3.0],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[[0.35, 1.85]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [8.8, 14.3],
            half: [0.5, 0.4],
            top: 7.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.2, 7.6],
            half: [0.5, 0.4],
            top: 6.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[0.9, 1.4], [0.9, -9.0]], 1.3)],
        shrubs: &[
            ([5.4, 0.7], 0.8, 1.2, Mat::DarkLeaf),
            ([7.0, 0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([9.0, 0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([10.1, 0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([11.6, 0.8], 0.6, 0.8, Mat::DarkLeaf),
        ],
        hedges: &[(&[[5.6, -7.2], [12.4, -7.2]], 0.9, 1.1)],
        trees: &[[-709.5, 249.5, 6.0, 18.6], [-705.0, 247.5, 5.5, 18.7]],
        lot: &[[-704.3, 241.5], [-716.8, 249.3], [-697.2, 279.3], [-685.5, 272.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
