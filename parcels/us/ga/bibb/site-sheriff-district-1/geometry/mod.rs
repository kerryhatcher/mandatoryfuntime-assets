//! The Sheriff's office for District 1, 662 Shurling Drive: a shop in the last row of the Northeast Plaza, behind wine-red glass under a green metal roof.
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
    address: "Bibb County Sheriff's Office, District 1, 662 Shurling Drive",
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
            what: "Front of District 1 and of the shop beside it: posts, wood panels, glass, signs, green roof",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Front of the taller unit to the right",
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
    at: [-87.0, -3098.0, -34.8],
    floor: 20.2,
    coat: Coat {
        wall: C(0xb9a78c),
        base: C(0x8d8a82),
        trim: C(0xcfc4ae),
        shutter: C(0x2a2d30),
        roof: C(0xa8a49a),
        door: C(0xd8d8d2),
        boards: None,
    },
    parts: &[
        Part::new([-21.2, -16.1, -2.75, 8.2], 4.55, 0.0, Crown::Flat(0.0)),
        Part::new([-21.2, -19.3, -2.75, -16.1], 4.6, 0.0, Crown::Flat(0.0)).on(2.85),
        Part::new([-2.75, -16.1, 15.4, 33.0], 5.35, 0.0, Crown::Flat(0.05)),
        Part::new([-2.75, -19.3, 15.4, -16.1], 5.35, 0.0, Crown::Flat(0.05)).on(2.9),
        Part::new([-20.6, -19.2, -19.9, -18.5], 2.86, 0.0, Crown::Bare).ink(C(0x6d4436)),
        Part::new([14.6, -19.2, 15.3, -18.5], 2.91, 0.0, Crown::Bare).ink(C(0x6d4436)),
    ],
    walls: &[
        (
            On::Front(-16.1),
            &[
                hole(Kind::Glazed, &[-13.1], 0.48, [0.0, 2.15]),
                hole(Kind::Glazed, &[-5.0], 0.48, [0.0, 2.15]),
                hole(Kind::Fixed([1, 1]), &[-15.2, -14.2, -12.1], 0.4, [0.55, 2.7]),
                hole(Kind::Fixed([1, 1]), &[-19.2, -8.95], 0.35, [0.55, 2.7]),
                hole(Kind::Fixed([1, 1]), &[-7.6, -6.4, -3.7], 0.45, [0.55, 2.7]),
                hole(Kind::Fixed([2, 1]), &[1.6, 4.4, 10.0, 12.8], 1.0, [0.55, 2.7]),
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
            ],
        ),
        (On::Back(8.2), &[hole(Kind::Door, &[-12.0], 0.48, [0.0, 2.15])]),
        (On::Back(33.0), &[hole(Kind::Door, &[4.0], 0.48, [0.0, 2.15])]),
    ],
    porches: &[Porch {
        deck: [-21.2, -19.3, 15.4, -16.1],
        y: [0.0, 2.85],
        beam: 0.02,
        over: 0.0,
        roof: Crown::Bare,
        post: Post::Square(0.06),
        posts: &[[-14.3, -19.1], [-8.7, -19.1], [-3.0, -19.1], [3.2, -19.1], [9.0, -19.1]],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    skins: &[
        Skin(On::Front(-16.1), [-18.7, -16.6], [0.02, 2.8], 0.03, C(0xb79a6d)),
        Skin(On::Front(-16.1), [-11.6, -9.4], [0.02, 2.8], 0.03, C(0xb79a6d)),
        Skin(On::Front(-16.1), [-3.15, -2.78], [0.02, 2.8], 0.03, C(0x6d4436)),
        Skin(On::Front(-16.1), [-2.7, 0.45], [0.02, 2.8], 0.03, C(0x6d4436)),
        Skin(On::Front(-16.1), [13.95, 15.35], [0.02, 2.8], 0.03, C(0x6d4436)),
        Skin(On::Front(-16.1), [-18.4, -16.95], [1.15, 2.35], 0.05, C(0xf0eee6)),
        Skin(On::Front(-16.1), [-11.2, -9.75], [1.15, 2.35], 0.05, C(0xf0eee6)),
        Skin(On::Front(-19.3), [-21.18, -2.8], [3.55, 4.58], 0.05, C(0x4f9583)),
    ],
    signs: &[
        Plate {
            on: On::Front(-16.1),
            at: [-17.67, 2.15],
            text: "SHERIFF",
            dot: 0.02,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-17.67, 1.95],
            text: "BIBB COUNTY",
            dot: 0.013,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-17.67, 1.3],
            text: "DISTRICT 1",
            dot: 0.014,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-17.67, 1.64],
            text: "*",
            dot: 0.055,
            mat: Mat::Gold,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-10.47, 2.15],
            text: "SHERIFF",
            dot: 0.02,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-10.47, 1.95],
            text: "BIBB COUNTY",
            dot: 0.013,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-10.47, 1.3],
            text: "DISTRICT 1",
            dot: 0.014,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-16.1),
            at: [-10.47, 1.64],
            text: "*",
            dot: 0.055,
            mat: Mat::Gold,
            board: Plank::None,
        },
    ],
    units: &[([-10.0, 1.5], 4.55), ([-4.6, 3.5], 4.55), ([2.6, 6.5], 5.4)],
    ..Home::EMPTY
};

