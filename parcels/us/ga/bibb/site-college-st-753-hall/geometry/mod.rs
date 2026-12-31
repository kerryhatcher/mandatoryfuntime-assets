//! 753 College Street: the long building of St. Paul's Church, of red brick in three parts under gray roofs, with stepped gables between them and a door under a gable up brick steps. A car park with about forty places lies behind.
//!
//! Sources are in `notes/college-street-753.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

mod play;

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "753 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and the high points of the stepped gables, car park with its lines, walks, air conditioners",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roofs, stepped gables, brick, steps to the door, shrubs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Play tower with a blue roof and red slides, bench",
            known: Known::Seen,
            from: "Photos in the packets of Macon-Bibb County's planning commission of 2024 and 2025",
        },
        Evidence {
            what: "Second roofed play tower with red slides, bench and picnic table",
            known: Known::Seen,
            from: "County aerial photo of 2025 and street view supplied December 30, 2026",
        },
        Evidence {
            what: "How the play towers and the slides are made in detail",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All windows and doors: no photo shows a wall of it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static MODEL: std::sync::LazyLock<crate::city::world::kit::Model> =
    std::sync::LazyLock::new(|| HOME.model());
static DETAIL: Detail = Detail {
    at: Vec2::new(-890.8, 903.8),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops(),

    contents: |s| {
        HOME.draw(s, &MODEL);
        play::draw(s);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

pub static HOME: Home = Home {
    at: [-893.62, 927.43, -62.0],
    floor: 38.54,
    coat: Coat {
        wall: C(0xa04c3a),
        boards: None,
        base: C(0x8c4334),
        trim: C(0xf0eee8),
        shutter: C(0x2a302e),
        roof: C(0x6a7074),
        door: C(0xf0eee8),
    },
    parts: &[
        Part::new([0.0, 4.35, 12.2, 13.25], 7.9, 0.2, Crown::Wide(11.0)),
        Part::new([12.2, 1.2, 27.9, 16.2], 8.7, 0.2, Crown::Wide(10.7)),
        Part::new([17.75, 0.0, 22.0, 8.3], 8.9, 0.2, Crown::Deep(10.6)),
        Part::new([27.9, 3.9, 33.4, 13.4], 6.5, 0.25, Crown::Wide(7.7)),
        Part::new([33.4, 2.6, 41.9, 13.4], 6.4, 0.25, Crown::Deep(7.8)),
        Part::new([27.9, 13.4, 29.7, 14.9], 7.5, 0.1, Crown::Flat(0.0)),
    ],
    lumps: &[
        ([12.0, 1.2, 12.6, 3.6], 8.6, 9.5, C(0xa04c3a)),
        ([11.95, 1.2, 12.65, 3.6], 9.5, 9.62, C(0xdad6cb)),
        ([12.0, 3.6, 12.6, 6.0], 8.6, 10.4, C(0xa04c3a)),
        ([11.95, 3.6, 12.65, 6.0], 10.4, 10.52, C(0xdad6cb)),
        ([12.0, 6.0, 12.6, 11.4], 8.6, 11.3, C(0xa04c3a)),
        ([11.95, 6.0, 12.65, 11.4], 11.3, 11.42, C(0xdad6cb)),
        ([12.0, 11.4, 12.6, 13.8], 8.6, 10.4, C(0xa04c3a)),
        ([11.95, 11.4, 12.65, 13.8], 10.4, 10.52, C(0xdad6cb)),
        ([12.0, 13.8, 12.6, 16.2], 8.6, 9.5, C(0xa04c3a)),
        ([11.95, 13.8, 12.65, 16.2], 9.5, 9.62, C(0xdad6cb)),
        ([12.0, 7.6, 12.6, 9.8], 11.3, 12.4, C(0xa04c3a)),
        ([11.95, 7.55, 12.65, 9.85], 12.4, 12.52, C(0xdad6cb)),
        ([27.35, 1.2, 27.95, 3.6], 8.6, 9.5, C(0xa04c3a)),
        ([27.3, 1.2, 28.0, 3.6], 9.5, 9.62, C(0xdad6cb)),
        ([27.35, 3.6, 27.95, 6.0], 8.6, 10.4, C(0xa04c3a)),
        ([27.3, 3.6, 28.0, 6.0], 10.4, 10.52, C(0xdad6cb)),
        ([27.35, 6.0, 27.95, 11.4], 8.6, 11.3, C(0xa04c3a)),
        ([27.3, 6.0, 28.0, 11.4], 11.3, 11.42, C(0xdad6cb)),
        ([27.35, 11.4, 27.95, 13.8], 8.6, 10.4, C(0xa04c3a)),
        ([27.3, 11.4, 28.0, 13.8], 10.4, 10.52, C(0xdad6cb)),
        ([27.35, 13.8, 27.95, 16.2], 8.6, 9.5, C(0xa04c3a)),
        ([27.3, 13.8, 28.0, 16.2], 9.5, 9.62, C(0xdad6cb)),
        ([27.35, 7.6, 27.95, 9.8], 11.3, 12.4, C(0xa04c3a)),
        ([27.3, 7.55, 28.0, 9.85], 12.4, 12.52, C(0xdad6cb)),
        ([-0.05, 4.35, 0.45, 6.0], 7.8, 8.9, C(0xa04c3a)),
        ([-0.1, 4.35, 0.5, 6.0], 8.9, 9.02, C(0xdad6cb)),
        ([-0.05, 6.0, 0.45, 7.6], 7.8, 10.2, C(0xa04c3a)),
        ([-0.1, 6.0, 0.5, 7.6], 10.2, 10.32, C(0xdad6cb)),
        ([-0.05, 7.6, 0.45, 10.0], 7.8, 11.5, C(0xa04c3a)),
        ([-0.1, 7.6, 0.5, 10.0], 11.5, 11.62, C(0xdad6cb)),
        ([-0.05, 10.0, 0.45, 11.6], 7.8, 10.2, C(0xa04c3a)),
        ([-0.1, 10.0, 0.5, 11.6], 10.2, 10.32, C(0xdad6cb)),
        ([-0.05, 11.6, 0.45, 13.25], 7.8, 8.9, C(0xa04c3a)),
        ([-0.1, 11.6, 0.5, 13.25], 8.9, 9.02, C(0xdad6cb)),
        ([33.6, 1.7, 34.7, 2.6], -1.4, 0.1, C(0xa04c3a)),
        ([37.3, 1.7, 40.8, 2.6], -1.4, 0.1, C(0xa04c3a)),
    ],
    walls: &[
        (
            On::Front(4.35),
            &[
                sash(&[1.8, 4.5, 7.2], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[1.8, 4.5, 7.2, 9.9], 0.5, [4.4, 6.3]).panes([3, 2]),
                hole(Kind::Glazed, &[10.0], 0.48, [0.0, 2.15]),
            ],
        ),
        (
            On::Front(1.2),
            &[
                sash(&[13.9, 16.0, 23.8, 25.9], 0.55, [0.8, 2.8]).panes([3, 2]),
                sash(&[13.9, 16.0, 23.8, 25.9], 0.55, [4.4, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Entrance, &[19.9], 1.0, [0.0, 2.7]),
                sash(&[18.7, 21.1], 0.45, [4.4, 6.3]).panes([3, 2]),
                hole(Kind::Fixed([3, 3]), &[19.9], 0.5, [7.2, 8.2]),
            ],
        ),
        (
            On::Front(3.9),
            &[
                hole(Kind::Glazed, &[31.8], 0.48, [0.0, 2.15]),
                sash(&[29.6], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[29.6, 31.8], 0.5, [4.4, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Front(2.6),
            &[
                sash(&[35.2, 37.6, 40.1], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[35.2, 37.6, 40.1], 0.5, [4.4, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Right(41.9),
            &[
                sash(&[4.6, 8.0, 11.4], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[4.6, 8.0, 11.4], 0.5, [4.4, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[6.4, 11.2], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[6.4, 11.2], 0.5, [4.4, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Back(13.25),
            &[
                sash(&[1.8, 4.5, 7.2, 9.9], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[1.8, 4.5, 7.2, 9.9], 0.5, [4.4, 6.3]).panes([3, 2]),
                sash(&[4.5, 7.2, 9.9], 0.5, [-2.0, -0.7]).panes([3, 2]),
            ],
        ),
        (
            On::Back(16.2),
            &[
                sash(&[13.8, 16.2, 18.6, 21.0, 23.4, 25.8], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[13.8, 16.2, 18.6, 21.0, 23.4, 25.8], 0.5, [4.4, 6.3]).panes([3, 2]),
                sash(&[13.8, 16.2, 18.6, 21.0, 23.4, 25.8], 0.5, [-2.0, -0.7]).panes([3, 2]),
            ],
        ),
        (
            On::Back(13.4),
            &[
                sash(&[31.5, 34.0, 36.6, 39.6], 0.5, [0.8, 2.8]).panes([3, 2]),
                sash(&[31.5, 34.0, 36.6, 39.6], 0.5, [4.4, 5.9]).panes([3, 2]),
                sash(&[31.5, 34.0, 36.6, 39.6], 0.5, [-2.0, -0.7]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [17.6, -1.0, 22.2, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([19.9, -1.0], On::Front(0.0), 3.6, Mat::RedBrick)],
            floor: Mat::RedBrick,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.2, 3.2, 10.8, 4.35],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.0, 3.2], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [31.0, 2.8, 32.6, 3.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([31.8, 2.8], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[
                    [-28.1, 67.6],
                    [-21.4, 62.1],
                    [4.6, 47.0],
                    [9.1, 42.1],
                    [10.9, 27.2],
                    [8.0, 20.0],
                    [-2.0, 17.5],
                    [-11.1, 12.3],
                    [-15.4, 5.3],
                    [-16.9, -4.6],
                    [-17.8, -15.0],
                    [-25.2, -13.5],
                    [-25.1, -0.5],
                    [-23.9, 43.8],
                    [-26.1, 51.7],
                    [-33.2, 57.0],
                    [-54.0, 56.7],
                    [-55.0, 70.3],
                ],
            ),
            (
                Mat::Concrete,
                &[[17.4, -3.2], [21.5, -3.2], [21.9, -12.6], [16.9, -12.6]],
            ),
        ],
        paths: &[
            (
                Mat::Concrete,
                &[
                    [-1.8, 0.2],
                    [10.4, 0.2],
                    [12.0, -2.2],
                    [14.0, -3.5],
                    [17.2, -4.3],
                ],
                1.1,
            ),
            (
                Mat::Concrete,
                &[
                    [21.6, -4.3],
                    [25.5, -3.3],
                    [28.6, -1.2],
                    [30.8, -0.6],
                    [42.2, -0.6],
                ],
                1.1,
            ),
            (Mat::Concrete, &[[31.8, -0.2], [31.8, 1.4]], 1.4),
            (
                Mat::RedPaver,
                &[[42.7, 13.1], [42.3, 18.4], [42.0, 25.4]],
                1.2,
            ),
            (Mat::WhitePaint, &[[-23.5, 62.7], [2.7, 46.9]], 0.1),
            (Mat::WhitePaint, &[[-17.1, 61.6], [-18.4, 59.3]], 0.1),
            (Mat::WhitePaint, &[[-11.8, 58.4], [-13.0, 56.1]], 0.1),
            (Mat::WhitePaint, &[[-6.5, 55.2], [-7.8, 52.9]], 0.1),
            (Mat::WhitePaint, &[[-1.2, 51.9], [-2.5, 49.6]], 0.1),
            (Mat::WhitePaint, &[[-5.4, 45.1], [-8.4, 19.4]], 0.1),
            (Mat::WhitePaint, &[[-9.9, 49.3], [-1.5, 41.6]], 0.1),
            (Mat::WhitePaint, &[[-10.2, 46.1], [-1.8, 38.4]], 0.1),
            (Mat::WhitePaint, &[[-10.5, 42.9], [-2.1, 35.2]], 0.1),
            (Mat::WhitePaint, &[[-10.8, 39.7], [-2.4, 32.0]], 0.1),
            (Mat::WhitePaint, &[[-11.1, 36.5], [-2.7, 28.8]], 0.1),
            (Mat::WhitePaint, &[[-11.4, 33.3], [-3.0, 25.5]], 0.1),
            (Mat::WhitePaint, &[[-11.7, 30.1], [-3.3, 22.3]], 0.1),
            (Mat::WhitePaint, &[[-12.0, 26.9], [-3.6, 19.1]], 0.1),
            (Mat::WhitePaint, &[[-12.3, 23.7], [-4.0, 15.9]], 0.1),
            (Mat::WhitePaint, &[[8.4, 42.6], [3.7, 40.9]], 0.1),
            (Mat::WhitePaint, &[[9.0, 40.0], [4.1, 38.2]], 0.1),
            (Mat::WhitePaint, &[[9.6, 37.4], [4.5, 35.4]], 0.1),
            (Mat::WhitePaint, &[[10.2, 34.7], [4.9, 32.7]], 0.1),
            (Mat::WhitePaint, &[[10.8, 32.1], [5.4, 30.0]], 0.1),
            (Mat::WhitePaint, &[[-18.1, 48.2], [-22.7, 45.8]], 0.1),
            (Mat::WhitePaint, &[[-18.3, 44.9], [-22.6, 42.4]], 0.1),
            (Mat::WhitePaint, &[[-18.3, 41.7], [-22.6, 39.1]], 0.1),
            (Mat::WhitePaint, &[[-18.3, 38.5], [-22.6, 35.6]], 0.1),
            (Mat::WhitePaint, &[[-18.2, 35.2], [-22.7, 32.3]], 0.1),
            (Mat::WhitePaint, &[[-18.3, 32.1], [-22.6, 29.1]], 0.1),
            (Mat::WhitePaint, &[[-18.4, 28.8], [-22.6, 25.7]], 0.1),
            (Mat::WhitePaint, &[[-18.5, 25.5], [-22.7, 22.3]], 0.1),
            (Mat::WhitePaint, &[[-18.7, 22.2], [-22.9, 19.4]], 0.1),
            (Mat::WhitePaint, &[[-31.4, 63.8], [-34.4, 60.3]], 0.1),
            (Mat::WhitePaint, &[[-34.7, 64.1], [-37.8, 60.4]], 0.1),
            (Mat::WhitePaint, &[[-38.6, 63.9], [-41.8, 60.3]], 0.1),
            (Mat::WhitePaint, &[[-42.5, 63.8], [-45.9, 60.3]], 0.1),
            (Mat::WhitePaint, &[[-46.8, 63.3], [-49.8, 60.0]], 0.1),
            (Mat::WhitePaint, &[[8.8, 25.2], [8.9, 23.0]], 0.1),
            (Mat::WhitePaint, &[[7.0, 24.4], [7.0, 22.3]], 0.1),
            (Mat::WhitePaint, &[[5.1, 23.7], [5.1, 21.5]], 0.1),
            (Mat::WhitePaint, &[[3.3, 22.9], [3.2, 20.8]], 0.1),
        ],
        shrubs: &[
            ([13.6, -0.3], 1.0, 1.2, Mat::DarkLeaf),
            ([16.2, -1.4], 1.0, 1.2, Mat::DarkLeaf),
            ([23.4, -1.0], 1.0, 1.2, Mat::DarkLeaf),
            ([25.6, -0.5], 0.9, 1.0, Mat::DarkLeaf),
            ([15.8, -9.0], 1.2, 1.5, Mat::DarkLeaf),
            ([22.9, -8.0], 1.0, 1.3, Mat::DarkLeaf),
        ],
        coolers: &[[7.1, 2.8], [15.4, -0.9], [28.6, 0.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
