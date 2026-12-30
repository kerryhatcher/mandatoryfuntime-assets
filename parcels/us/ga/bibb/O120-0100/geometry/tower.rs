//! The training building of 2023: five storeys of ribbed steel on concrete, with burn rooms, a shaft, stairs inside and outside, and an open deck with
//! a roof on top.
//!
//! `u` runs to the north-east, to the side with the entrance, and `v` to the south-east, to the tower. Outlines, roofs, openings and stairs are
//! measured: a county aerial photo with its shadows, a photo by the builder and stills of the county's film were solved together, to about 0.2 m. The
//! storeys come out at 3.0 m. What the film shows of the inside is where its windows and doors say; the rest of the partitions is a guess.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{
    super::st_joseph_church::shapes::{
        Face,
        Ink::{self, C},
        circle, disc, panel, poly, ring, sheet3,
    },
    works::{
        BLACK, CONCRETE,
        Finish::{Capped, Ribs},
        RED, RIBBED,
        Run::{U, V},
        STEEL, Works,
    },
};
use crate::city::{
    Mat, Scene,
    world::{kit::Frame, parcel::Door},
};

pub const FRAME: Frame = Frame {
    origin: Vec2::new(1965.0, 9917.0),
    u: Vec2::new(0.81915, -0.57358),
    v: Vec2::new(0.57358, 0.81915),
};
/// Its floor above the lab's. The yard is 0.2 m lower.
pub const BASE: f32 = 0.92;
const STOREY: f32 = 3.0;

// The house: its south-west and north-east walls, its north-west wall, and where the low part, the roof and the terrace end.
const SW: f32 = -4.45;
const NE: f32 = 2.28;
const NW: f32 = -10.87;
const GABLE: f32 = -6.44;
const TERRACE: f32 = -0.78;
/// The ridge of its roof is not in the middle.
const RIDGE: [f32; 2] = [0.0, 8.95];
const EAVES: f32 = 7.0;
// The tower: from its house side to its outer side, the shaft at its south-west end, and where its higher part begins.
const NEAR: f32 = 4.53;
const FAR: f32 = 8.06;
const SHAFT: [f32; 2] = [-5.65, -4.19];
const HIGH: f32 = 2.35;
const END: f32 = 6.82;
/// The tops of the parapets of the shaft and of the high part, and the eaves and the ridge of the roof over the deck.
const SHAFT_TOP: f32 = 15.85;
const HIGH_TOP: f32 = 16.0;
const COVER: [f32; 2] = [17.8, 18.35];
const COVER_PLAN: [f32; 4] = [2.2, 4.44, 6.82, 8.25];

/// The undersides of the floors.
const CEILING: f32 = STOREY - 0.16;

/// The openings in the outer walls. Those along `v`: from the north-west; those along `u`: from the south-west.
const FRONT_LOW: [[f32; 4]; 2] = [[-8.73, -7.6, 0.75, 2.05], [-9.72, -8.6, STOREY, 9.0]];
const FRONT: [[f32; 4]; 5] = [
    [-4.25, -3.2, 0.6, 2.1],
    [-2.1, -0.05, 0.0, 2.13],
    [0.2, 1.05, 0.75, 2.1],
    [-4.2, -3.1, 3.87, 5.13],
    [1.05, 2.1, 3.87, 5.13],
];
const BACK_LOW: [[f32; 4]; 1] = [[-9.65, -8.6, STOREY, 9.0]];
const BACK: [[f32; 4]; 4] = [
    [-3.05, -1.95, 0.0, 2.13],
    [-5.2, -4.07, 3.87, 5.13],
    [-1.94, -0.86, 3.87, 5.13],
    [3.28, 4.35, STOREY, STOREY + 2.13],
];
const LOW_END: [[f32; 4]; 1] = [[-2.97, -1.95, 0.0, 2.13]];
const FOURTH_WINDOW: [f32; 4] = [-0.94, 0.25, 9.7, 11.1];

