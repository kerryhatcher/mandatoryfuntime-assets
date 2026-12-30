//! The brick, the windows, the roofs and the two towers.

use super::*;

const DARK_GLASS: Ink = C(0x2d3136);
const LEADS: Ink = C(0x8a867a);
/// The places of the windows along the sides, with a brick pier between each two.
pub const BAYS: [f32; 6] = [1.7, 4.7, 7.7, 10.7, 13.7, 16.7];
/// From the sill to the point of the windows of the sanctuary, and half their width.
pub const SIDE: [f32; 2] = [31.4, 34.0];
pub const SIDE_HALF: f32 = 0.55;
/// The recess of the organ: half its width, where its arch begins, and how far that rises.
pub const RECESS: [f32; 3] = [2.45, 32.3, 1.9];
/// How far in the ways into the rooms of the towers are.
pub const TO_TOWERS: f32 = -1.7;
pub const TO_TOWERS_SIZE: [f32; 2] = [0.55, 2.15];

pub fn build(m: &mut Model) {
    let brick = Mat::RedBrick;
    let half = THICK / 2.0;
    let mut wall = |a: [f32; 2], b: [f32; 2], [low, high]: [f32; 2], openings: &[[f32; 4]]| {
        m.wall(
            brick,
            SITE.at(a[0], a[1]),
            SITE.at(b[0], b[1]),
            THICK,
            low,
            high,
            openings,
        )
    };
    let way = |from: f32, half: f32, tall: f32| [from - half, from + half, FLOOR - 0.06, FLOOR + tall];
    let whole = |top: f32| [FOOT, top];
    // The middle of the front, and its gable like stairs.
    wall(
        [WEST[2], V0 + half],
        [EAST[0], V0 + half],
        whole(40.6),
        &[way(MIDDLE - WEST[2], DOORWAY[0], DOORWAY[1])],
    );
    wall([MIDDLE - 2.1, V0 + half], [MIDDLE + 2.1, V0 + half], [40.6, 41.4], &[]);
    wall(
        [MIDDLE - 1.15, V0 + half],
        [MIDDLE + 1.15, V0 + half],
        [41.4, 42.9],
        &[],
    );
    // The sides, and the back with the recess of the organ in it.
    wall([U0 + half, WEST[3]], [U0 + half, V1], whole(SIDES), &[]);
    wall([U1 - half, EAST[3]], [U1 - half, V1], whole(SIDES), &[]);
    let from = MIDDLE - U0 - THICK;
    wall(
        [U0 + THICK, V1 - half],
        [U1 - THICK, V1 - half],
        whole(EAVES),
        &[[from - RECESS[0], from + RECESS[0], FLOOR, RECESS[1] + RECESS[2]]],
    );
    // Between the vestibule and the sanctuary.
    let v = NAVE - half;
    wall(
        [WEST[2], v],
        [EAST[0], v],
        whole(EAVES),
        &[way(MIDDLE - WEST[2], 0.85, 2.4)],
    );
    for (tower, top, inner) in [(WEST, RIM, WEST[2] - half), (EAST, SHOULDER, EAST[0] + half)] {
        let [u0, v0, u1, v1] = tower;
        wall([u0, v0 + half], [u1, v0 + half], whole(top), &[]);
        wall([u0, v1 - half], [u1, v1 - half], whole(top), &[]);
        let sides = [u0 + half, u1 - half];
        for u in sides {
            let opening = [way(TO_TOWERS - v0 - THICK, TO_TOWERS_SIZE[0], TO_TOWERS_SIZE[1])];
            wall(
                [u, v0 + THICK],
                [u, v1 - THICK],
                whole(top),
                if u == inner { &opening } else { &[] },
            );
        }
    }
    let [u0, v0, u1, v1] = BELFRY;
    let up = [SHOULDER, CORNICE];
    wall([u0, v0 + half], [u1, v0 + half], up, &[]);
    wall([u0, v1 - half], [u1, v1 - half], up, &[]);
    for u in [u0 + half, u1 - half] {
        wall([u, v0 + THICK], [u, v1 - THICK], up, &[]);
    }
    let [u0, v0, u1, v1] = APSE;
    wall([u0, v1 - half], [u1, v1 - half], whole(35.5), &[]);
    for u in [u0 + half, u1 - half] {
        wall([u, v0], [u, v1 - THICK], whole(35.5), &[]);
    }
    m.solid(
        brick,
        SITE.plan([ANNEX[0] + 0.01, ANNEX[1] + 0.01, ANNEX[2], ANNEX[3]]),
        FOOT,
        30.1,
    );
}

