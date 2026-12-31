//! The outside of the brick corner building, number 1090.

use super::*;
use crate::city::world::{
    house::{Paint, Sash, window},
    poplar_parks::lettering,
};

const TRIM: Paint = Paint {
    trim: C(0xe3ddd0),
    shade: C(0xc9c2b2),
    shutter: BLACK,
};
const SASH: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};
/// The windows upstairs: along the front, and along the western side with the short one.
const FRONT: [f32; 8] = [1.5, 3.9, 5.4, 7.6, 9.1, 10.7, 13.2, 14.9];
const WEST: [f32; 6] = [1.6, 3.1, 5.6, 8.1, 10.2, 14.0];
const SHORT: usize = 2;

/// An arched window: a frame, a bar where the arch springs, and a fan of panes over it.
fn arched(s: &mut Scene, f: Face, o: &Gap) {
    let (deep, inner) = ([-0.16, -0.08], o.inset(0.09));
    let line = |g: &Gap| {
        g.head(0.0)
            .into_iter()
            .chain([[g.u + g.half, g.foot], [g.u - g.half, g.foot]])
            .collect::<Vec<_>>()
    };
    slab(
        s,
        CLEAR,
        f,
        [o.u - o.half, o.u + o.half],
        [o.foot, o.spring],
        [-0.125, -0.115],
    );
    poly(s, CLEAR, f, &o.head(0.0), -0.12);
    let (outer, inner) = (line(o), line(&inner));
    for i in 0..outer.len() {
        let k = (i + 1) % outer.len();
        let dz = (i % 2) as f32 * 0.0004;
        prism(
            s,
            DARK,
            f,
            &[outer[i], outer[k], inner[k], inner[i]],
            [deep[0] - dz, deep[1] - dz],
        );
    }
    slab(
        s,
        DARK,
        f,
        [o.u - o.half, o.u + o.half],
        [o.spring - 0.09, o.spring + 0.09],
        [-0.18, -0.02],
    );
    let radius = (o.half.min(o.rise + 0.1)) - 0.05;
    for i in 1..8 {
        let turn = std::f32::consts::PI * i as f32 / 8.0;
        let (c, n) = (turn.cos(), turn.sin());
        bar(
            s,
            DARK,
            f,
            [o.u + 0.18 * c, o.spring + 0.18 * n],
            [o.u + o.half * 0.97 * c, o.spring + radius * n],
            0.035,
            [-0.15, -0.09],
        );
    }
    disc(s, DARK, f, [o.u, o.spring + 0.02], 0.2, -0.07);
    // The keystone.
    prism(
        s,
        PLASTER,
        f,
        &[
            [o.u - 0.13, o.top() + 0.02],
            [o.u + 0.13, o.top() + 0.02],
            [o.u + 0.19, CORNICE[0] - 0.02],
            [o.u - 0.19, CORNICE[0] - 0.02],
        ],
        [0.0, 0.06],
    );
}