fn all(m: &mut Works) {
    slabs(m);
    outer_walls(m);
    roofs(m);
    shutters(m);
    outer_stairs(m);
    m.inside = true;

    inner_stairs(m);

    m.inside = false;
    for door in doors(m) {
        // The two leaves of the main entrance meet without a post between them.
        m.m.stops(&door, !matches!(door.id, "training_front_a" | "training_front_b"));
    }
}

fn slabs(m: &mut Works) {
    let plain = [Mat::Concrete, Mat::Metal];
    m.put(CONCRETE, [SW - 0.12, NW - 0.12, NE + 0.12, NEAR - 0.12], [-0.9, -0.02]);
    m.put(
        CONCRETE,
        [SHAFT[0] - 0.12, NEAR - 0.12, END + 0.12, FAR + 0.12],
        [-0.9, -0.02],
    );
    for plan in [[SW, NW, NE, NEAR], [SHAFT[0], NEAR, END, FAR]] {
        m.floor(plan, 0.0, 0.2, [Mat::Concrete; 2]);
    }
    // The second floor and the low roof, round the well of the stairs; the terrace and the attic; and its balcony over the entrance side.
    for plan in [
        [SW, NW, NE, WELL[1]],
        [SW, WELL[1], WELL[0], WELL[3]],
        [WELL[2], WELL[1], NE, WELL[3]],
        [SW, WELL[3], NE, NEAR],
    ] {
        m.floor(plan, STOREY, 0.16, plain);
    }
    m.floor([SW, GABLE, NE, NEAR], 2.0 * STOREY, 0.16, plain);
    m.floor([NE, 1.0, 3.2, 3.15], 2.0 * STOREY, 0.16, plain);
    m.put(
        RED,
        [NE + 0.06, 0.95, 3.25, 3.2],
        [2.0 * STOREY - 0.4, 2.0 * STOREY - 0.17],
    );
    m.rail([NE, 1.05], [3.15, 1.05], [2.0 * STOREY; 2]);
    m.rail([NE, 3.1], [3.15, 3.1], [2.0 * STOREY; 2]);
    m.chains([3.15, 1.05], [3.15, 3.1], 2.0 * STOREY);
    // The floors of the tower beside its stairs, and the deck.
    for level in 1..=4 {
        m.floor([SHAFT[1], NEAR, HIGH, FAR], level as f32 * STOREY, 0.16, plain);
    }
    m.floor([HIGH, NEAR, END, FAR], 5.0 * STOREY, 0.16, plain);
}