/// The outline of a pointed opening, from its sill up.
pub fn pointed(u: f32, half: f32, [sill, top]: [f32; 2]) -> Vec<[f32; 2]> {
    let mut line = head(u, half, top, half * 1.6);
    line.extend([[u + half, sill], [u - half, sill]]);
    line
}

/// The line of its pointed head. `rise` is from where the sides end to the point.
pub fn head(u: f32, half: f32, top: f32, rise: f32) -> Vec<[f32; 2]> {
    arch(u, half, top - rise, rise, 8)
}

/// What a pointed window is filled with.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    /// Coloured glass, which is dark from the street, with a pattern of pale leads.
    Leaded,
    Plain,
    Louvres,
}

/// A pointed window under a hood of brick, on a stone sill.
fn lancet(s: &mut Scene, f: Face, u: f32, half: f32, [sill, top]: [f32; 2], fill: Fill) {
    let rise = half * 1.6;
    let spring = top - rise;
    let edge = (half * 0.2).min(0.07);
    poly(
        s,
        if fill == Fill::Louvres { C(0x1c1a19) } else { DARK_GLASS },
        f,
        &pointed(u, half, [sill, top]),
        0.015,
    );
    band(
        s,
        BROWN,
        f,
        &head(u, half - edge, top - edge * 1.4, rise - edge * 1.4),
        &head(u, half, top, rise),
        [0.0, 0.05],
    );
    for side in [-1.0, 1.0] {
        let at = u + side * (half - edge / 2.0);
        slab(
            s,
            BROWN,
            f,
            [at - edge / 2.0, at + edge / 2.0],
            [sill, spring],
            [0.0, 0.05],
        );
    }
    slab(
        s,
        STONE,
        f,
        [u - half - 0.12, u + half + 0.12],
        [sill - 0.13, sill],
        [0.0, 0.11],
    );
    band(
        s,
        RAISED,
        f,
        &head(u, half + 0.04, top + 0.05, rise + 0.05),
        &head(u, half + 0.2, top + 0.27, rise + 0.27),
        [0.0, 0.06],
    );
    let inner = half - edge;
    match fill {
        Fill::Leaded => {
            for i in 0..3 {
                let y = sill + (spring - sill) * (i as f32 + 0.5) / 3.0;
                ring(s, LEADS, f, [u, y], inner * 0.5, inner * 0.5 + 0.022, [0.015, 0.03]);
                disc(s, C([0x7a5a3a, 0x4f6a6d, 0x7c4037][i]), f, [u, y], inner * 0.42, 0.02);
            }
            for y in [sill + (spring - sill) / 3.0, sill + (spring - sill) * 2.0 / 3.0, spring] {
                slab(
                    s,
                    BROWN,
                    f,
                    [u - inner, u + inner],
                    [y - 0.014, y + 0.014],
                    [0.015, 0.036],
                );
            }
        }
        Fill::Louvres => {
            let count = ((top - 0.35 - sill) / 0.16) as usize;
            for i in 0..count {
                let y = sill + 0.05 + i as f32 * 0.16;
                // They get shorter in the pointed head.
                let above = ((y + 0.07 - spring) / rise).max(0.0);
                let wide = inner * (1.0 - above * above * 0.95 - above * 0.05);
                slab(s, C(0x3c3733), f, [u - wide, u + wide], [y, y + 0.07], [0.015, 0.05]);
            }
        }
        Fill::Plain => {}
    }
}

