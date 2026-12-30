//! The walls of boards, the windows with black shutters, the roofs and the chimneys.

use super::*;
use super::{
    grounds::{FLOOR, PORCH},
    rooms::{self, ROOMS, outside},
};
use crate::city::world::facade::{Gap, Sash, glazed};

/// The chimneys on the west wall, as how far back they are and their tops, and the one on the back wall.
pub const WEST: [(f32, f32); 3] = [(2.9, 45.0), (7.9, 45.6), (13.4, 43.4)];
/// The one on the east wall, in line with the first of those: a photo of 1908 shows it over the gable, and h03 its top.
pub const EAST_CHIMNEY: (f32, f32) = (2.9, 45.0);

fn chimney_parts() -> [([f32; 4], f32); 5] {
    let west = |(b, top): (f32, f32)| ([-7.5, b - 0.55, -6.8, b + 0.55], top);
    [
        west(WEST[0]),
        west(WEST[1]),
        west(WEST[2]),
        ([5.0, 18.2, 6.1, 18.8], 43.6),
        (
            [6.8, EAST_CHIMNEY.0 - 0.55, 7.22, EAST_CHIMNEY.0 + 0.55],
            EAST_CHIMNEY.1,
        ),
    ]
}

/// The shadows under the boards of a wall.
fn boards(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2]) {
    let count = ((high - low) / 0.24) as usize;
    for i in 0..count {
        let v = low + i as f32 * 0.24;
        slab(s, LINE, f, [u0, u1], [v, v + 0.03], [0.0, 0.02]);
    }
}

/// A sash window with panes in rows of three, and black shutters.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], shutter: f32) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.12, u + half + 0.12],
        [foot - 0.05, top + 0.14],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - half, u + half], [foot, top], 0.06);
    let rows = if top - foot > 1.6 { 6 } else { 4 };
    for i in 1..rows {
        let v = foot + (top - foot) * i as f32 / rows as f32;
        let thick = if i * 2 == rows { 0.03 } else { 0.012 };
        slab(s, WHITE, f, [u - half, u + half], [v - thick, v + thick], [0.06, 0.08]);
    }
    for way in [-1.0, 1.0] {
        let x = u + way * half / 3.0;
        slab(s, WHITE, f, [x - 0.012, x + 0.012], [foot, top], [0.06, 0.08]);
        if shutter > 0.0 {
            let (a, b) = (u + way * (half + 0.13), u + way * (half + 0.13 + shutter));
            slab(s, BLACK, f, [a.min(b), a.max(b)], [foot, top + 0.05], [0.0, 0.07]);
            for v in [foot + 0.08, (foot + top) / 2.0, top - 0.1] {
                slab(
                    s,
                    C(0x33383a),
                    f,
                    [a.min(b) + 0.04, a.max(b) - 0.04],
                    [v, v + 0.05],
                    [0.07, 0.085],
                );
            }
        }
    }
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.18, u + half + 0.18],
        [foot - 0.13, foot - 0.05],
        [0.0, 0.08],
    );
}

/// The openings of a room in one of its sides, as places on an outer wall whose own `u` runs `turn` times as the room's.
fn gaps(room: usize, side: usize, turn: f32) -> Vec<Gap> {
    ROOMS[room]
        .holes
        .iter()
        .filter(|h| h.side == side)
        .map(|h| h.gap(turn))
        .collect()
}

/// A window that can be seen through, of nine panes over nine, with its frame, its sill and black shutters.
fn sash(s: &mut Scene, f: Face, o: &Gap, shutter: f32) {
    glazed(
        s,
        f,
        o,
        0.1,
        Sash {
            frame: WHITE,
            glass: M(Mat::ClearGlass),
            panes: [3, 3],
            blind: None,
        },
    );
    let (a, b) = (o.u - o.half, o.u + o.half);
    for u in [[a - 0.12, a], [b, b + 0.12]] {
        slab(s, WHITE, f, u, [o.foot - 0.05, o.top() + 0.14], [0.0, 0.05]);
    }
    slab(s, WHITE, f, [a, b], [o.top(), o.top() + 0.14], [0.0, 0.05]);
    slab(
        s,
        WHITE,
        f,
        [a - 0.18, b + 0.18],
        [o.foot - 0.13, o.foot - 0.05],
        [0.0, 0.08],
    );
    slab(s, WHITE, f, [a, b], [o.foot - 0.05, o.foot], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        if shutter > 0.0 {
            let (p, q) = (o.u + way * (o.half + 0.13), o.u + way * (o.half + 0.13 + shutter));
            slab(s, BLACK, f, [p.min(q), p.max(q)], [o.foot, o.top() + 0.05], [0.0, 0.07]);
            for v in [o.foot + 0.08, (o.foot + o.top()) / 2.0, o.top() - 0.1] {
                slab(
                    s,
                    C(0x33383a),
                    f,
                    [p.min(q) + 0.04, p.max(q) - 0.04],
                    [v, v + 0.05],
                    [0.07, 0.085],
                );
            }
        }
    }
}

