//! 596 College Street: a white clapboard house of about 1910 by Neel Reid, with black shutters, five windows across, and a small porch of slim columns over a paneled door. Brick steps and a stone walk lead up to it.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0253"],
    address: "596 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, shutters, porch with columns and lantern, door between lights, brick steps, clipped shrubs, iron rails; side porch with columns, back with its hip",
            known: Known::Seen,
            from: "Photo of the county assessor of 2019",
        },
        Evidence {
            what: "Front in fall, stone walk with low curbs",
            known: Known::Seen,
            from: "Photo of 2011 on the site Flickr, looked at only",
        },
        Evidence {
            what: "White flat middle of the roof with its rail, carriage house",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 46 feet, side porch, carriage house",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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
    also: &[Vec2::new(-806.6, 598.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-835.5, 596.3));

pub static HOME: Home = Home {
    at: [-847.83, 587.89, 74.9],
    floor: 39.05,
    coat: Coat {
        wall: C(0xf3f3f0),
        boards: Some(0.14),
        base: C(0x9a5a48),
        trim: C(0xf8f7f4),
        shutter: C(0x1f2324),
        roof: C(0x5c5f64),
        door: C(0xf3f1ec),
    },
    parts: &[
        Part::new(
            [5.4, 2.4, 20.8, 14.4],
            7.1,
            0.35,
            Crown::Deck([10.2, 7.4, 16.0, 11.4], 10.2),
        ),
        Part::new([0.8, 9.6, 5.4, 14.4], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new([7.2, 14.4, 19.6, 18.9], 7.1, 0.35, Crown::Hip(8.9)),
        Part::new([9.6, 18.9, 20.0, 21.6], 3.6, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([15.8, 37.6, 24.7, 42.6], 5.6, 0.3, Crown::Wide(7.4)),
        Part::new([17.6, 31.2, 23.7, 37.6], 3.2, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[13.1], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.4),
            &[
                sash(&[6.2], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.2], 0.46, [4.3, 6.25]).panes([3, 2]),
            ],
        ),
        (On::Left(5.4), &[sash(&[4.15, 7.65], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Right(20.8),
            &[
                sash(&[3.9, 6.9, 9.9, 12.9], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[3.9, 6.9, 9.9, 12.9], 0.46, [4.3, 6.25]).panes([3, 2]),
            ],
        ),
        (
            On::Front(9.6),
            &[sash(&[3.1], 0.46, [0.65, 2.75]).panes([3, 2]).shutters()],
        ),
        (On::Back(14.4), &[sash(&[3.1], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Left(0.8), &[sash(&[10.8, 13.2], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Back(18.9),
            &[
                sash(&[8.3], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[8.75, 11.85, 14.95, 18.05], 0.46, [4.3, 6.25]).panes([3, 2]),
            ],
        ),
        (
            On::Left(7.2),
            &[
                sash(&[16.65], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[16.65], 0.46, [4.3, 6.25]).panes([3, 2]),
            ],
        ),
        (
            On::Right(19.6),
            &[
                sash(&[16.65], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[16.65], 0.46, [4.3, 6.25]).panes([3, 2]),
            ],
        ),
        (
            On::Back(21.6),
            &[
                hole(Kind::Glazed, &[14.8], 0.45, [0.0, 2.1]),
                sash(&[11.33, 18.27], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (On::Left(9.6), &[sash(&[20.25], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Right(20.0), &[sash(&[20.25], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Front(2.4),
            &[
                sash(&[11.75, 14.45], 0.22, [0.7, 2.3]).panes([1, 3]),
                sash(&[7.0, 9.4, 16.8, 19.2], 0.52, [0.4, 2.4]).panes([3, 3]).shutters(),
                sash(&[7.0, 9.4, 13.1, 16.8, 19.2], 0.46, [4.6, 6.4])
                    .panes([3, 2])
                    .shutters(),
            ],
        ),
        (
            On::Left(15.8),
            &[
                sash(&[38.8, 41.3], 0.46, [0.6, 2.2]).panes([3, 2]),
                sash(&[38.8, 41.3], 0.46, [3.5, 5.1]).panes([3, 2]),
            ],
        ),
        (
            On::Front(31.2),
            &[
                hole(Kind::Door, &[20.6], 0.45, [-0.65, 1.4]),
                sash(&[18.7, 22.5], 0.42, [0.4, 1.9]).panes([3, 2]),
            ],
        ),
        (On::Right(23.7), &[sash(&[33.0, 35.8], 0.42, [0.4, 1.9]).panes([3, 2])]),
        (On::Back(42.6), &[hole(Kind::Garage, &[18.2, 22.0], 1.25, [-0.65, 1.6])]),
    ],
    porches: &[
        Porch {
            deck: [10.8, 0.3, 15.4, 2.4],
            y: [-0.06, 4.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[[11.1, 0.6], [15.1, 0.6], [11.1, 2.3], [15.1, 2.3]],
            steps: &[([13.1, 0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.8, 2.6, 5.4, 9.6],
            y: [-0.06, 4.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[[1.1, 2.9], [5.1, 2.9], [1.1, 6.2], [1.1, 9.5]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.0, 21.6, 15.6, 22.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.8, 22.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[13.1, -1.2], [13.1, -4.6]], 1.8)],
        shrubs: &[
            ([6.2, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([7.4, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([8.6, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([9.8, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([16.4, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([17.6, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([18.8, 1.5], 0.55, 0.8, Mat::DarkLeaf),
            ([20.0, 1.5], 0.55, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-828.5, 579.0, 7.0, 21.5],
            [-813.5, 573.5, 2.5, 12.3],
            [-820.5, 600.5, 4.0, 9.4],
            [-806.0, 583.0, 5.0, 9.1],
        ],
        lot: &[[-806.9, 568.6], [-853.0, 582.4], [-844.4, 613.0], [-798.1, 600.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