/// A white stone at the point of an arch.
fn keystone(s: &mut Scene, f: Face, u: f32, y: f32, size: f32) {
    prism(
        s,
        WHITE,
        f,
        &[
            [u - size * 0.3, y - size * 0.5],
            [u + size * 0.3, y - size * 0.5],
            [u + size * 0.55, y + size * 0.45],
            [u - size * 0.55, y + size * 0.45],
        ],
        [0.0, 0.1],
    );
}

/// The pointed light with diamond panes over a door, and the hood round both.
fn doorway(s: &mut Scene, f: Face, u: f32, half: f32, foot: f32, stone: bool) {
    let low = foot + DOORWAY[1];
    let (rise, top) = (half * 1.3 + 0.1, low + half * 1.3 + 0.12);
    let outline = arch(u, half, low + 0.02, rise, 8);
    let mut glass = outline.clone();
    glass.extend([[u + half, low], [u - half, low]]);
    poly(s, C(0x20242a), f, &glass, 0.012);
    let count = 5;
    for i in 1..count * 2 {
        // Leads both ways, each no longer than the glass is high there.
        let at = u - half + half * i as f32 / count as f32;
        for side in [-1.0f32, 1.0] {
            let reach = |t: f32| at + side * t;
            let mut t = 0.0;
            while t < rise && (reach(t) - u).abs() < half * (1.0 - ((t + 0.05) / rise).powi(2)) {
                t += 0.04;
            }
            if t > 0.1 {
                bar(
                    s,
                    LEADS,
                    f,
                    [at, low + 0.03],
                    [reach(t), low + 0.03 + t],
                    0.012,
                    [0.012, 0.022],
                );
            }
        }
    }
    slab(s, BROWN, f, [u - half, u + half], [low - 0.03, low + 0.07], [0.0, 0.06]);
    band(
        s,
        BROWN,
        f,
        &arch(u, half - 0.06, low + 0.02, rise - 0.08, 8),
        &outline,
        [0.0, 0.05],
    );
    for (i, out) in [0.03, 0.2].into_iter().enumerate() {
        band(
            s,
            RAISED,
            f,
            &arch(u, half + out, low - 0.1, rise + out + 0.1, 8),
            &arch(u, half + out + 0.13, low - 0.1, rise + out + 0.25, 8),
            [0.0, 0.05 + 0.035 * i as f32],
        );
    }
    if stone {
        keystone(s, f, u, top + 0.27, 0.36);
    }
}

/// A door that stays shut, brown with panels.
fn shut(s: &mut Scene, f: Face, u: f32, half: f32, foot: f32, leaves: usize) {
    let wide = half / leaves as f32;
    for i in 0..leaves {
        let at = u - half + wide * (2 * i + 1) as f32;
        leaf(
            s,
            f,
            [at, wide - 0.012],
            [foot, foot + DOORWAY[1] - 0.02],
            [BROWN, C(0x472a1d)],
        );
    }
}

/// Rows of raised brick along a wall.
fn courses(s: &mut Scene, f: Face, across: [f32; 2], rows: &[f32], tall: f32) {
    for &y in rows {
        slab(s, RAISED, f, across, [y, y + tall], [0.0, 0.05]);
    }
}

/// Small bricks that stand out in a row, below an edge.
fn teeth(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: f32) {
    let count = ((b - a) / 0.3) as usize;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        slab(s, RAISED, f, [u - 0.07, u + 0.07], [y, y + 0.22], [0.0, 0.09]);
    }
}

pub fn draw(s: &mut Scene) {
    middle(s);
    west(s);
    east(s);
    sides(s);
    roofs(s);
    back(s);
}

