//! The Sheriff's office for District 2 and the crime lab, 2654 Houston Avenue: a long low building of white panels with a beige band, which was a shop.
//!
//! Its own frame has `u` to the right along the front as seen from the street, and `v` in from the street. Places of the grounds are on the
//! map. The notes are in `notes/sheriff-and-police.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{home::*, parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Bibb County Sheriff's Office, District 2, 2654 Houston Avenue",
    evidence: &[
        Evidence {
            what: "Outline, roofs and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Paving, lines, kerbs and machines on the roofs",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Front: white panels, beige band and arch, windows with small panes, two entrances, signs",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Doors at the back and the side",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All that is inside: nothing was looked for, as it is an office of the Sheriff",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [371.0, 3292.0, 78.1],
    floor: 36.3,
    coat: Coat {
        wall: C(0xdedbd2),
        base: C(0xcfcbc0),
        trim: C(0xcab391),
        shutter: C(0x2a2d30),
        roof: C(0x9b9b98),
        door: C(0x9a8c6c),
        boards: None,
    },
    parts: &[
        Part::new([-8.8, -19.9, 7.5, 19.9], 5.45, 0.0, Crown::Flat(0.1)),
        Part::new([7.5, -17.0, 15.8, 8.7], 5.45, 0.0, Crown::Flat(0.1)),
        Part::new([7.5, 8.7, 13.8, 19.9], 5.45, 0.0, Crown::Flat(0.1)),
        Part::new([-16.2, -19.9, -8.8, 19.9], 4.65, 0.0, Crown::Flat(0.35)),
        Part::new([-16.25, -20.3, 7.5, -19.9], 6.35, 0.0, Crown::Flat(0.0)),
        Part::new([7.5, -20.3, 15.85, -17.0], 6.35, 0.0, Crown::Flat(0.0)).on(3.1),
        Part::new([13.3, -20.3, 15.84, -17.0], 3.12, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(-20.3),
            &[
                hole(Kind::Glazed, &[-11.55], 0.5, [0.0, 2.3]),
                hole(Kind::Glazed, &[-10.5], 0.5, [0.0, 2.3]),
                hole(Kind::Fixed([4, 5]), &[-14.6], 1.15, [0.62, 3.05]),
                hole(Kind::Fixed([4, 5]), &[-7.9], 1.2, [0.62, 3.05]),
            ],
        ),
        (
            On::Front(-17.0),
            &[
                hole(Kind::Glazed, &[9.4], 0.5, [0.0, 2.3]),
                hole(Kind::Glazed, &[10.45], 0.5, [0.0, 2.3]),
            ],
        ),
        (
            On::Back(19.9),
            &[
                hole(Kind::Door, &[-12.5], 0.5, [0.0, 2.15]),
                hole(Kind::Garage, &[0.0], 1.6, [0.0, 3.0]),
                hole(Kind::Door, &[8.5], 0.5, [0.0, 2.15]),
            ],
        ),
        (On::Right(15.8), &[hole(Kind::Door, &[4.0], 0.5, [0.0, 2.15])]),
    ],
    skins: &[
        Skin(On::Front(-20.3), [-16.2, -13.35], [3.12, 3.72], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-8.7, 7.48], [3.12, 3.72], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [7.52, 15.8], [3.12, 3.72], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-13.38, -13.28], [3.12, 3.60], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-13.28, -13.18], [3.12, 3.95], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-13.18, -13.08], [3.12, 4.17], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-13.08, -12.98], [3.12, 4.35], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.98, -12.88], [3.12, 4.50], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.88, -12.78], [3.12, 4.63], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.78, -12.68], [3.54, 4.74], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.68, -12.58], [3.83, 4.84], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.58, -12.48], [4.02, 4.93], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.48, -12.38], [4.17, 5.01], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.38, -12.28], [4.29, 5.08], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.28, -12.18], [4.39, 5.14], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.18, -12.08], [4.48, 5.20], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-12.08, -11.98], [4.56, 5.25], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.98, -11.88], [4.62, 5.29], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.88, -11.78], [4.68, 5.33], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.78, -11.68], [4.72, 5.36], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.68, -11.58], [4.76, 5.39], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.58, -11.48], [4.80, 5.42], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.48, -11.38], [4.82, 5.44], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.38, -11.28], [4.84, 5.45], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.28, -11.18], [4.86, 5.46], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.18, -11.08], [4.87, 5.47], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.08, -10.98], [4.87, 5.47], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.98, -10.88], [4.87, 5.47], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.88, -10.78], [4.86, 5.46], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.78, -10.68], [4.84, 5.45], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.68, -10.58], [4.82, 5.44], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.58, -10.48], [4.80, 5.42], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.48, -10.38], [4.76, 5.39], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.38, -10.28], [4.72, 5.36], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.28, -10.18], [4.68, 5.33], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.18, -10.08], [4.62, 5.29], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-10.08, -9.98], [4.56, 5.25], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.98, -9.88], [4.48, 5.20], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.88, -9.78], [4.39, 5.14], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.78, -9.68], [4.29, 5.08], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.68, -9.58], [4.17, 5.01], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.58, -9.48], [4.02, 4.93], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.48, -9.38], [3.83, 4.84], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.38, -9.28], [3.54, 4.74], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.28, -9.18], [3.12, 4.63], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.18, -9.08], [3.12, 4.50], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-9.08, -8.98], [3.12, 4.35], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-8.98, -8.88], [3.12, 4.17], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-8.88, -8.78], [3.12, 3.95], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-8.78, -8.68], [3.12, 3.60], 0.05, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.45, -10.61], [4.92, 6.22], 0.08, C(0xcab391)),
        Skin(On::Front(-20.3), [-11.83, -10.23], [3.2, 4.65], 0.03, C(0xf0eee6)),
        Skin(On::Front(-20.3), [9.0, 10.5], [3.85, 5.05], 0.03, C(0xf0eee6)),
    ],
    signs: &[
        Plate {
            on: On::Front(-20.3),
            at: [-11.03, 4.4],
            text: "SHERIFF",
            dot: 0.022,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [-11.03, 4.2],
            text: "BIBB COUNTY",
            dot: 0.014,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [-11.03, 3.55],
            text: "CRIME LAB",
            dot: 0.015,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [-11.03, 3.88],
            text: "*",
            dot: 0.06,
            mat: Mat::Gold,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [9.75, 4.83],
            text: "SHERIFF",
            dot: 0.022,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [9.75, 4.63],
            text: "BIBB COUNTY",
            dot: 0.014,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [9.75, 3.98],
            text: "DISTRICT 2",
            dot: 0.015,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-20.3),
            at: [9.75, 4.31],
            text: "*",
            dot: 0.06,
            mat: Mat::Gold,
            board: Plank::None,
        },
    ],
    units: &[
        ([-12.6, 14.2], 4.7),
        ([-13.4, -6.2], 4.7),
        ([3.4, -1.8], 5.5),
        ([9.0, 6.6], 5.5),
        ([9.4, -11.3], 5.5),
    ],
    ..Home::EMPTY
};

