//! Fire Station No. 10, 800 Oglethorpe Street, the headquarters of the fire department: four bays in a row under a high white band, and a low wing of red
//! brick at each side. The left wing stands on lower ground. Behind them is a shed with a pitched roof.
//!
//! Its own frame has `u` to the right along the front of the bays as seen from the drive, and `v` in from there. Places of the grounds are on the
//! map. The notes are in `docs/research/fire-training-center.md` and in `notes/fire-station-10.md` in the research cache. The engine in the
//! open bay is in `world/engine`.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::{self, C};
use crate::{
    city::{
        Mat,
        world::{firehouse::*, home::*, parcel::*, park::*},
    },
    station_detail,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Fire Station No. 10, 800 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Outline of the walls",
            known: Known::Measured,
            from: "OpenStreetMap building, as in data/map (ODbL 1.0), checked against the lidar",
        },
        Evidence {
            what: "Heights of the roofs; the shed and its ridge; the ground",
            known: Known::Measured,
            from: "USGS lidar survey of 2019 to 2020",
        },
        Evidence {
            what: "Drive, car parks, walks, lawns, trees, kerbs, lamp, curved walls by the way in, vents and machines on the roofs",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Four bays with their doors, the fourth open; white bands, red brick, words, flagpole, cooler, shrubs",
            known: Known::Seen,
            from: "maconbibb.us (push-in ceremony, March 2026)",
        },
        Evidence {
            what: "Sizes of the doors, taken from the photo by the measured width of the front",
            known: Known::Seen,
            from: "The same photo",
        },
        Evidence {
            what: "Doors of the wings and of the shed, whose sides no photo shows; heights of the trees, which are younger than the lidar",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The room behind the bays; the rooms of the crew: closed doors are drawn where some way in must be",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-354.0, 1311.6)],
    ..Parcel::EMPTY
};

const BRICK: Ink = C(0x8a4a38);
const WHITE: Ink = C(0xe9e6de);
/// The height of a door of the bays, and where the bands of the bays and of the wings begin.
const DOOR: f32 = 4.12;
const BAY_BAND: f32 = 4.24;
const WING_BAND: f32 = 2.62;
/// The roofs above the floor.
const BAY_ROOF: f32 = 6.4;
const WING_ROOF: f32 = 4.2;