fn middle(s: &mut Scene) {
    let f = SITE.facing(V0);
    let (a, b) = (WEST[2], EAST[0]);
    doorway(s, f, MIDDLE, DOORWAY[0], FLOOR, true);
    for side in [-1.0, 1.0] {
        let at = MIDDLE + side * (DOORWAY[0] + 0.05);
        slab(
            s,
            BROWN,
            f,
            [at - 0.05, at + 0.05],
            [FLOOR, FLOOR + DOORWAY[1]],
            [0.0, 0.06],
        );
        crate::city::world::facade::wall_lantern(s, f, MIDDLE + side * 1.35, FLOOR + 1.95);
        // The name is parted by the white stone.
        for (word, y, off) in [(["HOLSEY", "TEMPLE"], 33.62, 0.86), (["CME", "CHURCH"], 33.27, 0.86)] {
            s.letters(
                Mat::Charcoal,
                word[(side > 0.0) as usize],
                f.p(MIDDLE + side * off, y, 0.03),
                f.right,
                f.out,
                0.031,
            );
        }
    }
    slab(
        s,
        C(0x2b2a28),
        f,
        [MIDDLE + 1.55, MIDDLE + 1.9],
        [FLOOR + 1.05, FLOOR + 1.35],
        [0.0, 0.03],
    );
    // The row of seven small windows on one long sill.
    slab(s, STONE, f, [a, b], [34.42, 34.56], [0.0, 0.12]);
    teeth(s, f, [a, b], 34.18);
    for i in -3..=3 {
        lancet(s, f, MIDDLE + i as f32 * 0.68, 0.16, [34.7, 35.85], Fill::Plain);
    }
    let at = [MIDDLE, 37.2];
    disc(s, DARK_GLASS, f, at, 0.42, 0.015);
    ring(s, BROWN, f, at, 0.36, 0.44, [0.0, 0.05]);
    ring(s, RAISED, f, at, 0.44, 0.7, [0.0, 0.07]);
    courses(s, f, [a, b], &[38.6, 39.9], 0.08);
    // Caps on the stairs of the gable.
    for (half, y) in [(2.1, 41.4), (1.15, 42.9)] {
        SITE.cuboid(
            s,
            RAISED,
            [MIDDLE - half - 0.04, MIDDLE + half + 0.04],
            [y - 0.1, y + 0.03],
            [V0 - 0.05, V0 + THICK + 0.04],
        );
    }
    for (from, to) in [(a, MIDDLE - 2.1), (MIDDLE + 2.1, b)] {
        SITE.cuboid(s, RAISED, [from, to], [40.52, 40.63], [V0 - 0.05, V0 + THICK + 0.04]);
    }
}

fn west(s: &mut Scene) {
    let [u0, v0, u1, v1] = WEST;
    let (front, side) = (SITE.facing(v0), SITE.left(u0));
    let foot = map::ground(SITE.at(-6.1, v0 - 0.3)).max(FLOOR - 0.35);
    doorway(s, front, -6.1, 0.55, foot, true);
    shut(s, front, -6.1, 0.55, foot, 1);
    for (f, middle, across) in [(front, (u0 + u1) / 2.0, [u0, u1]), (side, -(v0 + v1) / 2.0, [-v1, -v0])] {
        for off in [-0.8, 0.8] {
            lancet(s, f, middle + off, 0.3, [34.3, 36.6], Fill::Leaded);
        }
        courses(s, f, across, &[32.0, 37.7, 38.0, 38.9, 39.2, 40.4], 0.08);
        teeth(s, f, across, 40.75);
        // Flat piers at the corners.
        for at in [across[0] + 0.35, across[1] - 0.35] {
            slab(s, BRICK, f, [at - 0.35, at + 0.35], [FOOT, RIM], [0.0, 0.12]);
        }
    }
    // The crack, filled with pale mortar in steps along the bricks.
    let mut p: [f32; 2] = [-6.05, 33.35];
    for i in 0..10 {
        let next = [
            p[0] + if i % 2 == 0 { 0.11 } else { 0.0 } - if i == 4 { 0.16 } else { 0.0 },
            p[1] + if i % 2 == 0 { 0.0 } else { 0.16 },
        ];
        let [a, b, c, d] = [
            p[0].min(next[0]),
            p[0].max(next[0]),
            p[1].min(next[1]),
            p[1].max(next[1]),
        ];
        slab(
            s,
            C(0xb9aa98),
            front,
            [a - 0.025, b + 0.025],
            [c - 0.025, d + 0.025],
            [0.0, 0.012],
        );
        p = next;
    }
    // Battlements, with a pier at each corner. The one beside the gable is the tallest.
    for (u, v, top) in [(u0, v0, 42.1), (u1, v0, PIERS), (u0, v1, 42.1), (u1, v1, 42.1)] {
        let (u, v) = (
            if u == u0 { u + 0.35 } else { u - 0.35 },
            if v == v0 { v + 0.35 } else { v - 0.35 },
        );
        SITE.cuboid(
            s,
            BRICK,
            [u - 0.42, u + 0.42],
            [RIM - 0.3, top - 0.1],
            [v - 0.42, v + 0.42],
        );
        SITE.cuboid(s, RAISED, [u - 0.47, u + 0.47], [top - 0.1, top], [v - 0.47, v + 0.47]);
    }
    for t in [0.36, 0.64] {
        let (u, v) = (u0 + (u1 - u0) * t, v0 + (v1 - v0) * t);
        for v in [v0 + THICK / 2.0, v1 - THICK / 2.0] {
            SITE.cuboid(s, BRICK, [u - 0.36, u + 0.36], [RIM, RIM + 0.55], [v - 0.25, v + 0.25]);
        }
        for u in [u0 + THICK / 2.0, u1 - THICK / 2.0] {
            SITE.cuboid(s, BRICK, [u - 0.25, u + 0.25], [RIM, RIM + 0.55], [v - 0.36, v + 0.36]);
        }
    }
    // The grey roof sunk between its walls.
    let inner = [u0 + THICK, v0 + THICK, u1 - THICK, v1 - THICK];
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    SITE.hip(
        s,
        C(0x74777a),
        inner,
        [u - 0.05, v - 0.05, u + 0.05, v + 0.05],
        [38.8, 40.3],
    );
}

