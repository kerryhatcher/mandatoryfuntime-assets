//! 619 College Street: the McCaw-Massee House of 1901: a great house of buff brick with a red tile roof, four dormers, a terrace on top, round ends, and a porch with a balustrade across its whole front.
//!
//! Sources are in `notes/college-street-619.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0330"],
    address: "619 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Buff brick, cream trim, porch with its columns in pairs, balustrades, pediment, four dormers, chimneys, blue-green conifers, walk",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Round ends, roof over the drive, oval windows, arched double door",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons of 2011",
        },
        Evidence {
            what: "Back wing with groups of windows, terrace on the roof, low parts behind, gravel yard, lawn",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "Red roof, terrace, drive of brick, walk, gravel",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Round ends, porch, roof over the drive, low parts",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Bricks, ornament and arches are drawn plainer than they are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms and their looks: a paneled hall with wide arches to both sides and a stair in two arms to a gallery, a long music room, a sitting room that opens to a round dining room, a room with ceiling beams and a big screen, a kitchen with an island, a bar for drinks, a green powder room, bedrooms with mantels, a tiled bath with a tub",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "The basement with its bar and the flat in the attic are not built",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Where the rooms of the wing and of the upper floor lie, and the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: photos of a listing show how most of them look and that the hall lies between the music room and the sitting room, but no plan was found, so the rooms behind, the upper floor and most furniture are our own. The stair has two straight flights in place of its curved arms",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-897.1, 667.9));

pub static HOME: Home = Home {
    at: [-879.50, 679.85, -105.3],
    floor: 39.23,
    coat: Coat {
        wall: C(0xcdb78c),
        boards: None,
        base: C(0xb9a47c),
        trim: C(0xe6d9b8),
        shutter: C(0x2a302e),
        roof: C(0x9c3b2e),
        door: C(0x4a3326),
    },
    parts: &[
        Part::new([4.0, 3.7, 28.4, 16.4], 9.7, 0.35, Crown::Wide(12.8)).brackets(),
        Part::new([7.0, 16.4, 15.7, 33.8], 9.9, 0.12, Crown::Flat(0.0)),
        Part::new([17.3, 16.4, 23.0, 26.0], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([23.0, 16.4, 28.5, 26.0], 4.75, 0.12, Crown::Flat(0.0)),
        Part::new([13.4, 2.9, 19.4, 9.6], 9.7, 0.5, Crown::Deep(11.9))
            .on(4.5)
            .walls_to(3.7)
            .brackets(),
        Part::new([12.9, 6.4, 20.2, 13.9], 13.4, 0.12, Crown::Flat(0.0)).on(10.5),
        Part::new([5.45, 5.2, 6.95, 9.4], 11.5, 0.2, Crown::Deep(12.4)).on(10.2),
        Part::new([9.65, 5.2, 11.15, 9.4], 11.5, 0.2, Crown::Deep(12.4)).on(10.2),
        Part::new([21.25, 5.2, 22.75, 9.4], 11.5, 0.2, Crown::Deep(12.4)).on(10.2),
        Part::new([25.45, 5.2, 26.95, 9.4], 11.5, 0.2, Crown::Deep(12.4)).on(10.2),
    ],
    units: &[([19.1, 18.8], 3.9)],
    lumps: &[
        ([7.0, 16.75, 15.7, 33.8], 9.88, 10.0, C(0xd9d8d2)),
        ([17.3, 16.75, 22.85, 26.0], 3.78, 3.9, C(0xd9d8d2)),
        ([23.0, 16.75, 28.5, 26.0], 4.73, 4.85, C(0xd9d8d2)),
        ([12.9, 6.4, 20.2, 13.9], 13.38, 13.5, C(0xcfc3a4)),
        ([12.9, 6.4, 20.2, 6.58], 13.5, 14.35, C(0xe6d9b8)),
        ([12.9, 13.72, 20.2, 13.9], 13.5, 14.35, C(0xe6d9b8)),
        ([12.9, 6.58, 13.08, 13.72], 13.5, 14.35, C(0xe6d9b8)),
        ([20.02, 6.58, 20.2, 13.72], 13.5, 14.35, C(0xe6d9b8)),
    ],
    turrets: &[
        Turret {
            middle: [7.0, 8.23],
            r: 4.5,
            sides: 20,
            from: None,
            eaves: 9.7,
            peak: 9.75,
            windows: &[
                (13, [0.5, 3.0]),
                (15, [0.5, 3.0]),
                (17, [0.5, 3.0]),
                (13, [5.0, 7.1]),
                (15, [5.0, 7.1]),
                (17, [5.0, 7.1]),
            ],
        },
        Turret {
            middle: [25.4, 8.0],
            r: 4.5,
            sides: 20,
            from: None,
            eaves: 9.7,
            peak: 9.75,
            windows: &[
                (3, [0.5, 3.0]),
                (5, [0.5, 3.0]),
                (7, [0.5, 3.0]),
                (3, [5.0, 7.1]),
                (5, [5.0, 7.1]),
                (7, [5.0, 7.1]),
            ],
        },
    ],
    walls: &[
        (On::Left(4.0), &[sash(&[10.05], 0.36, [10.05, 11.15])]),
        (On::Right(28.4), &[sash(&[10.05], 0.36, [10.05, 11.15])]),
        (
            On::Front(3.7),
            &[
                hole(Kind::Entrance, &[16.4], 0.95, [0.0, 3.0]),
                sash(&[6.2, 10.0, 22.2, 26.2], 0.85, [0.3, 3.1]).panes([1, 1]),
                sash(&[14.2, 18.6], 0.3, [1.6, 2.5]).panes([1, 1]),
                sash(&[5.6, 10.0, 11.1, 21.6, 22.7, 27.0], 0.48, [5.0, 7.1]).panes([3, 2]),
                hole(Kind::Fixed([1, 1]), &[7.9, 24.9], 0.3, [5.3, 6.8]),
            ],
        ),
        (On::Front(2.9), &[sash(&[15.4, 17.4], 0.45, [5.0, 7.1]).panes([3, 2])]),
        (
            On::Front(5.2),
            &[hole(Kind::Arched(1), &[6.2, 10.4, 22.0, 26.2], 0.36, [10.5, 11.6])],
        ),
        (
            On::Left(7.0),
            &[
                sash(&[18.6, 20.8, 25.6, 28.2], 0.48, [0.6, 2.9]).panes([3, 2]),
                sash(&[18.4, 20.4, 23.1, 25.8, 29.0, 31.6], 0.48, [5.0, 7.1]).panes([3, 2]),
            ],
        ),
        (
            On::Back(33.8),
            &[
                sash(&[9.6, 11.2, 12.8], 0.62, [0.7, 2.9]).panes([1, 1]),
                sash(&[9.4, 11.2, 13.0], 0.66, [5.0, 7.2]).panes([1, 1]),
            ],
        ),
        (
            On::Right(15.7),
            &[
                hole(Kind::Glazed, &[28.0], 0.5, [0.0, 2.2]),
                sash(&[30.6, 32.4], 0.5, [0.7, 2.9]).panes([1, 1]),
                sash(&[18.4, 21.6, 25.8, 29.2, 32.0], 0.48, [5.0, 7.1]).panes([3, 2]),
            ],
        ),
        (
            On::Left(4.0),
            &[
                hole(Kind::Door, &[13.6], 0.5, [0.0, 2.2]),
                sash(&[14.9], 0.4, [0.8, 2.8]).panes([3, 2]),
                sash(&[13.2, 15.2], 0.45, [5.0, 7.1]).panes([3, 2]),
            ],
        ),
        (
            On::Right(28.4),
            &[
                sash(&[13.0, 15.2], 0.4, [1.2, 2.7]).panes([1, 1]),
                sash(&[13.0, 15.0], 0.45, [5.0, 7.1]).panes([3, 2]),
            ],
        ),
        (
            On::Right(28.5),
            &[sash(&[18.6, 21.4, 24.2], 0.5, [0.7, 2.9]).panes([3, 2])],
        ),
        (
            On::Back(26.0),
            &[
                sash(&[18.8, 21.4], 0.45, [1.0, 2.8]).panes([3, 2]),
                sash(&[24.4, 27.0], 0.5, [0.7, 2.9]).panes([3, 2]),
            ],
        ),
        (
            On::Left(17.3),
            &[
                hole(Kind::Glazed, &[19.4], 0.5, [0.0, 2.2]),
                sash(&[22.8, 24.8], 0.45, [0.9, 2.8]).panes([3, 2]),
            ],
        ),
        (
            On::Back(16.4),
            &[
                sash(&[22.0, 26.0], 0.48, [5.2, 7.2]).panes([3, 2]),
                sash(&[17.8, 19.0], 0.4, [5.2, 7.2]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.6, 0.0, 28.8, 3.7],
            y: [-0.06, 3.7],
            beam: 0.8,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [3.9, 0.3],
                [6.63, 0.3],
                [9.37, 0.3],
                [12.1, 0.3],
                [14.83, 0.3],
                [17.57, 0.3],
                [20.3, 0.3],
                [23.03, 0.3],
                [25.77, 0.3],
                [28.5, 0.3],
                [3.9, 3.6],
                [28.5, 3.6],
            ],
            rails: &[
                &[[4.1, 0.3], [6.43, 0.3]],
                &[[6.83, 0.3], [9.17, 0.3]],
                &[[9.57, 0.3], [11.9, 0.3]],
                &[[12.3, 0.3], [14.63, 0.3]],
                &[[17.77, 0.3], [20.1, 0.3]],
                &[[20.5, 0.3], [22.83, 0.3]],
                &[[23.23, 0.3], [25.57, 0.3]],
                &[[25.97, 0.3], [28.3, 0.3]],
                &[[3.9, 0.5], [3.9, 3.4]],
                &[[28.5, 0.5], [28.5, 3.4]],
            ],
            crest: &[&[[3.75, 3.6], [3.75, 0.15], [28.65, 0.15], [28.65, 3.6]]],
            steps: &[([16.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-1.6, 7.9, 2.6, 15.6],
            y: [-0.62, 3.7],
            beam: 0.7,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[[-1.3, 8.2], [-1.3, 10.6], [-1.3, 13.0], [-1.3, 15.3], [2.3, 15.3]],
            crest: &[&[[2.4, 8.1], [-1.4, 8.1], [-1.4, 15.4], [2.4, 15.4]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.6, 12.5, 4.0, 14.7],
            y: [-0.06, 3.7],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Flat(0.0),
            steps: &[([2.6, 13.6], On::Left(0.0), 1.6, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.5, 10.0],
            half: [0.5, 0.4],
            top: 15.0,
            ink: C(0xb5a588),
        },
        Stack {
            at: [27.9, 9.6],
            half: [0.5, 0.4],
            top: 15.0,
            ink: C(0xb5a588),
        },
        Stack {
            at: [10.6, 12.0],
            half: [0.5, 0.4],
            top: 14.0,
            ink: C(0xb5a588),
        },
        Stack {
            at: [24.2, 12.0],
            half: [0.5, 0.4],
            top: 14.0,
            ink: C(0xb5a588),
        },
        Stack {
            at: [11.4, 15.9],
            half: [0.5, 0.4],
            top: 14.9,
            ink: C(0xb5a588),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (
                Mat::RedPaver,
                &[[-3.7, -19.0], [-0.9, -19.0], [-0.9, 34.0], [-3.7, 34.0]],
            ),
            (Mat::RedPaver, &[[-0.9, 16.0], [6.6, 16.0], [6.6, 34.0], [-0.9, 34.0]]),
            (
                Mat::Cobble,
                &[
                    [-3.7, 34.0],
                    [17.0, 34.6],
                    [23.5, 38.0],
                    [23.5, 45.0],
                    [16.0, 46.0],
                    [9.0, 41.0],
                    [-3.7, 40.0],
                ],
            ),
        ],
        paths: &[(Mat::Concrete, &[[16.4, -1.5], [16.4, -18.12]], 2.6)],
        shrubs: &[
            ([4.4, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([7.0, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([9.6, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([12.2, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([20.6, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([23.2, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([25.8, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([28.4, -1.7], 1.2, 3.6, Mat::DarkLeaf),
            ([13.6, -1.5], 0.8, 1.1, Mat::DarkLeaf),
            ([19.2, -1.5], 0.8, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-886.0, 650.5, 4.0, 20.6],
            [-919.0, 659.5, 3.5, 19.7],
            [-933.0, 671.0, 4.0, 16.2],
            [-879.0, 651.0, 3.0, 6.9],
            [-871.5, 674.5, 2.5, 6.9],
            [-947.0, 694.0, 2.5, 6.2],
            [-955.0, 671.0, 7.0, 3.5],
        ],
        lot: &[[-869.8, 646.2], [-955.8, 668.5], [-947.6, 700.1], [-861.4, 678.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_619",
    storeys: &[[0.0, 3.6], [4.2, 8.3]],
    trim: C(0x4a2a1c),
    rooms: &[
        Section {
            level: 0,
            plan: [12.4, 3.7, 20.0, 16.4],
        }, // hall
        Section {
            level: 0,
            plan: [4.0, 3.7, 12.4, 11.7],
        }, // parlor
        Section {
            level: 0,
            plan: [4.0, 11.7, 12.4, 16.4],
        }, // family
        Section {
            level: 0,
            plan: [20.0, 3.7, 23.8, 11.5],
        }, // living
        Section {
            level: 0,
            plan: [23.8, 3.7, 28.4, 11.5],
        }, // dining
        Section {
            level: 0,
            plan: [20.0, 11.5, 25.4, 16.4],
        }, // store
        Section {
            level: 0,
            plan: [25.4, 11.5, 28.4, 13.9],
        }, // half
        Section {
            level: 0,
            plan: [25.4, 13.9, 28.4, 16.4],
        }, // laundry
        Section {
            level: 0,
            plan: [7.0, 16.4, 15.7, 22.6],
        }, // den
        Section {
            level: 0,
            plan: [7.0, 22.6, 15.7, 29.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.0, 29.2, 15.7, 33.8],
        }, // empty
        Section {
            level: 0,
            plan: [17.3, 16.4, 23.0, 21.2],
        }, // study
        Section {
            level: 0,
            plan: [17.3, 21.2, 23.0, 26.0],
        }, // bath
        Section {
            level: 0,
            plan: [23.0, 16.4, 28.5, 26.0],
        }, // bed
        Section {
            level: 1,
            plan: [12.4, 3.7, 20.0, 16.4],
        }, // landing
        Section {
            level: 1,
            plan: [4.0, 3.7, 12.4, 11.7],
        }, // bed
        Section {
            level: 1,
            plan: [4.0, 11.7, 8.0, 16.4],
        }, // bath
        Section {
            level: 1,
            plan: [8.0, 11.7, 12.4, 16.4],
        }, // bed
        Section {
            level: 1,
            plan: [20.0, 3.7, 28.4, 11.5],
        }, // bed
        Section {
            level: 1,
            plan: [24.6, 11.5, 28.4, 16.4],
        }, // bath
        Section {
            level: 1,
            plan: [20.0, 11.5, 24.6, 16.4],
        }, // bed
        Section {
            level: 1,
            plan: [13.4, 16.4, 15.7, 27.2],
        }, // landing
        Section {
            level: 1,
            plan: [7.0, 16.4, 13.4, 21.9],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 21.9, 13.4, 24.6],
        }, // bath
        Section {
            level: 1,
            plan: [7.0, 24.6, 13.4, 27.2],
        }, // laundry
        Section {
            level: 1,
            plan: [7.0, 27.2, 15.7, 33.8],
        }, // bed
    ],
};
