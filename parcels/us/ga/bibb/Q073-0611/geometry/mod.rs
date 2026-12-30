//! 303 College Street: a large house of 1892 under steep hips and gables, with a porch that turns round its corner at the alley.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0611"],
    address: "303 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, windows, doors and porch posts of all sides: no photo was found, so they follow the houses beside it",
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
    also: &[Vec2::new(-1108.0, 35.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1074.0, 25.5));

pub static HOME: Home = Home {
    at: [-1058.27, 29.39, -104.7],
    floor: 40.8,
    coat: Coat {
        wall: C(0xe3d596),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ebdc),
        shutter: C(0x2a302e),
        roof: C(0x5b5e62),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 1.2, 12.4, 18.0], 8.4, 0.4, Crown::Hip(12.7)),
        Part::new([0.6, 1.0, 5.8, 6.0], 8.4, 0.4, Crown::Deep(10.9)),
        Part::new([8.6, 2.2, 13.0, 7.0], 8.4, 0.35, Crown::Hip(11.6)),
        Part::new([12.4, 11.6, 13.3, 17.6], 8.2, 0.3, Crown::Flat(0.0)),
        Part::new([1.6, 18.0, 11.6, 24.6], 3.9, 0.2, Crown::Shed(On::Front(0.0), 5.4)),
        Part::new([2.8, 24.6, 12.4, 32.4], 4.0, 0.35, Crown::Hip(5.8)),
        Part::new([1.2, 45.7, 14.0, 53.3], 2.8, 0.3, Crown::Hip(3.9)),
        Part::new([0.5, 33.4, 3.4, 37.4], 1.8, 0.15, Crown::Deep(2.5)),
    ],
    // The round corner of the porch.
    turrets: &[Turret {
        middle: [12.3, 2.4],
        r: 2.7,
        sides: 20,
        from: Some(3.06),
        eaves: 3.4,
        peak: 4.4,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(1.0),
            &[
                sash(&[2.0, 3.2, 4.4], 0.48, [0.5, 2.8]),
                sash(&[2.0, 3.2, 4.4], 0.48, [4.6, 6.7]),
                hole(Kind::Fixed([3, 2]), &[3.2], 0.5, [8.7, 9.7]),
            ],
        ),
        (
            On::Front(1.2),
            &[
                hole(Kind::Entrance, &[7.3], 0.5, [0.0, 2.4]),
                sash(&[7.2], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Front(1.2),
            &[
                sash(&[10.0, 11.6], 0.48, [0.5, 2.8]),
                sash(&[10.0, 11.6], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[7.8, 10.6, 13.4, 16.2], 0.48, [0.6, 2.8]),
                sash(&[7.8, 10.6, 13.4, 16.2], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[3.75, 5.65], 0.45, [0.6, 2.8]),
                sash(&[3.75, 5.65], 0.45, [4.6, 6.7]),
            ],
        ),
        (
            On::Right(12.4),
            &[
                sash(&[8.35, 10.25], 0.45, [0.6, 2.8]),
                sash(&[8.35, 10.25], 0.45, [4.6, 6.7]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[13.3, 15.9], 0.48, [0.6, 2.8]),
                sash(&[13.3, 15.9], 0.48, [4.6, 6.7]),
            ],
        ),
        (On::Back(18.0), &[sash(&[2.72, 5.38, 8.03, 10.68], 0.45, [5.6, 7.0])]),
        (On::Left(1.6), &[sash(&[19.95, 22.65], 0.48, [0.7, 2.6])]),
        (On::Right(11.6), &[sash(&[20.1, 22.7], 0.48, [0.7, 2.6])]),
        (On::Left(2.8), &[sash(&[26.5, 28.7, 30.9], 0.48, [0.7, 2.5])]),
        (On::Right(12.4), &[sash(&[26.5, 28.7, 30.9], 0.48, [0.7, 2.5])]),
        (
            On::Back(32.4),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.1]),
                sash(&[4.6, 10.4], 0.48, [0.7, 2.5]),
            ],
        ),
        (
            On::Front(45.7),
            &[
                hole(Kind::Garage, &[4.6], 1.3, [-1.6, 0.9]),
                hole(Kind::Garage, &[8.6], 1.3, [-1.6, 0.9]),
                sash(&[12.0], 0.45, [0.2, 1.6]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.8, -0.4, 12.4, 2.2],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Doric(0.17),
            posts: &[[6.2, -0.1], [8.6, -0.1], [10.6, -0.1]],
            rails: &[&[[8.8, -0.1], [10.4, -0.1]]],
            steps: &[([7.4, -0.4], On::Front(0.0), 2.0, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.4, 0.6, 14.9, 11.6],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.2,
            roof: Crown::Shed(On::Left(0.0), 4.1),
            post: Post::Doric(0.17),
            posts: &[[14.6, 4.4], [14.6, 6.8], [14.6, 9.0], [14.6, 11.3]],
            rails: &[
                &[[14.6, 4.6], [14.6, 6.6]],
                &[[14.6, 7.0], [14.6, 8.8]],
                &[[14.6, 9.2], [14.6, 11.1]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-1.2, 10.6, 0.4, 15.8],
            y: [-0.06, 3.0],
            beam: 0.35,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[-1.0, 10.9], [-1.0, 13.2], [-1.0, 15.5]],
            rails: &[&[[-1.0, 11.1], [-1.0, 13.0]], &[[-1.0, 13.4], [-1.0, 15.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.4, 32.4, 8.8, 33.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.6, 33.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 13.8],
            half: [0.4, 0.6],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.2, 16.2],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.2, 5.8],
            half: [0.4, 0.6],
            top: 13.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[
            &[[0.4, -0.6], [5.6, -0.6], [5.6, 0.9], [0.4, 0.9]],
            &[[8.8, -1.4], [12.4, -1.4], [12.4, -0.5], [8.8, -0.5]],
        ],
        paved: &[
            (Mat::Asphalt, &[[1.4, 38.4], [13.8, 38.4], [13.8, 45.2], [1.4, 45.2]]),
            (Mat::Asphalt, &[[4.4, 35.4], [13.8, 35.4], [13.8, 38.4], [4.4, 38.4]]),
        ],
        paths: &[(Mat::Concrete, &[[7.4, -2.0], [7.4, -14.0]], 1.8)],
        hedges: &[
            (&[[0.8, 0.2], [5.2, 0.2]], 0.7, 0.8),
            (&[[9.2, -0.95], [12.0, -0.95]], 0.7, 0.7),
        ],
        coolers: &[[0.6, 20.6]],
        trees: &[[-1049.6, 27.2, 5.5, 17.4], [-1099.0, 39.4, 1.5, 3.1]],
        lot: &[[-1046.6, 12.2], [-1110.0, 28.4], [-1106.9, 40.7], [-1043.2, 24.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