/// The cornice with small blocks and gilt brackets, carrying the generic public building name.
fn band(s: &mut Scene, f: Face, [a, b]: [f32; 2], words: f32) {
    let [low, high] = CORNICE;
    slab(s, BLACK, f, [a, b], [low, high - 0.34], [0.0, 0.07]);
    slab(s, BLACK, f, [a, b], [low - 0.06, low + 0.02], [0.0, 0.11]);
    slab(
        s,
        BLACK,
        f,
        [a - 0.05, b + 0.05],
        [high - 0.22, high - 0.1],
        [0.0, 0.26],
    );
    slab(s, BLACK, f, [a - 0.09, b + 0.09], [high - 0.1, high], [0.0, 0.36]);
    let count = ((b - a) / 0.19) as usize;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        slab(
            s,
            BLACK,
            f,
            [u - 0.05, u + 0.05],
            [high - 0.34, high - 0.22],
            [0.0, 0.17],
        );
    }
    for u in [a + 0.17, b - 0.17] {
        slab(
            s,
            BLACK,
            f,
            [u - 0.16, u + 0.16],
            [low - 0.12, high + 0.02],
            [0.0, 0.16],
        );
        slab(s, GILT, f, [u - 0.12, u + 0.12], [low + 0.1, high - 0.36], [0.0, 0.24]);
        disc(s, BLACK, f, [u, high + 0.12], 0.17, 0.2);
    }
    let (tall, text) = (0.34, "BUTTONWOOD STEPS");
    let long = text.len() as f32 * 0.8 * tall;
    let Ink::C(gilt) = GILT else { return };
    lettering(s, gilt, text, tall, 0.045, |x, y| {
        f.p(words - long / 2.0 + x, low + 0.12 + tall - y, 0.09)
    });
    slab(s, PLASTER, f, [a, b], [high, BAND], [-0.2, 0.04]);
    slab(s, PLASTER, f, [a, b], [BAND - 0.1, BAND], [0.0, 0.1]);
}

/// Brick over the band: piers whose courses stand out in turn, battlements, and the higher wall of the tower.
fn brick(s: &mut Scene, f: Face, long: f32, tower: [f32; 2], piers: &[f32]) {
    slab(s, BRICK, f, [0.0, long], [BAND, WALL], [-0.3, 0.0]);
    slab(s, BRICK, f, tower, [WALL, TOWER_WALL], [-0.3, 0.0]);
    let in_tower = |u: f32| u > tower[0] - 0.02 && u < tower[1] + 0.02;
    for &u in piers {
        let top = if in_tower(u) { TOWER_WALL } else { WALL };
        let u = u.clamp(0.36, long - 0.36);
        slab(s, BRICK, f, [u - 0.32, u + 0.32], [BAND, top + 0.7], [-0.28, 0.06]);
        let mut y = BAND + 0.2;
        while y < top {
            slab(s, BRICK, f, [u - 0.35, u + 0.35], [y, y + 0.24], [0.0, 0.12]);
            y += 0.48;
        }
        slab(
            s,
            LINTEL,
            f,
            [u - 0.37, u + 0.37],
            [top + 0.7, top + 0.77],
            [-0.33, 0.12],
        );
    }
    let count = (long / 1.02).round() as usize;
    for i in 0..count {
        let u = long * (i as f32 + 0.5) / count as f32;
        if piers.iter().any(|p| (p.clamp(0.36, long - 0.36) - u).abs() < 0.6) {
            continue;
        }
        let top = if in_tower(u) { TOWER_WALL } else { WALL };
        slab(s, BRICK, f, [u - 0.25, u + 0.25], [top, top + 0.5], [-0.3, 0.0]);
        slab(
            s,
            LINTEL,
            f,
            [u - 0.29, u + 0.29],
            [top + 0.5, top + 0.56],
            [-0.33, 0.04],
        );
    }
}

fn upstairs(s: &mut Scene, f: Face, at: impl Iterator<Item = (f32, bool)>) {
    for (u, short) in at {
        let foot = if short { BAND + 0.95 } else { BAND + 0.12 };
        window(s, &TRIM, f, [u, 0.5], [foot, BAND + 2.05], SASH);
        slab(
            s,
            LINTEL,
            f,
            [u - 0.78, u + 0.78],
            [BAND + 2.19, BAND + 2.45],
            [0.0, 0.09],
        );
    }
}

