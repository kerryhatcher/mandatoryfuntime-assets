// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The two marble porticoes of the south side: a pier at each end, two Ionic columns between them, and a pediment.

use super::{
    super::shapes::{Face, Ink::C, bar, disc, lathe, prism, ring, slab},
    FOOT, FRAME, LOW, SOUTH_DOORS, SOUTH_WING,
    inside::FLOOR,
};
use crate::{civic::Model, *};

/// The foot of the entablature.
pub const BEAM: f32 = 36.84;
const CORNICE: f32 = 37.5;
const APEX: f32 = 38.26;
/// The middles of the piers and of the columns, to each side of the door, and half their widths.
const PIER: [f32; 2] = [1.67, 0.21];
const COLUMN: [f32; 2] = [0.98, 0.22];
/// How far the piers stand out from the wall, and where the columns are.
const OUT: f32 = 0.75;
const ROW: f32 = 0.5;

/// The middle of each door, and its wall.
fn places() -> [(f32, f32); 2] {
    [(SOUTH_DOORS[0], LOW[3]), (SOUTH_DOORS[1], SOUTH_WING[3])]
}

pub fn build(m: &mut Model) {
    for (door, wall) in places() {
        for way in [-1.0, 1.0] {
            let u = door + way * PIER[0];
            m.solid(
                Mat::Trim,
                FRAME.rect([u - PIER[1], wall, u + PIER[1], wall + OUT]),
                FOOT,
                BEAM,
            );
            let u = door + way * COLUMN[0];
            m.felt.push((
                FRAME.rect([
                    u - COLUMN[1],
                    wall + ROW - COLUMN[1],
                    u + COLUMN[1],
                    wall + ROW + COLUMN[1],
                ]),
                FLOOR,
                BEAM,
            ));
        }
    }
}

pub fn draw(s: &mut Scene) {
    let (marble, shade) = (C(0xe4e2dc), C(0xc9c6bf));
    for (door, wall) in places() {
        let middle = FRAME.at(door, wall);
        // Its `u` runs east from the middle of the door.
        let f = Face::new(
            Vec3::new(middle.x, 0.0, middle.y),
            Vec3::new(FRAME.v.x, 0.0, FRAME.v.y),
        );
        slab(
            s,
            marble,
            f,
            [-1.9, 1.9],
            [BEAM, CORNICE],
            [0.0, OUT + 0.02],
        );
        slab(
            s,
            shade,
            f,
            [-1.92, 1.92],
            [37.05, 37.09],
            [0.0, OUT + 0.04],
        );
        slab(
            s,
            marble,
            f,
            [-2.2, 2.2],
            [CORNICE, CORNICE + 0.12],
            [0.0, 1.0],
        );
        prism(
            s,
            marble,
            f,
            &[
                [-2.1, CORNICE + 0.12],
                [2.1, CORNICE + 0.12],
                [0.0, APEX - 0.08],
            ],
            [0.0, 0.85],
        );
        for way in [-1.0, 1.0] {
            bar(
                s,
                marble,
                f,
                [way * 2.2, CORNICE + 0.17],
                [0.0, APEX - 0.05],
                0.1,
                [0.0, 1.0],
            );
            // The head and foot of a pier.
            let u = way * PIER[0];
            slab(
                s,
                marble,
                f,
                [u - 0.25, u + 0.25],
                [BEAM - 0.2, BEAM - 0.002],
                [0.0, OUT + 0.04],
            );
            slab(
                s,
                marble,
                f,
                [u - 0.25, u + 0.25],
                [FLOOR, FLOOR + 0.16],
                [0.0, OUT + 0.04],
            );
            // A column with its scrolls.
            let u = door + way * COLUMN[0];
            let at: Vec2 = FRAME.at(u, wall + ROW);
            let at = [at.x, at.y];
            lathe(
                s,
                marble,
                at,
                &[
                    (FLOOR, 0.235),
                    (FLOOR + 0.07, 0.235),
                    (FLOOR + 0.1, 0.2),
                    (FLOOR + 0.15, 0.215),
                    (FLOOR + 0.2, 0.18),
                    (BEAM - 0.26, 0.152),
                    (BEAM - 0.2, 0.19),
                ],
                16,
                0.0,
            );
            let u = way * COLUMN[0];
            slab(
                s,
                marble,
                f,
                [u - 0.2, u + 0.2],
                [BEAM - 0.2, BEAM - 0.1],
                [ROW - 0.17, ROW + 0.17],
            );
            slab(
                s,
                marble,
                f,
                [u - 0.23, u + 0.23],
                [BEAM - 0.1, BEAM - 0.002],
                [ROW - 0.21, ROW + 0.21],
            );
            for side in [-0.2, 0.2] {
                disc(s, marble, f, [u + side, BEAM - 0.19], 0.085, ROW + 0.18);
                ring(
                    s,
                    shade,
                    f,
                    [u + side, BEAM - 0.19],
                    0.045,
                    0.06,
                    [ROW + 0.16, ROW + 0.19],
                );
            }
        }
    }
}