static HOUSE: Home = Home {
    at: [-311.7, 1301.6, -134.6],
    floor: 17.62,
    coat: Coat {
        wall: BRICK,
        base: BRICK,
        trim: C(0xb9b4a8),
        shutter: C(0x2a2d30),
        roof: C(0x55565a),
        door: C(0xb79c74),
        boards: None,
    },
    parts: &[
        Part::new([-22.1, 3.0, -9.5, 13.5], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([-16.8, 13.5, -9.5, 20.4], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([-30.1, 13.5, -16.8, 29.3], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([9.5, 3.2, 21.5, 13.2], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([9.5, 13.2, 16.3, 20.4], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([16.3, 13.2, 30.0, 29.1], WING_ROOF, 0.0, Crown::Flat(0.0)),
        Part::new([-9.5, 0.0, 9.5, 21.8], BAY_ROOF, 0.0, Crown::Flat(0.0)),
    ],
    // Each wing has one slanted corner.
    wedges: &[
        (&[[-22.1, 10.0], [-22.1, 13.5], [-25.4, 13.5]], WING_ROOF, BRICK),
        (&[[21.5, 9.8], [25.0, 13.2], [21.5, 13.2]], WING_ROOF, BRICK),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[hole(Kind::Open, &[-6.825, -2.275, 2.275, 6.825], 1.825, [0.0, DOOR])],
        ),
        (On::Front(3.0), &[hole(Kind::Door, &[-10.4], 0.45, [0.0, 2.1])]),
        (On::Front(13.2), &[hole(Kind::Glazed, &[25.9], 0.5, [0.0, 2.15])]),
        (On::Back(20.4), &[hole(Kind::Door, &[13.0], 0.5, [0.0, 2.1])]),
    ],
    signs: &[Plate {
        on: On::Front(3.2),
        at: [13.3, 1.5],
        text: "FIRE STATION",
        dot: 0.028,
        mat: Mat::Trim,
        board: Plank::None,
    }],
    units: &[
        ([10.4, 13.3], WING_ROOF),
        ([10.7, 17.1], WING_ROOF),
        ([10.4, 19.4], WING_ROOF),
        ([-14.3, 10.3], WING_ROOF),
        ([-17.5, 10.3], WING_ROOF),
    ],
    lumps: &[
        // Vents, and the tall one in the middle of the bays.
        ([2.40, 7.30, 3.00, 7.90], BAY_ROOF, BAY_ROOF + 0.5, C(0xd6d8d6)),
        ([2.40, 14.70, 3.00, 15.30], BAY_ROOF, BAY_ROOF + 0.5, C(0xd6d8d6)),
        ([-7.10, 7.30, -6.50, 7.90], BAY_ROOF, BAY_ROOF + 0.5, C(0xd6d8d6)),
        ([-7.20, 14.60, -6.60, 15.20], BAY_ROOF, BAY_ROOF + 0.5, C(0xd6d8d6)),
        ([22.50, 21.20, 23.10, 21.80], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([17.10, 15.70, 17.70, 16.30], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([12.30, 11.60, 12.90, 12.20], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([17.40, 23.40, 18.00, 24.00], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([18.20, 27.50, 18.80, 28.10], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([-16.60, 11.80, -16.00, 12.40], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([-19.40, 18.00, -18.80, 18.60], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([-21.60, 16.70, -21.00, 17.30], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([-26.40, 21.20, -25.80, 21.80], WING_ROOF, WING_ROOF + 0.5, C(0xd6d8d6)),
        ([-1.55, 11.85, -0.85, 12.55], BAY_ROOF, BAY_ROOF + 1.3, C(0xd6d8d6)),
    ],
    envelope: Some(&Envelope {
        name: "fire_station_10_bay",
        storeys: &[[0.0, 6.2]],
        trim: C(0xb9b4a8),
        rooms: &[Section {
            level: 0,
            plan: [-9.5, 0.0, 9.5, 21.8],
        }],
    }),
    yard: Yard {
        shrubs: &[
            ([-27.0, 12.1], 1.1, 1.1, Mat::RedLeaf),
            ([-29.4, 12.2], 1.0, 1.0, Mat::RedLeaf),
        ],
        coolers: &[[-15.6, 24.1]],
        trees: &[
            [-345.0, 1271.0, 1.4, 3.5],
            [-339.0, 1277.0, 1.9, 4.5],
            [-329.5, 1275.0, 2.1, 5.0],
            [-309.0, 1269.0, 1.4, 3.5],
            [-299.0, 1266.0, 1.3, 3.5],
            [-293.0, 1263.0, 1.7, 4.0],
            [-260.5, 1267.5, 3.4, 7.0],
            [-266.0, 1273.0, 2.4, 5.5],
            [-269.5, 1278.0, 1.8, 4.5],
            [-274.0, 1283.5, 1.8, 4.5],
            [-277.5, 1290.0, 1.7, 4.5],
            [-281.0, 1296.0, 1.6, 4.5],
            [-284.0, 1302.0, 1.6, 4.5],
            [-286.0, 1309.0, 2.2, 5.0],
            [-288.5, 1315.0, 1.8, 4.5],
            [-290.0, 1320.0, 1.9, 4.5],
            [-297.0, 1351.5, 2.0, 4.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

/// The shed behind the right wing. Its white gable looks over the roofs to the drive.
static SHED: Home = Home {
    at: [-311.7, 1301.6, -134.6],
    floor: 17.45,
    coat: Coat {
        wall: C(0xdedcd3),
        base: C(0x9b9890),
        trim: C(0xe6e4dc),
        shutter: C(0x2a2d30),
        roof: C(0x45474c),
        door: C(0xd8d5cb),
        boards: Some(0.2),
    },
    parts: &[Part::new([12.8, 33.3, 29.8, 42.7], 4.4, 0.5, Crown::Deep(7.45))],
    walls: &[(On::Front(33.3), &[hole(Kind::Door, &[14.6], 0.5, [0.0, 2.1])])],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 10",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-379.5, 1267.5],
                    [-357.0, 1267.5],
                    [-330.0, 1267.0],
                    [-300.0, 1258.5],
                    [-284.0, 1253.0],
                    [-258.0, 1259.5],
                    [-251.0, 1262.0],
                    [-252.0, 1267.0],
                    [-265.5, 1293.0],
                    [-275.0, 1318.0],
                    [-281.0, 1345.0],
                    [-282.5, 1357.0],
                    [-300.0, 1363.0],
                    [-327.0, 1363.0],
                    [-343.0, 1358.5],
                    [-354.0, 1358.5],
                    [-364.5, 1346.0],
                    [-380.5, 1329.5],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-318.4, 1294.8],
                    [-317.4, 1293.8],
                    [-281.5, 1259.0],
                    [-282.0, 1253.2],
                    [-256.0, 1259.6],
                    [-259.5, 1262.5],
                    [-305.0, 1308.4],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-379.5, 1275.0],
                    [-372.5, 1275.0],
                    [-372.5, 1267.0],
                    [-365.0, 1267.0],
                    [-365.0, 1275.5],
                    [-357.5, 1275.5],
                    [-357.5, 1293.5],
                    [-365.0, 1293.5],
                    [-365.0, 1309.0],
                    [-364.0, 1310.5],
                    [-356.5, 1303.0],
                    [-349.5, 1310.0],
                    [-343.9, 1310.4],
                    [-337.7, 1304.3],
                    [-333.89, 1310.14],
                    [-320.55, 1323.67],
                    [-319.55, 1322.69],
                    [-314.4, 1327.9],
                    [-320.7, 1334.2],
                    [-311.4, 1343.6],
                    [-300.2, 1332.5],
                    [-303.5, 1329.2],
                    [-303.3, 1324.3],
                    [-298.3, 1319.4],
                    [-296.0, 1317.5],
                    [-284.5, 1327.0],
                    [-289.0, 1340.0],
                    [-290.5, 1349.5],
                    [-300.0, 1348.5],
                    [-301.0, 1351.5],
                    [-299.0, 1355.0],
                    [-288.0, 1357.5],
                    [-281.5, 1357.0],
                    [-281.5, 1364.5],
                    [-297.0, 1364.5],
                    [-313.0, 1364.0],
                    [-327.0, 1362.0],
                    [-336.0, 1357.5],
                    [-342.5, 1352.0],
                    [-347.0, 1351.5],
                    [-354.0, 1357.0],
                    [-364.0, 1345.5],
                    [-380.0, 1329.0],
                    [-374.0, 1327.0],
                    [-373.3, 1315.5],
                    [-379.5, 1315.5],
                ],
            ),
            // Lawns with concrete round them: before the left wing's car park, and behind the shed.
            Area(
                Mat::Lawn,
                4,
                &[
                    [-333.5, 1336.5],
                    [-330.5, 1334.6],
                    [-321.6, 1335.2],
                    [-325.5, 1340.5],
                    [-319.5, 1355.0],
                    [-326.0, 1353.0],
                    [-331.5, 1348.5],
                    [-334.5, 1342.0],
                ],
            ),
            Area(
                Mat::Lawn,
                4,
                &[
                    [-364.0, 1310.5],
                    [-351.0, 1323.2],
                    [-343.8, 1316.4],
                    [-342.5, 1318.0],
                    [-347.0, 1323.5],
                    [-352.0, 1325.5],
                    [-357.5, 1323.0],
                    [-364.5, 1314.0],
                ],
            ),
            Area(
                Mat::Mulch,
                4,
                &[
                    [-303.4, 1328.6],
                    [-301.6, 1329.4],
                    [-299.0, 1332.0],
                    [-300.2, 1332.4],
                    [-303.4, 1329.2],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1275.4], [-373.2, 1275.4], [-373.2, 1275.5], [-379.3, 1275.5]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1278.15],
                    [-373.2, 1278.15],
                    [-373.2, 1278.25],
                    [-379.3, 1278.25],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1280.9], [-373.2, 1280.9], [-373.2, 1281.0], [-379.3, 1281.0]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1283.65],
                    [-373.2, 1283.65],
                    [-373.2, 1283.75],
                    [-379.3, 1283.75],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1286.4], [-373.2, 1286.4], [-373.2, 1286.5], [-379.3, 1286.5]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1289.15],
                    [-373.2, 1289.15],
                    [-373.2, 1289.25],
                    [-379.3, 1289.25],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1291.9], [-373.2, 1291.9], [-373.2, 1292.0], [-379.3, 1292.0]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1294.65],
                    [-373.2, 1294.65],
                    [-373.2, 1294.75],
                    [-379.3, 1294.75],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1297.4], [-373.2, 1297.4], [-373.2, 1297.5], [-379.3, 1297.5]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1300.15],
                    [-373.2, 1300.15],
                    [-373.2, 1300.25],
                    [-379.3, 1300.25],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1302.9], [-373.2, 1302.9], [-373.2, 1303.0], [-379.3, 1303.0]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1305.65],
                    [-373.2, 1305.65],
                    [-373.2, 1305.75],
                    [-379.3, 1305.75],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1308.4], [-373.2, 1308.4], [-373.2, 1308.5], [-379.3, 1308.5]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-379.3, 1311.15],
                    [-373.2, 1311.15],
                    [-373.2, 1311.25],
                    [-379.3, 1311.25],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-379.3, 1313.9], [-373.2, 1313.9], [-373.2, 1314.0], [-379.3, 1314.0]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-364.4, 1276.0], [-357.9, 1276.0], [-357.9, 1276.1], [-364.4, 1276.1]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-364.4, 1278.75],
                    [-357.9, 1278.75],
                    [-357.9, 1278.85],
                    [-364.4, 1278.85],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-364.4, 1281.5], [-357.9, 1281.5], [-357.9, 1281.6], [-364.4, 1281.6]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-364.4, 1284.25],
                    [-357.9, 1284.25],
                    [-357.9, 1284.35],
                    [-364.4, 1284.35],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-364.4, 1287.0], [-357.9, 1287.0], [-357.9, 1287.1], [-364.4, 1287.1]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-364.4, 1289.75],
                    [-357.9, 1289.75],
                    [-357.9, 1289.85],
                    [-364.4, 1289.85],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-364.4, 1292.5], [-357.9, 1292.5], [-357.9, 1292.6], [-364.4, 1292.6]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-285.2, 1328.6], [-290.0, 1327.5], [-290.0, 1327.6], [-285.2, 1328.7]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-286.1, 1331.4], [-290.9, 1330.3], [-290.9, 1330.4], [-286.1, 1331.5]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-287.0, 1334.2], [-291.8, 1333.1], [-291.8, 1333.2], [-287.0, 1334.3]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-287.9, 1337.0], [-292.7, 1335.9], [-292.7, 1336.0], [-287.9, 1337.1]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-288.8, 1339.8], [-293.6, 1338.7], [-293.6, 1338.8], [-288.8, 1339.9]],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[[-289.7, 1342.6], [-294.5, 1341.5], [-294.5, 1341.6], [-289.7, 1342.7]],
            ),
        ],
        walks: &[
            Walk(
                Mat::Concrete,
                1.4,
                &[[-357.4, 1286.0], [-324.5, 1286.0], [-317.2, 1293.2]],
            ),
            Walk(Mat::Concrete, 1.4, &[[-344.0, 1286.8], [-337.9, 1292.5]]),
            Walk(Mat::Concrete, 1.0, &[[-357.3, 1293.6], [-355.8, 1301.8]]),
        ],
        lows: &[
            // Curved walls of brick at both sides of the way in from the street.
            Low(
                0.35,
                0.9,
                Mat::RedBrick,
                &[[-287.2, 1356.9], [-286.4, 1355.1], [-284.8, 1353.9], [-282.9, 1353.4]],
            ),
            Low(
                0.35,
                0.9,
                Mat::RedBrick,
                &[[-287.6, 1365.6], [-286.8, 1367.2], [-285.4, 1368.4], [-284.0, 1369.0]],
            ),
        ],
        kerbs: &[
            &[[-305.0, 1308.4], [-259.5, 1262.5], [-256.0, 1259.6]],
            &[[-357.5, 1275.5], [-357.5, 1293.5], [-365.0, 1293.5], [-365.0, 1309.0]],
            &[[-296.0, 1317.5], [-284.5, 1327.0], [-289.0, 1340.0], [-290.5, 1349.5]],
            &[
                [-297.0, 1364.5],
                [-313.0, 1364.0],
                [-327.0, 1362.0],
                [-336.0, 1357.5],
                [-342.5, 1352.0],
            ],
        ],
        set: &[
            Fix(Set::Flag(8.8), [-316.5, 1290.5, 45.0]),
            Fix(Set::Lamp(6.5, 1), [-327.8, 1343.4, 0.0]),
            Fix(Set::Case(1.5, 1.1, 1.0, C(0xb9bbb4)), [-298.0, 1317.6, 45.4]),
        ],
        homes: &[&HOUSE, &SHED],
        walk: ([-296.0, 1285.0], [-322.0, 1306.0], 48.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        bay(-6.825, Roll::Down),
        bay(-2.275, Roll::Down),
        bay(2.275, Roll::Down),
        bay(6.825, Roll::Up),
    ],
    inner: &[(On::Right(-9.338), 14.0), (On::Left(9.338), 16.0)],
    drains: &[
        [-7.0, 2.0, -6.65, 19.5],
        [-2.45, 2.0, -2.1, 19.5],
        [2.1, 2.0, 2.45, 19.5],
        [6.65, 2.0, 7.0, 19.5],
    ],
    bands: &[
        Band {
            line: &[
                [-9.5, 20.4],
                [-16.8, 20.4],
                [-16.8, 29.3],
                [-30.1, 29.3],
                [-30.1, 13.5],
                [-25.4, 13.5],
                [-22.1, 10.0],
                [-22.1, 3.0],
                [-9.5, 3.0],
            ],
            y: [WING_BAND, WING_ROOF + 0.15],
            ink: WHITE,
        },
        Band {
            line: &[
                [9.5, 3.2],
                [21.5, 3.2],
                [21.5, 9.8],
                [25.0, 13.2],
                [30.0, 13.2],
                [30.0, 29.1],
                [16.3, 29.1],
                [16.3, 20.4],
                [9.5, 20.4],
            ],
            y: [WING_BAND, WING_ROOF + 0.15],
            ink: WHITE,
        },
        Band {
            line: &[[-9.5, 0.0], [9.5, 0.0], [9.5, 21.8], [-9.5, 21.8], [-9.5, 0.0]],
            y: [BAY_BAND, BAY_ROOF + 0.15],
            ink: WHITE,
        },
    ],
};

/// Each door has seven rows, with glass in the three in the middle.
const fn bay(at: f32, door: Roll) -> Bay {
    Bay {
        on: On::Front(0.0),
        at,
        half: 1.825,
        high: DOOR,
        door,
        ink: C(0xd3d5d4),
        rows: 7,
        glass: &[2, 3, 4],
        fan: 0.0,
    }
}

station_detail!(Vec2::new(-317.4, 1307.2));