fn east(s: &mut Scene) {
    let [u0, v0, u1, v1] = EAST;
    let (front, side) = (SITE.facing(v0), SITE.right(u1));
    let foot = map::ground(SITE.at(4.5, v0 - 0.3)).max(FLOOR - 0.5);
    doorway(s, front, 4.5, 0.72, foot, false);
    shut(s, front, 4.5, 0.72, foot, 2);
    for (f, middle, across) in [(front, (u0 + u1) / 2.0, [u0, u1]), (side, (v0 + v1) / 2.0, [v0, v1])] {
        for off in [-0.66, 0.66] {
            lancet(s, f, middle + off, 0.4, [34.5, 37.0], Fill::Leaded);
        }
        courses(s, f, across, &[32.0, 34.0], 0.1);
        for at in [across[0] + 0.35, across[1] - 0.35] {
            slab(
                s,
                BRICK,
                f,
                [at - 0.35, at + 0.35],
                [FOOT, SHOULDER - 0.35],
                [0.0, 0.15],
            );
            slab(
                s,
                RAISED,
                f,
                [at - 0.38, at + 0.38],
                [SHOULDER - 0.35, SHOULDER - 0.22],
                [0.0, 0.19],
            );
        }
    }
    // The pair of windows below, on the side.
    for off in [-0.66, 0.66] {
        lancet(s, side, (v0 + v1) / 2.0 + off, 0.4, [30.6, 32.9], Fill::Leaded);
    }
    SITE.cuboid(
        s,
        RAISED,
        [u0 - 0.05, u1 + 0.05],
        [SHOULDER - 0.02, SHOULDER + 0.1],
        [v0 - 0.05, v1 + 0.05],
    );
    // The upper part: a lattice of brick, two openings with louvres on each side, and small arches under the cornice.
    let [u0, v0, u1, v1] = BELFRY;
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    for (f, middle) in [
        (SITE.facing(v0), u),
        (SITE.right(u1), v),
        (SITE.left(u0), -v),
        (SITE.behind(v1), -u),
    ] {
        let half = 2.25;
        courses(s, f, [middle - half, middle + half], &[37.95, 38.6], 0.08);
        let step = 0.4;
        for i in 0..10 {
            let a = middle - 2.0 + i as f32 * step;
            bar(s, RAISED, f, [a, 38.05], [a + step, 38.58], 0.07, [0.0, 0.04]);
            bar(s, RAISED, f, [a + step, 38.05], [a, 38.58], 0.07, [0.0, 0.036]);
        }
        for off in [-0.68, 0.68] {
            lancet(s, f, middle + off, 0.42, [39.05, 41.8], Fill::Louvres);
        }
        teeth(s, f, [middle - half, middle + half], 42.95);
        courses(s, f, [middle - half, middle + half], &[42.6], 0.1);
    }
    let around =
        |s: &mut Scene, half: f32, y: [f32; 2]| SITE.cuboid(s, WHITE, [u - half, u + half], y, [v - half, v + half]);
    around(s, 2.42, [CORNICE - 0.3, CORNICE]);
    around(s, 2.6, [CORNICE, CORNICE + 0.3]);
    let square = |half: f32| [u - half, v - half, u + half, v + half];
    // The spire flares at its foot.
    let roof = C(0x5d4438);
    SITE.hip(s, roof, square(2.72), square(1.75), [CORNICE + 0.3, 45.6]);
    SITE.hip(s, roof, square(1.75), square(0.06), [45.6, 53.4]);
    let p = SITE.at(u, v);
    lathe(
        s,
        WHITE,
        [p.x, p.y],
        &[(53.3, 0.14), (53.5, 0.16), (53.6, 0.05)],
        8,
        0.0,
    );
    let f = SITE.facing(v);
    slab(s, WHITE, f, [u - 0.045, u + 0.045], [53.55, 54.7], [-0.045, 0.045]);
    slab(s, WHITE, f, [u - 0.34, u + 0.34], [54.2, 54.29], [-0.045, 0.045]);
}

