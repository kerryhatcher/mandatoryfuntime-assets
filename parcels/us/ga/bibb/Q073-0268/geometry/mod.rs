//! 606 Orange Street: a long low office of 1975 with white walls and flat roofs. Its front wing is higher and reaches out as a roof over the door, on a pier of brown brick, with a big red 618. The ground falls behind it, so that a lower floor shows there, with a long roof over the parking places.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0268"],
    address: "606 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls, higher wing with the roof over the door, red number 618, brown brick, low front with its flat edge, shrubs, drive, low brick wall",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Wide lawn, row of round shrubs, brick piers between the bays of the low front, thin conifers",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "White roofs, long ribbed roof behind, drive and parking places, islands",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Building of 70 by 134 feet, roof over the door of 10 by 30 feet, roof behind of 80 by 20 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Heights of all roofs, and ground that falls by 3.5 m to the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The sides, the lower floor and what lies inside",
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

crate::home_detail!(Vec2::new(-644.4, 612.9));

pub static HOME: Home = Home {
    at: [-665.61, 597.00, 89.3],
    floor: 31.70,
    coat: Coat {
        wall: C(0xefeeea),
        boards: None,
        base: C(0xefeeea),
        trim: C(0xf6f6f3),
        shutter: C(0x2a302e),
        roof: C(0xe6e5e1),
        door: C(0x2d3236),
    },
    parts: &[
        Part::new([5.4, 1.8, 26.5, 40.2], 2.9, 0.12, Crown::Flat(0.0)),
        Part::new([9.6, 40.2, 18.6, 43.2], 2.6, 0.12, Crown::Flat(0.0)),
        Part::new([4.9, 0.7, 16.0, 10.8], 3.9, 0.1, Crown::Flat(0.0)),
    ],
    signs: &[Plate {
        on: On::Front(0.7),
        at: [7.0, 3.35],
        text: "618",
        dot: 0.07,
        mat: Mat::RedCloth,
        board: Plank::None,
    }],
    walls: &[
        (
            On::Back(40.2),
            &[sash(&[7.4, 19.92, 22.55, 25.18], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Left(5.4),
            &[sash(&[6.6, 16.2, 25.8, 35.4], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Right(26.5),
            &[sash(
                &[3.4, 6.6, 9.8, 13.0, 16.2, 19.4, 22.6, 25.8, 29.0, 32.2, 35.4, 38.6],
                0.46,
                [0.65, 2.55],
            )
            .panes([1, 1])],
        ),
        (On::Left(9.6), &[sash(&[41.7], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (On::Right(18.6), &[sash(&[41.7], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (
            On::Front(1.8),
            &[hole(
                Kind::Fixed([2, 1]),
                &[17.6, 19.6, 21.6, 23.6, 25.4],
                0.75,
                [0.5, 2.3],
            )],
        ),
        (
            On::Left(4.9),
            &[
                hole(Kind::Shop, &[6.4], 0.95, [0.0, 2.2]),
                hole(Kind::Fixed([1, 1]), &[3.6, 8.8], 0.6, [0.3, 2.2]),
            ],
        ),
        (On::Back(43.2), &[hole(Kind::Shop, &[14.0], 0.95, [-3.55, -1.4])]),
        (
            On::Back(40.2),
            &[hole(Kind::Fixed([2, 1]), &[7.6, 20.8, 23.4], 0.8, [-2.6, -1.2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.0, 0.7, 4.9, 10.8],
            y: [-0.06, 3.9],
            beam: 0.7,
            over: 0.1,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.45),
            posts: &[[1.8, 2.0], [1.8, 9.8]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.5, 43.4, 24.5, 49.9],
            y: [-4.4, -0.94],
            beam: 0.25,
            over: 0.1,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.1),
            posts: &[
                [0.0, 43.9],
                [0.0, 49.4],
                [6.0, 43.9],
                [6.0, 49.4],
                [12.0, 43.9],
                [12.0, 49.4],
                [18.0, 43.9],
                [18.0, 49.4],
                [24.0, 43.9],
                [24.0, 49.4],
            ],
            floor: Mat::Asphalt,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[-6.0, -9.0], [0.9, -9.0], [0.9, 43.3], [-6.0, 43.3]]),
            (Mat::Asphalt, &[[-6.0, 43.3], [28.0, 43.3], [28.0, 62.0], [-6.0, 62.0]]),
            (Mat::Concrete, &[[1.0, -1.0], [4.9, -1.0], [4.9, 0.7], [1.0, 0.7]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[-4.6, 20.0], [-0.2, 20.0]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 22.75], [-0.2, 22.75]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 25.5], [-0.2, 25.5]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 28.25], [-0.2, 28.25]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 31.0], [-0.2, 31.0]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 33.75], [-0.2, 33.75]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 36.5], [-0.2, 36.5]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 39.25], [-0.2, 39.25]], 0.1),
            (Mat::WhitePaint, &[[-4.6, 42.0], [-0.2, 42.0]], 0.1),
        ],
        shrubs: &[
            ([16.6, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([18.1, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([19.6, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([21.1, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([22.6, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([24.1, 0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([9.4, -0.3], 0.45, 2.6, Mat::DarkLeaf),
            ([10.4, -0.3], 0.45, 2.8, Mat::DarkLeaf),
            ([11.4, -0.3], 0.45, 2.5, Mat::DarkLeaf),
        ],
        trees: &[
            [-666.5, 625.0, 3.0, 18.6],
            [-608.0, 626.5, 5.0, 10.5],
            [-614.5, 625.0, 2.0, 10.5],
            [-620.5, 624.5, 2.5, 7.0],
            [-631.0, 628.5, 2.5, 5.1],
            [-644.5, 598.5, 3.0, 4.7],
        ],
        lot: &[[-600.1, 597.0], [-674.5, 595.9], [-674.5, 628.4], [-600.3, 629.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
