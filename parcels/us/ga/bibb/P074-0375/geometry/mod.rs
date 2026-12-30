//! 1429 Oglethorpe St: a wide clinic on the plan of a cross, with low walls under great hipped roofs, a white lantern where the ridges meet and a loop of drive at its door.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0375"],
    address: "1429 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1144.2, 1210.1));

pub static HOME: Home = Home {
    at: [-1116.46, 1184.43, 179.3],
    floor: 34.17,
    coat: Coat {
        wall: C(0xb08a6f),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede6),
        shutter: C(0x2a302e),
        roof: C(0x857a6c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.2, 9.0, 54.1, 35.1], 3.4, 0.6, Crown::Hip(7.4)),
        Part::new([15.7, 35.1, 41.4, 48.6], 3.4, 0.6, Crown::Hip(5.8)),
        Part::new([16.9, 0.0, 40.3, 9.0], 3.3, 0.6, Crown::Deep(7.4)),
        Part::new([44.0, 35.1, 54.1, 40.7], 3.3, 0.6, Crown::Hip(4.5)),
        Part::new([3.2, 35.1, 13.1, 40.5], 3.3, 0.6, Crown::Hip(4.5)),
        Part::new([0.0, 13.8, 3.2, 28.1], 3.0, 0.6, Crown::Shed(On::Right(0.0), 4.2)),
        Part::new([31.4, 48.6, 41.4, 52.4], 3.3, 0.6, Crown::Hip(4.4)),
        Part::new([15.7, 48.6, 25.7, 52.3], 3.3, 0.6, Crown::Hip(4.4)),
        Part::new([26.9, 20.6, 29.9, 23.6], 8.6, 0.15, Crown::Hip(9.4)).on(6.6),
    ],
    walls: &[
        (
            On::Front(9.0),
            &[sash(
                &[4.9, 8.3, 11.7, 15.1, 41.94, 45.41, 48.89, 52.36],
                0.46,
                [0.65, 2.75],
            )],
        ),
        (On::Back(35.1), &[sash(&[14.3, 42.6], 0.46, [0.65, 2.75])]),
        (On::Left(3.2), &[sash(&[11.3, 29.77, 33.32], 0.46, [0.65, 2.75])]),
        (
            On::Right(54.1),
            &[sash(
                &[10.63, 13.89, 17.16, 20.42, 23.68, 26.94, 30.21, 33.47],
                0.46,
                [0.65, 2.75],
            )],
        ),
        (On::Back(48.6), &[sash(&[27.1, 29.9], 0.46, [0.65, 2.75])]),
        (
            On::Left(15.7),
            &[sash(&[36.79, 40.16, 43.54, 46.91], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(41.4),
            &[sash(&[36.79, 40.16, 43.54, 46.91], 0.46, [0.65, 2.75])],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[28.6], 0.48, [0.0, 2.15]),
                sash(
                    &[18.36, 21.29, 24.21, 27.14, 30.06, 32.99, 35.91, 38.84],
                    0.46,
                    [0.65, 2.55],
                ),
                sash(&[28.6], 0.36, [3.65, 4.75]),
            ],
        ),
        (On::Back(9.0), &[sash(&[28.6], 0.36, [3.65, 4.75])]),
        (On::Left(16.9), &[sash(&[1.5, 4.5, 7.5], 0.46, [0.65, 2.55])]),
        (On::Right(40.3), &[sash(&[1.5, 4.5, 7.5], 0.46, [0.65, 2.55])]),
        (On::Back(40.7), &[sash(&[45.68, 49.05, 52.42], 0.46, [0.65, 2.55])]),
        (On::Left(44.0), &[sash(&[36.5, 39.3], 0.46, [0.65, 2.55])]),
        (On::Right(54.1), &[sash(&[36.5, 39.3], 0.46, [0.65, 2.55])]),
        (On::Back(40.5), &[sash(&[4.85, 8.15, 11.45], 0.46, [0.65, 2.55])]),
        (On::Left(3.2), &[sash(&[36.45, 39.15], 0.46, [0.65, 2.55])]),
        (On::Right(13.1), &[sash(&[36.45, 39.15], 0.46, [0.65, 2.55])]),
        (On::Front(13.8), &[sash(&[1.6], 0.46, [0.65, 2.55])]),
        (On::Back(28.1), &[sash(&[1.6], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.0),
            &[sash(&[15.23, 18.09, 20.95, 23.81, 26.67], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(52.4),
            &[
                hole(Kind::Glazed, &[36.4], 0.45, [0.0, 2.1]),
                sash(&[33.07, 39.73], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(31.4), &[sash(&[50.5], 0.46, [0.65, 2.55])]),
        (On::Right(41.4), &[sash(&[50.5], 0.46, [0.65, 2.55])]),
        (On::Back(52.3), &[sash(&[17.37, 20.7, 24.03], 0.46, [0.65, 2.55])]),
        (On::Left(15.7), &[sash(&[50.45], 0.46, [0.65, 2.55])]),
        (On::Right(25.7), &[sash(&[50.45], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [27.8, -1.1, 29.4, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([28.6, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [35.6, 52.4, 37.2, 53.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([36.4, 53.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[42.5, -12.0], [56.0, -12.0], [56.0, 7.4], [48.0, 7.4], [42.5, 2.0]],
            ),
            (
                Mat::Asphalt,
                &[[-1.0, -12.0], [14.2, -12.0], [14.2, 2.0], [9.0, 7.4], [-1.0, 7.4]],
            ),
        ],
        paths: &[(Mat::Concrete, &[[28.6, -1.5], [28.6, -7.9]], 2.4)],
        shrubs: &[
            ([18.4, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([20.4, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([22.4, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([34.8, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([36.8, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([38.8, -0.9], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-1142.5, 1101.5, 7.0, 19.4],
            [-1132.0, 1109.5, 5.5, 17.3],
            [-1154.0, 1243.0, 7.0, 15.2],
            [-1122.5, 1097.5, 7.0, 13.3],
            [-1146.0, 1241.0, 4.5, 13.6],
            [-1166.0, 1241.5, 7.0, 13.4],
            [-1148.0, 1118.0, 5.0, 12.4],
            [-1149.5, 1124.0, 4.0, 12.2],
            [-1134.5, 1115.0, 4.5, 12.4],
            [-1129.5, 1150.0, 4.5, 12.4],
            [-1110.5, 1172.0, 5.5, 10.8],
            [-1106.0, 1168.5, 3.5, 10.8],
            [-1110.5, 1148.5, 5.0, 10.0],
            [-1111.0, 1128.5, 4.5, 11.5],
            [-1160.0, 1240.0, 4.5, 9.7],
            [-1129.0, 1189.5, 3.0, 9.7],
        ],
        lot: &[
            [-1106.1, 1091.2],
            [-1174.3, 1105.0],
            [-1172.5, 1246.0],
            [-1101.2, 1245.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
