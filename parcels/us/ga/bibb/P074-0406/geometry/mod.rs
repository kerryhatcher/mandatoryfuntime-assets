//! 1709 Rembert Ave: a house of 1890 in grey-tan boards under roofs of ribbed metal, with a wing that stands forward and a porch on white posts beside it.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0406"],
    address: "1709 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, metal roofs, wing, porch, posts, rail, door with a half round of glass, windows, steps and walk",
            known: Known::Seen,
            from: "Photo of a sales listing of 2019, looked at only",
        },
        Evidence {
            what: "The back and the sides, and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms, 2 baths, wood floors and three fireplaces, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1483.1, 1305.6));

pub static HOME: Home = Home {
    at: [-1490.28, 1312.56, -1.3],
    floor: 26.42,
    coat: Coat {
        wall: C(0xb7ab99),
        boards: Some(0.14),
        base: C(0xa79c8b),
        trim: C(0xf5f3ee),
        shutter: C(0x2a302e),
        roof: C(0x9ba1a5),
        door: C(0xf1efea),
    },
    parts: &[
        Part::new([0.7, 0.15, 5.6, 3.0], 3.4, 0.35, Crown::Hip(4.9)),
        Part::new([0.7, 3.0, 12.75, 12.3], 3.7, 0.35, Crown::Hip(6.8)),
        Part::new([3.8, 12.3, 12.75, 14.7], 2.6, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
    ],
    walls: &[
        (On::Left(0.7), &[sash(&[1.57], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(5.6), &[sash(&[1.57], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Front(3.0), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (On::Back(12.3), &[sash(&[2.2], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(0.7),
            &[sash(&[4.55, 7.65, 10.75], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(12.75),
            &[sash(&[4.55, 7.65, 10.75], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Back(14.7),
            &[
                hole(Kind::Glazed, &[8.27], 0.45, [0.0, 2.1]),
                sash(&[5.29, 11.26], 0.42, [0.65, 2.25]).panes([2, 2]),
            ],
        ),
        (On::Left(3.8), &[sash(&[13.5], 0.42, [0.65, 2.25]).panes([2, 2])]),
        (On::Right(12.75), &[sash(&[13.5], 0.42, [0.65, 2.25]).panes([2, 2])]),
        (On::Front(0.15), &[sash(&[3.1], 0.48, [0.4, 2.4]).panes([2, 2])]),
        (On::Front(3.0), &[sash(&[8.9, 11.2], 0.45, [0.4, 2.4]).panes([2, 2])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, 0.6, 12.75, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.7),
            post: Post::Square(0.11),
            posts: &[[5.9, 0.9], [9.17, 0.9], [12.45, 0.9], [12.45, 2.9]],
            rails: &[&[[9.37, 0.9], [12.25, 0.9]], &[[12.45, 1.1], [12.45, 2.7]]],
            steps: &[([6.8, 0.6], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.47, 14.7, 9.07, 15.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.27, 15.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.8, -0.9], [6.8, -6.8]], 1.4)],
        shrubs: &[
            ([1.6, -0.7], 0.5, 0.7, Mat::DarkLeaf),
            ([3.2, -0.7], 0.4, 0.5, Mat::DarkLeaf),
            ([4.6, -0.7], 0.55, 0.8, Mat::DarkLeaf),
            ([9.0, -0.4], 0.5, 0.7, Mat::DarkLeaf),
            ([10.6, -0.4], 0.5, 0.7, Mat::DarkLeaf),
        ],
        coolers: &[[-1.0, 12.8]],
        trees: &[[-1491.5, 1295.0, 5.5, 14.9], [-1477.5, 1294.5, 6.0, 12.0]],
        lot: &[
            [-1476.2, 1278.6],
            [-1494.3, 1278.9],
            [-1494.5, 1314.5],
            [-1475.8, 1314.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "rembert_ave_1709",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.65, 3.0, 7.55, 12.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.7, 3.0, 5.65, 6.62],
        }, // dining
        Section {
            level: 0,
            plan: [0.7, 6.62, 5.65, 10.06],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.7, 10.06, 5.65, 12.3],
        }, // bath
        Section {
            level: 0,
            plan: [7.55, 3.0, 12.75, 6.58],
        }, // living
        Section {
            level: 0,
            plan: [7.55, 6.58, 12.75, 9.44],
        }, // bed
        Section {
            level: 0,
            plan: [7.55, 9.44, 12.75, 12.3],
        }, // bed
        Section {
            level: 0,
            plan: [0.7, 0.15, 5.6, 3.0],
        }, // bed
    ],
};
