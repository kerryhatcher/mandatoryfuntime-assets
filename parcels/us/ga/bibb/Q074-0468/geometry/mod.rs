//! 555 First St: a white-columned cottage with a hipped roof, once a family home and now the office of a doctor.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0468"],
    address: "555 First St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Grey-beige boards, porch with slim white columns, black door with sidelights and number, tall windows of many panes, brick steps with a black rail, painted brick behind with an arched window",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2024; Planning and zoning packet of Macon-Bibb County of October 2026",
        },
        Evidence {
            what: "A room inside: high ceiling, grey-white walls, one tall window with a curtain; a dark door and a floor of wood",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2024; Planning and zoning packet of Macon-Bibb County of October 2026",
        },
        Evidence {
            what: "Which room is where",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A room with a high ceiling, grey-white walls and one tall window with a curtain; floor of wood",
            known: Known::Seen,
            from: "Photos of the preservation awards of 2024 and of a county packet of October 2026, looked at only",
        },
        Evidence {
            what: "Which room is where and what stands in them, as only one room was seen",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-196.0, 437.0));

pub static HOME: Home = Home {
    at: [-204.10, 428.80, 90.0],
    floor: 9.95,
    coat: Coat {
        wall: C(0xb9b3a4),
        boards: None,
        base: C(0x9b8f80),
        trim: C(0xf0eee7),
        shutter: C(0x2a302e),
        roof: C(0x4a4744),
        door: C(0x1c1d20),
    },
    parts: &[
        Part::new([3.05, 3.15, 15.84, 20.0], 3.5, 0.0, Crown::Hip(5.2)),
        Part::new([8.88, 0.0, 15.84, 3.15], 3.5, 0.0, Crown::Hip(4.9)),
        Part::new([0.0, 3.15, 3.05, 7.97], 3.4, 0.0, Crown::Hip(4.3)),
    ],
    lumps: &[
        ([5.0, 3.02, 5.16, 3.12], 1.75, 2.15, C(0x1b1c1f)),
        ([7.24, 3.02, 7.4, 3.12], 1.75, 2.15, C(0x1b1c1f)),
    ],
    signs: &[Plate {
        on: On::Front(3.15),
        at: [7.65, 2.3],
        text: "555",
        dot: 0.03,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    units: &[([8.4, 7.8], 4.9)],
    walls: &[
        (On::Front(0.0), &[sash(&[10.6, 13.9], 0.5, [0.35, 2.75]).panes([2, 3])]),
        (
            On::Front(3.15),
            &[
                hole(Kind::Entrance, &[6.2], 0.55, [0.0, 2.3]),
                sash(&[4.1], 0.4, [0.35, 2.75]).panes([2, 3]),
                sash(&[1.5], 0.42, [0.6, 2.4]).panes([2, 3]),
            ],
        ),
        (
            On::Right(15.84),
            &[sash(&[1.6, 5.4, 9.0, 12.6, 16.8], 0.5, [0.6, 2.75]).panes([2, 3])],
        ),
        (
            On::Left(3.05),
            &[sash(&[10.2, 12.4, 17.2], 0.5, [0.6, 2.75]).panes([2, 3])],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Arched(1), &[5.6], 0.5, [0.8, 2.4]),
                hole(Kind::Door, &[8.6], 0.5, [0.0, 2.1]),
                hole(Kind::Door, &[12.6], 0.5, [0.0, 2.1]),
                sash(&[14.6], 0.45, [0.8, 2.4]).panes([2, 2]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [3.05, 0.35, 8.88, 3.15],
        y: [-0.05, 3.1],
        beam: 0.35,
        over: 0.25,
        roof: Crown::Shed(On::Back(0.0), 3.5),
        post: Post::Doric(0.12),
        posts: &[[3.3, 0.6], [5.1, 0.6], [7.3, 0.6], [8.6, 0.6]],
        rails: &[&[[3.3, 0.6], [5.1, 0.6]], &[[7.3, 0.6], [8.6, 0.6]]],
        steps: &[([6.2, 0.35], On::Front(0.0), 1.9, Mat::RedPaver)],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -1.2], [6.2, -12.0]], 1.5)],
        shrubs: &[
            ([9.6, -0.8], 0.45, 0.7, Mat::DarkLeaf),
            ([11.0, -0.8], 0.45, 0.7, Mat::DarkLeaf),
            ([12.4, -0.8], 0.45, 0.7, Mat::DarkLeaf),
            ([13.8, -0.8], 0.45, 0.7, Mat::DarkLeaf),
            ([15.0, -0.8], 0.45, 0.7, Mat::DarkLeaf),
            ([3.7, -0.5], 0.45, 0.7, Mat::DarkLeaf),
            ([1.0, 2.3], 0.45, 0.7, Mat::DarkLeaf),
            ([2.1, 2.3], 0.45, 0.7, Mat::DarkLeaf),
            ([8.3, -0.5], 0.45, 0.7, Mat::DarkLeaf),
        ],
        paved: &[(Mat::Concrete, &[[1.0, 20.4], [17.5, 20.4], [17.5, 21.1], [1.0, 21.1]])],
        lot: &[[-213.2, 426.5], [-183.0, 426.5], [-183.0, 447.5], [-213.2, 447.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "1st_st_555",
    storeys: &[[0.0, 3.2]],
    trim: C(0xf0eee7),
    rooms: &[
        Section {
            level: 0,
            plan: [5.2, 3.15, 7.4, 14.0],
        }, // hall
        Section {
            level: 0,
            plan: [8.88, 0.0, 15.84, 6.4],
        }, // waiting
        Section {
            level: 0,
            plan: [7.4, 3.15, 8.88, 6.4],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 3.15, 3.05, 7.97],
        }, // office
        Section {
            level: 0,
            plan: [3.05, 3.15, 5.2, 7.97],
        }, // office
        Section {
            level: 0,
            plan: [3.05, 7.97, 5.2, 14.0],
        }, // office
        Section {
            level: 0,
            plan: [7.4, 6.4, 15.84, 10.6],
        }, // bed
        Section {
            level: 0,
            plan: [7.4, 10.6, 15.84, 14.0],
        }, // office
        Section {
            level: 0,
            plan: [7.4, 14.0, 9.8, 20.0],
        }, // hall
        Section {
            level: 0,
            plan: [3.05, 14.0, 7.4, 20.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.8, 14.0, 11.6, 16.6],
        }, // half
        Section {
            level: 0,
            plan: [9.8, 16.6, 11.6, 20.0],
        }, // store
        Section {
            level: 0,
            plan: [11.6, 14.0, 15.84, 20.0],
        }, // office
    ],
};