/// The outer walls below, with their openings.
fn walls(s: &mut Scene) {
    let site = site();
    let low = 34.5;
    let window = |g: &&Gap| g.foot > rooms::FLOOR + 0.1 && g.half > 0.3;
    // The street side has the openings of the hall too.
    let front: Vec<Gap> = [2, 0, 4].into_iter().flat_map(|r| gaps(r, 1, 1.0)).collect();
    let f = site.facing(0.0);
    outside(s, f, [MAIN[0], MAIN[2]], [low, FRONT_EAVE], &front);
    for g in front.iter().filter(window) {
        sash(s, f, g, 0.46);
    }
    // West: the parlour, the dining room and the room at the back. The boards run past the chimneys.
    let f = site.left(MAIN[0]);
    let west: Vec<Gap> = [2, 3].into_iter().flat_map(|r| gaps(r, 0, -1.0)).collect();
    outside(s, f, [-MAIN[3], 0.0], [low, FRONT_EAVE], &west);
    let back = gaps(6, 0, -1.0);
    outside(s, f, [-LOW[3], -LOW[1]], [low, 37.4], &back);
    for g in west.iter().filter(window) {
        sash(s, f, g, 0.24);
    }
    for g in back.iter().filter(window) {
        sash(s, f, g, 0.0);
    }
    let f = site.right(MAIN[2]);
    let east: Vec<Gap> = [4, 5].into_iter().flat_map(|r| gaps(r, 2, 1.0)).collect();
    outside(s, f, [0.0, MAIN[3]], [low, FRONT_EAVE], &east);
    let f = site.behind(LOW[3]);
    let back = gaps(6, 3, -1.0);
    outside(s, f, [-LOW[2], -LOW[0]], [low, 37.4], &back);
    for g in &back {
        sash(s, f, g, 0.38);
    }
    // The part of two storeys, whose front is inside the house.
    for (f, u) in [
        (site.left(REAR[0]), [-REAR[3], -REAR[1]]),
        (site.right(REAR[2]), [REAR[1], REAR[3]]),
        (site.behind(REAR[3]), [-REAR[2], -REAR[0]]),
    ] {
        slab(s, WHITE, f, u, [FOOT, 40.8], [-0.12, 0.0]);
    }
    let f = site.facing(REAR[1]);
    slab(s, WHITE, f, [MAIN[2], REAR[2]], [FOOT, 40.8], [-0.12, 0.0]);
    slab(s, WHITE, f, [REAR[0], MAIN[2]], [BACK_EAVE - 0.3, 40.8], [-0.12, 0.0]);
}

pub fn draw(s: &mut Scene) {
    walls(s);
    front(s);
    ends(s);
    roofs(s);
    middle_gable(s);
    for u in [-3.75, 3.75] {
        dormer(s, u);
    }
    behind(s);
    for (part, top) in chimney_parts() {
        chimney(s, part, top);
    }
}

fn front(s: &mut Scene) {
    let (f, _) = side(MAIN, Way::Street);
    // The door is a real one. The frame is round it and the narrow window on each side.
    for u in [[-1.15, -1.0], [-0.66, -0.52], [0.52, 0.66], [1.0, 1.15]] {
        slab(s, WHITE, f, u, [FLOOR, 36.75], [0.0, 0.06]);
    }
    slab(s, WHITE, f, [-1.15, 1.15], [36.75, 36.95], [0.0, 0.06]);
    slab(s, WHITE, f, [-1.3, 1.3], [36.95, 37.15], [0.0, 0.14]);
    for way in [-1.0, 1.0] {
        let u = way * 0.83;
        panel(s, M(Mat::ClearGlass), f, [u - 0.17, u + 0.17], [35.35, 36.75], -0.06);
        slab(s, WHITE, f, [u - 0.17, u + 0.17], [FLOOR, 35.35], [0.0, 0.06]);
        slab(
            s,
            LINE,
            f,
            [u - 0.15, u + 0.15],
            [FLOOR + 0.15, FLOOR + 0.75],
            [0.06, 0.075],
        );
        // Bronze plates, and lamps, on the boards beside it.
        slab(
            s,
            C(0x4a3d2c),
            f,
            [way * 1.62 - 0.17, way * 1.62 + 0.17],
            [FLOOR + 1.35, FLOOR + 1.6],
            [0.0, 0.04],
        );
        slab(
            s,
            BLACK,
            f,
            [way * 1.62 - 0.07, way * 1.62 + 0.07],
            [FLOOR + 1.8, FLOOR + 2.1],
            [0.0, 0.16],
        );
    }
}

