//! 2733 Hillcrest Avenue: the Guy E. Paine House of 1928, of buff brick with roofs of red clay tiles round a flat middle with a long skylight, a square tower of two storeys with a pergola and a porch with a low broad arch.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O074-0215"],
    address: "2733 Hillcrest Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, tower with three narrow windows, pergola on a brick pier, porch with stucco parapet and arch, dark door, steps in two flights with side walls, post lamp, board fence, granite kerb",
            known: Known::Seen,
            from: "Street picture of August 2026, looked at only",
        },
        Evidence {
            what: "Red tiles, flat middle, skylight, round vents, walks and drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of 4 bedrooms, of which not all found a place, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-3048.6, 1939.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-3030.2, 1956.3));

pub static HOME: Home = Home {
    at: [-3016.92, 1961.31, -123.0],
    floor: 55.76,
    coat: Coat {
        wall: C(0xc9a877),
        boards: None,
        base: C(0xb28f5f),
        trim: C(0xe9e2cf),
        shutter: C(0x2a302e),
        roof: C(0xb0523a),
        door: C(0x2a201b),
    },
    parts: &[
        Part::new(
            [0.6, 7.4, 20.0, 17.5],
            3.7,
            0.6,
            Crown::Deck([7.2, 7.5, 17.4, 13.0], 5.4),
        ),
        Part::new([3.4, 0.7, 10.0, 7.4], 6.6, 0.6, Crown::Hip(8.4)),
        Part::new([10.0, 0.7, 20.0, 7.4], 3.7, 0.6, Crown::Shed(On::Back(0.0), 5.4)),
        Part::new([20.0, 0.0, 22.2, 13.1], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([32.5, 10.19, 41.01, 18.3], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(7.4), &[sash(&[1.9], 0.46, [0.65, 2.75]).panes([2, 3])]),
        (
            On::Back(17.5),
            &[
                hole(Kind::Glazed, &[11.92], 0.45, [0.0, 2.1]),
                sash(&[2.22, 5.45, 8.68, 15.15, 18.38], 0.46, [0.65, 2.75]).panes([2, 3]),
            ],
        ),
        (
            On::Left(0.6),
            &[sash(&[9.08, 12.45, 15.82], 0.46, [0.65, 2.75]).panes([2, 3])],
        ),
        (On::Right(20.0), &[sash(&[15.25], 0.46, [0.65, 2.75]).panes([2, 3])]),
        (On::Back(7.4), &[sash(&[5.05, 8.35], 0.46, [4.05, 5.8]).panes([2, 3])]),
        (
            On::Left(3.4),
            &[
                sash(&[2.38, 5.73], 0.46, [0.65, 2.55]).panes([2, 3]),
                sash(&[2.38, 5.73], 0.46, [4.05, 5.8]).panes([2, 3]),
            ],
        ),
        (On::Front(0.7), &[hole(Kind::Glazed, &[12.2], 0.48, [0.0, 2.15])]),
        (On::Back(13.1), &[sash(&[21.1], 0.46, [0.65, 2.75]).panes([2, 3])]),
        (
            On::Right(22.2),
            &[sash(&[1.64, 4.91, 8.19, 11.46], 0.46, [0.65, 2.75]).panes([2, 3])],
        ),
        (
            On::Front(10.19),
            &[
                hole(Kind::Garage, &[34.63], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[38.88], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(0.7),
            &[
                sash(&[5.4, 6.7, 8.0], 0.3, [4.4, 5.8]).panes([1, 3]),
                sash(&[5.2, 6.7, 8.2], 0.55, [0.6, 2.5]).panes([2, 3]),
                sash(&[15.6, 18.2], 0.5, [0.7, 2.4]).panes([2, 3]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Arched(1), &[21.1], 0.7, [0.4, 2.4])]),
    ],
    porches: &[
        Porch {
            deck: [11.12, 17.5, 12.72, 18.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.92, 18.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.2, -2.0, 14.4, 0.7],
            y: [-0.06, 2.6],
            beam: 0.7,
            over: 0.05,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.3),
            posts: &[[10.6, -1.6], [14.0, -1.6]],
            steps: &[([12.2, -2.0], On::Front(0.0), 2.0, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.2, -1.2, 10.0, 0.7],
            y: [-0.04, 2.6],
            beam: 0.16,
            over: 0.2,
            roof: Crown::Bare,
            post: Post::Brick(0.25),
            posts: &[[3.6, -0.9]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.6, 15.4],
        half: [0.5, 0.4],
        top: 7.2,
        ink: C(0xb28f5f),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[12.2, -0.8], [12.2, -14.55]], 1.4)],
        shrubs: &[
            ([16.0, -0.6], 0.9, 1.3, Mat::DarkLeaf),
            ([17.8, -0.6], 0.9, 1.3, Mat::DarkLeaf),
            ([19.4, -0.6], 0.9, 1.4, Mat::DarkLeaf),
            ([4.6, -2.2], 0.7, 0.9, Mat::DarkLeaf),
            ([6.4, -2.2], 0.7, 0.9, Mat::DarkLeaf),
            ([8.2, -2.2], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-3029.0, 1938.5, 4.5, 21.7],
            [-3040.0, 1970.0, 7.0, 20.4],
            [-3043.0, 1935.0, 5.2, 20.5],
            [-3046.5, 1952.5, 7.0, 20.5],
            [-3028.0, 1928.0, 7.0, 20.8],
            [-3032.5, 1978.0, 7.0, 19.8],
            [-3034.5, 1935.5, 7.0, 20.1],
            [-3036.0, 1942.0, 6.9, 17.1],
            [-3046.0, 1943.0, 3.0, 17.0],
            [-3020.0, 1935.0, 7.0, 13.6],
            [-3054.5, 1943.0, 5.7, 11.2],
            [-3023.0, 1969.0, 2.0, 9.5],
            [-3018.0, 1949.5, 7.0, 9.1],
            [-3014.0, 1953.5, 6.5, 8.8],
            [-3016.5, 1965.5, 3.0, 5.8],
        ],
        lot: &[
            [-3027.0, 1921.5],
            [-3059.4, 1942.4],
            [-3030.8, 1984.9],
            [-2998.2, 1963.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "hillcrest_ave_2733",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [10.0, 0.7, 12.95, 7.4],
        }, // hall
        Section {
            level: 0,
            plan: [12.95, 0.7, 20.0, 4.42],
        }, // living
        Section {
            level: 0,
            plan: [12.95, 4.42, 20.0, 7.4],
        }, // bed
        Section {
            level: 0,
            plan: [9.91, 7.4, 20.0, 17.5],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.6, 7.4, 9.91, 17.5],
        }, // bed
        Section {
            level: 0,
            plan: [3.4, 0.7, 10.0, 5.05],
        }, // bed
        Section {
            level: 0,
            plan: [3.4, 5.05, 10.0, 7.4],
        }, // bath
        Section {
            level: 0,
            plan: [20.0, 0.0, 22.2, 13.1],
        }, // laundry
    ],
};
