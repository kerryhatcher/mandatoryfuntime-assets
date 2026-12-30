//! 172 College Street: the Rosewood: a house of 1890 that was moved to this corner, with the large halls and offices that were built onto it.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0157"],
    address: "172 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves and ridges of all parts, the half-round porches and bay, the fall of the ground, machines on the roof, and the car park",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, hip roof with a gable of saw-toothed trim, wide porch that curves round the corner, bay of three windows, arched double door",
            known: Known::Seen,
            from: "Photos on the site of the Rosewood of the house before and during its move; it has been altered since",
        },
        Evidence {
            what: "Colours and windows of today, all walls of the additions, and which end is the old house",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: articles tell of offices on two floors and of a ballroom of about 3,500 square feet with arches, beams and a stained-glass skylight, but no plan was found. That it is over the back wing, and all walls, doors and the stair, are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1058.0, -219.0));

pub static HOME: Home = Home {
    at: [-1083.94, -224.72, 74.3],
    floor: 27.9,
    coat: Coat {
        wall: C(0xd8d6cc),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf2f0ea),
        shutter: C(0x2a302e),
        roof: C(0x4c4f52),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([10.6, 4.6, 22.0, 14.6], 9.2, 0.4, Crown::Hip(12.4)),
        Part::new([14.6, 4.2, 19.4, 8.0], 9.2, 0.4, Crown::Deep(11.8)),
        Part::new([10.6, 14.6, 23.0, 20.4], 8.9, 0.2, Crown::Flat(0.0)),
        Part::new([6.8, 20.4, 23.0, 33.0], 8.4, 0.1, Crown::Flat(0.6)),
        Part::new([9.4, 33.0, 23.4, 53.0], 9.0, 0.4, Crown::Hip(12.8)),
        Part::new([4.4, 43.8, 9.4, 52.6], 1.0, 0.1, Crown::Flat(0.3)),
        Part::new([3.9, 31.4, 9.4, 43.8], 0.7, 0.1, Crown::Flat(0.3)),
        Part::new([4.8, 49.4, 9.4, 52.5], 5.6, 0.2, Crown::Shed(On::Right(0.0), 6.6)),
    ],
    turrets: &[
        // The curved roof of the front porch, that of the door on Walnut Street, and the bay at the car park.
        Turret {
            middle: [16.5, 4.8],
            r: 4.8,
            sides: 24,
            from: Some(3.6),
            eaves: 4.35,
            peak: 4.35,
            windows: &[],
        },
        Turret {
            middle: [21.0, 23.9],
            r: 4.3,
            sides: 24,
            from: Some(3.4),
            eaves: 4.1,
            peak: 4.1,
            windows: &[],
        },
        Turret {
            middle: [5.6, 40.3],
            r: 4.1,
            sides: 16,
            from: None,
            eaves: 0.7,
            peak: 0.7,
            windows: &[],
        },
    ],
    lumps: &[
        ([10.4, 21.6, 12.4, 23.2], 8.4, 9.7, C(0xb4b6b6)),
        ([13.4, 22.0, 15.4, 23.8], 8.4, 9.7, C(0xb4b6b6)),
        ([16.6, 25.2, 18.8, 26.8], 8.4, 9.8, C(0xb4b6b6)),
        ([18.8, 22.0, 20.4, 23.6], 8.4, 9.6, C(0xb4b6b6)),
        ([10.4, 24.4, 12.2, 26.0], 8.4, 9.6, C(0xb4b6b6)),
    ],
    walls: &[
        (
            On::Front(4.6),
            &[
                sash(&[12.0, 13.4, 19.6, 20.9], 0.48, [0.5, 2.6]),
                sash(&[12.0, 13.4, 20.6], 0.48, [5.0, 7.2]),
            ],
        ),
        (
            On::Front(4.2),
            &[hole(Kind::Arched(2), &[16.4], 0.8, [0.0, 2.2]).head(Head::Hood)],
        ),
        (On::Front(4.2), &[sash(&[16.2, 17.8], 0.5, [5.0, 7.2])]),
        (
            On::Left(10.6),
            &[
                sash(&[6.83, 9.7, 12.57], 0.48, [0.5, 2.6]),
                sash(&[6.83, 9.7, 12.57], 0.48, [5.0, 7.2]),
            ],
        ),
        (
            On::Right(22.0),
            &[
                sash(&[6.83, 9.7, 12.57], 0.48, [0.5, 2.6]),
                sash(&[6.83, 9.7, 12.57], 0.48, [5.0, 7.2]),
            ],
        ),
        (On::Right(23.0), &[sash(&[16.45, 18.55], 0.48, [5.0, 7.2])]),
        (
            On::Right(23.0),
            &[
                sash(&[28.95, 31.25], 0.48, [0.5, 2.6]),
                sash(&[28.95, 31.25], 0.48, [5.0, 7.0]),
            ],
        ),
        (
            On::Right(23.4),
            &[
                sash(&[35.29, 37.86, 40.43, 43.0, 45.57, 48.14, 50.71], 0.48, [0.5, 2.6]),
                sash(&[35.29, 37.86, 40.43, 43.0, 45.57, 48.14, 50.71], 0.48, [5.0, 7.2]),
            ],
        ),
        (
            On::Left(9.4),
            &[sash(&[35.5, 38.5, 41.5, 44.5, 47.5, 50.5], 0.48, [5.0, 7.2])],
        ),
        (
            On::Left(6.8),
            &[
                sash(&[22.72, 25.38, 28.02, 30.68], 0.48, [2.0, 3.8]),
                sash(&[22.72, 25.38, 28.02, 30.68], 0.48, [5.2, 7.0]),
            ],
        ),
        (
            On::Left(10.6),
            &[
                sash(&[16.4, 18.8], 0.48, [0.5, 2.6]),
                sash(&[16.4, 18.8], 0.48, [5.0, 7.2]),
            ],
        ),
        (
            On::Back(53.0),
            &[
                sash(&[11.62, 14.06, 16.5, 18.94, 21.38], 0.48, [1.8, 3.6]),
                sash(&[11.62, 14.06, 16.5, 18.94, 21.38], 0.48, [5.0, 7.2]),
            ],
        ),
        (On::Left(3.9), &[sash(&[33.0, 35.0], 0.48, [-2.0, -0.6])]),
    ],
    porches: &[
        Porch {
            deck: [10.6, 2.2, 21.8, 4.6],
            y: [-0.06, 3.6],
            beam: 0.6,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[[10.9, 2.5], [13.2, 2.5], [19.6, 2.5], [21.5, 2.5]],
            rails: &[
                &[[11.1, 2.5], [13.0, 2.5]],
                &[[10.9, 4.5], [10.9, 2.7]],
                &[[21.5, 2.7], [21.5, 4.5]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.8, 0.6, 19.2, 2.2],
            y: [-0.06, 3.6],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Doric(0.2),
            posts: &[[14.6, 1.1], [18.4, 1.1]],
            steps: &[([16.4, 0.6], On::Front(0.0), 2.6, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        // The drive goes under this roof.
        Porch {
            deck: [0.2, 20.8, 6.8, 27.0],
            y: [-3.8, 0.1],
            beam: 0.5,
            over: 0.15,
            roof: Crown::Flat(0.3),
            post: Post::Square(0.25),
            posts: &[[0.55, 21.1], [0.55, 26.7]],
            floor: Mat::Asphalt,
            ..Porch::EMPTY
        },
        Porch {
            deck: [23.0, 20.6, 24.9, 27.2],
            y: [0.1, 3.4],
            beam: 0.5,
            over: 0.1,
            roof: Crown::Bare,
            post: Post::Doric(0.18),
            posts: &[[24.5, 21.6], [24.6, 23.2], [24.6, 25.0], [24.5, 26.4]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lawns: &[&[
            [-4.0, -7.0],
            [27.0, -7.0],
            [27.0, 55.0],
            [24.0, 55.0],
            [24.0, 5.0],
            [-4.0, 4.0],
        ]],
        beds: &[
            &[[1.6, 10.0], [4.4, 10.0], [4.4, 17.6], [2.3, 17.6], [1.4, 15.0]],
            &[[-3.0, 44.6], [3.6, 44.6], [4.0, 54.6], [-1.0, 54.6]],
        ],
        paved: &[(
            Mat::Asphalt,
            &[
                [-5.2, 4.8],
                [6.0, 4.8],
                [6.0, 9.8],
                [1.2, 10.2],
                [1.2, 17.8],
                [4.4, 18.0],
                [4.4, 20.4],
                [-0.2, 20.4],
                [-0.2, 27.4],
                [3.6, 27.4],
                [3.6, 31.0],
                [1.0, 38.0],
                [2.6, 44.4],
                [-5.0, 44.4],
            ],
        )],
        paths: &[
            (Mat::Concrete, &[[16.4, -2.0], [16.4, -7.0]], 2.4),
            (Mat::Concrete, &[[25.6, 24.0], [29.0, 24.0]], 2.0),
        ],
        fences: &[(&[[13.9, 54.2], [22.3, 54.5]], 1.8, Fence::Mesh)],
        trees: &[
            [-1036.5, -236.5, 2.0, 3.4],
            [-1084.6, -221.6, 4.5, 13.0],
            [-1080.4, -205.8, 4.5, 13.0],
            [-1085.5, -213.0, 4.5, 13.0],
        ],
        lot: &[
            [-1031.5, -244.3],
            [-1080.8, -231.4],
            [-1073.1, -202.7],
            [-1023.9, -216.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_172",
    storeys: &[[0.0, 3.9], [4.35, 8.2]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [14.6, 4.6, 18.4, 14.6],
        }, // hall
        Section {
            level: 0,
            plan: [14.6, 4.2, 19.4, 4.6],
        }, // nook
        Section {
            level: 0,
            plan: [10.6, 4.6, 14.6, 14.6],
        }, // office
        Section {
            level: 0,
            plan: [18.4, 4.6, 22.0, 14.6],
        }, // office
        Section {
            level: 0,
            plan: [10.6, 14.6, 23.0, 20.4],
        }, // waiting
        Section {
            level: 0,
            plan: [6.8, 20.4, 13.6, 26.6],
        }, // office
        Section {
            level: 0,
            plan: [6.8, 26.6, 13.6, 33.0],
        }, // office
        Section {
            level: 0,
            plan: [13.6, 20.4, 16.2, 33.0],
        }, // hall
        Section {
            level: 0,
            plan: [16.2, 20.4, 23.0, 26.6],
        }, // meeting
        Section {
            level: 0,
            plan: [16.2, 26.6, 23.0, 33.0],
        }, // office
        Section {
            level: 0,
            plan: [15.0, 33.0, 17.4, 53.0],
        }, // hall
        Section {
            level: 0,
            plan: [9.4, 33.0, 15.0, 39.6],
        }, // office
        Section {
            level: 0,
            plan: [9.4, 39.6, 15.0, 46.2],
        }, // office
        Section {
            level: 0,
            plan: [9.4, 46.2, 15.0, 53.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [17.4, 33.0, 23.4, 39.6],
        }, // office
        Section {
            level: 0,
            plan: [17.4, 39.6, 23.4, 42.0],
        }, // half
        Section {
            level: 0,
            plan: [17.4, 42.0, 23.4, 47.4],
        }, // office
        Section {
            level: 0,
            plan: [17.4, 47.4, 23.4, 53.0],
        }, // store
        Section {
            level: 1,
            plan: [14.6, 4.6, 18.4, 14.6],
        }, // landing
        Section {
            level: 1,
            plan: [14.6, 4.2, 19.4, 4.6],
        }, // nook
        Section {
            level: 1,
            plan: [10.6, 4.6, 14.6, 14.6],
        }, // office
        Section {
            level: 1,
            plan: [18.4, 4.6, 22.0, 14.6],
        }, // office
        Section {
            level: 1,
            plan: [10.6, 14.6, 23.0, 20.4],
        }, // waiting
        Section {
            level: 1,
            plan: [6.8, 20.4, 13.6, 26.6],
        }, // office
        Section {
            level: 1,
            plan: [6.8, 26.6, 13.6, 33.0],
        }, // office
        Section {
            level: 1,
            plan: [13.6, 20.4, 16.2, 33.0],
        }, // landing
        Section {
            level: 1,
            plan: [16.2, 20.4, 23.0, 26.6],
        }, // meeting
        Section {
            level: 1,
            plan: [16.2, 26.6, 23.0, 33.0],
        }, // office
        Section {
            level: 1,
            plan: [9.4, 33.0, 23.4, 53.0],
        }, // empty
    ],
};
