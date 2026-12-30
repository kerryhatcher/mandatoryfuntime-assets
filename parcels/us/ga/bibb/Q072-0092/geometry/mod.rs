//! 1071 Walnut Street: a large tall house under a grey roof with three small dormers, with two storeys and an attic, now six flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0092"],
    address: "1071 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grey roof with three dormers on the front slope",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of six flats of 1 and 2 bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-909.3, -236.8));

pub static HOME: Home = Home {
    at: [-918.07, -229.42, 0.4],
    floor: 24.69,
    coat: Coat {
        wall: C(0xdcd8ca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86898b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.09, 2.93, 14.61, 13.5], 7.0, 0.35, Crown::Wide(11.4)),
        Part::new([14.61, 3.79, 16.19, 8.48], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([3.85, 4.4, 5.35, 8.0], 9.0, 0.2, Crown::Deep(10.0)).on(7.6),
        Part::new([7.6, 4.4, 9.1, 8.0], 9.0, 0.2, Crown::Deep(10.0)).on(7.6),
        Part::new([11.35, 4.4, 12.85, 8.0], 9.0, 0.2, Crown::Deep(10.0)).on(7.6),
    ],
    walls: &[
        (
            On::Front(2.93),
            &[
                hole(Kind::Glazed, &[8.3], 0.48, [0.0, 2.15]),
                sash(&[3.65, 6.79, 9.91, 13.04], 0.46, [0.65, 2.75]),
                sash(&[13.95], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(13.5),
            &[
                hole(Kind::Glazed, &[9.91], 0.45, [0.0, 2.1]),
                sash(&[3.65, 6.79, 13.04], 0.46, [0.65, 2.75]),
                sash(&[3.65, 6.79, 9.91, 13.04], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Left(2.09),
            &[
                sash(&[4.69, 8.21, 11.74], 0.46, [0.65, 2.75]),
                sash(&[4.69, 8.21, 11.74], 0.46, [4.25, 6.2]),
                sash(&[8.21], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Right(14.61),
            &[
                sash(&[9.62, 12.21], 0.46, [0.65, 2.75]),
                sash(&[4.69, 8.21, 11.74], 0.46, [4.25, 6.2]),
                sash(&[8.21], 0.36, [7.35, 8.45]),
            ],
        ),
        (On::Front(3.79), &[sash(&[15.4], 0.46, [0.65, 2.55])]),
        (On::Back(8.48), &[sash(&[15.4], 0.46, [0.65, 2.55])]),
        (On::Right(16.19), &[sash(&[4.96, 7.31], 0.46, [0.65, 2.55])]),
        (
            On::Front(4.4),
            &[hole(Kind::Fixed([1, 1]), &[4.6, 8.35, 12.1], 0.4, [8.2, 8.95])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.2, 13.4, 2.93],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Doric(0.17),
            posts: &[
                [0.7, 0.5],
                [3.18, 0.5],
                [5.66, 0.5],
                [7.25, 0.5],
                [9.35, 0.5],
                [10.62, 0.5],
                [13.1, 0.5],
                [0.7, 2.83],
                [13.1, 2.83],
            ],
            rails: &[
                &[[0.9, 0.5], [2.98, 0.5]],
                &[[3.38, 0.5], [5.46, 0.5]],
                &[[5.86, 0.5], [7.05, 0.5]],
                &[[9.55, 0.5], [10.42, 0.5]],
                &[[10.82, 0.5], [12.9, 0.5]],
                &[[0.7, 0.7], [0.7, 2.63]],
                &[[13.1, 0.7], [13.1, 2.63]],
            ],
            steps: &[([8.3, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.11, 13.5, 10.71, 14.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.91, 14.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.3, -1.3], [8.3, -9.7]], 1.4)],
        fences: &[(&[[-4.4, 19.0], [-4.2, -1.0]], 1.6, Fence::Boards)],
        trees: &[
            [-914.0, -257.0, 5.5, 23.6],
            [-904.5, -257.0, 7.0, 22.6],
            [-910.5, -249.5, 7.0, 17.1],
            [-904.0, -249.0, 7.0, 16.8],
            [-898.0, -260.5, 7.0, 15.4],
            [-921.0, -236.0, 3.0, 3.9],
        ],
        lot: &[
            [-894.2, -262.2],
            [-925.9, -259.7],
            [-925.8, -227.8],
            [-895.9, -229.9],
            [-896.0, -244.8],
            [-894.4, -258.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1071",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.1, 2.93, 9.25, 13.5],
        }, // hall
        Section {
            level: 0,
            plan: [2.09, 2.93, 6.1, 6.87],
        }, // living
        Section {
            level: 0,
            plan: [2.09, 6.87, 6.1, 10.34],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.09, 10.34, 6.1, 13.5],
        }, // bed
        Section {
            level: 0,
            plan: [9.25, 2.93, 14.61, 6.87],
        }, // living
        Section {
            level: 0,
            plan: [9.25, 6.87, 14.61, 10.34],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.25, 10.34, 14.61, 13.5],
        }, // bed
        Section {
            level: 1,
            plan: [6.1, 2.93, 9.25, 11.3],
        }, // landing
        Section {
            level: 1,
            plan: [2.09, 2.93, 6.1, 6.87],
        }, // living
        Section {
            level: 1,
            plan: [2.09, 6.87, 6.1, 10.34],
        }, // kitchen
        Section {
            level: 1,
            plan: [2.09, 10.34, 6.1, 13.5],
        }, // bed
        Section {
            level: 1,
            plan: [9.25, 2.93, 14.61, 6.87],
        }, // living
        Section {
            level: 1,
            plan: [9.25, 6.87, 14.61, 10.34],
        }, // kitchen
        Section {
            level: 1,
            plan: [9.25, 10.34, 14.61, 13.5],
        }, // bed
        Section {
            level: 1,
            plan: [6.1, 11.3, 9.25, 13.5],
        }, // store
    ],
};
