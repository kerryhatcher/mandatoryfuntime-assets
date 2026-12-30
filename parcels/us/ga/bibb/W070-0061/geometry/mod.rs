//! Fire Station No. 22, 3947 Jeffersonville Road, the Lonzy Edwards Fire Station of 2017: brick with bands of pale stone, two bays under a white gable, and hipped wings, with a drive round a wide lawn.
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
    numbers: &["W070-0061"],
    address: "Fire Station No. 22, 3947 Jeffersonville Road, the Lonzy Edwards Fire Station of 2017",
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
            what: "Brick with bands of stone, two white doors with glass under a white gable, porch, mast, flagpole, lamps, sign wall",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Sizes of doors and windows, and the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All that is inside: nothing is known of it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(6209.8, -4316.4)],
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [6216.0, -4338.0, 166.6],
    floor: 27.62,
    coat: Coat {
        wall: C(0x95503f),
        base: C(0x95503f),
        trim: C(0xefede6),
        shutter: C(0x2a2d30),
        roof: C(0x6f6560),
        door: C(0x7a4a38),
        boards: None,
    },
    parts: &[
        Part::new([-7.6, -13.0, 3.5, 10.9], 4.95, 0.3, Crown::Deep(7.15)),
        Part::new([-16.5, -10.1, -7.6, 9.7], 3.4, 0.4, Crown::Hip(6.6)),
        Part::new([-20.9, -8.3, -16.5, 1.1], 3.4, 0.35, Crown::Hip(5.3)),
        Part::new([3.5, -10.7, 11.8, 5.8], 3.4, 0.4, Crown::Hip(6.2)),
        Part::new([11.8, -7.9, 15.7, 1.8], 3.4, 0.35, Crown::Hip(5.2)),
    ],
    walls: &[
        (
            On::Front(-10.1),
            &[
                hole(Kind::Sash([2, 1]), &[-15.0, -9.0], 0.55, [0.9, 2.6]),
                hole(Kind::Glazed, &[-12.2], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Left(-20.9),
            &[hole(Kind::Sash([2, 1]), &[-5.6, -1.6], 0.55, [0.9, 2.6])],
        ),
        (
            On::Left(-16.5),
            &[
                hole(Kind::Door, &[4.6], 0.5, [0.0, 2.15]),
                hole(Kind::Sash([2, 1]), &[7.6], 0.55, [0.9, 2.6]),
            ],
        ),
        (
            On::Back(9.7),
            &[hole(Kind::Sash([2, 1]), &[-14.8, -10.4], 0.55, [0.9, 2.6])],
        ),
        (
            On::Front(-10.7),
            &[hole(Kind::Sash([2, 1]), &[6.0, 9.4], 0.55, [0.9, 2.6])],
        ),
        (
            On::Right(15.7),
            &[
                hole(Kind::Sash([2, 1]), &[-5.4], 0.55, [0.9, 2.6]),
                hole(Kind::Door, &[-2.0], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Back(5.8),
            &[
                hole(Kind::Sash([2, 1]), &[9.6], 0.55, [0.9, 2.6]),
                hole(Kind::Door, &[5.4], 0.5, [0.0, 2.15]),
            ],
        ),
        (On::Front(-8.3), &[hole(Kind::Sash([2, 1]), &[-18.7], 0.55, [0.9, 2.6])]),
    ],
    porches: &[Porch {
        deck: [-14.0, -11.9, -10.4, -10.1],
        y: [-0.03, 2.6],
        beam: 0.3,
        over: 0.15,
        roof: Crown::Flat(0.1),
        post: Post::Square(0.14),
        posts: &[[-13.75, -11.7], [-10.65, -11.7]],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    skins: &[
        Skin(On::Front(-13.0), [-7.58, -6.55], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-7.58, -6.55], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-7.58, -6.55], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-2.72, -1.45], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-2.72, -1.45], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-2.72, -1.45], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [2.4, 3.48], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [2.4, 3.48], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [2.4, 3.48], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-7.58, -6.55], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-7.58, -6.55], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-7.58, -6.55], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-2.72, -1.45], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-2.72, -1.45], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [-2.72, -1.45], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [2.4, 3.48], [0.9, 1.2], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [2.4, 3.48], [2.1, 2.4], 0.03, C(0xcbb893)),
        Skin(On::Back(10.9), [2.4, 3.48], [3.3, 3.6], 0.03, C(0xcbb893)),
        Skin(On::Front(-13.0), [-7.58, 3.48], [4.2, 4.85], 0.06, C(0xefede6)),
    ],
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [6216.0, -4338.0, 166.6],
    floor: 27.5,
    coat: Coat {
        wall: C(0x95503f),
        boards: None,
        base: C(0x8d8a82),
        trim: C(0xdeddd6),
        shutter: C(0x2a2d30),
        roof: C(0x6f6560),
        door: C(0xd9d8d2),
    },
    parts: &[Part::new([6.5, 14.6, 12.9, 24.6], 2.9, 0.25, Crown::Deep(4.0))],
    walls: &[
        (On::Back(24.6), &[hole(Kind::Garage, &[9.7], 1.4, [0.0, 2.4])]),
        (On::Left(6.5), &[hole(Kind::Door, &[17.0], 0.47, [0.0, 2.15])]),
    ],
    ..Home::EMPTY
};