fn outer_walls(m: &mut Works) {
    let (low, terrace) = (STOREY + 1.0, 2.0 * STOREY + 1.0);
    // The low part.
    m.wall(RIBBED, U(NW), [SW, NE], [0.0, low], &LOW_END, Capped);
    m.wall(RIBBED, V(SW), [NW, GABLE], [0.0, low], &BACK_LOW, Capped);
    m.wall(RIBBED, V(NE), [NW, GABLE], [0.0, low], &FRONT_LOW, Capped);
    // The house up to its eaves, and the parapet of the terrace.
    for (u, openings) in [(SW, &BACK[..]), (NE, &FRONT[..])] {
        m.wall(RIBBED, V(u), [GABLE, TERRACE], [0.0, EAVES - 0.05], openings, Ribs);
    }
    m.wall(RIBBED, V(SW), [TERRACE, NEAR], [0.0, terrace], &BACK, Capped);
    let gap = [1.05, 3.1, 2.0 * STOREY, 9.0];
    m.wall(
        RIBBED,
        V(NE),
        [TERRACE, NEAR],
        [0.0, terrace],
        &[FRONT[1], FRONT[2], FRONT[4], gap],
        Capped,
    );
    // The two gables, with the doors to the low roof, the attic's window and the low door to the attic.
    m.wall(
        RIBBED,
        U(GABLE),
        [SW, NE],
        [0.0, EAVES],
        &[
            [0.2, 1.2, 0.0, 2.13],
            [-0.05, 1.0, STOREY, STOREY + 2.13],
            [-3.2, -2.1, 3.87, 5.13],
        ],
        Ribs,
    );
    m.wall(RIBBED, U(TERRACE), [SW, NE], [2.0 * STOREY, EAVES], &[ATTIC_DOOR], Ribs);
    // The tower's side to the house. Its lower part ends in the parapet of the fifth floor.
    let fifth = 4.0 * STOREY + 1.0;
    let near = [
        [0.3, 1.3, 0.0, 2.13],
        [0.3, 1.3, STOREY, STOREY + 2.13],
        [-0.95, 0.15, 2.0 * STOREY, 2.0 * STOREY + 2.13],
        FOURTH_WINDOW,
    ];
    m.wall(RIBBED, U(NEAR), SHAFT, [0.0, SHAFT_TOP], &[], Capped);
    m.wall(RIBBED, U(NEAR), [SHAFT[1], HIGH], [0.0, fifth], &near, Capped);
    m.wall(
        RIBBED,
        U(NEAR),
        [HIGH, END],
        [0.0, HIGH_TOP],
        &[[2.5, 3.47, 0.0, 2.13], [4.66, 5.54, 5.0 * STOREY, 20.0]],
        Capped,
    );
    // Its outer side, along the stairs.
    let far = [
        [1.0, 1.97, 2.0 * STOREY, 2.0 * STOREY + 2.13],
        [1.0, 1.97, 4.0 * STOREY, 20.0],
    ];
    m.wall(RIBBED, U(FAR), SHAFT, [0.0, SHAFT_TOP], &[], Capped);
    m.wall(RIBBED, U(FAR), [SHAFT[1], HIGH], [0.0, fifth], &far, Capped);
    m.wall(
        RIBBED,
        U(FAR),
        [HIGH, END],
        [0.0, HIGH_TOP],
        &[[5.6, 6.5, 5.0 * STOREY, 20.0]],
        Capped,
    );
    m.wall(RIBBED, V(SHAFT[0]), [NEAR, FAR], [0.0, SHAFT_TOP], &[], Capped);
    m.wall(
        RIBBED,
        V(END),
        [NEAR, FAR],
        [0.0, HIGH_TOP],
        &[[4.75, 5.6, 5.0 * STOREY, 20.0], [6.6, 7.57, 5.0 * STOREY, 20.0]],
        Capped,
    );
    for (a, b) in [
        ([5.6, FAR], [6.5, FAR]),
        ([4.66, NEAR], [5.54, NEAR]),
        ([END, 4.75], [END, 5.6]),
        ([END, 6.6], [END, 7.57]),
    ] {
        m.chains(a, b, 5.0 * STOREY);
    }
    for (a, b) in [([NE, -9.72], [NE, -8.6]), ([SW, -9.65], [SW, -8.6])] {
        m.chains(a, b, STOREY);
    }
    for (at, heights) in [
        ([NE, NW], [0.0, low]),
        ([SW, NW], [0.0, low]),
        ([NE, GABLE], [STOREY, EAVES - 0.1]),
        ([SW, GABLE], [STOREY, EAVES - 0.1]),
        ([SHAFT[0], NEAR], [0.0, SHAFT_TOP]),
        ([SHAFT[0], FAR], [0.0, SHAFT_TOP]),
        ([SHAFT[1], NEAR], [fifth, SHAFT_TOP]),
        ([SHAFT[1], FAR], [fifth, SHAFT_TOP]),
        ([HIGH, NEAR], [fifth, HIGH_TOP]),
        ([HIGH, FAR], [fifth, HIGH_TOP]),
        ([END, NEAR], [0.0, HIGH_TOP]),
        ([END, FAR], [0.0, HIGH_TOP]),
    ] {
        m.corner(at, heights);
    }
}