static PARK: Park = Park {
    name: "sheriff district 2",
    areas: &[
        Area(
            Mat::Concrete,
            3,
            &[
                [344.53, 3280.82],
                [353.68, 3324.26],
                [356.91, 3323.58],
                [347.75, 3280.14],
            ],
        ),
        Area(
            Mat::Concrete,
            2,
            &[
                [343.39, 3267.67],
                [346.09, 3280.49],
                [395.02, 3270.18],
                [392.32, 3257.36],
            ],
        ),
        Area(
            Mat::Asphalt,
            2,
            &[
                [354.46, 3311.94],
                [357.32, 3325.54],
                [395.78, 3317.44],
                [392.91, 3303.84],
            ],
        ),
        Area(
            Mat::Concrete,
            2,
            &[
                [387.29, 3271.81],
                [393.76, 3302.53],
                [404.43, 3300.29],
                [397.95, 3269.56],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[[355.51, 3312.82], [357.98, 3316.8], [357.9, 3316.85], [355.42, 3312.88]],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [358.44, 3312.21],
                [360.92, 3316.18],
                [360.83, 3316.23],
                [358.36, 3312.26],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [361.38, 3311.59],
                [363.85, 3315.56],
                [363.77, 3315.62],
                [361.29, 3311.64],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[[364.31, 3310.97], [366.79, 3314.94], [366.7, 3315.0], [364.23, 3311.02]],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [367.25, 3310.35],
                [369.72, 3314.33],
                [369.64, 3314.38],
                [367.17, 3310.4],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [370.19, 3309.73],
                [372.66, 3313.71],
                [372.57, 3313.76],
                [370.1, 3309.78],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [373.12, 3309.11],
                [375.59, 3313.09],
                [375.51, 3313.14],
                [373.04, 3309.17],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [376.06, 3308.49],
                [378.53, 3312.47],
                [378.44, 3312.52],
                [375.97, 3308.55],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [378.99, 3307.88],
                [381.47, 3311.85],
                [381.38, 3311.9],
                [378.91, 3307.93],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [381.93, 3307.26],
                [384.4, 3311.23],
                [384.32, 3311.29],
                [381.84, 3307.31],
            ],
        ),
    ],
    set: &[
        Fix(Set::Post(0.04, 2.4, C(0x5c5f5a)), [349.96, 3301.75, 78.1]),
        Fix(Set::Case(1.0, 0.6, 1.0, C(0x8c9088)), [389.94, 3280.04, 78.1]),
    ],
    homes: &[&HOUSE],
    walk: ([343.29, 3286.6], [347.6, 3285.69], 40.0),
    ..Park::EMPTY
};

park_detail!(Vec2::new(371.0, 3292.0), false);