/// The outline of an end wall above the eaves: the back of the roof was raised for more room upstairs.
fn gable(along: &impl Fn(f32) -> f32) -> Vec<[f32; 2]> {
    [
        (0.0, FRONT_EAVE - 0.01),
        (RIDGE_AT, RIDGE - 0.1),
        (MAIN[3], BACK_EAVE - 0.1),
        (MAIN[3], FRONT_EAVE - 0.01),
    ]
    .map(|(b, y)| [along(b), y])
    .to_vec()
}

fn ends(s: &mut Scene) {
    for way in [Way::West, Way::East] {
        let (f, along) = side(MAIN, way);
        prism(s, WHITE, f, &gable(&along), [-0.2, 0.0]);
        for i in 0..13 {
            // Above the eaves each board ends at the slope in front.
            let v = 38.2 + i as f32 * 0.24;
            let from = (v - FRONT_EAVE) / (RIDGE - 0.15 - FRONT_EAVE) * RIDGE_AT + 0.05;
            let to = if v < BACK_EAVE - 0.2 {
                MAIN[3]
            } else {
                MAIN[3] - (v - BACK_EAVE + 0.2) * 3.2
            };
            if to > from {
                let (a, b) = (along(from), along(to));
                slab(s, LINE, f, [a.min(b), a.max(b)], [v, v + 0.03], [0.0, 0.02]);
            }
        }
        for b in [4.7, 9.4] {
            window(s, f, along(b), 0.4, [38.6, 39.9], 0.36);
        }
    }
}

fn roofs(s: &mut Scene) {
    let lip = 0.45;
    let (left, right) = (MAIN[0] - lip, MAIN[2] + lip);
    let slope = (RIDGE - FRONT_EAVE) / RIDGE_AT;
    let low = |b: f32| FRONT_EAVE + b * slope;
    sheet(
        s,
        SHINGLE,
        &[
            at(left, low(-0.1), -0.1),
            at(right, low(-0.1), -0.1),
            at(right, RIDGE, RIDGE_AT),
            at(left, RIDGE, RIDGE_AT),
        ],
    );
    let back = |b: f32| RIDGE + (BACK_EAVE - RIDGE) * (b - RIDGE_AT) / (MAIN[3] - RIDGE_AT);
    // Shingles, then a flatter part of metal.
    for (paint, b0, b1) in [(SHINGLE, RIDGE_AT, 7.2), (TIN, 7.2, MAIN[3] + 0.3)] {
        sheet(
            s,
            paint,
            &[
                at(left, back(b0), b0),
                at(right, back(b0), b0),
                at(right, back(b1), b1),
                at(left, back(b1), b1),
            ],
        );
    }
    // White boards along the slopes of both ends, with their undersides.
    for way in [Way::West, Way::East] {
        let (f, along) = side(MAIN, way);
        for (a, b) in [
            ((0.0, FRONT_EAVE), (RIDGE_AT, RIDGE)),
            ((RIDGE_AT, RIDGE), (MAIN[3] + 0.3, back(MAIN[3] + 0.3))),
        ] {
            bar(
                s,
                WHITE,
                f,
                [along(a.0), a.1 - 0.17],
                [along(b.0), b.1 - 0.17],
                0.24,
                [0.0, lip],
            );
        }
    }
    // The raised wall of the upper floor, with its windows over the low part.
    let (f, along) = side(MAIN, Way::Back);
    slab(s, WHITE, f, [-6.8, 6.8], [FRONT_EAVE - 0.02, BACK_EAVE], [-0.2, 0.0]);
    boards(s, f, [along(2.5), along(-6.8)], [37.7, 39.9]);
    for u in [-5.2, -2.6, 0.8] {
        window(s, f, along(u), 0.4, [38.5, 39.8], 0.36);
    }
    slab(
        s,
        WHITE,
        f,
        [-7.1, 7.1],
        [BACK_EAVE - 0.35, BACK_EAVE - 0.12],
        [0.0, 0.26],
    );

    // The porch roof leans on the front wall.
    let (u0, u1, edge) = (PORCH[0] - 0.4, PORCH[2] + 0.4, PORCH[1] - 0.45);
    sheet(
        s,
        SHINGLE,
        &[
            at(u0, 37.42, edge),
            at(u1, 37.42, edge),
            at(u1, 38.16, 0.0),
            at(u0, 38.16, 0.0),
        ],
    );
    cuboid(s, WHITE, [u0, u1], [37.2, 37.4], [edge, 0.0]);
    cuboid(
        s,
        WHITE,
        [PORCH[0], PORCH[2]],
        [36.9, 37.2],
        [PORCH[1] + 0.04, PORCH[1] + 0.36],
    );
    for (u, way) in [(PORCH[0], 1.0), (PORCH[2], -1.0)] {
        let inner = u + way * 0.32;
        cuboid(
            s,
            WHITE,
            [u.min(inner), u.max(inner)],
            [36.9, 37.2],
            [PORCH[1] + 0.36, 0.0],
        );
        let (f, along) = side(
            [u.min(u0 + 0.2), PORCH[1], u.max(u1 - 0.2), 0.0],
            if way > 0.0 { Way::West } else { Way::East },
        );
        tri(
            s,
            WHITE,
            [
                f.p(along(edge), 37.4, 0.0),
                f.p(along(0.0), 37.4, 0.0),
                f.p(along(0.0), 38.13, 0.0),
            ],
            f.out,
        );
    }
}

