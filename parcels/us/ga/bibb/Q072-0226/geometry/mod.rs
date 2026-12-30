//! 233 College Street: a very large house, by the county from 1835 and now flats, inside a wide flat-roofed porch with a half-round front.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0226"],
    address: "233 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tall windows in groups, with patterned upper glass in one",
            known: Known::Seen,
            from: "Pictures of rooms in a rental listing, looked at only",
        },
        Evidence {
            what: "The columns, colours, doors and windows, and which of the parts under the flat roofs are porch and which are rooms: no photo of the outside was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "High cream walls, white mantels with a mirror, fans, dark wood floors, tall windows, kitchens with brown cupboards and white machines",
            known: Known::Seen,
            from: "Four photos of a rental listing",
        },
        Evidence {
            what: "The plan: the photos show rooms of a flat but not how they join, so all walls, doors and the stair are our own",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "High cream walls, white mantels with a mirror, fans, dark wood floors, tall windows, kitchens with brown cupboards and white machines",
            known: Known::Seen,
            from: "Four photos of a rental listing",
        },
        Evidence {
            what: "The plan: the photos show rooms of a flat but not how they join, so all walls, doors and the stair are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1157.0, -93.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1104.0, -97.0));

pub static HOME: Home = Home {
    at: [-1086.75, -88.56, -104.5],
    floor: 36.1,
    coat: Coat {
        wall: C(0xe9e6dc),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8b8d8e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([5.6, 5.4, 21.6, 24.2], 7.7, 0.1, Crown::Hip(11.9)),
        Part::new([1.9, 5.4, 5.6, 17.2], 7.7, 0.3, Crown::Flat(0.0)),
        Part::new([21.6, 5.4, 27.0, 14.2], 7.7, 0.3, Crown::Flat(0.0)),
        Part::new([21.6, 14.2, 25.0, 20.2], 7.6, 0.3, Crown::Flat(0.0)),
        Part::new([6.2, 24.2, 20.9, 32.3], 7.9, 0.2, Crown::Flat(0.0)),
        Part::new([2.3, 17.2, 5.6, 27.4], 3.2, 0.2, Crown::Flat(0.0)),
        Part::new([0.2, 27.4, 6.2, 32.7], 3.3, 0.2, Crown::Flat(0.0)),
        Part::new([14.3, 63.7, 28.4, 69.6], 2.35, 0.3, Crown::Shed(On::Back(0.0), 3.1)),
    ],
    // The half-round middle of the front, which the columns carry.
    turrets: &[Turret {
        middle: [14.5, 5.5],
        r: 5.45,
        sides: 24,
        from: Some(7.02),
        eaves: 7.8,
        peak: 7.8,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(5.4),
            &[
                hole(Kind::Entrance, &[14.5], 0.7, [0.0, 2.7]).head(Head::Cornice),
                hole(Kind::Glazed, &[14.5], 0.55, [3.95, 6.4]),
                sash(&[3.8, 7.4, 8.9, 10.4, 18.6, 20.1, 23.2, 24.9], 0.52, [0.4, 3.0]).head(Head::Cornice),
                sash(&[3.8, 7.4, 8.9, 10.4, 18.6, 20.1, 23.2, 24.9], 0.5, [4.4, 6.6]),
            ],
        ),
        (
            On::Right(27.0),
            &[
                sash(&[7.3, 9.9, 12.5], 0.5, [0.5, 2.9]),
                sash(&[7.3, 9.9, 12.5], 0.5, [4.4, 6.6]),
            ],
        ),
        (
            On::Right(25.0),
            &[
                sash(&[16.05, 18.55], 0.5, [0.5, 2.9]),
                sash(&[16.05, 18.55], 0.5, [4.4, 6.6]),
            ],
        ),
        (
            On::Left(1.9),
            &[
                sash(&[7.35, 10.05, 12.75, 15.45], 0.5, [0.5, 2.9]),
                sash(&[7.35, 10.05, 12.75, 15.45], 0.5, [4.4, 6.6]),
            ],
        ),
        (On::Left(2.3), &[sash(&[19.33, 22.4, 25.47], 0.48, [0.8, 2.6])]),
        (
            On::Right(20.9),
            &[
                sash(&[25.97, 28.3, 30.63], 0.5, [0.6, 2.8]),
                sash(&[25.97, 28.3, 30.63], 0.5, [4.4, 6.6]),
            ],
        ),
        (On::Left(5.6), &[sash(&[19.3, 22.3], 0.5, [4.4, 6.6])]),
        (On::Left(6.2), &[sash(&[29.0, 31.0], 0.5, [4.4, 6.4])]),
        (
            On::Back(32.3),
            &[
                sash(&[8.34, 11.02, 13.7, 16.38, 19.06], 0.48, [4.4, 6.6]),
                hole(Kind::Glazed, &[13.6], 0.48, [0.0, 2.1]),
                sash(&[8.4, 11.0, 16.4, 19.0], 0.48, [0.7, 2.7]),
            ],
        ),
        (On::Back(32.7), &[sash(&[2.05, 4.55], 0.48, [0.8, 2.4])]),
        (
            On::Front(63.7),
            &[
                hole(Kind::Garage, &[17.4], 1.3, [-0.8, 1.3]),
                hole(Kind::Garage, &[21.4], 1.3, [-0.8, 1.3]),
                hole(Kind::Garage, &[25.4], 1.3, [-0.8, 1.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.4, 1.9, 25.7, 5.4],
            y: [-0.06, 7.0],
            beam: 0.8,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.32),
            posts: &[
                [3.9, 2.4],
                [7.1, 2.4],
                [10.3, 2.4],
                [18.7, 2.4],
                [21.9, 2.4],
                [25.2, 2.4],
            ],
            rails: &[
                &[[4.3, 2.4], [6.7, 2.4]],
                &[[7.5, 2.4], [9.9, 2.4]],
                &[[19.1, 2.4], [21.5, 2.4]],
                &[[22.3, 2.4], [24.8, 2.4]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.7, 0.1, 18.3, 1.9],
            y: [-0.06, 7.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Doric(0.32),
            posts: &[[12.7, 0.6], [16.3, 0.6]],
            steps: &[([14.5, 0.1], On::Front(0.0), 3.0, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.6, 32.3, 15.6, 34.2],
            y: [-0.06, 2.5],
            beam: 0.3,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.1),
            posts: &[[11.8, 34.0], [15.4, 34.0]],
            steps: &[([13.6, 34.2], On::Back(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.6, 7.8],
            half: [0.4, 0.6],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [20.6, 8.4],
            half: [0.4, 0.6],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.2, 15.8],
            half: [0.5, 0.4],
            top: 12.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.5, 13.4],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.6, 19.4],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [17.2, 28.0],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[3.4, 0.4], [10.4, 0.4], [10.4, 1.8], [3.4, 1.8]],
            &[[18.6, 0.4], [25.6, 0.4], [25.6, 1.8], [18.6, 1.8]],
        ],
        paved: &[
            (Mat::Dirt, &[[2.0, 44.6], [30.0, 44.6], [30.0, 63.0], [2.0, 63.0]]),
            (Mat::Dirt, &[[22.4, 35.6], [30.2, 36.4], [30.0, 44.6], [22.4, 44.6]]),
        ],
        paths: &[(Mat::Concrete, &[[14.5, -1.6], [14.4, -8.2]], 2.0)],
        hedges: &[
            (&[[4.0, 1.1], [10.0, 1.1]], 0.8, 0.8),
            (&[[19.0, 1.1], [25.2, 1.1]], 0.8, 0.8),
            (&[[-1.8, 34.0], [-1.8, 46.0]], 1.0, 1.8),
        ],
        fences: &[
            (&[[25.2, 38.8], [30.6, 35.6]], 1.2, Fence::Mesh),
            (&[[30.4, 33.0], [30.4, 16.1], [30.0, -7.6]], 1.2, Fence::Iron),
            (&[[13.7, 35.0], [13.7, 44.2], [0.2, 44.3]], 1.8, Fence::Boards),
        ],
        coolers: &[[-0.2, 18.4]],
        trees: &[
            [-1152.0, -78.0, 4.0, 15.2],
            [-1093.9, -115.6, 2.5, 13.2],
            [-1084.2, -88.4, 3.5, 9.7],
        ],
        lot: &[[-1155.8, -68.8], [-1077.9, -88.0], [-1086.2, -120.5], [-1163.0, -100.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_233",
    storeys: &[[0.0, 3.55], [3.9, 7.3]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [12.6, 5.4, 16.6, 24.2],
        }, // hall
        Section {
            level: 0,
            plan: [1.9, 5.4, 8.15, 11.4],
        }, // bed
        Section {
            level: 0,
            plan: [8.15, 5.4, 12.6, 11.4],
        }, // living
        Section {
            level: 0,
            plan: [1.9, 11.4, 7.0, 17.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.0, 11.4, 12.6, 17.2],
        }, // bed
        Section {
            level: 0,
            plan: [5.6, 17.2, 8.4, 20.8],
        }, // bath
        Section {
            level: 0,
            plan: [8.4, 17.2, 12.6, 24.2],
        }, // living
        Section {
            level: 0,
            plan: [5.6, 20.8, 8.4, 24.2],
        }, // bath
        Section {
            level: 0,
            plan: [6.2, 24.2, 12.6, 27.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.2, 27.4, 12.6, 32.3],
        }, // bed
        Section {
            level: 0,
            plan: [21.6, 5.4, 27.0, 14.2],
        }, // living
        Section {
            level: 0,
            plan: [16.6, 5.4, 21.6, 11.4],
        }, // bed
        Section {
            level: 0,
            plan: [16.6, 11.4, 21.6, 17.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [21.6, 14.2, 25.0, 20.2],
        }, // bed
        Section {
            level: 0,
            plan: [16.6, 17.2, 21.6, 20.2],
        }, // bath
        Section {
            level: 0,
            plan: [16.6, 20.2, 18.6, 24.2],
        }, // bath
        Section {
            level: 0,
            plan: [18.6, 20.2, 21.6, 24.2],
        }, // living
        Section {
            level: 0,
            plan: [12.6, 24.2, 15.1, 32.3],
        }, // hall
        Section {
            level: 0,
            plan: [15.1, 24.2, 20.9, 29.5],
        }, // kitchen
        Section {
            level: 0,
            plan: [15.1, 29.5, 20.9, 32.3],
        }, // bed
        Section {
            level: 1,
            plan: [12.6, 5.4, 16.6, 24.2],
        }, // landing
        Section {
            level: 1,
            plan: [1.9, 5.4, 8.15, 11.4],
        }, // bed
        Section {
            level: 1,
            plan: [8.15, 5.4, 12.6, 11.4],
        }, // living
        Section {
            level: 1,
            plan: [1.9, 11.4, 7.0, 17.2],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.0, 11.4, 12.6, 17.2],
        }, // bed
        Section {
            level: 1,
            plan: [5.6, 17.2, 8.4, 20.8],
        }, // bath
        Section {
            level: 1,
            plan: [8.4, 17.2, 12.6, 24.2],
        }, // living
        Section {
            level: 1,
            plan: [5.6, 20.8, 8.4, 24.2],
        }, // bath
        Section {
            level: 1,
            plan: [6.2, 24.2, 12.6, 27.4],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.2, 27.4, 12.6, 32.3],
        }, // bed
        Section {
            level: 1,
            plan: [21.6, 5.4, 27.0, 14.2],
        }, // living
        Section {
            level: 1,
            plan: [16.6, 5.4, 21.6, 11.4],
        }, // bed
        Section {
            level: 1,
            plan: [16.6, 11.4, 21.6, 17.2],
        }, // kitchen
        Section {
            level: 1,
            plan: [21.6, 14.2, 25.0, 20.2],
        }, // bed
        Section {
            level: 1,
            plan: [16.6, 17.2, 21.6, 20.2],
        }, // bath
        Section {
            level: 1,
            plan: [16.6, 20.2, 18.6, 24.2],
        }, // bath
        Section {
            level: 1,
            plan: [18.6, 20.2, 21.6, 24.2],
        }, // living
        Section {
            level: 1,
            plan: [12.6, 24.2, 15.1, 32.3],
        }, // hall
        Section {
            level: 1,
            plan: [15.1, 24.2, 20.9, 29.5],
        }, // kitchen
        Section {
            level: 1,
            plan: [15.1, 29.5, 20.9, 32.3],
        }, // bed
    ],
};