fn roofs(m: &mut Works) {
    // The top of the shaft.
    m.put(
        STEEL,
        [SHAFT[0] + 0.05, NEAR + 0.05, SHAFT[1] - 0.05, FAR - 0.05],
        [SHAFT_TOP - 0.35, SHAFT_TOP - 0.25],
    );
    // The rails round the pitched roof, for practice on it, with chains between them at the eaves.
    let on = |u: f32| {
        if u < RIDGE[0] {
            EAVES + (RIDGE[1] - EAVES) * (u - SW) / (RIDGE[0] - SW)
        } else {
            EAVES + (RIDGE[1] - EAVES) * (NE - u) / (NE - RIDGE[0])
        }
    };
    for v in [GABLE + 0.08, TERRACE - 0.08] {
        for u in [SW, NE] {
            m.rail([u, v], [RIDGE[0], v], [on(u), on(RIDGE[0])]);
        }
    }
    for u in [SW, NE] {
        m.rail([u, GABLE + 0.08], [u, GABLE + 1.55], [EAVES; 2]);
        m.rail([u, TERRACE - 1.6], [u, TERRACE - 0.08], [EAVES; 2]);
        m.chains([u, GABLE + 1.55], [u, TERRACE - 1.6], EAVES);
        let red = if u < 0.0 {
            [u - 0.13, GABLE, u - 0.09, TERRACE]
        } else {
            [u + 0.09, GABLE, u + 0.13, TERRACE]
        };
        m.put(RED, red, [EAVES - 0.2, EAVES - 0.02]);
    }
    // The posts of the roof over the deck, and the braces between them.
    let [u0, v0, u1, v1] = COVER_PLAN;
    let ends = [u0 + 0.3, (u0 + u1) / 2.0 + 0.05, u1 - 0.15];
    for v in [v0 + 0.24, v1 - 0.34] {
        for u in ends {
            m.solid(
                STEEL,
                [u - 0.05, v - 0.05, u + 0.05, v + 0.05],
                [5.0 * STOREY, COVER[0]],
            );
        }
        m.bar(STEEL, m.at([ends[0], v], 16.3), m.at([ends[1], v], COVER[0]), 0.05);
        m.bar(STEEL, m.at([ends[2], v], 16.3), m.at([ends[1], v], COVER[0]), 0.05);
    }
    // Floodlights at its corners and on the shaft.
    for ([u, v], h) in [
        ([u1 + 0.12, v0], COVER[0]),
        ([u1 + 0.12, v1], COVER[0]),
        ([u0 - 0.12, v0], COVER[0]),
        ([u0 - 0.12, v1], COVER[0]),
        ([SHAFT[0], NEAR], 16.35),
        ([SHAFT[0], FAR], 16.35),
    ] {
        m.put(BLACK, [u - 0.16, v - 0.06, u + 0.16, v + 0.06], [h - 0.1, h + 0.2]);
        m.put(STEEL, [u - 0.03, v - 0.03, u + 0.03, v + 0.03], [h - 0.4, h - 0.1]);
    }
}