/// The steep gable over the door, with a star cut in its boards.
fn middle_gable(s: &mut Scene) {
    let (half, peak, foot) = (1.7, 41.65, 38.05);
    let (f, _) = side(MAIN, Way::Street);
    let f = f.moved(0.0, 0.0, 0.06);
    let slope = (RIDGE - FRONT_EAVE) / RIDGE_AT;
    prism(
        s,
        WHITE,
        f,
        &[[-half, foot], [half, foot], [0.0, peak - 0.08]],
        [-0.3, 0.0],
    );
    for i in 1..13 {
        let v = foot + i as f32 * 0.24;
        let reach = half * (1.0 - (v - foot) / (peak - foot)) - 0.12;
        slab(s, LINE, f, [-reach, reach], [v, v + 0.03], [0.0, 0.02]);
    }
    let meets = (peak - FRONT_EAVE) / slope;
    let wide = half + 0.22;
    let low = foot - 0.35;
    for way in [-1.0, 1.0] {
        sheet(
            s,
            SHINGLE,
            &[
                at(way * wide, low + 0.12, -0.38),
                at(0.0, peak + 0.06, -0.38),
                at(0.0, peak + 0.06, meets),
                at(way * wide, FRONT_EAVE - 0.08, 0.0),
            ],
        );
        bar(s, WHITE, f, [way * wide, low], [0.0, peak - 0.05], 0.22, [0.0, 0.3]);
        // Small teeth under the boards.
        for i in 1..12 {
            let t = i as f32 / 12.0;
            let (u, v) = (way * wide * (1.0 - t), low + (peak - low) * t - 0.3);
            slab(s, WHITE, f, [u - 0.05, u + 0.05], [v - 0.08, v + 0.08], [0.02, 0.1]);
        }
    }
    window(s, f, 0.0, 0.42, [38.35, 39.75], 0.38);
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let (x, y) = (a.cos() * 0.16, a.sin() * 0.16);
        bar(s, C(0x9ea09c), f, [-x, 40.35 - y], [x, 40.35 + y], 0.035, [0.02, 0.035]);
    }
}

fn dormer(s: &mut Scene, u: f32) {
    let slope = (RIDGE - FRONT_EAVE) / RIDGE_AT;
    let (b, half, eave, peak) = (0.75, 0.62, 40.05, 40.75);
    let (f, _) = side([u - half, b, u + half, b + 2.0], Way::Street);
    let foot = FRONT_EAVE + b * slope - 0.05;
    let (eave_back, peak_back) = ((eave - FRONT_EAVE) / slope - b, (peak - FRONT_EAVE) / slope - b);
    slab(s, WHITE, f, [-half, half], [foot, eave], [-0.1, 0.0]);
    // Its cheeks end on the roof, so that nothing hangs into the rooms below.
    for way in [-1.0, 1.0] {
        let cheek = [
            f.p(way * half, foot, 0.0),
            f.p(way * half, eave, 0.0),
            f.p(way * half, eave, -eave_back),
        ];
        tri(s, WHITE, cheek, f.right * way);
    }
    prism(
        s,
        WHITE,
        f,
        &[[-half, eave - 0.01], [half, eave - 0.01], [0.0, peak - 0.05]],
        [-0.3, 0.0],
    );
    window(s, f.moved(0.0, 0.0, 0.01), 0.0, 0.33, [foot + 0.18, eave - 0.1], 0.24);
    for way in [-1.0, 1.0] {
        let low = eave - 0.2;
        sheet(
            s,
            SHINGLE,
            &[
                f.p(way * (half + 0.18), low, 0.22),
                f.p(0.0, peak, 0.22),
                f.p(0.0, peak, -peak_back),
                f.p(way * (half + 0.18), low, -(low - FRONT_EAVE) / slope + b),
            ],
        );
        bar(
            s,
            WHITE,
            f,
            [way * (half + 0.2), low - 0.07],
            [0.0, peak - 0.06],
            0.14,
            [0.02, 0.2],
        );
    }
}