fn sides(s: &mut Scene) {
    for (f, way) in [(SITE.right(U1), 1.0), (SITE.left(U0), -1.0)] {
        let across = if way > 0.0 { [NAVE, V1] } else { [-V1, -NAVE] };
        for v in BAYS {
            lancet(s, f, way * v, SIDE_HALF, SIDE, Fill::Leaded);
            keystone(s, f, way * v, SIDE[1] + 0.3, 0.3);
            // Low windows of the level below, as far as the ground lets them show.
            let sill = 27.75;
            if v > 4.0 && !(way < 0.0 && (v - 9.8).abs() < 2.5) {
                poly(s, DARK_GLASS, f, &pointed_low(way * v, 0.42, [sill, sill + 1.0]), 0.015);
                band(
                    s,
                    RAISED,
                    f,
                    &arch(way * v, 0.44, sill + 0.78, 0.24, 6),
                    &arch(way * v, 0.62, sill + 0.78, 0.42, 6),
                    [0.0, 0.05],
                );
                slab(
                    s,
                    STONE,
                    f,
                    [way * v - 0.5, way * v + 0.5],
                    [sill - 0.1, sill],
                    [0.0, 0.07],
                );
            }
        }
        // A pier between each two windows, and at the end.
        for i in 0..BAYS.len() {
            let v = way * (BAYS[i] + 1.5).min(V1 - 0.36);
            slab(s, BRICK, f, [v - 0.35, v + 0.35], [FOOT, SIDES - 0.45], [0.0, 0.2]);
            slab(
                s,
                STONE,
                f,
                [v - 0.37, v + 0.37],
                [SIDES - 0.45, SIDES - 0.36],
                [0.0, 0.23],
            );
        }
        teeth(s, f, across, SIDES - 0.32);
        courses(s, f, across, &[SIDES - 0.09], 0.08);
    }
    // The white gutters on top of the brick beside the roof.
    SITE.cuboid(
        s,
        WHITE,
        [U0 + 0.02, U0 + THICK - 0.02],
        [SIDES, SIDES + 0.05],
        [NAVE + 0.02, V1],
    );
    SITE.cuboid(
        s,
        WHITE,
        [U1 - THICK + 0.02, U1 - 0.02],
        [SIDES, SIDES + 0.05],
        [NAVE + 0.02, V1],
    );
    // A red pipe down the western side.
    SITE.cuboid(
        s,
        C(0x9b3b27),
        [U0 - 0.13, U0 - 0.01],
        [25.5, SIDES],
        [V1 - 0.95, V1 - 0.83],
    );
    // The way in from the covered passage. It stays shut.
    let f = SITE.left(U0);
    let ground = map::ground(SITE.at(U0 - 0.5, 9.8));
    slab(s, WHITE, f, [-10.35, -9.25], [ground - 0.2, ground + 2.15], [0.0, 0.05]);
    slab(
        s,
        C(0x6f6a60),
        f,
        [-10.25, -9.35],
        [ground - 0.2, ground + 2.05],
        [0.05, 0.07],
    );
}

