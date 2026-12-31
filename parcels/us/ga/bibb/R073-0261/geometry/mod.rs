//! 543 Cherry St: the Rookery, a restaurant in two joined brick buildings of two storeys: green hoods over three small windows and three arches at the left, wide cream windows and a stone tablet with the years 1909 and 1929 at the right. Tables stand on a fenced terrace before it.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0261"],
    address: "543 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, hoods, arches with their striped surrounds, windows, cornice and tablet, dark shop front, terrace with its rail, blue chairs and tables",
            known: Known::Seen,
            from: "A photo of December 2026 and Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The rooms: no plan or photo was found yet",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(117.0, 112.0));

pub static HOME: Home = Home {
    at: [105.70, 130.60, 0.0],
    floor: -0.95,
    coat: Coat {
        wall: C(0x93503f),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9e2cc),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 23.5, 36.4], 9.85, 0.0, Crown::Flat(0.0))],
    skins: &[
        Skin(On::Front(0.0), [8.0, 23.5], [3.35, 4.7], 0.08, C(0xe8dfc9)),
        Skin(On::Front(0.0), [8.0, 23.5], [-0.3, 3.35], 0.04, C(0x2b2a29)),
        Skin(On::Front(0.0), [0.0, 8.0], [3.9, 4.5], 0.07, C(0xa83a2c)),
        Skin(On::Front(0.0), [0.0, 8.0], [-0.3, 3.9], 0.04, C(0xb79a6c)),
    ],
    lumps: &[
        ([7.98, -0.28, 23.52, 0.25], 8.9, 9.2, C(0xe8dfc9)),
        ([8.0, -0.1, 23.5, 0.25], 9.2, 10.5, C(0x93503f)),
        ([7.98, -0.18, 23.52, 0.0], 10.4, 10.6, C(0xe8dfc9)),
        ([14.2, -0.22, 17.4, 0.2], 9.3, 11.1, C(0xe8dfc9)),
        ([-0.02, -0.15, 8.0, 0.25], 9.85, 10.5, C(0x93503f)),
        ([7.75, -0.12, 8.05, 0.0], -0.3, 9.6, C(0x93503f)),
    ],

    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [1.0, 2.6],
            top: 7.75,
            down: 0.95,
            out: 0.75,
            edge: 0.22,
            ink: C(0x43536a),
        },
        Awning {
            on: On::Front(0.0),
            span: [3.3, 4.9],
            top: 7.75,
            down: 0.95,
            out: 0.75,
            edge: 0.22,
            ink: C(0x43536a),
        },
        Awning {
            on: On::Front(0.0),
            span: [5.6, 7.2],
            top: 7.75,
            down: 0.95,
            out: 0.75,
            edge: 0.22,
            ink: C(0x43536a),
        },
    ],
    signs: &[
        Plate {
            on: On::Front(-0.2),
            at: [15.8, 10.55],
            text: "1909 THORPE 1929",
            dot: 0.024,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [4.1, 2.95],
            text: "THE SPOONBILL TABLE",
            dot: 0.02,
            mat: Mat::Yellow,
            board: Plank::Flat(0.95, 0.22, C(0x23331f)),
        },
    ],
    units: &[
        ([3.0, 20.0], 9.95),
        ([4.6, 20.0], 9.95),
        ([3.0, 23.0], 9.95),
        ([4.6, 23.0], 9.95),
        ([15.0, 30.0], 9.95),
    ],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[1.8, 4.1, 6.4], 0.55, [5.4, 7.0]).panes([2, 2]),
            hole(Kind::Arched(2), &[1.7, 6.5], 0.85, [0.7, 1.9]),
            hole(Kind::Door, &[4.1], 0.75, [0.0, 2.3]),
            sash(&[10.1, 11.3, 13.5, 14.7, 16.9, 18.1, 20.3, 21.5], 0.56, [5.3, 7.3]).panes([1, 1]),
            hole(Kind::Fixed([1, 1]), &[9.6, 11.4, 13.2], 0.8, [0.5, 2.9]),
            hole(Kind::Shop, &[15.3], 0.9, [0.0, 2.4]),
            hole(Kind::Fixed([1, 1]), &[17.4, 19.2, 21.0], 0.8, [0.5, 2.9]),
            hole(Kind::Door, &[22.6], 0.5, [0.0, 2.3]),
        ],
    )],
    yard: Yard {
        fences: &[
            (&[[2.4, -9.2], [12.2, -9.2]], 0.95, Fence::Iron),
            (&[[2.4, -9.2], [2.4, -4.2]], 0.95, Fence::Iron),
            (&[[12.2, -9.2], [12.2, -4.2]], 0.95, Fence::Iron),
        ],
        lot: &[[105.5, 93.8], [130.0, 93.8], [130.0, 130.7], [105.5, 130.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
