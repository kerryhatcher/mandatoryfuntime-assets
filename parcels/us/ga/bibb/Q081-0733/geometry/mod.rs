//! 875 Orange Terrace: a white house of 1900 with rose-pink trim, two steep gables side by side with slatted vents, and a little porch with a frieze of spindles at its right.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0733"],
    address: "875 Orange Terrace",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, pink trim, gables, vents, porch, turned posts, frieze, door with many panes, grey steps with white rails, bay with tall windows, brick walk, planted garden, yucca, yellow kerb",
            known: Known::Seen,
            from: "Street picture of November 2021, looked at only",
        },
        Evidence {
            what: "Grey roof of crossing gables, three machines behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of 4 bedrooms and 3 baths, or of two flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-444.5, 966.9));

pub static HOME: Home = Home {
    at: [-451.62, 973.45, 13.1],
    floor: 33.99,
    coat: Coat {
        wall: C(0xf4f2ee),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xdba0a4),
        shutter: C(0x2a302e),
        roof: C(0x8a8e91),
        door: C(0xf2f0ea),
    },
    parts: &[
        Part::new([0.3, 1.4, 9.3, 11.1], 6.9, 0.35, Crown::Hip(10.6)),
        Part::new([0.9, 0.2, 4.7, 1.4], 6.9, 0.12, Crown::Flat(0.0)),
        Part::new([4.2, 11.1, 6.7, 15.7], 6.6, 0.35, Crown::Deep(8.6)),
        Part::new([0.3, 11.1, 4.2, 15.7], 3.0, 0.35, Crown::Shed(On::Right(0.0), 5.0)),
        Part::new([6.7, 11.1, 9.3, 15.7], 2.9, 0.35, Crown::Shed(On::Left(0.0), 4.0)),
        Part::new([0.7, 0.1, 4.9, 6.0], 6.9, 0.3, Crown::Deep(10.2)).on(6.6),
        Part::new([5.3, 1.3, 9.4, 6.0], 6.9, 0.3, Crown::Deep(10.0)).on(6.6),
    ],
    walls: &[
        (On::Front(1.4), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(11.1), &[sash(&[8.0], 0.46, [4.2, 6.15]).panes([1, 1])]),
        (
            On::Left(0.3),
            &[
                sash(&[3.02, 6.25, 9.48], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.02, 6.25, 9.48], 0.46, [4.2, 6.15]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.3),
            &[
                sash(&[3.02, 6.25, 9.48], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.02, 6.25, 9.48], 0.46, [4.2, 6.15]).panes([1, 1]),
            ],
        ),
        (On::Front(11.1), &[sash(&[5.45], 0.36, [6.95, 7.7]).panes([1, 1])]),
        (
            On::Back(15.7),
            &[
                sash(&[5.45], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[5.45], 0.46, [4.05, 5.8]).panes([1, 1]),
                sash(&[5.45], 0.36, [6.95, 7.7]).panes([1, 1]),
            ],
        ),
        (On::Right(6.7), &[sash(&[13.4], 0.46, [4.05, 5.8]).panes([1, 1])]),
        (On::Back(15.7), &[hole(Kind::Glazed, &[2.25], 0.45, [0.0, 2.1])]),
        (On::Left(0.3), &[sash(&[13.4], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Back(15.7), &[sash(&[8.0], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(9.3), &[sash(&[13.4], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(0.2),
            &[
                sash(&[1.9, 2.8, 3.7], 0.38, [0.5, 2.7]),
                sash(&[2.2, 3.4], 0.42, [4.2, 6.1]),
                hole(Kind::Louvre, &[2.8], 0.26, [8.0, 8.8]),
            ],
        ),
        (
            On::Front(1.3),
            &[
                sash(&[6.6, 8.0], 0.4, [4.2, 6.1]),
                hole(Kind::Louvre, &[7.3], 0.26, [8.0, 8.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.6, -0.2, 9.3, 1.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.08),
            posts: &[[5.9, 0.1], [9.0, 0.1], [5.9, 1.3], [9.0, 1.3]],
            rails: &[&[[5.9, 0.3], [5.9, 1.1]], &[[9.0, 0.3], [9.0, 1.1]]],
            steps: &[([7.6, -0.2], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.45, 15.7, 3.05, 16.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.25, 16.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.6, -1.7], [7.6, -7.35]], 1.4)],
        shrubs: &[
            ([1.0, -1.2], 0.6, 0.8, Mat::DarkLeaf),
            ([2.2, -1.6], 0.7, 0.8, Mat::DarkLeaf),
            ([3.6, -1.2], 0.6, 0.7, Mat::DarkLeaf),
            ([4.8, -1.9], 0.5, 0.7, Mat::DarkLeaf),
        ],
        coolers: &[[6.0, 16.7]],
        lot: &[[-443.2, 978.9], [-437.5, 951.1], [-448.1, 950.3], [-452.4, 974.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_ter_875",
    storeys: &[[0.0, 3.25], [3.6, 6.3]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.4, 1.4, 9.3, 11.1],
        }, // hall
        Section {
            level: 0,
            plan: [0.3, 1.4, 6.4, 5.19],
        }, // living
        Section {
            level: 0,
            plan: [0.3, 5.19, 6.4, 8.37],
        }, // dining
        Section {
            level: 0,
            plan: [0.3, 8.37, 6.4, 11.1],
        }, // study
        Section {
            level: 0,
            plan: [4.2, 11.1, 6.7, 15.7],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.4, 1.4, 9.3, 8.8],
        }, // landing
        Section {
            level: 1,
            plan: [0.3, 1.4, 6.4, 4.63],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 4.63, 6.4, 7.87],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 7.87, 6.4, 11.1],
        }, // bed
        Section {
            level: 1,
            plan: [4.2, 11.1, 6.7, 15.7],
        }, // bed
        Section {
            level: 1,
            plan: [6.4, 8.8, 9.3, 11.1],
        }, // bath
    ],
};