/// The leaves of black steel that stand open beside and below the windows, or are shut.
fn shutters(m: &mut Works) {
    let (upper, below) = ([3.87, 5.13], [2.62, 3.84]);
    let front = [
        ([0.0, 1.03], upper),
        ([2.12, 3.15], upper),
        ([1.05, 2.1], below),
        ([-3.08, -2.05], upper),
        ([-5.25, -4.22], upper),
        ([-4.2, -3.1], below),
        ([1.1, 2.05], [0.75, 2.1]),
        ([-5.3, -4.28], [0.6, 2.1]),
    ];
    for ([a, b], heights) in front {
        m.put(BLACK, [NE + 0.09, a, NE + 0.13, b], heights);
    }
    m.put(C(0xd3d0c3), [NE + 0.09, -9.85, NE + 0.13, -8.76], [0.75, 2.05]);
    let back = [
        ([-6.25, -5.22], upper),
        ([-5.2, -4.07], below),
        ([-3.0, -1.96], upper),
        ([-1.94, -0.86], below),
        ([1.13, 2.4], upper),
        ([-8.57, -7.47], [0.65, 2.1]),
        ([-5.2, -4.07], [0.65, 2.1]),
    ];
    for ([a, b], heights) in back {
        m.put(BLACK, [SW - 0.13, a, SW - 0.09, b], heights);
    }
    m.put(BLACK, [-4.25, GABLE - 0.13, -3.22, GABLE - 0.09], upper);
    m.put(BLACK, [-1.15, GABLE - 0.13, -0.1, GABLE - 0.09], [6.05, 6.85]);
    m.put(C(0xd3d0c3), [0.27, NEAR - 0.13, 1.2, NEAR - 0.09], [9.7, 11.1]);
    // Those of the deck hang below its gaps.
    let hung = [5.0 * STOREY - 1.15, 5.0 * STOREY - 0.05];
    for [a, b] in [[4.75, 5.6], [6.6, 7.57]] {
        m.put(BLACK, [END + 0.09, a, END + 0.13, b], hung);
    }
    m.put(BLACK, [4.66, NEAR - 0.13, 5.54, NEAR - 0.09], hung);
    m.put(BLACK, [5.6, FAR + 0.09, 6.5, FAR + 0.13], hung);
    // The low door to the attic stands open on the terrace.
    m.solid(
        BLACK,
        [ATTIC_DOOR[1], TERRACE + 0.1, ATTIC_DOOR[1] + 0.05, TERRACE + 1.1],
        [6.05, 6.85],
    );
    // The window that can be forced has a frame of orange, with a bar across.
    let [a, b, low, high] = FRONT[2];
    let u = [NE - 0.09, NE + 0.09];
    for (v, h) in [
        ([a, a + 0.07], [low, high]),
        ([b - 0.07, b], [low, high]),
        ([a, b], [low, low + 0.07]),
        ([a, b], [high - 0.07, high]),
        ([a, b], [(low + high) / 2.0 - 0.03, (low + high) / 2.0 + 0.03]),
    ] {
        m.put(C(0xd9481c), [u[0], v[0] + 0.005, u[1], v[1] - 0.005], h);
    }
    // The words on the emblem and on the sign over the entrance.
    for (text, mat, [u, v], h, pixel) in [
        ("MACON-BIBB COUNTY", Mat::Maroon, [NE + 0.15, -1.05], 3.4, 0.022),
        ("TRAINING ACADEMY", Mat::Maroon, [NE + 0.15, -1.05], 2.45, 0.025),
        ("FIRE DEPT.", Mat::Trim, [END + 0.155, 6.1], 10.52, 0.02),
        ("CLASS 1", Mat::Trim, [END + 0.125, 6.1], 9.95, 0.03),
    ] {
        let (at, out) = (m.frame.at(u, v), m.frame.u);
        m.m.sign(text, mat, at, BASE + h, out, pixel);
    }
    // The inlet for a hose, of brass, by the corner of the tower.
    m.put(RED, [6.1, FAR + 0.05, 6.35, FAR + 0.09], [0.5, 0.75]);
    m.solid(C(0xb08a3e), [6.15, FAR + 0.09, 6.3, FAR + 0.32], [0.55, 0.7]);
}