static SIGN: Home = Home {
    at: [6216.0, -4338.0, 166.6],
    floor: 27.3,
    coat: Coat {
        wall: C(0x95503f),
        boards: None,
        base: C(0x95503f),
        trim: C(0xcbb893),
        shutter: C(0x2a2d30),
        roof: C(0xcbb893),
        door: C(0x6e2c2c),
    },
    lumps: &[
        ([-18.1, -30.2, -17.5, -29.3], -0.6, 1.95, C(0x95503f)),
        ([-18.03, -29.3, -17.57, -26.6], -0.6, 1.6, C(0xcbb893)),
        ([-18.1, -26.6, -17.5, -25.7], -0.6, 1.95, C(0x95503f)),
    ],
    signs: &[
        Plate {
            on: On::Left(-18.03),
            at: [-27.95, 1.2],
            text: "MACON-BIBB COUNTY",
            dot: 0.02,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Left(-18.03),
            at: [-27.95, 0.86],
            text: "FIRE STATION No. 22",
            dot: 0.02,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(-17.57),
            at: [-27.95, 1.0],
            text: "FIRE STATION No. 22",
            dot: 0.02,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
    ],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 22",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [6252.17, -4384.65],
                    [6193.57, -4371.72],
                    [6181.26, -4311.22],
                    [6180.71, -4283.33],
                    [6272.38, -4304.14],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6221.02, -4353.18],
                    [6211.88, -4351.0],
                    [6211.21, -4356.39],
                    [6208.16, -4370.06],
                    [6204.9, -4373.39],
                    [6198.72, -4376.03],
                    [6221.66, -4380.67],
                    [6218.22, -4376.15],
                    [6217.5, -4372.28],
                    [6218.83, -4365.81],
                    [6220.28, -4364.92],
                    [6224.07, -4365.83],
                    [6226.2, -4356.88],
                    [6221.63, -4355.79],
                    [6220.7, -4354.54],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6224.58, -4328.74],
                    [6215.24, -4326.51],
                    [6217.52, -4317.8],
                    [6219.89, -4312.2],
                    [6223.61, -4306.92],
                    [6230.47, -4304.03],
                    [6223.85, -4302.45],
                    [6224.58, -4297.69],
                    [6248.2, -4302.08],
                    [6271.04, -4305.47],
                    [6253.38, -4383.91],
                    [6248.39, -4380.67],
                    [6250.72, -4376.08],
                    [6251.36, -4372.53],
                    [6250.66, -4371.14],
                    [6246.0, -4370.02],
                    [6248.15, -4349.77],
                    [6252.21, -4326.68],
                    [6258.18, -4327.49],
                    [6259.31, -4323.65],
                    [6258.32, -4318.27],
                    [6254.5, -4314.48],
                    [6250.75, -4312.97],
                    [6239.95, -4310.81],
                    [6233.42, -4312.34],
                    [6228.37, -4316.28],
                    [6225.91, -4321.45],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6258.28, -4330.54],
                    [6252.83, -4329.66],
                    [6252.82, -4329.76],
                    [6258.26, -4330.64],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6257.47, -4333.18],
                    [6252.36, -4332.37],
                    [6252.34, -4332.47],
                    [6257.46, -4333.28],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6256.67, -4335.82],
                    [6251.89, -4335.09],
                    [6251.87, -4335.19],
                    [6256.65, -4335.91],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6255.87, -4338.45],
                    [6251.42, -4337.8],
                    [6251.4, -4337.9],
                    [6255.85, -4338.55],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6255.06, -4341.09],
                    [6250.94, -4340.52],
                    [6250.93, -4340.62],
                    [6255.05, -4341.19],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6254.26, -4343.72],
                    [6250.47, -4343.23],
                    [6250.46, -4343.33],
                    [6254.25, -4343.82],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6253.46, -4346.36],
                    [6250.0, -4345.95],
                    [6249.99, -4346.05],
                    [6253.45, -4346.46],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6252.65, -4348.99],
                    [6249.53, -4348.66],
                    [6249.52, -4348.76],
                    [6252.64, -4349.09],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6251.85, -4351.63],
                    [6249.05, -4351.37],
                    [6249.04, -4351.47],
                    [6251.84, -4351.73],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6251.05, -4354.27],
                    [6248.58, -4354.09],
                    [6248.57, -4354.19],
                    [6251.04, -4354.37],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6250.24, -4356.9],
                    [6248.11, -4356.8],
                    [6248.1, -4356.9],
                    [6250.24, -4357.0],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6249.44, -4359.54],
                    [6247.63, -4359.52],
                    [6247.63, -4359.62],
                    [6249.44, -4359.64],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6248.63, -4362.17],
                    [6247.16, -4362.23],
                    [6247.16, -4362.33],
                    [6248.64, -4362.27],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6247.83, -4364.81],
                    [6246.68, -4364.95],
                    [6246.69, -4365.05],
                    [6247.84, -4364.91],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6224.74, -4362.36],
                    [6224.08, -4359.95],
                    [6223.98, -4359.97],
                    [6224.64, -4362.39],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6223.71, -4362.12],
                    [6223.06, -4359.7],
                    [6222.96, -4359.73],
                    [6223.62, -4362.15],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6222.69, -4361.88],
                    [6222.04, -4359.46],
                    [6221.94, -4359.49],
                    [6222.6, -4361.9],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6221.67, -4361.63],
                    [6221.01, -4359.22],
                    [6220.92, -4359.24],
                    [6221.57, -4361.66],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6224.77, -4362.45],
                    [6220.1, -4361.34],
                    [6220.08, -4361.43],
                    [6224.75, -4362.55],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [6225.35, -4360.02],
                    [6220.68, -4358.9],
                    [6220.66, -4359.0],
                    [6225.33, -4360.11],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6218.44, -4313.09],
                    [6215.84, -4323.98],
                    [6213.51, -4323.43],
                    [6216.11, -4312.53],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [6231.12, -4323.72],
                    [6228.59, -4323.11],
                    [6228.04, -4325.45],
                    [6230.57, -4326.05],
                ],
            ),
            Area(
                Mat::Mulch,
                2,
                &[
                    [6227.09, -4353.59],
                    [6221.83, -4352.34],
                    [6221.58, -4355.16],
                    [6226.35, -4356.71],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.6, &[[6252.93, -4326.24], [6244.87, -4369.55]]),
            Walk(Mat::Concrete, 1.4, &[[6250.77, -4332.71], [6224.52, -4328.11]]),
            Walk(Mat::Concrete, 1.5, &[[6246.71, -4355.8], [6222.58, -4351.8]]),
            Walk(Mat::Concrete, 1.4, &[[6228.1, -4353.22], [6226.1, -4364.67]]),
            Walk(Mat::Concrete, 1.3, &[[6236.12, -4332.93], [6233.5, -4341.35]]),
            Walk(
                Mat::Concrete,
                1.4,
                &[
                    [6214.41, -4330.01],
                    [6203.61, -4327.85],
                    [6199.14, -4331.1],
                    [6198.38, -4336.89],
                ],
            ),
            Walk(Mat::Concrete, 1.3, &[[6218.37, -4311.22], [6210.06, -4309.45]]),
        ],
        nets: &[
            Net(1.5, Mat::Metal, &[[6212.49, -4297.48], [6189.85, -4294.15]]),
            Net(
                1.5,
                Mat::Metal,
                &[
                    [6212.49, -4297.48],
                    [6211.55, -4304.04],
                    [6208.16, -4304.47],
                    [6204.64, -4320.08],
                    [6198.61, -4322.96],
                    [6195.42, -4337.21],
                    [6197.73, -4343.93],
                    [6203.19, -4350.37],
                    [6205.3, -4357.04],
                    [6204.26, -4363.99],
                    [6201.99, -4369.2],
                    [6193.46, -4365.32],
                ],
            ),
        ],
        set: &[
            Fix(Set::Flag(8.6), [6227.92, -4365.2, 186.6]),
            Fix(Set::Mast(16.5), [6229.58, -4324.58, 166.6]),
            Fix(Set::Lamp(8.2, 1), [6209.6, -4360.53, 346.6]),
            Fix(Set::Lamp(8.2, 1), [6247.45, -4348.37, 346.6]),
            Fix(Set::Lamp(8.2, 1), [6258.78, -4324.14, 346.6]),
            Fix(Set::Lamp(8.2, 1), [6225.88, -4306.02, 31.6]),
            Fix(Set::Lamp(8.2, 1), [6247.46, -4300.88, 256.6]),
            Fix(Set::Case(1.4, 2.6, 1.7, C(0xb9beb8)), [6206.94, -4325.97, 166.6]),
            Fix(Set::Case(2.0, 1.8, 1.6, C(0x6d8a78)), [6201.6, -4325.94, 166.6]),
            Fix(Set::Case(1.0, 1.0, 1.0, C(0x8d9290)), [6231.1, -4330.7, 166.6]),
            Fix(Set::Case(1.0, 1.0, 1.0, C(0x8d9290)), [6209.94, -4329.77, 166.6]),
            Fix(Set::Table, [6236.54, -4339.81, 256.6]),
        ],
        homes: &[&HOUSE, &SHED, &SIGN],
        walk: ([6214.79, -4360.33], [6218.92, -4338.7], 44.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-13.0),
            at: -4.65,
            half: 1.8,
            high: 3.9,
            door: Roll::Shut,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-13.0),
            at: 0.5,
            half: 1.8,
            high: 3.9,
            door: Roll::Shut,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(10.9),
            at: -4.65,
            half: 1.8,
            high: 3.9,
            door: Roll::Shut,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(10.9),
            at: 0.5,
            half: 1.8,
            high: 3.9,
            door: Roll::Shut,
            ink: C(0xecebe6),
            rows: 6,
            glass: &[3, 4],
            fan: 0.0,
        },
    ],
    inner: &[],
    drains: &[],
    bands: &[],
};

station_detail!(Vec2::new(6216.0, -4338.0));

/// The ground of the lot as it is since the station was built: the squares of the map are older.
static HEIGHTS: [i16; 111 * 91] = heights(include_bytes!("fire-station-22-ground.bin"));

pub static PATCH: Patch = Patch {
    first: IVec2::new(6180, -4365),
    wide: 111,
    heights: &HEIGHTS,
};
