//! 851 Orange Street: the campus of Mount de Sales Academy, a Catholic school of 1871: brick halls round lawns, a gymnasium and a hall for the arts.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::world::home::sash;
use crate::{
    city::{
        Mat, Scene,
        world::{
            campus::{self, Block, Look, Rows},
            home::*,
            kit::Model,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0537"],
    address: "851 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red brick hall with buff bands, gables, a cross in the middle one, slate roof, and an iron porch",
            known: Known::Seen,
            from: "Photo of the school of about 2016",
        },
        Evidence {
            what: "Where the halls, walks, gardens, terraces and car parks are",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Windows and doors of the other halls, and which hall has which name",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A lobby with a stair, striped tile floor and display cases",
            known: Known::Seen,
            from: "Two photos on the school's site",
        },
        Evidence {
            what: "The plan: photos show the lobby, and the school names classrooms, laboratories and offices, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-770.0, 1005.0),
        Vec2::new(-690.0, 975.0),
        Vec2::new(-733.0, 961.0),
        Vec2::new(-702.0, 952.0),
        Vec2::new(-722.0, 1028.0),
        Vec2::new(-700.0, 1010.0),
        Vec2::new(-785.0, 980.0),
    ],
    ..Parcel::EMPTY
};

const BRICK: Ink = C(0xa1452f);

const WEST: [[f32; 2]; 4] = [[-812.5, 986.1], [-791.7, 963.8], [-769.6, 985.2], [-790.2, 1007.8]];
const LINK: [[f32; 2]; 4] = [[-791.7, 963.8], [-777.3, 949.2], [-756.4, 970.6], [-769.6, 985.2]];
const APSE: [[f32; 2]; 4] = [[-814.6, 996.3], [-808.5, 989.8], [-793.9, 1003.7], [-799.9, 1010.0]];
const ARTS: [[f32; 2]; 12] = [
    [-770.1, 1051.2],
    [-779.2, 1043.0],
    [-781.8, 1045.8],
    [-790.7, 1037.4],
    [-793.1, 1040.0],
    [-803.1, 1030.7],
    [-798.8, 1026.1],
    [-801.1, 1024.0],
    [-795.4, 1018.9],
    [-792.8, 1021.0],
    [-757.9, 984.9],
    [-731.0, 1009.8],
];
const STAGE: [[f32; 2]; 4] = [[-768.0, 994.0], [-750.0, 1010.5], [-772.0, 1034.5], [-790.0, 1018.0]];
const NORTH: [[f32; 2]; 4] = [[-713.6, 975.0], [-725.4, 962.5], [-691.4, 930.4], [-679.6, 942.9]];
const SMALL: [[f32; 2]; 4] = [[-738.2, 970.3], [-742.9, 964.9], [-727.9, 951.7], [-723.2, 957.1]];
const EAST: [[f32; 2]; 10] = [
    [-679.6, 1000.4],
    [-685.2, 993.6],
    [-680.2, 989.5],
    [-687.2, 981.1],
    [-696.6, 989.0],
    [-705.3, 978.6],
    [-695.4, 970.4],
    [-696.9, 968.6],
    [-686.1, 959.5],
    [-663.0, 986.6],
];
const WHITE: [[f32; 2]; 4] = [[-711.5, 1030.6], [-722.9, 1016.7], [-690.4, 990.2], [-679.0, 1004.0]];
const CORNER: [[f32; 2]; 4] = [[-720.1, 1035.3], [-729.2, 1025.9], [-723.7, 1020.6], [-714.6, 1029.9]];

const LOW: Look = Look::Rows(Rows {
    first: 3.4,
    storey: 9.0,
    wide: 1.6,
    high: 1.8,
    every: 3.2,
    frame: M(Mat::Trim),
    ledge: None,
});
const TWO: Look = Look::Rows(Rows {
    first: 3.0,
    storey: 3.5,
    wide: 1.5,
    high: 1.7,
    every: 3.0,
    frame: M(Mat::Trim),
    ledge: None,
});
const TALL: Look = Look::Blank;

/// The other halls. The first three are the gymnasium with its wings, the next two the hall for the arts.
static BLOCKS: [Block; 10] = [
    Block {
        plan: Cow::Borrowed(&WEST),
        foot: 36.0,
        top: 47.3,
        wall: BRICK,
        look: TALL,
    },
    Block {
        plan: Cow::Borrowed(&LINK),
        foot: 37.0,
        top: 44.2,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&APSE),
        foot: 36.0,
        top: 42.3,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&ARTS),
        foot: 32.0,
        top: 43.0,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&STAGE),
        foot: 42.8,
        top: 47.8,
        wall: BRICK,
        look: TALL,
    },
    Block {
        plan: Cow::Borrowed(&NORTH),
        foot: 38.0,
        top: 44.5,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&SMALL),
        foot: 38.0,
        top: 44.5,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&EAST),
        foot: 37.0,
        top: 44.4,
        wall: BRICK,
        look: LOW,
    },
    Block {
        plan: Cow::Borrowed(&WHITE),
        foot: 34.0,
        top: 43.2,
        wall: BRICK,
        look: TWO,
    },
    Block {
        plan: Cow::Borrowed(&CORNER),
        foot: 34.0,
        top: 43.7,
        wall: BRICK,
        look: TWO,
    },
];

