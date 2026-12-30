//! 1038 Walnut Street: a town house in green boards with two storeys over a floor for cars, with a gallery along the front, above a shared drive.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0227"],
    address: "1038 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Green boards, red-brown posts and rail, white glazed doors, black lanterns, white board ceiling",
            known: Known::Seen,
            from: "Photo of a rental listing, looked at only",
        },
        Evidence {
            what: "Dark roof and the shared drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The ground floor with its garage doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of generous rooms, a fireplace and a laundry, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-802.7, -174.0));

pub static HOME: Home = Home {
    at: [-795.36, -183.03, -179.7],
    floor: 29.00,
    coat: Coat {
        wall: C(0x7c9474),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf2f1ec),
        shutter: C(0x2a302e),
        roof: C(0x55585b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.43, 2.45, 14.37, 16.44], 4.8, 0.35, Crown::Wide(8.0)),
        Part::new([14.37, 2.2, 17.6, 5.12], 4.4, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[7.9], 0.48, [0.0, 2.15]),
                sash(&[3.05, 6.28, 9.52, 12.75], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(16.44),
            &[
                hole(Kind::Glazed, &[9.52], 0.45, [0.0, 2.1]),
                sash(&[3.05, 6.28, 12.75], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.43),
            &[
                sash(&[3.85, 6.65, 9.45, 12.24, 15.04], 0.46, [0.65, 2.75]),
                sash(&[9.45], 0.36, [5.15, 6.25]),
            ],
        ),
        (
            On::Right(14.37),
            &[
                sash(&[6.47, 9.32, 12.17, 15.02], 0.46, [0.65, 2.75]),
                sash(&[9.45], 0.36, [5.15, 6.25]),
            ],
        ),
        (On::Front(2.2), &[sash(&[15.98], 0.46, [0.65, 2.75])]),
        (On::Back(5.12), &[sash(&[15.98], 0.46, [0.65, 2.75])]),
        (On::Right(17.6), &[sash(&[3.66], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [1.43, 0.1, 14.37, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.73, 0.4],
                [4.2, 0.4],
                [6.67, 0.4],
                [9.13, 0.4],
                [11.6, 0.4],
                [14.07, 0.4],
                [1.73, 2.35],
                [14.07, 2.35],
            ],
            rails: &[
                &[[1.93, 0.4], [4.0, 0.4]],
                &[[4.4, 0.4], [6.47, 0.4]],
                &[[9.33, 0.4], [11.4, 0.4]],
                &[[11.8, 0.4], [13.87, 0.4]],
                &[[1.73, 0.6], [1.73, 2.15]],
                &[[14.07, 0.6], [14.07, 2.15]],
            ],
            steps: &[([7.9, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.72, 16.44, 10.32, 17.54],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.52, 17.54], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [15.52, 4.01],
            half: [0.5, 0.4],
            top: 9.09,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.59, 10.17],
            half: [0.5, 0.4],
            top: 8.69,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[-3.0, -6.2], [18.0, -6.2], [18.0, -0.6], [-3.0, -0.6]])],
        paths: &[(Mat::Concrete, &[[7.9, -1.4], [7.9, -21.8]], 1.4)],
        trees: &[[-804.5, -161.5, 7.0, 16.5], [-800.5, -194.5, 7.0, 9.0]],
        lot: &[[-796.2, -196.8], [-805.6, -197.0], [-806.0, -158.2], [-796.6, -157.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1038",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.95, 2.45, 8.85, 16.44],
        }, // hall
        Section {
            level: 0,
            plan: [1.43, 2.45, 6.95, 8.7],
        }, // living
        Section {
            level: 0,
            plan: [1.43, 8.7, 6.95, 11.44],
        }, // bath
        Section {
            level: 0,
            plan: [1.43, 11.44, 6.95, 16.44],
        }, // bed
        Section {
            level: 0,
            plan: [8.85, 2.45, 14.37, 7.89],
        }, // dining
        Section {
            level: 0,
            plan: [8.85, 7.89, 14.37, 13.59],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.85, 13.59, 14.37, 16.44],
        }, // bath
        Section {
            level: 0,
            plan: [14.37, 2.2, 17.6, 5.12],
        }, // bed
    ],
};