/// A round window in the tower.
fn eye(s: &mut Scene, f: Face, u: f32) {
    let y = TOWER_WALL - 0.75;
    disc(s, C(0x6b7a80), f, [u, y], 0.3, 0.012);
    ring(s, C(0x4d1f17), f, [u, y], 0.29, 0.42, [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        bar(
            s,
            BLACK,
            f,
            [u - 0.2, y - 0.2 * way],
            [u + 0.2, y + 0.2 * way],
            0.025,
            [0.012, 0.03],
        );
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let (front, west) = (site.facing(0.0), site.right(WIDE));
    let arch = |[u, half]: [f32; 2], foot: f32| Gap::new(u, half, [foot, HEAD], half.min(1.15));
    // The plaster of the front, with its arches, its door and the three narrow openings at the eastern end.
    let ends: Vec<Gap> = [1.15, 2.75, 4.35]
        .iter()
        .map(|&u| Gap::new(u, 0.52, [31.3, 34.9], 0.0))
        .collect();
    let mut holes: Vec<Gap> = ARCHES.iter().map(|&a| arch(a, SILL)).collect();
    holes.push(Gap::new(DOOR, BAY, [FLOOR - 0.12, HEAD + 0.1], 0.0));
    holes.extend(ends.iter().copied());
    brickwork(s, PLASTER, front, [0.0, WIDE], [FOOT, CORNICE[1]], 0.1, &holes);
    for a in ARCHES {
        arched(s, front, &arch(a, SILL));
        // The grey panel under the glass.
        slab(
            s,
            DARK,
            front,
            [a[0] - a[1], a[0] + a[1]],
            [FLOOR - 0.1, SILL - 0.06],
            [0.0, 0.03],
        );
        slab(
            s,
            C(0x7b8085),
            front,
            [a[0] - a[1] - 0.05, a[0] + a[1] + 0.05],
            [SILL - 0.06, SILL + 0.02],
            [-0.08, 0.075],
        );
    }
    for (i, o) in ends.iter().enumerate() {
        let u = [o.u - o.half, o.u + o.half];
        slab(s, DARK, front, u, [o.foot, o.top()], [-0.1, -0.07]);
        let panes = if i == 1 {
            [[32.2, 33.5], [33.75, 34.8]]
        } else {
            [[32.0, 33.6], [33.75, 34.8]]
        };
        for y in panes {
            slab(s, M(Mat::Glass), front, [u[0] + 0.12, u[1] - 0.12], y, [-0.07, -0.06]);
        }
        if i == 1 {
            slab(
                s,
                GILT,
                front,
                [u[1] - 0.16, u[1] - 0.12],
                [32.25, 32.45],
                [-0.07, -0.02],
            );
        }
    }
    for way in [-1.0, 1.0] {
        wall_lantern(s, front, DOOR + way * (BAY + 0.42), FLOOR + 2.5);
    }
    band(s, front, [0.0, WIDE], DOOR);
    brick(s, front, WIDE, [WIDE - TOWER, WIDE], &[0.0, 6.5, WIDE - TOWER, WIDE]);
    upstairs(s, front, FRONT.iter().map(|&u| (u, false)));
    for u in [13.2, 14.9] {
        eye(s, front, u);
    }
    // The side on Orange Street.
    let mut holes = vec![arch(WEST_ARCH, TERRACE)];
    for ([a, b], foot) in [(OPENING, TERRACE), (WINDOW, HIGH_SILL)] {
        holes.push(Gap::new((a + b) / 2.0, (b - a) / 2.0, [foot, HEAD], 0.0));
    }
    brickwork(s, PLASTER, west, [0.0, DEEP], [FOOT, CORNICE[1]], 0.1, &holes);
    arched(s, west, &holes[0]);
    terrace_doors(s, west);
    let [a, b] = WINDOW;
    frame(s, west, [a, b], [HIGH_SILL, HEAD]);
    slab(s, DARK, west, [a, b], [33.8, 33.9], [-0.17, -0.08]);
    slab(s, CLEAR, west, [a, b], [HIGH_SILL, HEAD], [-0.125, -0.115]);
    for v in [OPENING[0] - 0.4, OPENING[1] + 0.4] {
        wall_lantern(s, west, v, TERRACE + 2.0);
    }
    // The door to the stairs, its awning, and the board with names, which is left blank.
    slab(s, DARK, west, [14.35, 15.6], [32.3, 34.6], [0.0, 0.04]);
    slab(s, C(0x43474c), west, [14.47, 15.48], [32.35, 34.5], [0.0, 0.05]);
    for (v, y) in [
        (14.75, [32.5, 33.2]),
        (15.2, [32.5, 33.2]),
        (14.75, [33.35, 34.35]),
        (15.2, [33.35, 34.35]),
    ] {
        slab(s, DARK, west, [v - 0.17, v + 0.17], y, [0.0, 0.06]);
    }
    slab(s, BLACK, west, [13.5, 14.0], [33.3, 34.2], [0.0, 0.03]);
    cloth(s, BLACK, west, [13.1, 15.75], [35.23, 35.04, 34.95], 0.9);
    band(s, west, [0.0, DEEP], 6.4);
    brick(s, west, DEEP, [0.0, TOWER], &[0.0, TOWER, DEEP]);
    upstairs(s, west, WEST.iter().enumerate().map(|(i, &v)| (v, i == SHORT)));
    for v in [1.6, 3.1] {
        eye(s, west, v);
    }
    // The eastern and the southern side: brick over what the neighbours hide. The tower shows over the roof.
    // The brick at the back stands a little further out than the ends of the walls beside it.
    let (east, south) = (site.left(0.0), site.behind(DEEP + 0.012));
    slab(s, PLASTER, east, [-DEEP, 0.0], [FOOT, BAND], [-0.2, 0.0]);
    brick(
        s,
        Face {
            at: east.p(-DEEP, 0.0, 0.0),
            ..east
        },
        DEEP,
        [DEEP + 1.0, DEEP + 1.0],
        &[0.0, 5.6, 11.2, DEEP],
    );
    upstairs(s, east, [-2.8, -8.4, -14.0].into_iter().map(|v| (v, false)));
    slab(s, BRICK, south, [0.02 - WIDE, -0.02], [FOOT, WALL], [-0.3, 0.0]);
    slab(
        s,
        BRICK,
        site.left(WIDE - TOWER),
        [-TOWER, -0.3],
        [ROOF, TOWER_WALL],
        [-0.3, 0.0],
    );
    slab(
        s,
        BRICK,
        site.behind(TOWER),
        [0.3 - WIDE, TOWER - WIDE],
        [ROOF, TOWER_WALL],
        [-0.3, 0.0],
    );
    let [u0, v0, u1, v1] = [0.29, 0.29, WIDE - 0.29, DEEP - 0.29];
    site.level(s, C(0xd2d0cb), &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], ROOF, true);
    // The vent in the middle of the roof, and the chimney at the back.
    let p = Vec2::new(-756.3, 442.7);
    lathe(
        s,
        C(0x77736c),
        [p.x, p.y],
        &[
            (ROOF - 0.05, 0.32),
            (ROOF + 0.45, 0.32),
            (ROOF + 0.5, 0.45),
            (ROOF + 0.7, 0.4),
            (ROOF + 0.8, 0.0),
        ],
        14,
        0.0,
    );
    site.chimney(s, BRICK, [4.2, DEEP - 0.6], [0.9, 0.6], [ROOF, 42.7]);
    // Sloped white-plaster wing retaining wall at the south end of the Orange St frontage (IMG_7117).
    let wing_base = FOOT + 0.6;
    prism(
        s,
        PLASTER,
        front,
        &[
            [WIDE, wing_base],
            [WIDE + 2.6, wing_base],
            [WIDE + 2.6, wing_base + 0.55],
            [WIDE + 0.9, wing_base + 1.85],
            [WIDE, wing_base + 1.85],
        ],
        [DEEP - 0.35, DEEP + 0.05],
    );
    hanging_sign(s, front, west);
}

/// A frame round an opening in the side.
fn frame(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    for u in [[a, a + 0.09], [b - 0.09, b]] {
        slab(s, DARK, f, u, [low, high], [-0.17, -0.06]);
    }
    for y in [[low, low + 0.09], [high - 0.09, high]] {
        slab(s, DARK, f, [a + 0.09, b - 0.09], y, [-0.168, -0.062]);
    }
}

/// The wide opening to the terrace: a pair of glass doors between two broad windows. They stay shut.
fn terrace_doors(s: &mut Scene, f: Face) {
    let [a, b] = OPENING;
    let y = [TERRACE, HEAD];
    frame(s, f, OPENING, y);
    slab(s, CLEAR, f, OPENING, y, [-0.125, -0.115]);
    let middle = (a + b) / 2.0;
    for u in [middle - 0.85, middle, middle + 0.85] {
        slab(s, DARK, f, [u - 0.05, u + 0.05], y, [-0.166, -0.064]);
    }
    for (from, to, count) in [(a, middle - 0.85, 3), (middle + 0.85, b, 3)] {
        for i in 1..count {
            let u = from + (to - from) * i as f32 / count as f32;
            slab(s, DARK, f, [u - 0.015, u + 0.015], y, [-0.15, -0.09]);
        }
    }
    for i in 1..5 {
        let at = y[0] + (y[1] - y[0]) * i as f32 / 5.0;
        slab(s, DARK, f, [a, b], [at - 0.015, at + 0.015], [-0.148, -0.092]);
    }
}

/// The iron arm at the corner with stacked twin white-bordered dark plaques (blank in public;
/// commercial tenant lettering lives in the private appearance layer) (IMG_7117).
fn hanging_sign(s: &mut Scene, front: Face, west: Face) {
    let at = front.p(WIDE, BAND + 0.35, 0.0);
    let out = west.out;
    let arm = |s: &mut Scene, from: Vec3, to: Vec3, thick: f32| {
        let along = (to - from).normalize();
        let side = along.cross(front.out).normalize();
        ink(s, BLACK, |b| {
            b.tilted_block(
                (from + to) / 2.0,
                along,
                side,
                Vec3::new(from.distance(to), thick, thick),
            )
        });
    };
    arm(s, at, at + out * 2.6, 0.06);
    arm(s, at + Vec3::Y * 1.3, at + out * 2.55, 0.015);
    let board = Face {
        at: at + out * 1.5 - Vec3::Y * 1.28,
        ..front
    };
    // Upper and lower stacked charcoal plaques with crisp white inset border trims.
    for [y0, y1] in [[0.62_f32, 1.15], [0.0, 0.52]] {
        slab(s, BLACK, board, [-0.88, 0.88], [y0, y1], [-0.028, 0.028]);
        slab(
            s,
            C(0xebe9e3),
            board,
            [-0.84, 0.84],
            [y0 + 0.035, y1 - 0.035],
            [-0.031, 0.031],
        );
        slab(
            s,
            C(0x23262a),
            board,
            [-0.81, 0.81],
            [y0 + 0.065, y1 - 0.065],
            [-0.034, 0.034],
        );
    }
    // Iron suspension rods from the top arm and connecting the two plaques.
    for u in [-0.62_f32, 0.62] {
        slab(s, BLACK, board, [u - 0.018, u + 0.018], [1.15, 1.28], [-0.018, 0.018]);
        slab(s, BLACK, board, [u - 0.018, u + 0.018], [0.52, 0.62], [-0.018, 0.018]);
    }
    // Generic public stand-in lettering on the twin plaques (commercial signage lives in the private layer).
    for turned in [
        board,
        Face {
            right: -board.right,
            out: -board.out,
            ..board
        },
    ] {
        for (words, y) in [("BUTTONWOOD", 0.80), ("STEPS", 0.18)] {
            let (tall, long) = (0.17, words.len() as f32 * 0.8 * 0.17);
            lettering(s, 0xe2e0da, words, tall, 0.018, |x, h| {
                turned.p(x - long / 2.0, y + tall - h, 0.038)
            });
        }
    }
}
