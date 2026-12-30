//! Fire Station No. 3, 4036 Napier Avenue, the Bert Bivins Fire Station and Sheriff Precinct of 2018: brick with bands of pale stone, a bay with three doors under a tall hipped roof, and long wings with small white porches.
//!
//! Its own frame has `u` to the right along the front as seen from the street, and `v` in from the street. Places of the grounds are on the
//! map. The notes are in `notes/fire-stations.md` in the research cache.

use glam::{IVec2, Vec2};

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{firehouse::*, home::*, parcel::*, park::*},
    },
    map::Patch,
    station_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Fire Station No. 3, 4036 Napier Avenue, the Bert Bivins Fire Station and Sheriff Precinct of 2018",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges and roofs; the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Drives, walks, lots, lawns, sheds and fences",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Brick with bands of stone, gables over the outer doors, white porches, sign wall, mast, flagpole and lamps; in the bay tan block with a band of maroon, tall doors with glass, a concrete floor with drains and a maroon door",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026, and photos of the county and of 41NBC at the opening in 2018",
        },
        Evidence {
            what: "Sizes of doors and windows, and the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What stands in the bays, and the rooms of the crew: closed doors are drawn where some way in must be",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-5900.4, 1603.9)],
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [-5872.0, 1578.0, 178.5],
    floor: 60.45,
    coat: Coat {
        wall: C(0x8f4b3c),
        base: C(0x8f4b3c),
        trim: C(0xe9e6dd),
        shutter: C(0x2a2d30),
        roof: C(0x6b635d),
        door: C(0x6e2c2c),
        boards: None,
    },
    parts: &[
        Part::new([5.2, -11.3, 21.9, 13.8], 4.85, 0.5, Crown::Hip(9.7)),
        Part::new([5.2, -11.3, 11.0, -5.5], 4.85, 0.35, Crown::Deep(7.0)).on(4.7),
        Part::new([5.2, 8.0, 11.0, 13.8], 4.85, 0.35, Crown::Deep(7.0)).on(4.7),
        Part::new([16.1, -11.3, 21.9, -5.5], 4.85, 0.35, Crown::Deep(7.0)).on(4.7),
        Part::new([16.1, 8.0, 21.9, 13.8], 4.85, 0.35, Crown::Deep(7.0)).on(4.7),
        Part::new([-14.2, -9.8, 5.2, 12.6], 3.55, 0.4, Crown::Wide(7.3)),
        Part::new([-17.0, -1.2, -14.2, 10.4], 3.45, 0.35, Crown::Wide(6.0)),
        Part::new([21.9, -5.7, 30.2, 9.5], 3.6, 0.4, Crown::Hip(6.2)),
        Part::new([30.2, -2.2, 34.2, 6.4], 3.4, 0.35, Crown::Hip(5.2)),
    ],
    walls: &[
        (
            On::Front(-11.3),
            &[hole(Kind::Open, &[8.4, 13.55, 18.7], 1.8, [0.0, 3.85])],
        ),
        (
            On::Back(13.8),
            &[hole(Kind::Open, &[8.4, 13.55, 18.7], 1.8, [0.0, 3.85])],
        ),
        (
            On::Front(-9.8),
            &[
                hole(Kind::Sash([2, 1]), &[-12.2, -5.4, -3.6, 4.2], 0.55, [0.9, 2.6]),
                hole(Kind::Glazed, &[-8.4, 2.2], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Left(-17.0),
            &[
                hole(Kind::Glazed, &[5.0], 0.5, [0.0, 2.15]),
                hole(Kind::Sash([2, 1]), &[1.4, 8.4], 0.55, [0.9, 2.6]),
            ],
        ),
        (
            On::Left(-14.2),
            &[hole(Kind::Sash([2, 1]), &[-7.0, -4.0], 0.55, [0.9, 2.6])],
        ),
        (
            On::Back(12.6),
            &[
                hole(Kind::Sash([2, 1]), &[-6.0, -3.0, 0.0], 0.55, [0.9, 2.6]),
                hole(Kind::Door, &[3.0], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Front(-5.7),
            &[hole(Kind::Sash([2, 1]), &[24.6, 27.8], 0.55, [0.9, 2.6])],
        ),
        (
            On::Right(34.2),
            &[hole(Kind::Sash([2, 1]), &[0.0, 4.0], 0.55, [0.9, 2.6])],
        ),
        (
            On::Back(9.5),
            &[
                hole(Kind::Door, &[24.0], 0.5, [0.0, 2.15]),
                hole(Kind::Sash([2, 1]), &[27.4], 0.55, [0.9, 2.6]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [-10.0, -11.5, -6.8, -9.8],
            y: [-0.03, 2.55],
            beam: 0.3,
            over: 0.15,
            roof: Crown::Deep(4.0),
            post: Post::Square(0.13),
            posts: &[[-9.75, -11.3], [-7.05, -11.3]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.6, -11.5, 3.8, -9.8],
            y: [-0.03, 2.55],
            beam: 0.3,
            over: 0.15,
            roof: Crown::Deep(4.0),
            post: Post::Square(0.13),
            posts: &[[0.85, -11.3], [3.55, -11.3]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    skins: &[
        Skin(On::Front(-11.3), [5.22, 6.3], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [5.22, 6.3], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [5.22, 6.3], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [10.3, 11.6], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [10.3, 11.6], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [10.3, 11.6], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [15.5, 16.8], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [15.5, 16.8], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [15.5, 16.8], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [20.8, 21.88], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [20.8, 21.88], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-11.3), [20.8, 21.88], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [5.22, 6.3], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [5.22, 6.3], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [5.22, 6.3], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [10.3, 11.6], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [10.3, 11.6], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [10.3, 11.6], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [15.5, 16.8], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [15.5, 16.8], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [15.5, 16.8], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [20.8, 21.88], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [20.8, 21.88], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(13.8), [20.8, 21.88], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-9.8), [-14.18, 5.18], [0.0, 0.75], 0.03, C(0x7c4034)),
    ],
    envelope: Some(&Envelope {
        name: "fire_station_3_bay",
        storeys: &[[0.0, 4.6]],
        trim: C(0xe9e6dd),
        rooms: &[Section {
            level: 0,
            plan: [5.2, -11.3, 21.9, 13.8],
        }],
    }),
    yard: Yard {
        shrubs: &[
            ([-15.6, -2.6], 0.55, 0.9, Mat::RedLeaf),
            ([-15.6, -4.3], 0.55, 0.9, Mat::RedLeaf),
            ([-15.6, -5.9], 0.55, 0.9, Mat::DarkLeaf),
            ([-15.6, -7.5], 0.55, 0.9, Mat::RedLeaf),
            ([26.4, -7.2], 0.6, 0.9, Mat::RedLeaf),
            ([28.2, -7.5], 0.6, 0.9, Mat::RedLeaf),
            ([30.2, -7.3], 0.6, 0.9, Mat::RedLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [-5872.0, 1578.0, 178.5],
    floor: 60.45,
    coat: Coat {
        wall: C(0x8f4b3c),
        boards: None,
        base: C(0x8d8a82),
        trim: C(0xdeddd6),
        shutter: C(0x2a2d30),
        roof: C(0x6b635d),
        door: C(0xd9d8d2),
    },
    parts: &[Part::new([22.7, 20.1, 29.2, 29.7], 3.3, 0.25, Crown::Deep(4.3))],
    walls: &[
        (On::Back(29.7), &[hole(Kind::Garage, &[25.95], 1.4, [0.0, 2.4])]),
        (On::Left(22.7), &[hole(Kind::Door, &[22.6], 0.47, [0.0, 2.15])]),
    ],
    ..Home::EMPTY
};

static SIGN: Home = Home {
    at: [-5872.0, 1578.0, 178.5],
    floor: 59.75,
    coat: Coat {
        wall: C(0x8f4b3c),
        boards: None,
        base: C(0x8f4b3c),
        trim: C(0xcbb893),
        shutter: C(0x2a2d30),
        roof: C(0xcbb893),
        door: C(0x6e2c2c),
    },
    lumps: &[
        ([0.3, -37.4, 0.95, -36.4], -0.6, 1.95, C(0x8f4b3c)),
        ([0.38, -36.4, 0.87, -34.0], -0.6, 1.6, C(0xcbb893)),
        ([0.3, -34.0, 0.95, -33.0], -0.6, 1.95, C(0x8f4b3c)),
    ],
    signs: &[
        Plate {
            on: On::Left(0.38),
            at: [-35.2, 1.32],
            text: "MACON-BIBB COUNTY",
            dot: 0.018,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Left(0.38),
            at: [-35.2, 1.02],
            text: "FIRE STATION No. 3",
            dot: 0.018,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Left(0.38),
            at: [-35.2, 0.72],
            text: "SHERIFF DISTRICT 3",
            dot: 0.018,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(0.87),
            at: [-35.2, 1.1],
            text: "FIRE STATION No. 3",
            dot: 0.018,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
    ],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 3",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-5832.17, 1532.94],
                    [-5827.33, 1564.83],
                    [-5824.84, 1621.78],
                    [-5890.79, 1624.51],
                    [-5912.33, 1604.06],
                    [-5917.14, 1535.17],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-5878.5, 1566.77],
                    [-5893.59, 1567.16],
                    [-5894.6, 1547.58],
                    [-5895.96, 1541.61],
                    [-5900.08, 1537.22],
                    [-5905.17, 1533.85],
                    [-5874.18, 1533.04],
                    [-5878.58, 1536.66],
                    [-5881.14, 1542.23],
                    [-5881.04, 1549.83],
                    [-5879.71, 1550.89],
                    [-5874.71, 1550.76],
                    [-5874.29, 1559.45],
                    [-5879.08, 1559.78],
                    [-5880.05, 1561.0],
                    [-5879.93, 1565.6],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-5878.04, 1591.96],
                    [-5891.63, 1592.32],
                    [-5890.79, 1624.51],
                    [-5876.79, 1624.14],
                    [-5877.25, 1606.55],
                    [-5875.89, 1605.11],
                    [-5871.51, 1604.4],
                    [-5871.67, 1598.4],
                    [-5876.87, 1598.33],
                    [-5877.9, 1597.16],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-5846.87, 1597.95],
                    [-5841.47, 1597.81],
                    [-5840.42, 1599.68],
                    [-5841.33, 1603.21],
                    [-5847.22, 1607.36],
                    [-5849.22, 1607.61],
                    [-5851.81, 1604.08],
                    [-5873.56, 1617.65],
                    [-5870.85, 1621.98],
                    [-5869.8, 1623.96],
                    [-5848.8, 1623.41],
                    [-5838.93, 1618.55],
                    [-5840.82, 1615.2],
                    [-5840.46, 1613.59],
                    [-5833.18, 1608.99],
                    [-5831.65, 1605.95],
                    [-5831.67, 1601.55],
                    [-5826.99, 1600.83],
                    [-5828.25, 1575.65],
                    [-5832.46, 1575.36],
                    [-5833.9, 1573.6],
                    [-5834.01, 1569.4],
                    [-5831.69, 1566.54],
                    [-5826.37, 1563.4],
                    [-5830.93, 1557.32],
                    [-5835.49, 1558.64],
                    [-5842.37, 1563.62],
                    [-5847.75, 1564.16],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.36, 1597.89],
                    [-5832.86, 1598.03],
                    [-5832.86, 1597.93],
                    [-5827.37, 1597.79],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.44, 1595.14],
                    [-5832.93, 1595.28],
                    [-5832.94, 1595.18],
                    [-5827.44, 1595.04],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.51, 1592.39],
                    [-5833.01, 1592.53],
                    [-5833.01, 1592.43],
                    [-5827.51, 1592.29],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.58, 1589.64],
                    [-5833.08, 1589.79],
                    [-5833.08, 1589.69],
                    [-5827.58, 1589.54],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.65, 1586.89],
                    [-5833.15, 1587.04],
                    [-5833.15, 1586.94],
                    [-5827.65, 1586.79],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.72, 1584.14],
                    [-5833.22, 1584.29],
                    [-5833.22, 1584.19],
                    [-5827.73, 1584.04],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.8, 1581.39],
                    [-5833.29, 1581.54],
                    [-5833.3, 1581.44],
                    [-5827.8, 1581.29],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5827.87, 1578.64],
                    [-5833.37, 1578.79],
                    [-5833.37, 1578.69],
                    [-5827.87, 1578.55],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.56, 1594.23],
                    [-5846.66, 1594.59],
                    [-5846.66, 1594.49],
                    [-5840.57, 1594.13],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.63, 1591.48],
                    [-5846.73, 1591.84],
                    [-5846.73, 1591.74],
                    [-5840.64, 1591.38],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.71, 1588.73],
                    [-5846.8, 1589.09],
                    [-5846.81, 1588.99],
                    [-5840.71, 1588.63],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.78, 1585.99],
                    [-5846.87, 1586.35],
                    [-5846.88, 1586.25],
                    [-5840.78, 1585.89],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.85, 1583.24],
                    [-5846.94, 1583.6],
                    [-5846.95, 1583.5],
                    [-5840.86, 1583.14],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.92, 1580.49],
                    [-5847.02, 1580.85],
                    [-5847.02, 1580.75],
                    [-5840.93, 1580.39],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5840.99, 1577.74],
                    [-5847.09, 1578.1],
                    [-5847.09, 1578.0],
                    [-5841.0, 1577.64],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5841.07, 1574.99],
                    [-5847.16, 1575.35],
                    [-5847.17, 1575.25],
                    [-5841.07, 1574.89],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5841.14, 1572.24],
                    [-5847.23, 1572.6],
                    [-5847.24, 1572.5],
                    [-5841.14, 1572.14],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5841.21, 1569.49],
                    [-5847.3, 1569.85],
                    [-5847.31, 1569.75],
                    [-5841.22, 1569.39],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5874.97, 1554.7],
                    [-5876.14, 1556.13],
                    [-5876.21, 1556.07],
                    [-5875.05, 1554.64],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5876.07, 1554.73],
                    [-5877.24, 1556.16],
                    [-5877.31, 1556.1],
                    [-5876.15, 1554.67],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5877.17, 1554.76],
                    [-5878.34, 1556.19],
                    [-5878.41, 1556.13],
                    [-5877.25, 1554.7],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5878.27, 1554.79],
                    [-5879.43, 1556.22],
                    [-5879.51, 1556.16],
                    [-5878.35, 1554.73],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5879.37, 1554.82],
                    [-5880.53, 1556.25],
                    [-5880.61, 1556.19],
                    [-5879.45, 1554.75],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5874.81, 1554.62],
                    [-5880.81, 1554.77],
                    [-5880.81, 1554.67],
                    [-5874.82, 1554.52],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-5874.77, 1556.22],
                    [-5880.77, 1556.37],
                    [-5880.77, 1556.27],
                    [-5874.77, 1556.12],
                ],
            ),
            Area(
                Mat::Mulch,
                2,
                &[
                    [-5857.65, 1576.02],
                    [-5855.45, 1575.97],
                    [-5855.65, 1568.17],
                    [-5857.85, 1568.23],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.6, &[[-5847.73, 1599.37], [-5848.93, 1564.99]]),
            Walk(
                Mat::Concrete,
                1.5,
                &[[-5848.92, 1565.29], [-5866.31, 1566.05], [-5878.9, 1566.48]],
            ),
            Walk(Mat::Concrete, 1.5, &[[-5873.11, 1566.03], [-5873.86, 1548.84]]),
            Walk(Mat::Concrete, 1.5, &[[-5847.42, 1599.76], [-5872.98, 1616.84]]),
            Walk(Mat::Concrete, 1.3, &[[-5849.08, 1582.4], [-5853.58, 1582.52]]),
            Walk(
                Mat::Concrete,
                1.4,
                &[[-5853.7, 1581.52], [-5853.47, 1590.52], [-5878.03, 1592.16]],
            ),
            Walk(
                Mat::Concrete,
                1.3,
                &[[-5893.66, 1591.37], [-5895.03, 1592.61], [-5893.98, 1609.59]],
            ),
            Walk(
                Mat::Concrete,
                1.3,
                &[[-5895.3, 1589.81], [-5907.08, 1590.52], [-5907.35, 1580.53]],
            ),
        ],
        set: &[
            Fix(Set::Flag(8.6), [-5873.65, 1549.43, 198.5]),
            Fix(Set::Mast(21.0), [-5870.38, 1609.37, 178.5]),
            Fix(Set::Lamp(8.2, 1), [-5894.3, 1551.57, 358.5]),
            Fix(Set::Lamp(8.2, 1), [-5831.89, 1573.95, 178.5]),
            Fix(Set::Lamp(8.2, 1), [-5890.25, 1618.49, 358.5]),
            Fix(Set::Case(1.9, 1.0, 1.4, C(0x3f6a68)), [-5848.57, 1593.99, 268.5]),
            Fix(Set::Case(0.9, 0.8, 0.8, C(0x4a3530)), [-5849.84, 1587.82, 178.5]),
            Fix(Set::Case(0.9, 0.8, 0.8, C(0x4a3530)), [-5849.81, 1588.82, 178.5]),
            Fix(Set::Case(0.9, 0.8, 0.8, C(0x4a3530)), [-5849.78, 1589.82, 178.5]),
            Fix(Set::Case(3.0, 1.3, 1.9, C(0xd6cba6)), [-5901.28, 1594.37, 268.5]),
            Fix(Set::Case(1.8, 1.7, 1.6, C(0x6d8a78)), [-5905.55, 1595.48, 178.5]),
            Fix(Set::Case(1.0, 1.0, 1.0, C(0x8d9290)), [-5859.29, 1589.57, 178.5]),
            Fix(Set::Case(1.0, 1.0, 1.0, C(0x8d9290)), [-5860.89, 1589.61, 178.5]),
            Fix(Set::Case(2.0, 0.8, 1.0, C(0x8d9290)), [-5862.89, 1589.67, 178.5]),
            Fix(Set::Post(0.09, 1.2, C(0x3a3a38)), [-5883.94, 1565.11, 178.5]),
            Fix(Set::Post(0.09, 1.2, C(0x3a3a38)), [-5888.44, 1565.23, 178.5]),
        ],
        homes: &[&HOUSE, &SHED, &SIGN],
        walk: ([-5886.02, 1558.36], [-5874.95, 1580.08], 46.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-11.3),
            at: 8.4,
            half: 1.8,
            high: 3.85,
            door: Roll::Down,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-11.3),
            at: 13.55,
            half: 1.8,
            high: 3.85,
            door: Roll::Up,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-11.3),
            at: 18.7,
            half: 1.8,
            high: 3.85,
            door: Roll::Down,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(13.8),
            at: 8.4,
            half: 1.8,
            high: 3.85,
            door: Roll::Down,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(13.8),
            at: 13.55,
            half: 1.8,
            high: 3.85,
            door: Roll::Up,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(13.8),
            at: 18.7,
            half: 1.8,
            high: 3.85,
            door: Roll::Down,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
    ],
    inner: &[(On::Right(5.362), 6.4), (On::Left(21.738), 6.4)],
    drains: &[
        [8.1, -9.5, 8.4, 12.0],
        [13.4, -9.5, 13.7, 12.0],
        [18.55, -9.5, 18.85, 12.0],
    ],
    bands: &[],
};

station_detail!(Vec2::new(-5875.95, 1580.1));

/// The ground of the lot as it is since the station was built: the squares of the map are older.
static HEIGHTS: [i16; 141 * 121] = heights(include_bytes!("fire-station-3-ground.bin"));

pub static PATCH: Patch = Patch {
    first: IVec2::new(-5930, 1535),
    wide: 141,
    heights: &HEIGHTS,
};
