//! 218 Orange Street: a house of 1880 with two storeys in deep blue boards, with a porch on thin turned posts that turns one corner, now two flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0192"],
    address: "218 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards, white corner boards and frieze, gable, paired and single windows, tall windows and door under the porch, turned posts with brackets, sawn balusters, brick base and steps with brick walls, gas meter, shrubs, brick walk",
            known: Known::Seen,
            from: "Photo of a sales listing of 2026, looked at only",
        },
        Evidence {
            what: "The rooms: a listing tells of two flats, each with two bedrooms, a bath and a kitchen, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-937.5, -189.6));

pub static HOME: Home = Home {
    at: [-946.08, -195.36, 87.6],
    floor: 29.20,
    coat: Coat {
        wall: C(0x2f4f7c),
        boards: Some(0.14),
        base: C(0x8a4436),
        trim: C(0xf4f4f1),
        shutter: C(0x2a302e),
        roof: C(0x3f4246),
        door: C(0xe9e6dc),
    },
    parts: &[Part::new([0.89, 2.45, 10.7, 13.12], 7.4, 0.35, Crown::Deep(9.0))],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[2.52, 5.79], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(13.12),
            &[
                hole(Kind::Glazed, &[5.79], 0.45, [0.0, 2.1]),
                sash(&[2.52, 9.06], 0.46, [0.65, 2.75]),
                sash(&[2.52, 5.79, 9.06], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Left(0.89),
            &[
                sash(&[4.23, 7.78, 11.34], 0.46, [0.65, 2.75]),
                sash(&[6.56, 9.19, 11.81], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Right(10.7),
            &[
                sash(&[4.23, 7.78, 11.34], 0.46, [0.65, 2.75]),
                sash(&[4.23, 7.78, 11.34], 0.46, [4.45, 6.4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.89, 0.0, 9.55, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.08),
            posts: &[[1.19, 0.3], [3.88, 0.3], [6.56, 0.3], [9.25, 0.3], [9.25, 2.35]],
            rails: &[
                &[[1.39, 0.3], [3.68, 0.3]],
                &[[4.08, 0.3], [6.36, 0.3]],
                &[[9.25, 0.5], [9.25, 2.15]],
            ],
            steps: &[([8.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 0.0, 0.89, 5.26],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.08),
            posts: &[[0.3, 0.3], [0.3, 2.73], [0.3, 5.16]],
            rails: &[&[[0.3, 0.5], [0.3, 2.53]], &[[0.3, 2.93], [0.3, 4.96]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.0, 13.12, 6.59, 14.22],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.79, 14.22], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.4, -1.5], [8.4, -5.9]], 1.4)],
        shrubs: &[
            ([2.8, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([5.2, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([0.2, -1.4], 0.4, 1.7, Mat::DarkLeaf),
        ],
        trees: &[[-922.0, -187.0, 5.5, 18.2], [-925.0, -196.0, 2.0, 7.5]],
        lot: &[[-922.4, -196.5], [-952.3, -196.4], [-948.8, -184.2], [-921.5, -185.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_218",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.2, 2.45, 10.7, 13.12],
        }, // hall
        Section {
            level: 0,
            plan: [0.89, 2.45, 7.2, 8.43],
        }, // living
        Section {
            level: 0,
            plan: [0.89, 8.43, 7.2, 13.12],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.2, 2.45, 10.7, 10.67],
        }, // landing
        Section {
            level: 1,
            plan: [0.89, 2.45, 7.2, 8.13],
        }, // living
        Section {
            level: 1,
            plan: [0.89, 8.13, 7.2, 13.12],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.2, 10.67, 10.7, 13.12],
        }, // bath
    ],
};