/// The machines on the roofs: place and the height of the roof there.
const MACHINES: [([f32; 2], f32); 8] = [
    ([-789.0, 974.0], 47.3),
    ([-782.0, 981.0], 47.3),
    ([-794.0, 1030.0], 43.0),
    ([-788.0, 1032.0], 43.0),
    ([-780.0, 1038.0], 43.0),
    ([-756.0, 1028.0], 43.0),
    ([-712.0, 1016.0], 43.2),
    ([-696.0, 1003.0], 43.2),
];

/// The roof over the walk from the gymnasium to the halls: `[x0, z0, x1, z1]`.
const WALK: [f32; 4] = [-756.4, 971.2, -720.0, 973.8];

static MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(-655.0, 930.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops().into_iter().chain(campus::tops(&BLOCKS)).collect(),

    contents: |s| {
        HOME.draw(s, &MODEL);
        campus::draw(s, &BLOCKS, C(0xd3d2cc));
        rest(s);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

fn posts() -> impl Iterator<Item = Vec2> {
    (0..10).flat_map(|i| [WALK[1] + 0.2, WALK[3] - 0.2].map(|z| Vec2::new(WALK[0] + 0.4 + 3.95 * i as f32, z)))
}

fn rest(s: &mut Scene) {
    for (p, roof) in MACHINES {
        block(
            s,
            C(0x9a9d9e),
            Vec3::new(p[0], roof + 0.6, p[1]),
            Vec3::new(0.72, 0.0, 0.69).normalize(),
            Vec3::new(2.4, 1.24, 1.6),
        );
    }
    cube(s, C(0xe4e2da), [WALK[0], WALK[2]], [42.4, 42.65], [WALK[1], WALK[3]]);
    for p in posts() {
        drum(
            s,
            C(0xe4e2da),
            [p.x, p.y],
            (map::ground(p) - 0.1, 0.07),
            (42.41, 0.07),
            8,
            0.0,
        );
    }
}

pub static HOME: Home = Home {
    at: [-631.50, 930.70, -133.9],
    floor: 38.20,
    coat: Coat {
        wall: C(0xa1452f),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xe9c98f),
        shutter: C(0x2a302e),
        roof: C(0x6c6e75),
        door: C(0x23272e),
    },
    parts: &[
        Part::new(
            [0.0, 1.0, 32.6, 32.6],
            8.2,
            0.35,
            Crown::Deck([8.0, 9.0, 24.6, 24.6], 11.4),
        ),
        Part::new([0.0, 0.4, 7.4, 9.0], 8.22, 0.3, Crown::Deep(11.6)),
        Part::new([25.2, 0.4, 32.6, 9.0], 8.22, 0.3, Crown::Deep(11.6)),
        Part::new([13.2, 0.6, 19.4, 9.0], 8.22, 0.3, Crown::Deep(11.9)),
    ],
    walls: &[
        (
            On::Front(1.0),
            &[
                sash(&[7.41, 10.37, 22.23, 25.19], 0.46, [0.65, 2.75]),
                sash(&[9.97, 22.45], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Front(0.6),
            &[
                hole(Kind::Glazed, &[16.3], 0.48, [0.0, 2.15]),
                sash(&[13.81, 18.79], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Front(0.4),
            &[
                sash(&[1.48, 4.45, 28.15, 31.12], 0.46, [0.65, 2.75]),
                sash(&[1.42, 4.27, 6.79, 25.81, 28.25, 31.15], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Back(32.6),
            &[
                hole(Kind::Glazed, &[16.3], 0.45, [0.0, 2.1]),
                sash(
                    &[1.48, 4.45, 7.41, 10.37, 13.34, 19.26, 22.23, 25.19, 28.15, 31.12],
                    0.46,
                    [0.65, 2.75],
                ),
                sash(
                    &[1.48, 4.45, 7.41, 10.37, 13.34, 16.3, 19.26, 22.23, 25.19, 28.15, 31.12],
                    0.46,
                    [4.5, 6.45],
                ),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(
                    &[2.58, 5.74, 8.9, 12.06, 15.22, 18.38, 21.54, 24.7, 27.86, 31.02],
                    0.46,
                    [0.65, 2.75],
                ),
                sash(
                    &[2.58, 5.74, 8.9, 12.06, 15.22, 18.38, 21.54, 24.7, 27.86, 31.02],
                    0.46,
                    [4.5, 6.45],
                ),
            ],
        ),
        (
            On::Right(32.6),
            &[
                sash(
                    &[2.58, 5.74, 8.9, 12.06, 15.22, 18.38, 21.54, 24.7, 27.86, 31.02],
                    0.46,
                    [0.65, 2.75],
                ),
                sash(
                    &[2.58, 5.74, 8.9, 12.06, 15.22, 18.38, 21.54, 24.7, 27.86, 31.02],
                    0.46,
                    [4.5, 6.45],
                ),
            ],
        ),
    ],
    porches: &[
        // The ground behind is a little higher than the floor: a sunk landing before the back door.
        Porch {
            deck: [15.4, 32.6, 17.2, 33.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.6, -2.2, 21.0, 1.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.6),
            post: Post::Square(0.07),
            posts: &[
                [11.9, -1.9],
                [14.83, -1.9],
                [17.77, -1.9],
                [20.7, -1.9],
                [11.9, 0.9],
                [20.7, 0.9],
            ],
            steps: &[([16.3, -2.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [27.78, 31.84],
            half: [0.5, 0.4],
            top: 13.29,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.72, 31.98],
            half: [0.5, 0.4],
            top: 13.29,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.42, 13.38],
            half: [0.5, 0.4],
            top: 12.89,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [27.78, 24.06],
            half: [0.5, 0.4],
            top: 12.89,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[-4.07, 36.56], [-4.88, 4.01], [-20.92, -8.31], [-20.24, 31.31]],
            ),
            (
                Mat::Asphalt,
                &[[138.69, 211.46], [143.64, 196.13], [87.38, 178.98], [84.71, 193.5]],
            ),
            (
                Mat::RedPaver,
                &[[24.32, -7.47], [15.84, -7.63], [15.7, 0.15], [24.18, 0.3]],
            ),
        ],
        paths: &[
            (
                Mat::Concrete,
                &[
                    [-4.92, 44.32],
                    [-6.24, 46.07],
                    [-6.95, 48.14],
                    [-6.99, 50.33],
                    [-6.35, 52.43],
                    [-5.1, 54.22],
                    [-3.35, 55.54],
                    [-1.28, 56.26],
                    [0.91, 56.3],
                    [3.01, 55.66],
                    [4.8, 54.4],
                    [6.12, 52.66],
                    [6.83, 50.59],
                    [6.88, 48.4],
                    [6.24, 46.3],
                    [4.98, 44.51],
                    [3.23, 43.19],
                    [1.16, 42.47],
                    [-1.03, 42.43],
                    [-3.12, 43.07],
                    [-4.92, 44.32],
                ],
                1.8,
            ),
            (
                Mat::RedPaver,
                &[
                    [64.68, 182.8],
                    [63.55, 184.3],
                    [62.94, 186.08],
                    [62.9, 187.95],
                    [63.45, 189.75],
                    [64.52, 191.29],
                    [66.02, 192.42],
                    [67.8, 193.03],
                    [69.67, 193.07],
                    [71.47, 192.52],
                    [73.01, 191.44],
                    [74.14, 189.94],
                    [74.75, 188.17],
                    [74.79, 186.29],
                    [74.24, 184.5],
                    [73.16, 182.96],
                    [71.66, 181.83],
                    [69.89, 181.21],
                    [68.01, 181.18],
                    [66.22, 181.73],
                    [64.68, 182.8],
                ],
                5.0,
            ),
            (Mat::Concrete, &[[19.95, -0.48], [34.94, -7.99], [44.28, -15.59]], 2.0),
            (Mat::Concrete, &[[19.34, -5.44], [-1.13, -7.94], [-17.84, -22.39]], 2.0),
            (Mat::Concrete, &[[9.09, 51.65], [23.1, 58.98], [17.8, 77.98]], 1.8),
            (Mat::Concrete, &[[16.3, -3.7], [16.3, -26.85]], 1.4),
        ],
        shrubs: &[
            ([6.6, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([6.6, -1.1], 0.4, 1.6, Mat::DarkLeaf),
            ([7.7, -2.4], 0.4, 1.6, Mat::DarkLeaf),
            ([5.5, -1.1], 0.5, 1.3, Mat::DarkLeaf),
            ([27.5, -2.2], 0.5, 1.14, Mat::DarkLeaf),
            ([31.9, -1.1], 0.5, 0.97, Mat::DarkLeaf),
        ],
        trees: &[
            [-722.0, 950.0, 6.5, 15.7],
            [-629.6, 937.0, 5.5, 16.0],
            [-679.5, 917.5, 3.5, 11.1],
            [-676.3, 958.4, 3.5, 8.5],
            [-651.3, 897.2, 2.0, 7.7],
            [-681.5, 925.0, 4.5, 6.8],
            [-683.0, 928.0, 3.5, 6.2],
            [-676.5, 933.0, 2.5, 6.2],
            [-605.0, 933.5, 3.0, 5.7],
            [-604.5, 937.5, 2.5, 5.7],
            [-667.5, 915.0, 3.0, 4.8],
            [-636.0, 924.0, 2.0, 5.3],
            [-667.0, 944.0, 2.0, 4.2],
            [-649.6, 890.0, 2.5, 4.4],
            [-662.5, 949.0, 2.5, 3.5],
            [-662.0, 953.0, 2.5, 3.5],
        ],
        walls: &[
            (
                &[
                    [29.5, 119.56],
                    [29.92, 118.49],
                    [30.18, 117.38],
                    [30.26, 116.24],
                    [30.17, 115.09],
                    [29.9, 113.98],
                    [29.47, 112.92],
                    [28.89, 111.94],
                    [28.16, 111.06],
                    [27.31, 110.3],
                    [26.34, 109.67],
                    [25.3, 109.2],
                    [24.2, 108.9],
                    [23.06, 108.77],
                    [21.92, 108.81],
                    [20.79, 109.02],
                    [19.72, 109.41],
                ],
                0.4,
                0.4,
                Mat::Concrete,
            ),
            (
                &[
                    [31.29, 120.43],
                    [31.83, 119.09],
                    [32.15, 117.67],
                    [32.26, 116.23],
                    [32.14, 114.78],
                    [31.81, 113.37],
                    [31.27, 112.03],
                    [30.52, 110.79],
                    [29.6, 109.67],
                    [28.52, 108.7],
                    [27.3, 107.92],
                    [25.98, 107.32],
                    [24.58, 106.94],
                    [23.14, 106.77],
                    [21.69, 106.82],
                    [20.27, 107.09],
                    [18.9, 107.58],
                ],
                0.4,
                0.4,
                Mat::Concrete,
            ),
            (
                &[
                    [33.09, 121.31],
                    [33.74, 119.68],
                    [34.13, 117.97],
                    [34.26, 116.22],
                    [34.12, 114.47],
                    [33.72, 112.77],
                    [33.06, 111.14],
                    [32.16, 109.63],
                    [31.04, 108.28],
                    [29.73, 107.11],
                    [28.26, 106.16],
                    [26.66, 105.44],
                    [24.96, 104.97],
                    [23.22, 104.77],
                    [21.47, 104.83],
                    [19.75, 105.16],
                    [18.09, 105.75],
                ],
                0.4,
                0.4,
                Mat::Concrete,
            ),
        ],
        lot: &[
            [-817.3, 991.8],
            [-879.1, 978.3],
            [-841.8, 1024.6],
            [-758.5, 979.7],
            [-597.4, 939.4],
            [-642.9, 893.2],
            [-650.1, 883.8],
            [-748.5, 968.1],
            [-803.3, 973.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_851",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [14.0, 1.0, 18.6, 32.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.0, 14.0, 5.06],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 5.06, 14.0, 14.54],
        }, // class
        Section {
            level: 0,
            plan: [0.0, 14.54, 14.0, 23.57],
        }, // class
        Section {
            level: 0,
            plan: [0.0, 23.57, 14.0, 32.6],
        }, // class
        Section {
            level: 0,
            plan: [18.6, 1.0, 32.6, 6.41],
        }, // office
        Section {
            level: 0,
            plan: [18.6, 6.41, 32.6, 15.88],
        }, // class
        Section {
            level: 0,
            plan: [18.6, 15.88, 32.6, 22.88],
        }, // workshop
        Section {
            level: 0,
            plan: [18.6, 22.88, 32.6, 32.6],
        }, // class
        Section {
            level: 1,
            plan: [14.0, 1.0, 18.6, 30.4],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 1.0, 14.0, 9.55],
        }, // class
        Section {
            level: 1,
            plan: [0.0, 9.55, 14.0, 16.8],
        }, // class
        Section {
            level: 1,
            plan: [0.0, 16.8, 14.0, 25.35],
        }, // class
        Section {
            level: 1,
            plan: [0.0, 25.35, 14.0, 32.6],
        }, // class
        Section {
            level: 1,
            plan: [18.6, 1.0, 32.6, 10.69],
        }, // class
        Section {
            level: 1,
            plan: [18.6, 10.69, 32.6, 20.37],
        }, // class
        Section {
            level: 1,
            plan: [18.6, 20.37, 32.6, 22.91],
        }, // half
        Section {
            level: 1,
            plan: [18.6, 22.91, 32.6, 32.6],
        }, // class
        Section {
            level: 1,
            plan: [14.0, 30.4, 18.6, 32.6],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 0.4, 7.4, 1.0],
        }, // nook
        Section {
            level: 1,
            plan: [0.0, 0.4, 7.4, 1.0],
        }, // nook
        Section {
            level: 0,
            plan: [25.2, 0.4, 32.6, 1.0],
        }, // nook
        Section {
            level: 1,
            plan: [25.2, 0.4, 32.6, 1.0],
        }, // nook
        Section {
            level: 0,
            plan: [13.2, 0.6, 19.4, 1.0],
        }, // nook
        Section {
            level: 1,
            plan: [13.2, 0.6, 19.4, 1.0],
        }, // nook
    ],
};
