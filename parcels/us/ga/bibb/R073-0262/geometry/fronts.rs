//! The fronts on Cherry Street and Third Street.

use super::*;

/// From one floor to the next, and the sill of the lowest of the six floors with bays.
pub const STOREY: f32 = 3.37;
const FIRST: f32 = 10.75;
const HIGH: f32 = 1.95;
/// The top of the stone base, the belt over the bays, and the sill of the top floor.
const BASE: f32 = 9.2;
const BELT: f32 = 30.25;
const TOP_SILL: f32 = 30.9;

/// What stands one above another at one place along a front.
#[derive(Clone, Copy, PartialEq)]
enum Tier {
    Bay,
    Pair,
    Slit,
    /// Pairs up to the top floor, without the wide window there.
    Plain,
}
use Tier::*;

/// Metres from the middle of the front on Cherry Street.
const ON_CHERRY: [(f32, Tier); 11] = [
    (-16.5, Bay),
    (-13.2, Slit),
    (-10.3, Pair),
    (-6.4, Bay),
    (-2.5, Pair),
    (0.0, Slit),
    (2.5, Pair),
    (6.4, Bay),
    (10.3, Pair),
    (13.2, Slit),
    (16.5, Bay),
];
/// Metres north of the corner on Third Street. What is past the first of the plain pairs is a guess.
const ON_THIRD: [(f32, Tier); 13] = [
    (3.3, Bay),
    (6.5, Slit),
    (9.7, Bay),
    (13.8, Pair),
    (16.7, Slit),
    (19.6, Pair),
    (24.0, Bay),
    (27.3, Slit),
    (30.6, Bay),
    (35.4, Plain),
    (39.6, Plain),
    (43.0, Slit),
    (46.2, Plain),
];
const ON_NORTH_END: [(f32, Tier); 4] = [(51.4, Plain), (54.4, Slit), (57.4, Plain), (61.4, Plain)];

pub fn draw(s: &mut Scene) {
    let middle = (WEST + THIRD) / 2.0;
    let cherry = Face::new(Vec3::new(middle, 0.0, CHERRY), Vec3::Z);
    let third = Face::new(Vec3::new(THIRD, 0.0, CHERRY), Vec3::X);
    let half = (THIRD - WEST) / 2.0;
    for (u, tier) in ON_CHERRY {
        tier_of(s, cherry, u, tier, PARAPET);
    }
    // Along Third Street, `u` runs from the corner to the north or against it.
    let north = Vec3::NEG_Z.dot(third.right);
    for (u, tier) in ON_THIRD {
        tier_of(s, third, u * north, tier, PARAPET);
    }
    for (u, tier) in ON_NORTH_END {
        tier_of(s, third, u * north, tier, NORTH_PARAPET);
    }
    let span = |a: f32, b: f32| [(a * north).min(b * north), (a * north).max(b * north)];
    trim(s, cherry, [-half, half], PARAPET);
    trim(s, third, span(0.0, CHERRY - STEP), PARAPET);
    trim(s, third, span(CHERRY - STEP, CHERRY - ALLEY), NORTH_PARAPET);
    // The parapets stand over the roof on the other sides as well.
    for [x0, z0, x1, z1] in [
        [WEST, 122.6, WEST + 0.35, CHERRY - 0.4],
        [155.0, STEP, THIRD - 0.4, STEP + 0.35],
    ] {
        cube(s, PLAIN, [x0, x1], [ROOF + 0.64, PARAPET - 0.3], [z0, z1]);
    }
    // Plain windows on the court side of the wing on Third Street.
    let court = Face::new(Vec3::new(155.0, 0.0, 98.0), Vec3::NEG_X);
    for i in 0..10 {
        for floor in 0..8 {
            window(
                s,
                court,
                (i as f32 - 4.5) * 3.1,
                FIRST - STOREY + floor as f32 * STOREY + 0.3,
                [1.0, 1.7],
            );
        }
    }
    // And on the alley.
    let alley = Face::new(Vec3::new(163.0, 0.0, ALLEY), Vec3::NEG_Z);
    for floor in 0..8 {
        for u in [-4.2, 0.0, 4.2] {
            window(s, alley, u, 3.95 + floor as f32 * STOREY, [1.0, 1.75]);
        }
    }
    let west = Face::new(Vec3::new(WEST, 0.0, 126.4), Vec3::NEG_X);
    for floor in 0..7 {
        for u in [-2.0, 2.0] {
            window(s, west, u, FIRST + floor as f32 * STOREY, [1.0, HIGH]);
        }
    }
}