/// The stairs of galvanised steel at the end of the tower: landings by turns at its two ends, from 3 to 12 m up.
fn outer_stairs(m: &mut Works) {
    let (near, far) = ([0.9, FAR + 0.08, 2.1, 10.2], [-4.4, FAR + 0.08, -3.2, 10.2]);
    let steel = [Mat::Steel; 2];
    for (plan, levels) in [(near, [2, 4]), (far, [1, 3])] {
        for level in levels {
            let h = level as f32 * STOREY;
            m.floor(plan, h, 0.12, steel);
            let outer = if plan[0] > 0.0 { plan[2] } else { plan[0] };
            m.rail([plan[0], 10.17], [plan[2], 10.17], [h; 2]);
            m.rail([outer, plan[1]], [outer, 10.17], [h; 2]);
        }
    }
    m.rail([near[0], FAR + 0.1], [near[0], 9.15], [4.0 * STOREY; 2]);
    let (inner, outer) = (8.65, 9.68);
    for level in 0..4 {
        let from = if level == 0 { -0.2 } else { level as f32 * STOREY };
        let to = (level + 1) as f32 * STOREY;
        // Whoever goes up the inner flights has the wall on the right.
        if level % 2 == 0 {
            m.flight([near[0], inner], [far[2], inner], 0.98, [from, to], [true, false]);
        } else {
            m.flight([far[2], outer], [near[0], outer], 0.98, [from, to], [true, true]);
        }
    }
    for u in [-4.35, -3.25, 0.95, 2.05] {
        m.solid(STEEL, [u - 0.07, 10.2, u + 0.07, 10.34], [-0.3, 13.0]);
        m.put(STEEL, [u - 0.18, 10.08, u + 0.18, 10.46], [-0.3, -0.17]);
    }
    // The flight up the back of the house, to the second burn room.
    m.flight([-5.03, -0.55], [-5.03, 3.2], 1.0, [-0.17, STOREY], [false, true]);
    m.floor([-5.6, 3.2, SW - 0.06, 4.44], STOREY, 0.12, steel);
    m.rail([-5.57, 3.2], [-5.57, 4.4], [STOREY; 2]);
    m.rail([-5.57, 4.4], [SW - 0.08, 4.4], [STOREY; 2]);
    m.solid(STEEL, [-5.6, 3.22, -5.5, 3.32], [-0.3, STOREY - 0.12]);
}

/// The well of the stairs in the hall.
const WELL: [f32; 4] = [-0.25, -0.5, 0.85, 2.6];
const ATTIC_DOOR: [f32; 4] = [-0.6, 0.5, 2.0 * STOREY, 6.85];

fn inner_stairs(m: &mut Works) {
    // From the hall to the second floor.
    m.flight([0.3, -1.9], [0.3, WELL[3]], 1.0, [0.0, STOREY], [true, true]);
    let [u0, v0, u1, v1] = WELL;
    for (a, b) in [([u0, v0], [u0, v1]), ([u1, v0], [u1, v1]), ([u0, v0], [u1, v0])] {
        m.rail(a, b, [STOREY; 2]);
    }
    // In the tower, with a landing halfway: up along the house side, and back along the outer side.
    let (landing, half, up, back) = (3.4, 5.8, 5.17, 7.41);
    for level in 0..4 {
        let h = level as f32 * STOREY;
        m.floor([HIGH, NEAR, landing, FAR], h + STOREY, 0.12, [Mat::Steel; 2]);
        m.floor([half, NEAR, END, FAR], h + STOREY / 2.0, 0.12, [Mat::Steel; 2]);
        m.flight([landing, up], [half, up], 1.1, [h, h + STOREY / 2.0], [false, true]);
        m.flight(
            [half, back],
            [landing, back],
            1.1,
            [h + STOREY / 2.0, h + STOREY],
            [false, true],
        );
        m.rail([half, up + 0.6], [half, back - 0.6], [h + STOREY / 2.0; 2]);
        let from = if level == 3 { NEAR + 0.08 } else { up + 0.6 };
        m.rail([landing, from], [landing, back - 0.6], [h + STOREY; 2]);
    }
    // The steep steps from the fifth floor to the deck are in the open.
    m.inside = false;
    m.flight(
        [0.2, 6.8],
        [HIGH, 6.8],
        0.96,
        [4.0 * STOREY, 5.0 * STOREY],
        [true, true],
    );
    m.inside = true;
}

