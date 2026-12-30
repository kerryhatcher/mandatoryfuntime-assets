//! The rooms of three floors. `u` goes to the west from the middle of the north door, and `v` in from the wall beside its porch.
//!
//! One comes in half way between the lowest floor and the main one. A broad stair goes up to the long hall, and a small one
//! down on each side of it.

use super::{BRICK, CELLAR, OVER, WHITE};
use crate::city::world::{
    home::*,
    parcels::st_joseph_church::shapes::Ink::{self, C},
};

pub const YELLOW: Ink = C(0xe2c272);

/// The main floor and the one over it, above the lab's floor.
pub const MAIN: f32 = CELLAR + 3.9;
pub const UPPER: f32 = CELLAR + 9.1;
/// The floor and the ceiling of each.
pub const STOREYS: &[[f32; 2]] = &[[0.0, 3.55], [3.9, 8.6], [9.1, 13.85]];
const SASH: Kind = Kind::Sash([2, 2]);

pub static HOME: Home = Home {
    at: [-1129.3, 1613.9, 180.0],
    floor: CELLAR,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: WHITE,
        shutter: WHITE,
        roof: C(0x565c66),
        door: C(0xe3dfd0),
    },
    parts: &[
        Part::new([7.1, -0.2, 14.7, 13.1], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-2.8, 0.0, 2.8, 1.4], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-8.5, 1.4, 7.1, 15.6], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-15.3, 0.1, -8.5, 6.9], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-14.2, 6.9, -8.5, 18.7], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-14.2, 18.7, -6.2, 20.6], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([-8.5, 15.6, -3.45, 18.7], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([2.25, 15.6, 7.1, 18.7], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([7.1, 13.1, 13.1, 18.7], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([5.3, 18.7, 13.1, 20.6], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([14.7, 7.3, 16.8, 10.3], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([14.7, 10.3, 17.0, 15.7], OVER - CELLAR, 0.0, Crown::Bare),
        Part::new([13.1, 13.1, 14.7, 15.7], OVER - CELLAR, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(-0.2),
            &[
                hole(SASH, &[9.2, 12.6], 0.55, [0.90, 2.90]),
                hole(SASH, &[9.2, 12.6], 0.55, [4.75, 7.60]),
                hole(SASH, &[9.2, 12.6], 0.55, [9.60, 12.60]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Open, &[0.0], 1.12, [0.0, 3.42]),
                hole(SASH, &[-1.2, 1.2], 0.5, [9.95, 11.90]),
            ],
        ),
        (
            On::Front(1.4),
            &[
                hole(SASH, &[5.9, 4.2, -4.1, -6.2], 0.5, [0.50, 2.60]),
                hole(SASH, &[5.9, 4.2, -4.1, -6.2], 0.5, [4.60, 8.10]),
                hole(SASH, &[5.9, 4.2, -4.1, -6.2], 0.5, [10.00, 12.10]),
            ],
        ),
        (
            On::Front(0.1),
            &[
                hole(SASH, &[-12.62, -11.18], 0.55, [0.80, 2.80]),
                hole(SASH, &[-12.52, -11.28], 0.5, [4.75, 6.70]),
                hole(SASH, &[-12.62, -11.18], 0.5, [9.50, 12.40]),
            ],
        ),
        (
            On::Left(-15.3),
            &[
                hole(SASH, &[2.78, 4.22], 0.55, [0.80, 2.80]),
                hole(SASH, &[2.88, 4.12], 0.5, [4.75, 6.70]),
                hole(SASH, &[2.78, 4.22], 0.5, [9.50, 12.40]),
            ],
        ),
        (
            On::Left(-14.2),
            &[
                hole(Kind::Door, &[10.4], 0.48, [0.0, 2.25]),
                hole(SASH, &[15.7, 17.5, 19.3], 0.45, [0.90, 2.90]),
                hole(SASH, &[15.7, 17.5, 19.3], 0.45, [4.75, 7.90]),
                hole(SASH, &[8.3, 10.4, 12.5, 15.7, 17.5, 19.3], 0.45, [10.00, 12.07]),
            ],
        ),
        (
            On::Back(20.6),
            &[
                hole(SASH, &[7.3, 11.1, -12.1, -8.3], 0.5, [0.90, 2.90]),
                hole(SASH, &[7.3, 11.1, -12.1, -8.3], 0.5, [4.75, 7.90]),
                hole(SASH, &[7.3, 11.1, -12.1, -8.3], 0.5, [10.00, 12.10]),
            ],
        ),
        (
            On::Back(18.7),
            &[
                hole(SASH, &[4.4, -5.4], 0.4, [0.70, 2.80]),
                hole(SASH, &[4.4, 3.1, -4.3, -5.4], 0.4, [4.75, 7.90]),
                hole(SASH, &[4.4, 3.1, -4.3, -5.4], 0.4, [10.00, 12.14]),
            ],
        ),
        (
            On::Right(14.7),
            &[
                hole(SASH, &[1.5, 3.5, 5.5], 0.5, [0.90, 2.90]),
                hole(SASH, &[1.5, 3.5, 5.5], 0.5, [4.75, 7.60]),
                hole(SASH, &[1.5, 3.5, 5.5], 0.5, [9.60, 12.60]),
            ],
        ),
        (On::Right(16.8), &[hole(SASH, &[8.8], 0.42, [9.90, 12.01])]),
        (
            On::Right(17.0),
            &[
                hole(Kind::Door, &[11.0], 0.48, [0.0, 2.5]),
                hole(Kind::Door, &[11.0], 0.48, [3.9, 6.15]),
                hole(SASH, &[13.0], 0.42, [6.00, 8.21]),
                hole(SASH, &[13.0], 0.42, [10.00, 12.21]),
            ],
        ),
        (
            On::Right(13.1),
            &[
                hole(SASH, &[17.1, 19.25], 0.5, [0.90, 2.90]),
                hole(SASH, &[17.1, 19.25], 0.5, [4.75, 7.90]),
                hole(SASH, &[17.1, 19.25], 0.5, [10.00, 12.10]),
            ],
        ),
        (
            On::Back(15.6),
            &[
                hole(Kind::Open, &[-0.45], 1.1, [0.0, 2.6]),
                hole(Kind::Open, &[-0.45], 1.1, [3.9, 7.7]),
                hole(Kind::Open, &[-0.45], 1.1, [9.1, 12.2]),
            ],
        ),
    ],
    // The walls towards the stair in the turret are plastered.
    skins: &[
        Skin(On::Back(15.6), [-3.45, 2.25], [-0.1, 13.9], 0.006, YELLOW),
        Skin(On::Right(-3.45), [15.603, 18.697], [-0.1, 13.9], 0.006, YELLOW),
        Skin(On::Left(2.25), [15.603, 18.697], [-0.1, 13.9], 0.006, YELLOW),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "godsey",
    storeys: STOREYS,
    trim: C(0xf3f0e6),
    rooms: &[
        Section {
            level: 0,
            plan: [-2.8, 0.0, 2.8, 7.4],
        },
        Section {
            level: 0,
            plan: [-1.65, 7.4, 1.65, 11.5],
        },
        Section {
            level: 0,
            plan: [-1.65, 11.5, 1.65, 15.6],
        },
        Section {
            level: 0,
            plan: [-15.3, 0.1, -8.5, 6.9],
        },
        Section {
            level: 0,
            plan: [-8.5, 1.4, -2.8, 7.4],
        },
        Section {
            level: 0,
            plan: [-8.5, 7.4, -1.65, 15.6],
        },
        Section {
            level: 0,
            plan: [-14.2, 6.9, -8.5, 13.6],
        },
        Section {
            level: 0,
            plan: [-14.2, 13.6, -8.5, 18.7],
        },
        Section {
            level: 0,
            plan: [-14.2, 18.7, -6.2, 20.6],
        },
        Section {
            level: 0,
            plan: [-8.5, 15.6, -3.45, 18.7],
        },
        Section {
            level: 0,
            plan: [2.8, 1.4, 7.1, 7.4],
        },
        Section {
            level: 0,
            plan: [1.65, 7.4, 7.1, 15.6],
        },
        Section {
            level: 0,
            plan: [7.1, -0.2, 14.7, 6.4],
        },
        Section {
            level: 0,
            plan: [7.1, 6.4, 14.7, 13.1],
        },
        Section {
            level: 0,
            plan: [7.1, 13.1, 13.1, 18.7],
        },
        Section {
            level: 0,
            plan: [5.3, 18.7, 13.1, 20.6],
        },
        Section {
            level: 0,
            plan: [2.25, 15.6, 7.1, 18.7],
        },
        Section {
            level: 0,
            plan: [14.7, 7.3, 16.8, 10.3],
        },
        Section {
            level: 0,
            plan: [14.7, 10.3, 17.0, 15.7],
        },
        Section {
            level: 0,
            plan: [13.1, 13.1, 14.7, 15.7],
        },
        Section {
            level: 1,
            plan: [-2.8, 0.0, 2.8, 7.4],
        },
        Section {
            level: 1,
            plan: [-1.65, 7.4, 1.65, 11.5],
        },
        Section {
            level: 1,
            plan: [-1.65, 11.5, 1.65, 15.6],
        },
        Section {
            level: 1,
            plan: [-15.3, 0.1, -8.5, 6.9],
        },
        Section {
            level: 1,
            plan: [-8.5, 1.4, -2.8, 7.4],
        },
        Section {
            level: 1,
            plan: [-8.5, 7.4, -1.65, 15.6],
        },
        Section {
            level: 1,
            plan: [-14.2, 6.9, -8.5, 13.6],
        },
        Section {
            level: 1,
            plan: [-14.2, 13.6, -8.5, 18.7],
        },
        Section {
            level: 1,
            plan: [-14.2, 18.7, -6.2, 20.6],
        },
        Section {
            level: 1,
            plan: [-8.5, 15.6, -3.45, 18.7],
        },
        Section {
            level: 1,
            plan: [2.8, 1.4, 7.1, 7.4],
        },
        Section {
            level: 1,
            plan: [1.65, 7.4, 7.1, 15.6],
        },
        Section {
            level: 1,
            plan: [7.1, -0.2, 14.7, 6.4],
        },
        Section {
            level: 1,
            plan: [7.1, 6.4, 14.7, 13.1],
        },
        Section {
            level: 1,
            plan: [7.1, 13.1, 13.1, 18.7],
        },
        Section {
            level: 1,
            plan: [5.3, 18.7, 13.1, 20.6],
        },
        Section {
            level: 1,
            plan: [2.25, 15.6, 7.1, 18.7],
        },
        Section {
            level: 1,
            plan: [14.7, 7.3, 16.8, 10.3],
        },
        Section {
            level: 1,
            plan: [14.7, 10.3, 17.0, 15.7],
        },
        Section {
            level: 1,
            plan: [13.1, 13.1, 14.7, 15.7],
        },
        Section {
            level: 2,
            plan: [-2.8, 0.0, 2.8, 7.4],
        },
        Section {
            level: 2,
            plan: [-1.65, 7.4, 1.65, 11.5],
        },
        Section {
            level: 2,
            plan: [-1.65, 11.5, 1.65, 15.6],
        },
        Section {
            level: 2,
            plan: [-15.3, 0.1, -8.5, 6.9],
        },
        Section {
            level: 2,
            plan: [-8.5, 1.4, -2.8, 7.4],
        },
        Section {
            level: 2,
            plan: [-8.5, 7.4, -1.65, 15.6],
        },
        Section {
            level: 2,
            plan: [-14.2, 6.9, -8.5, 13.6],
        },
        Section {
            level: 2,
            plan: [-14.2, 13.6, -8.5, 18.7],
        },
        Section {
            level: 2,
            plan: [-14.2, 18.7, -6.2, 20.6],
        },
        Section {
            level: 2,
            plan: [-8.5, 15.6, -3.45, 18.7],
        },
        Section {
            level: 2,
            plan: [2.8, 1.4, 7.1, 7.4],
        },
        Section {
            level: 2,
            plan: [1.65, 7.4, 7.1, 15.6],
        },
        Section {
            level: 2,
            plan: [7.1, -0.2, 14.7, 6.4],
        },
        Section {
            level: 2,
            plan: [7.1, 6.4, 14.7, 13.1],
        },
        Section {
            level: 2,
            plan: [7.1, 13.1, 13.1, 18.7],
        },
        Section {
            level: 2,
            plan: [5.3, 18.7, 13.1, 20.6],
        },
        Section {
            level: 2,
            plan: [2.25, 15.6, 7.1, 18.7],
        },
        Section {
            level: 2,
            plan: [14.7, 7.3, 16.8, 10.3],
        },
        Section {
            level: 2,
            plan: [14.7, 10.3, 17.0, 15.7],
        },
        Section {
            level: 2,
            plan: [13.1, 13.1, 14.7, 15.7],
        },
    ],
};