/// The stone base, the belts, the white band and the parapet, from end to end of a front.
fn trim(s: &mut Scene, f: Face, u: [f32; 2], parapet: f32) {
    // The base is in blocks over the shops.
    slab(s, STONE, f, u, [3.5, BASE], [0.0, 0.12]);
    for v in [4.15, 4.8, 5.45, 8.35] {
        slab(s, C(0xb5aa94), f, u, [v, v + 0.03], [0.12, 0.13]);
    }
    slab(s, CREAM, f, u, [8.62, 8.75], [0.12, 0.2]);
    slab(s, CREAM, f, u, [BASE, BASE + 0.22], [0.0, 0.5]);
    slab(s, CREAM, f, u, [BASE + 0.22, BASE + 0.36], [0.0, 0.62]);
    let count = ((u[1] - u[0]) / 0.42) as usize;
    for i in 0..count {
        let x = u[0] + 0.2 + i as f32 * (u[1] - u[0] - 0.4) / (count - 1) as f32;
        slab(s, CREAM, f, [x - 0.09, x + 0.09], [BASE - 0.2, BASE], [0.12, 0.4]);
    }
    let low = PARAPET - parapet;
    slab(s, CREAM, f, u, [BELT - low, BELT + 0.28 - low], [0.0, 0.1]);
    slab(s, BRICK, f, u, [ROOF - 0.7 - low, parapet - 0.12], [-0.4, 0.05]);
    slab(s, C(0xf0ebdc), f, u, [33.45 - low, 34.3 - low], [0.05, 0.16]);
    slab(s, C(0x8f8a7c), f, u, [parapet - 0.12, parapet], [-0.45, 0.12]);
}

/// A window with a dark frame and a light sill.
fn window(s: &mut Scene, f: Face, u: f32, v: f32, [wide, high]: [f32; 2]) {
    let h = wide / 2.0;
    slab(
        s,
        FRAME,
        f,
        [u - h - 0.05, u + h + 0.05],
        [v, v + high + 0.05],
        [0.0, 0.04],
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - h + 0.03, u + h - 0.03],
        [v + 0.05, v + high - 0.02],
        0.05,
    );
    slab(
        s,
        FRAME,
        f,
        [u - h, u + h],
        [v + high * 0.5 - 0.03, v + high * 0.5 + 0.03],
        [0.04, 0.07],
    );
    slab(s, CREAM, f, [u - h - 0.12, u + h + 0.12], [v - 0.12, v], [0.0, 0.1]);
}

/// A wide window of three parts, cut into small panes.
fn triple(s: &mut Scene, f: Face, u: f32, v: f32, [wide, high]: [f32; 2]) {
    let h = wide / 2.0;
    slab(
        s,
        FRAME,
        f,
        [u - h - 0.06, u + h + 0.06],
        [v, v + high + 0.06],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - h, u + h], [v + 0.05, v + high], 0.06);
    for i in 1..6 {
        let x = u - h + wide * i as f32 / 6.0;
        let thick = if i % 2 == 0 { 0.05 } else { 0.018 };
        slab(s, FRAME, f, [x - thick, x + thick], [v + 0.05, v + high], [0.06, 0.085]);
    }
    for t in [0.33, 0.5, 0.72] {
        slab(
            s,
            FRAME,
            f,
            [u - h, u + h],
            [v + high * t - 0.02, v + high * t + 0.02],
            [0.06, 0.08],
        );
    }
    slab(s, CREAM, f, [u - h - 0.15, u + h + 0.15], [v - 0.13, v], [0.0, 0.14]);
}

/// A cream panel with a shield and a frame, for between the windows of two floors.
fn ornament(s: &mut Scene, f: Face, u: f32, [v0, v1]: [f32; 2], half: f32, d: f32) {
    let paint = C(0xc4b898);
    let middle = (v0 + v1) / 2.0;
    for (a, b) in [
        ([u - half, v0], [u + half, v0]),
        ([u - half, v1], [u + half, v1]),
        ([u - half, v0], [u - half, v1]),
        ([u + half, v0], [u + half, v1]),
    ] {
        bar(s, paint, f, a, b, 0.05, [d, d + 0.03]);
    }
    prism(
        s,
        paint,
        f,
        &[
            [u - 0.16, middle + 0.2],
            [u + 0.16, middle + 0.2],
            [u + 0.14, middle - 0.05],
            [u, middle - 0.22],
            [u - 0.14, middle - 0.05],
        ],
        [d, d + 0.06],
    );
}

