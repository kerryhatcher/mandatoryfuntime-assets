//! Fire Station No. 20, 2302 Weaver Road: red brick under green roofs, with a white gable over two bays that go right through, and a drive round the back.
//!
//! Its own frame has `u` to the right along the front as seen from the street, and `v` in from the street. Places of the grounds are on the
//! map. The notes are in `notes/fire-stations.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{firehouse::*, home::*, parcel::*, park::*},
    },
    station_detail,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["V084-0007"],
    address: "Fire Station No. 20, 2302 Weaver Road",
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
            what: "Red brick, white gable over the bays that are open right through, green roofs, brick sign, flagpole",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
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
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [6725.0, -2219.0, -103.5],
    floor: 18.85,
    coat: Coat {
        wall: C(0x93493c),
        base: C(0x93493c),
        trim: C(0xefede6),
        shutter: C(0x35483f),
        roof: C(0x5c6b64),
        door: C(0xf0eee8),
        boards: None,
    },
    parts: &[
        Part::new([-6.8, -10.1, 5.0, 7.6], 4.85, 0.3, Crown::Deep(6.95)),
        Part::new([-17.9, -5.0, -6.8, 6.9], 2.65, 0.35, Crown::Wide(5.0)),
        Part::new([5.0, -9.6, 15.2, 2.1], 2.65, 0.35, Crown::Wide(5.0)),
        Part::new([5.0, 2.1, 9.9, 5.7], 2.6, 0.3, Crown::Shed(On::Front(0.0), 4.1)),
    ],
    walls: &[
        (On::Front(-10.1), &[hole(Kind::Open, &[-3.45, 1.65], 2.0, [0.0, 3.9])]),
        (On::Back(7.6), &[hole(Kind::Open, &[-3.45, 1.65], 2.0, [0.0, 3.9])]),
        (
            On::Front(-5.0),
            &[hole(Kind::Sash([3, 2]), &[-15.6, -12.4, -9.2], 0.5, [0.8, 2.3])],
        ),
        (
            On::Back(6.9),
            &[hole(Kind::Sash([3, 2]), &[-15.6, -12.4, -9.2], 0.5, [0.8, 2.3])],
        ),
        (
            On::Front(-9.6),
            &[
                hole(Kind::Sash([3, 2]), &[10.4, 13.2], 0.5, [0.8, 2.3]),
                hole(Kind::Glazed, &[7.6], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Right(15.2),
            &[
                hole(Kind::Sash([3, 2]), &[-6.6, -1.0], 0.5, [0.8, 2.3]),
                hole(Kind::Louvre, &[-3.75], 0.4, [3.2, 3.9]),
            ],
        ),
        (On::Back(2.1), &[hole(Kind::Sash([3, 2]), &[12.4], 0.5, [0.8, 2.3])]),
        (On::Back(5.7), &[hole(Kind::Door, &[7.6], 0.5, [0.0, 2.15])]),
        (
            On::Left(-17.9),
            &[
                hole(Kind::Sash([3, 2]), &[-2.0, 4.0], 0.5, [0.8, 2.3]),
                hole(Kind::Louvre, &[0.95], 0.4, [3.2, 3.9]),
            ],
        ),
    ],
    skins: &[
        Skin(On::Front(-10.1), [-6.78, 4.98], [4.15, 4.75], 0.05, C(0xefede6)),
        Skin(On::Back(7.6), [-6.78, 4.98], [4.15, 4.75], 0.05, C(0xefede6)),
    ],
    signs: &[Plate {
        on: On::Front(-10.1),
        at: [-0.9, 4.45],
        text: "MACON-BIBB COUNTY FIRE DEPARTMENT",
        dot: 0.03,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    envelope: Some(&Envelope {
        name: "fire_station_20_bay",
        storeys: &[[0.0, 4.55]],
        trim: C(0xefede6),
        rooms: &[Section {
            level: 0,
            plan: [-6.8, -10.1, 5.0, 7.6],
        }],
    }),
    yard: Yard {
        hedges: &[
            (&[[16.1, -8.6], [16.1, 0.8]], 0.9, 0.9),
            (&[[-17.2, 7.7], [-7.6, 7.7]], 0.9, 1.0),
        ],
        shrubs: &[
            ([5.0, -14.8], 1.0, 1.2, Mat::DarkLeaf),
            ([6.2, -14.2], 0.9, 1.1, Mat::DarkLeaf),
            ([-18.6, -6.6], 1.1, 1.4, Mat::DarkLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [6725.0, -2219.0, -103.5],
    floor: 19.05,
    coat: Coat {
        wall: C(0x93493c),
        boards: None,
        base: C(0x8d8a82),
        trim: C(0xdeddd6),
        shutter: C(0x2a2d30),
        roof: C(0x5c6b64),
        door: C(0xd9d8d2),
    },
    parts: &[Part::new([-17.8, 21.9, -9.3, 26.4], 2.6, 0.25, Crown::Wide(3.95))],
    walls: &[(On::Right(-9.3), &[hole(Kind::Garage, &[24.15], 1.5, [0.0, 2.4])])],
    ..Home::EMPTY
};

static SIGN: Home = Home {
    at: [6725.0, -2219.0, -103.5],
    floor: 18.0,
    coat: Coat {
        wall: C(0x93493c),
        boards: None,
        base: C(0x93493c),
        trim: C(0xefede6),
        shutter: C(0x2a2d30),
        roof: C(0xcbb893),
        door: C(0x6e2c2c),
    },
    lumps: &[
        ([11.95, -36.2, 12.45, -35.6], -0.6, 1.8, C(0x93493c)),
        ([12.0, -35.6, 12.4, -32.6], -0.6, 1.5, C(0x93493c)),
        ([11.95, -32.6, 12.45, -32.0], -0.6, 1.8, C(0x93493c)),
    ],
    signs: &[
        Plate {
            on: On::Left(12.0),
            at: [-34.1, 1.2],
            text: "No 20",
            dot: 0.022,
            mat: Mat::WhitePaint,
            board: Plank::None,
        },
        Plate {
            on: On::Left(12.0),
            at: [-34.1, 0.88],
            text: "MACON-BIBB COUNTY",
            dot: 0.022,
            mat: Mat::WhitePaint,
            board: Plank::None,
        },
        Plate {
            on: On::Left(12.0),
            at: [-34.1, 0.58],
            text: "FIRE DEPARTMENT",
            dot: 0.022,
            mat: Mat::WhitePaint,
            board: Plank::None,
        },
    ],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 20",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [6768.33, -2184.15],
                    [6749.23, -2268.01],
                    [6697.46, -2256.61],
                    [6685.48, -2256.82],
                    [6705.42, -2169.46],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6736.64, -2215.93],
                    [6734.51, -2224.78],
                    [6737.04, -2225.39],
                    [6739.72, -2226.24],
                    [6740.95, -2227.97],
                    [6740.37, -2231.23],
                    [6744.67, -2232.16],
                    [6745.33, -2229.43],
                    [6747.15, -2227.82],
                    [6749.65, -2227.69],
                    [6758.21, -2229.75],
                    [6760.31, -2221.0],
                    [6748.77, -2218.54],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6718.71, -2212.66],
                    [6716.49, -2221.89],
                    [6711.15, -2221.02],
                    [6707.27, -2221.74],
                    [6703.41, -2224.1],
                    [6700.9, -2228.13],
                    [6700.92, -2232.76],
                    [6703.33, -2236.42],
                    [6706.92, -2238.62],
                    [6719.65, -2241.27],
                    [6753.66, -2248.71],
                    [6752.16, -2254.93],
                    [6744.53, -2253.31],
                    [6742.41, -2254.44],
                    [6741.24, -2259.3],
                    [6708.72, -2252.53],
                    [6709.89, -2247.66],
                    [6707.25, -2245.8],
                    [6700.54, -2243.77],
                    [6695.36, -2239.65],
                    [6692.73, -2233.47],
                    [6692.91, -2226.72],
                    [6695.09, -2221.07],
                    [6698.15, -2216.87],
                    [6701.29, -2205.08],
                    [6706.06, -2206.23],
                    [6708.57, -2210.33],
                    [6712.66, -2212.13],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6712.65, -2247.1],
                    [6711.54, -2252.59],
                    [6711.64, -2252.61],
                    [6712.75, -2247.11],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6715.32, -2247.74],
                    [6714.21, -2253.23],
                    [6714.31, -2253.25],
                    [6715.42, -2247.76],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6718.0, -2248.38],
                    [6716.89, -2253.87],
                    [6716.98, -2253.89],
                    [6718.1, -2248.4],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6720.67, -2249.02],
                    [6719.56, -2254.51],
                    [6719.66, -2254.53],
                    [6720.77, -2249.04],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6723.35, -2249.66],
                    [6722.23, -2255.15],
                    [6722.33, -2255.17],
                    [6723.44, -2249.68],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6726.02, -2250.3],
                    [6724.91, -2255.8],
                    [6725.01, -2255.82],
                    [6726.12, -2250.32],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6728.69, -2250.95],
                    [6727.58, -2256.44],
                    [6727.68, -2256.46],
                    [6728.79, -2250.97],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6731.37, -2251.59],
                    [6730.26, -2257.08],
                    [6730.35, -2257.1],
                    [6731.47, -2251.61],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6734.04, -2252.23],
                    [6732.93, -2257.72],
                    [6733.03, -2257.74],
                    [6734.14, -2252.25],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6736.72, -2252.87],
                    [6735.6, -2258.36],
                    [6735.7, -2258.38],
                    [6736.81, -2252.89],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [6739.39, -2253.51],
                    [6738.28, -2259.01],
                    [6738.38, -2259.03],
                    [6739.49, -2253.53],
                ],
            ),
            Area(
                Mat::Mulch,
                2,
                &[
                    [6737.19, -2225.63],
                    [6736.35, -2229.13],
                    [6740.43, -2230.11],
                    [6740.95, -2227.97],
                    [6739.72, -2226.24],
                ],
            ),
            Area(
                Mat::Mulch,
                2,
                &[
                    [6753.69, -2236.58],
                    [6752.09, -2237.23],
                    [6752.5, -2238.97],
                    [6754.79, -2240.55],
                    [6756.88, -2240.43],
                    [6757.88, -2238.82],
                    [6756.61, -2237.28],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.4, &[[6736.34, -2225.32], [6732.24, -2243.67]]),
            Walk(Mat::Concrete, 1.2, &[[6732.66, -2229.07], [6740.73, -2230.59]]),
            Walk(Mat::Concrete, 1.3, &[[6717.61, -2222.37], [6713.65, -2239.72]]),
        ],
        set: &[
            Fix(Set::Flag(7.6), [6739.3, -2227.99, 276.5]),
            Fix(
                Set::Shelter(4.0, 2.2, 2.35, 3.05, C(0x5f7168)),
                [6715.31, -2227.68, 256.5],
            ),
            Fix(Set::Case(1.6, 1.0, 1.3, C(0xc9a85c)), [6710.69, -2224.62, 256.5]),
            Fix(Set::Case(3.6, 2.6, 2.3, C(0xdcdcd6)), [6694.44, -2247.76, 256.5]),
            Fix(Set::Case(1.4, 1.4, 1.0, C(0x3a3a3a)), [6697.39, -2244.05, 256.5]),
            Fix(Set::Case(1.8, 1.8, 0.5, C(0xcfc8ba)), [6747.24, -2257.45, 301.5]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [6737.57, -2214.61, 256.5]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [6735.21, -2226.18, 256.5]),
        ],
        homes: &[&HOUSE, &SHED, &SIGN],
        walk: ([6746.63, -2223.16], [6725.54, -2225.3], 42.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-10.1),
            at: -3.45,
            half: 2.0,
            high: 3.9,
            door: Roll::Up,
            ink: C(0xeceae3),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-10.1),
            at: 1.65,
            half: 2.0,
            high: 3.9,
            door: Roll::Up,
            ink: C(0xeceae3),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(7.6),
            at: -3.45,
            half: 2.0,
            high: 3.9,
            door: Roll::Up,
            ink: C(0xeceae3),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(7.6),
            at: 1.65,
            half: 2.0,
            high: 3.9,
            door: Roll::Up,
            ink: C(0xeceae3),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
    ],
    inner: &[(On::Right(-6.638), 1.2), (On::Left(4.838), -4.0)],
    drains: &[[-3.6, -8.4, -3.3, 6.0], [1.5, -8.4, 1.8, 6.0]],
    bands: &[],
};

station_detail!(Vec2::new(6725.0, -2219.0));