static PARK: Park = Park {
    name: "sheriff district 1",
    areas: &[
        Area(
            Mat::Concrete,
            3,
            &[
                [-93.5, -3069.86],
                [-63.28, -3090.86],
                [-65.22, -3093.65],
                [-95.44, -3072.65],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-93.39, -3069.69],
                [-72.53, -3084.19],
                [-72.64, -3084.35],
                [-93.5, -3069.86],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-92.53, -3068.46],
                [-71.67, -3082.96],
                [-71.76, -3083.08],
                [-92.62, -3068.58],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-92.17, -3068.92],
                [-92.45, -3070.37],
                [-92.35, -3070.39],
                [-92.07, -3068.94],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-90.9, -3069.8],
                [-91.18, -3071.25],
                [-91.08, -3071.27],
                [-90.8, -3069.82],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-89.63, -3070.69],
                [-89.9, -3072.14],
                [-89.81, -3072.16],
                [-89.53, -3070.7],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-88.35, -3071.57],
                [-88.63, -3073.02],
                [-88.53, -3073.04],
                [-88.26, -3071.59],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-87.08, -3072.46],
                [-87.36, -3073.91],
                [-87.26, -3073.92],
                [-86.98, -3072.47],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-85.81, -3073.34],
                [-86.09, -3074.79],
                [-85.99, -3074.81],
                [-85.71, -3073.36],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-84.54, -3074.22],
                [-84.81, -3075.68],
                [-84.72, -3075.69],
                [-84.44, -3074.24],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-83.26, -3075.11],
                [-83.54, -3076.56],
                [-83.44, -3076.58],
                [-83.16, -3075.13],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-81.99, -3075.99],
                [-82.27, -3077.44],
                [-82.17, -3077.46],
                [-81.89, -3076.01],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-80.72, -3076.88],
                [-81.0, -3078.33],
                [-80.9, -3078.35],
                [-80.62, -3076.9],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-79.44, -3077.76],
                [-79.72, -3079.21],
                [-79.62, -3079.23],
                [-79.35, -3077.78],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-78.17, -3078.65],
                [-78.45, -3080.1],
                [-78.35, -3080.12],
                [-78.07, -3078.67],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-76.9, -3079.53],
                [-77.18, -3080.98],
                [-77.08, -3081.0],
                [-76.8, -3079.55],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-75.63, -3080.42],
                [-75.9, -3081.87],
                [-75.81, -3081.89],
                [-75.53, -3080.44],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-74.35, -3081.3],
                [-74.63, -3082.75],
                [-74.53, -3082.77],
                [-74.26, -3081.32],
            ],
        ),
        Area(
            Mat::YellowPaint,
            6,
            &[
                [-73.08, -3082.19],
                [-73.36, -3083.64],
                [-73.26, -3083.66],
                [-72.98, -3082.2],
            ],
        ),
    ],
    set: &[
        Fix(Set::Post(0.06, 1.2, C(0x8a8d8a)), [-96.67, -3073.01, 325.2]),
        Fix(Set::Case(2.0, 1.4, 1.5, C(0x4f6b52)), [-106.04, -3115.94, 325.2]),
    ],
    homes: &[&HOUSE],
    walk: ([-84.63, -3071.64], [-87.94, -3076.4], 30.0),
    ..Park::EMPTY
};

park_detail!(Vec2::new(-95.0, -3092.0), false);