fn behind(s: &mut Scene) {
    // The roofs of the long low part, the sun room and the stoop, and the part of two storeys.
    cuboid(
        s,
        DARK_ROOF,
        [LOW[0] - 0.25, LOW[2]],
        [37.35, 37.6],
        [LOW[1], LOW[3] + 0.25],
    );
    cuboid(
        s,
        DARK_ROOF,
        [EAST[0], EAST[2] + 0.2],
        [37.55, 37.75],
        [EAST[1] - 0.2, EAST[3] + 0.2],
    );
    cuboid(
        s,
        DARK_ROOF,
        [STOOP[0] - 0.2, STOOP[2]],
        [36.95, 37.15],
        [STOOP[1] + 0.26, STOOP[3] + 0.2],
    );
    let (u, ridge, eave) = ((REAR[0] + REAR[2]) / 2.0, 41.8, 40.8);
    for (edge, way) in [(REAR[0], -1.0), (REAR[2], 1.0)] {
        let lip = edge + way * 0.35;
        sheet(
            s,
            DARK_ROOF,
            &[
                at(lip, eave - 0.1, REAR[1] - 0.6),
                at(lip, eave - 0.1, REAR[3] + 0.3),
                at(u, ridge, REAR[3] + 0.3),
                at(u, ridge, REAR[1] - 0.6),
            ],
        );
        let face = if way < 0.0 { Way::West } else { Way::East };
        let (f, _) = side(REAR, face);
        slab(s, WHITE, f, [-3.65, 3.65], [eave - 0.32, eave - 0.12], [0.0, 0.3]);
    }
    let half = (REAR[2] - REAR[0]) / 2.0;
    let (f, along) = side(REAR, Way::Back);
    prism(
        s,
        WHITE,
        f,
        &[[-half, eave - 0.01], [half, eave - 0.01], [0.0, ridge - 0.08]],
        [-0.2, 0.0],
    );
    boards(s, f, [-half, half], [33.6, 40.5]);
    for u in [3.6, 7.0] {
        window(s, f, along(u), 0.42, [34.9, 36.6], 0.36);
        window(s, f, along(u), 0.42, [38.3, 39.8], 0.36);
    }
    let (f, along) = side(REAR, Way::East);
    boards(s, f, [-3.65 + 0.75, 3.65], [33.6, 40.5]);
    for b in [13.2, 16.2] {
        window(s, f, along(b), 0.42, [34.9, 36.6], 0.36);
        window(s, f, along(b), 0.42, [38.3, 39.8], 0.36);
    }
    let (f, _) = side(STOOP, Way::Back);
    slab(s, WHITE, f, [-0.55, 0.55], [33.3, 35.5], [0.0, 0.05]);
    slab(s, C(0x36433c), f, [-0.45, 0.45], [33.3, 35.4], [0.05, 0.08]);
}

/// White-painted brick with a wider top.
fn chimney(s: &mut Scene, [u0, b0, u1, b1]: [f32; 4], top: f32) {
    let brick = C(0xdedcd4);
    let narrow: f32 = 0.17;
    let back = b0 > 18.0;
    let shoulder = 38.6;
    cuboid(s, brick, [u0, u1], [FOOT, shoulder], [b0, b1]);
    let inset = if back { [narrow, 0.0] } else { [0.0, narrow] };
    cuboid(
        s,
        brick,
        [u0 + inset[0], u1 - inset[0]],
        [shoulder, top],
        [b0 + inset[1], b1 - inset[1]],
    );
    cuboid(
        s,
        C(0xc9c6bc),
        [u0 - 0.05, u1 + 0.05],
        [shoulder - 0.05, shoulder + 0.12],
        [b0 - 0.05, b1 + 0.05],
    );
    cuboid(
        s,
        C(0xc9c6bc),
        [u0 + inset[0] - 0.07, u1 - inset[0] + 0.07],
        [top - 0.3, top - 0.05],
        [b0 + inset[1] - 0.07, b1 - inset[1] + 0.07],
    );
}