fn doors(m: &Works) -> Vec<Door> {
    let (u, v) = ([1.0, 0.0], [0.0, 1.0]);
    let back = |[a, b]: [f32; 2]| [-a, -b];
    vec![
        m.door("training_front_a", [NE, -0.08], back(v), u, 0.0, 0.98),
        m.door("training_front_b", [NE, -2.07], v, u, 0.0, 0.98),
        m.door("training_burn_room", [-2.94, NW], u, back(v), 0.0, 0.96),
        m.door("training_back", [SW, -3.02], v, back(u), 0.0, 1.04),
        m.door("training_tower", [3.44, NEAR], back(u), back(v), 0.0, 0.91),
        m.door("training_back_stairs", [SW, 4.32], back(v), u, STOREY, 1.01),
        m.door("training_low_roof", [0.97, GABLE], back(u), v, STOREY, 0.99),
        m.door("training_terrace", [-0.92, NEAR], u, back(v), 2.0 * STOREY, 1.04),
        m.door("training_stairs", [1.03, FAR], u, back(v), 2.0 * STOREY, 0.91),
    ]
}

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let mut m = Works::new(FRAME, BASE);
    all(&mut m);
    m
});

pub fn all_doors() -> Vec<Door> {
    doors(&WORKS)
}

/// The house and the tower: the yard is cut away under their floors, as the county's model has a hump there.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    [[SW, NW, NE, NEAR], [SHAFT[0], NEAR, END, FAR]]
        .map(|plan| (FRAME.rect(plan), BASE))
        .to_vec()
}

const TOPS: [([f32; 4], f32); 5] = [
    ([SW, NW, NE, GABLE], STOREY + 1.0),
    ([SW, GABLE, NE, TERRACE], RIDGE[1]),
    ([SW, TERRACE, NE, NEAR], 7.0),
    ([SHAFT[0], NEAR, HIGH, FAR], SHAFT_TOP),
    ([HIGH, NEAR, END, FAR], COVER[1]),
];

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    TOPS.map(|(plan, top)| (FRAME.rect(plan), BASE + top)).to_vec()
}

/// A roof of two slopes: its top, and its underside a hand lower.
fn pitched(s: &mut Scene, corners: [[[f32; 3]; 4]; 2], [top, under]: [Ink; 2]) {
    let at = |[u, v, h]: [f32; 3], less: f32| WORKS.at([u, v], h - less);
    for slope in corners {
        let middle = slope.map(|p| at(p, 0.0)).iter().sum::<Vec3>() / 4.0;
        sheet3(s, top, &slope.map(|p| at(p, 0.0)), middle + Vec3::Y * 9.0);
        sheet3(s, under, &slope.map(|p| at(p, 0.08)), middle - Vec3::Y * 9.0);
    }
}

/// What its openings show while its rooms are not there, storey by storey: the house, the tower, and above the open fifth floor the shaft and the stairs.
fn dark(s: &mut Scene) {
    let tower = [SHAFT[0], NEAR, END, FAR];
    let mut storeys = vec![
        ([SW, NW, NE, NEAR], 0.0, CEILING),
        ([SW, GABLE, NE, NEAR], STOREY, STOREY + CEILING),
        ([SW, GABLE, NE, TERRACE], 2.0 * STOREY, EAVES - 0.05),
    ];
    storeys.extend((0..4).map(|i| i as f32 * STOREY).map(|h| (tower, h, h + CEILING)));
    storeys.extend([
        ([SHAFT[0], NEAR, SHAFT[1], FAR], 4.0 * STOREY, SHAFT_TOP - 0.4),
        ([HIGH, NEAR, END, FAR], 4.0 * STOREY, 4.0 * STOREY + CEILING),
    ]);
    for (plan, low, high) in storeys {
        s.dark(&[plan], 0.2, [BASE + low, BASE + high], |u, v| FRAME.at(u, v));
    }
}