/// A low opening under a flat arch.
fn pointed_low(u: f32, half: f32, [sill, top]: [f32; 2]) -> Vec<[f32; 2]> {
    let mut line = arch(u, half, top - 0.22, 0.22, 6);
    line.extend([[u + half, sill], [u - half, sill]]);
    line
}

fn roofs(s: &mut Scene) {
    let paint = [SHINGLE, BROWN];
    let (a, b) = (U0 + THICK - 0.02, U1 - THICK + 0.02);
    let middle = (a + b) / 2.0;
    SITE.gable(
        s,
        [SHINGLE, BROWN, BRICK],
        [a, NAVE, b, V1 + 0.2],
        true,
        [EAVES, RIDGE],
        0.2,
    );
    // Over the vestibule, between the towers.
    let fall = (RIDGE - EAVES) / (b - middle);
    let y = |u: f32| RIDGE - (u - middle).abs() * fall;
    for (u, edge) in [(WEST[2], WEST[2]), (EAST[0], EAST[0])] {
        SITE.slope(
            s,
            paint,
            &[
                [middle, RIDGE, V0 + THICK],
                [middle, RIDGE, NAVE],
                [edge, y(u), NAVE],
                [edge, y(u), V0 + THICK],
            ],
        );
    }
    SITE.cuboid(
        s,
        SHINGLE,
        [middle - 0.1, middle + 0.1],
        [RIDGE - 0.05, RIDGE + 0.04],
        [V0 + THICK, V1 + 0.2],
    );
    for (u, v) in [(-3.4, 12.6), (-4.6, 7.2)] {
        let p = SITE.at(u, v);
        lathe(
            s,
            C(0x3a3431),
            [p.x, p.y],
            &[(y(u) - 0.1, 0.06), (y(u) + 0.3, 0.06), (y(u) + 0.31, 0.01)],
            8,
            0.0,
        );
    }
    let [u0, v0, u1, v1] = APSE;
    SITE.hip(
        s,
        SHINGLE,
        [u0 - 0.15, v0, u1 + 0.15, v1 + 0.15],
        [u0 + 0.6, v0, u1 - 0.6, v1 - 0.6],
        [35.4, 36.1],
    );
    let [u0, v0, u1, v1] = ANNEX;
    SITE.slope(
        s,
        [C(0x6d6a66), BROWN],
        &[
            [u0, 30.6, v0],
            [u1 + 0.15, 30.6, v0],
            [u1 + 0.15, 30.12, v1 + 0.2],
            [u0, 30.12, v1 + 0.2],
        ],
    );
}

/// Nothing shows the back at the height of a person: a door and windows are made up, few and plain.
fn back(s: &mut Scene) {
    let f = SITE.behind(ANNEX[3]);
    let ground = map::ground(SITE.at(4.75, ANNEX[3] + 0.4));
    slab(s, WHITE, f, [-5.3, -4.2], [ground - 0.2, ground + 2.2], [0.0, 0.05]);
    slab(s, BROWN, f, [-5.2, -4.3], [ground - 0.2, ground + 2.1], [0.05, 0.07]);
    let f = SITE.behind(APSE[3]);
    for u in [-0.9, 2.5] {
        poly(s, DARK_GLASS, f, &pointed_low(u, 0.45, [26.9, 28.3]), 0.015);
        band(
            s,
            RAISED,
            f,
            &arch(u, 0.47, 28.08, 0.24, 6),
            &arch(u, 0.65, 28.08, 0.42, 6),
            [0.0, 0.05],
        );
        slab(s, STONE, f, [u - 0.55, u + 0.55], [26.78, 26.9], [0.0, 0.1]);
    }
}