fn tier_of(s: &mut Scene, f: Face, u: f32, tier: Tier, parapet: f32) {
    let low = PARAPET - parapet;
    let sill = |i: usize| FIRST + i as f32 * STOREY;
    // The north end is lower: its belt and its top floor come down with it.
    let floors = if low > 0.0 { 5 } else { 6 };
    let gap = |i: usize| [sill(i) + HIGH + 0.3, sill(i + 1) - 0.35];
    match tier {
        Bay => bay(s, f, u),
        Pair | Plain => {
            let top = if low > 0.0 { sill(4) + HIGH + 0.2 } else { BELT };
            slab(s, CREAM, f, [u - 1.35, u + 1.35], [BASE + 0.36, top], [0.0, 0.06]);
            let f = f.moved(0.0, 0.0, 0.06);
            for i in 0..floors {
                for side in [-0.66, 0.66] {
                    window(s, f, u + side, sill(i), [1.0, HIGH]);
                    if i + 1 < floors {
                        ornament(s, f, u + side, gap(i), 0.5, 0.0);
                    }
                }
            }
        }
        Slit => (0..floors).for_each(|i| window(s, f, u, sill(i) + 0.35, [0.42, 1.4])),
    }
    let top = TOP_SILL - low;
    match tier {
        Bay | Pair => triple(s, f, u, top, [2.5, 2.1]),
        Plain => [-0.66, 0.66]
            .into_iter()
            .for_each(|side| window(s, f, u + side, top + 0.05, [1.0, 1.9])),
        Slit if low == 0.0 && u.abs() < 20.0 && f.out == Vec3::Z => window(s, f, u, top + 0.4, [0.42, 1.3]),
        Slit => {}
    }
    // The floor over the shops.
    let f = f.moved(0.0, 0.0, 0.12);
    if tier == Slit {
        window(s, f, u, 6.4, [0.42, 1.5]);
    } else {
        triple(s, f, u, 6.0, [2.1, 2.1]);
        for side in [-1.6, 1.6] {
            ornament(s, f, u + side, [6.2, 7.9], 0.2, 0.0);
        }
    }
}

/// A bay of six floors that stands out from the wall, with a window in each of its three sides.
fn bay(s: &mut Scene, f: Face, u: f32) {
    let (deep, half, front) = (0.75, 1.5, 0.85);
    let (foot, top) = (BASE + 0.95, BELT + 0.1);
    // The plan of the bay, as places along the front and distances out from it.
    let ring = |out: f32| {
        [
            [-half - out, 0.0],
            [-front - out * 0.6, deep + out],
            [front + out * 0.6, deep + out],
            [half + out, 0.0],
        ]
    };
    let shell = |s: &mut Scene, paint: Ink, a: f32, b: f32, y0: f32, y1: f32| {
        let (low, high) = (ring(a), ring(b));
        let at = |[x, d]: [f32; 2], y: f32| f.p(u + x, y, d);
        for i in 0..3 {
            let n = (at(low[i + 1], 0.0) - at(low[i], 0.0)).cross(Vec3::Y);
            let n = if n.dot(f.out) < 0.0 { -n } else { n };
            quad(
                s,
                paint,
                [at(low[i], y0), at(low[i + 1], y0), at(high[i + 1], y1), at(high[i], y1)],
                n.normalize(),
            );
        }
        quad(s, paint, high.map(|p| at(p, y1)), Vec3::Y);
        quad(s, paint, low.map(|p| at(p, y0)), Vec3::NEG_Y);
    };
    shell(s, CREAM, 0.0, 0.0, foot, top);
    shell(s, CREAM, 0.12, 0.12, foot - 0.14, foot + 0.1);
    shell(s, CREAM, -0.45, 0.05, BASE + 0.37, foot - 0.14);
    shell(s, CREAM, 0.1, 0.1, top, top + 0.16);
    let side = |way: f32| {
        let middle = f.p(u + way * (half + front) / 2.0, 0.0, deep / 2.0);
        let out = (f.right * way * deep + f.out * (half - front)).normalize();
        Face::new(middle, out)
    };
    let faces = [(f.moved(u, 0.0, deep), 1.15), (side(-1.0), 0.55), (side(1.0), 0.55)];
    for (g, wide) in faces {
        for i in 0..6 {
            let v = FIRST + i as f32 * STOREY;
            window(s, g, 0.0, v, [wide, HIGH]);
            if i < 5 {
                ornament(s, g, 0.0, [v + HIGH + 0.3, v + STOREY - 0.35], wide / 2.0 - 0.02, 0.0);
            }
        }
    }
}