pub fn draw(s: &mut Scene) {
    WORKS.draw(s);
    dark(s);
    // The pitched roof and its gables.
    let (a, b) = (GABLE - 0.1, TERRACE + 0.1);
    let slope = |u: f32, to: f32| [[u, a, EAVES], [to, a, RIDGE[1]], [to, b, RIDGE[1]], [u, b, EAVES]];
    pitched(
        s,
        [slope(SW - 0.12, RIDGE[0]), slope(NE + 0.12, RIDGE[0])],
        [C(0x3a3f45), C(0x8a7452)],
    );
    for v in [GABLE, TERRACE] {
        for side in [-1.0, 1.0] {
            let at = |u: f32, h: f32| WORKS.at([u, v + side * 0.05], h);
            let corners = [at(SW, EAVES), at(NE, EAVES), at(RIDGE[0], RIDGE[1] - 0.09)];
            sheet3(s, RIBBED, &corners, WORKS.at([0.0, v + side * 9.0], EAVES));
        }
        let out = if v == GABLE { -0.13 } else { 0.13 };
        for u in [SW, NE] {
            let ends = [
                WORKS.at([u, v + out], EAVES - 0.1),
                WORKS.at([RIDGE[0], v + out], RIDGE[1] - 0.1),
            ];
            super::super::five_star_stadium::beam(s, RED, ends[0], ends[1], 0.18, 0.04);
        }
    }
    // The roof over the deck.
    let [u0, v0, u1, v1] = COVER_PLAN;
    let ridge = (v0 + v1) / 2.0;
    let slope = |v: f32| {
        [
            [u0, v, COVER[0]],
            [u1, v, COVER[0]],
            [u1, ridge, COVER[1]],
            [u0, ridge, COVER[1]],
        ]
    };
    pitched(s, [slope(v0), slope(v1)], [C(0xb3babd), C(0x9da3a5)]);
    emblem(s);
    sign(s);
}

/// The round emblem of the fire department on the tower. The figures on it are left out.
fn emblem(s: &mut Scene) {
    let out = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);
    let face = Face::new(WORKS.at([END + 0.1, 6.1], 0.0), out);
    let (y, dark, gold) = (11.45, C(0x15192b), C(0xb98a35));
    let plate = [
        [-1.2, 9.95],
        [-0.85, 9.7],
        [0.85, 9.7],
        [1.2, 9.95],
        [1.0, 10.5],
        [-1.0, 10.5],
    ];
    poly(
        s,
        gold,
        face,
        &plate.map(|[u, v]| [u * 1.04, if v < 10.0 { v - 0.05 } else { v }]),
        0.0,
    );
    poly(s, dark, face, &plate, 0.01);
    disc(s, gold, face, [0.0, y], 1.2, 0.02);
    disc(s, RED, face, [0.0, y], 1.13, 0.03);
    ring(s, C(0xeceae4), face, [0.0, y], 0.72, 0.8, [0.03, 0.04]);
    disc(s, dark, face, [0.0, y], 0.72, 0.045);
    // A helmet, in place of the figures.
    let mut helmet = circle(0.0, y - 0.05, 0.36, 0.0, std::f32::consts::PI, 10);
    helmet.extend([[-0.55, y - 0.12], [-0.5, y - 0.2], [0.5, y - 0.2], [0.55, y - 0.12]]);
    poly(s, gold, face, &helmet, 0.06);
}

/// The white sign with an arched top over the entrance.
fn sign(s: &mut Scene) {
    let out = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);
    let face = Face::new(WORKS.at([NE + 0.1, -1.05], 0.0), out);
    let mut board = circle(0.0, 0.7, 3.15, 1.0389, 2.1027, 12);
    board.extend([[-1.6, 2.24], [1.6, 2.24]]);
    poly(s, C(0xecebe6), face, &board, 0.03);
    for (v, half) in [(3.0, 1.1), (2.92, 0.95), (2.84, 0.8)] {
        panel(
            s,
            if v == 2.92 { C(0x23262e) } else { RED },
            face,
            [-half, half],
            [v, v + 0.03],
            0.04,
        );
    }
    disc(s, C(0x8f959a), face, [0.0, 2.96], 0.24, 0.05);
}
