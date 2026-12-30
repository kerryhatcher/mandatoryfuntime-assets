//! 945 Walnut Street, the home at the left end of the row: its walls and the rooms in them. The roof, the cornice, the porch
//! and what is below the main floor are drawn with the rest of the row.
//!
//! The hall with the stair, the parlour, the dining room, the boarded room behind it and the kitchen beside that one are as
//! a listing of 2025 shows them. Of the upper floor it shows only one bedroom, so the rest there is a guess.

use super::{FLOOR, HOUSE, LOW, PAINT, PARTY, SITE, STUCCO, WALL};
use crate::city::{
    Mat, Scene,
    world::{
        home::*,
        parcels::st_joseph_church::shapes::{
            Ink::{self, C},
            panel,
        },
    },
};

const HALL: f32 = -14.0;
const CREAM: Ink = C(0xf0ebdd);

pub static HOME: Home = Home {
    at: [-582.5, -228.0, 0.0],
    floor: FLOOR,
    coat: Coat {
        wall: WALL,
        boards: Some(0.16),
        base: STUCCO,
        trim: PAINT.trim,
        shutter: PAINT.shutter,
        roof: C(0x55575a),
        door: C(0x23292a),
    },
    // The steep roof stands back from the walls, so the rooms upstairs do too.
    parts: &[
        Part::new([HOUSE[0], HOUSE[1], PARTY, 1.25], 3.7, 0.0, Crown::Bare),
        Part::new([HOUSE[0], 1.25, PARTY, 11.3], 6.9, 0.0, Crown::Bare),
        Part::new([HOUSE[0], 11.3, PARTY, HOUSE[3]], 3.7, 0.0, Crown::Bare),
        Part::new([HOUSE[0], LOW[1], PARTY, LOW[3]], 3.25, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(HOUSE[1]),
            &[
                hole(Kind::Entrance, &[-15.196], 0.5, [0.0, 2.2]),
                sash(&[-12.787, -10.379], 0.46, [0.55, 2.55]).panes([3, 4]).shutters(),
            ],
        ),
        (
            On::Front(1.25),
            &[sash(&[-15.196, -12.787, -10.379], 0.42, [4.2, 5.95]).panes([3, 6])],
        ),
        (
            On::Left(HOUSE[0]),
            &[
                sash(&[3.4, 8.9], 0.46, [0.65, 2.55]).panes([3, 4]),
                sash(&[3.4, 8.9], 0.44, [4.25, 6.0]).panes([3, 4]),
                sash(&[13.9], 0.4, [1.35, 2.3]).panes([2, 2]),
            ],
        ),
        (
            On::Back(11.3),
            &[sash(&[-12.787, -10.379], 0.42, [4.4, 5.95]).panes([3, 6])],
        ),
        (
            On::Back(LOW[3]),
            &[
                hole(Kind::Glazed, &[-12.5], 0.45, [0.0, 2.1]),
                sash(&[-11.1, -10.0], 0.42, [0.7, 2.4]).panes([3, 4]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [-13.3, LOW[3], -11.7, 17.0],
        y: [-0.06, 3.0],
        roof: Crown::Bare,
        posts: &[],
        rails: &[&[[-13.2, 15.6], [-13.2, 16.9]], &[[-11.8, 15.6], [-11.8, 16.9]]],
        steps: &[([-12.5, 17.0], On::Back(17.0), 1.3, Mat::Pine)],
        floor: Mat::Pine,
        ..Porch::EMPTY
    }],
    // The low walls under the openings between the parlour, the dining room and the boarded room, with a post at each end.
    lumps: &[
        ([-13.0, 6.1, -12.2, 6.3], 0.0, 0.8, CREAM),
        ([-12.2, 6.1, -12.06, 6.3], 0.0, 2.55, CREAM),
        ([-11.14, 6.1, -11.0, 6.3], 0.0, 2.55, CREAM),
        ([-11.0, 6.1, -10.2, 6.3], 0.0, 0.8, CREAM),
        ([-13.0, 12.2, -12.2, 12.4], 0.0, 0.8, CREAM),
        ([-12.2, 12.2, -12.06, 12.4], 0.0, 2.55, CREAM),
        ([-11.14, 12.2, -11.0, 12.4], 0.0, 2.55, CREAM),
        ([-11.0, 12.2, -10.2, 12.4], 0.0, 0.8, CREAM),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_945",
    storeys: &[[0.0, 3.2], [3.7, 6.7]],
    trim: CREAM,
    rooms: &[
        Section {
            level: 0,
            plan: [HOUSE[0], HOUSE[1], HALL, 12.3],
        },
        Section {
            level: 0,
            plan: [HALL, HOUSE[1], PARTY, 6.2],
        },
        Section {
            level: 0,
            plan: [HALL, 6.2, PARTY, 12.3],
        },
        Section {
            level: 0,
            plan: [-13.4, 12.3, PARTY, LOW[3]],
        },
        Section {
            level: 0,
            plan: [HOUSE[0], 12.3, -13.4, LOW[3]],
        },
        Section {
            level: 1,
            plan: [HOUSE[0], 1.25, HALL, 11.3],
        },
        Section {
            level: 1,
            plan: [HALL, 1.25, PARTY, 5.4],
        },
        Section {
            level: 1,
            plan: [HALL, 5.4, PARTY, 7.4],
        },
        Section {
            level: 1,
            plan: [HALL, 7.4, PARTY, 11.3],
        },
    ],
};

/// The daylight behind the windows upstairs, which look into the backs of the dormers.
pub fn dormers(s: &mut Scene) {
    for (f, us) in [
        (SITE.behind(1.13), &[-15.196_f32, -12.787, -10.379][..]),
        (SITE.facing(11.42), &[-12.787, -10.379]),
    ] {
        let way = if us.len() == 3 { -1.0 } else { 1.0 };
        for u in us {
            panel(
                s,
                C(0xc9dbe6),
                f,
                [u * way - 0.55, u * way + 0.55],
                [FLOOR + 4.1, FLOOR + 6.1],
                0.0,
            );
        }
    }
}
