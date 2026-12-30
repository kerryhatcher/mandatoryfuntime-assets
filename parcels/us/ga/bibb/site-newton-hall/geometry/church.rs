//! The church: its gables and roofs, its windows, and the tower with its spire.

use super::*;

const SLATE: Ink = C(0x5c6063);
/// Colours of the stained glass.
const GLASS: [Ink; 5] = [C(0x2f4568), C(0x4c4a74), C(0x35586a), C(0x5a4663), C(0x3a5a55)];

/// A pointed outline, from its left foot round to its right.
fn lancet(u: f32, half: f32, foot: f32, spring: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, spring, half * 1.5, 6))
        .chain([[u + half, foot]])
        .collect()
}

/// A tall pointed window of coloured glass, cut by cream bars.
fn stained(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    let spring = top - half * 1.5;
    band(
        s,
        DARK_BRICK,
        f,
        &lancet(u, half + 0.1, foot, spring),
        &lancet(u, half + 0.3, foot, spring),
        [0.0, 0.04],
    );
    band(
        s,
        CREAM,
        f,
        &lancet(u, half - 0.02, foot, spring),
        &lancet(u, half + 0.1, foot, spring),
        [0.0, 0.08],
    );
    poly(s, GLASS[0], f, &lancet(u, half, foot, spring), 0.02);
    let cut = foot + (spring - foot) * 0.62;
    let rows = ((spring - foot) / 0.55) as usize;
    for i in 0..rows {
        let v = foot + (spring - foot) * (i as f32 + 0.5) / rows as f32;
        for (k, x) in [-0.5, 0.5].into_iter().enumerate() {
            slab(
                s,
                GLASS[(i * 2 + k + 1) % 5],
                f,
                [u + x * half - half * 0.36, u + x * half + half * 0.36],
                [v - 0.19, v + 0.19],
                [0.02, 0.03],
            );
        }
    }
    slab(
        s,
        C(0xb58a3e),
        f,
        [u - half * 0.25, u + half * 0.25],
        [foot + 0.5, foot + 1.5],
        [0.03, 0.04],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half, u + half],
        [cut - 0.06, cut + 0.06],
        [0.02, 0.09],
    );
    if half > 0.5 {
        slab(
            s,
            CREAM,
            f,
            [u - 0.04, u + 0.04],
            [cut + 0.06, spring + half * 0.4],
            [0.02, 0.09],
        );
        for side in [-1.0, 1.0] {
            bar(
                s,
                CREAM,
                f,
                [u, spring + half * 0.35],
                [u + side * half * 0.6, spring + half * 0.95],
                0.07,
                [0.02, 0.09],
            );
        }
    }
}

/// The great window of a gable: five in steps, over one belt of stone, with a small vent near the top.
fn great_window(s: &mut Scene, f: Face, wide: [f32; 2]) {
    for (u, half, top) in [
        (0.0, 0.66, 47.0),
        (-1.78, 0.45, 46.0),
        (1.78, 0.45, 46.0),
        (-3.15, 0.38, 44.4),
        (3.15, 0.38, 44.4),
    ] {
        stained(s, f, u, half, [40.55, top]);
    }
    slab(s, CREAM, f, wide, [40.3, 40.5], [0.0, 0.12]);
    let vent = |r: f32| -> Vec<[f32; 2]> {
        [[-r, 49.2]]
            .into_iter()
            .chain(arch(0.0, r, 49.35, r * 1.5, 5))
            .chain([[r, 49.2]])
            .collect()
    };
    band(s, CREAM, f, &vent(0.44), &vent(0.56), [0.0, 0.07]);
    poly(s, C(0x8f9aa0), f, &vent(0.44), 0.02);
    ring(s, CREAM, f, [0.0, 49.55], 0.14, 0.19, [0.02, 0.05]);
}

/// The wall of a gable above its eaves, with a cream coping that stands over the roof.
fn gable(s: &mut Scene, f: Face, half: f32, eave: f32, ridge: f32) {
    let lift = 0.3;
    prism(
        s,
        BRICK,
        f,
        &[
            [-half, eave - 0.01],
            [half, eave - 0.01],
            [half, eave + lift],
            [0.0, ridge + lift],
            [-half, eave + lift],
        ],
        [-0.4, 0.0],
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            CREAM,
            f,
            [side * (half + 0.12), eave + lift - 0.05],
            [0.0, ridge + lift + 0.08],
            0.2,
            [-0.45, 0.1],
        );
        slab(
            s,
            CREAM,
            f,
            [side * half - 0.28, side * half + 0.28],
            [eave - 0.35, eave + lift],
            [-0.42, 0.14],
        );
    }
}

/// The two slopes of a roof whose ridge runs along x or along z.
fn slopes(s: &mut Scene, part: &Part, along_x: bool) {
    let [x0, z0, x1, z1] = part.at;
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let above = Vec3::new(x, 200.0, z);
    for side in [-1.0, 1.0] {
        let (half, low) = if along_x {
            ((z1 - z0) / 2.0, part.eave + 0.02)
        } else {
            ((x1 - x0) / 2.0, part.eave + 0.02)
        };
        let (eave, drop) = (half + 0.3, low - 0.3 * (part.ridge - low) / half);
        let points = if along_x {
            [
                Vec3::new(x0 + 0.1, drop, z + side * eave),
                Vec3::new(x1 - 0.1, drop, z + side * eave),
                Vec3::new(x1 - 0.1, part.ridge, z),
                Vec3::new(x0 + 0.1, part.ridge, z),
            ]
        } else {
            [
                Vec3::new(x + side * eave, drop, z0 + 0.1),
                Vec3::new(x + side * eave, drop, z1 - 0.1),
                Vec3::new(x, part.ridge, z1 - 0.1),
                Vec3::new(x, part.ridge, z0 + 0.1),
            ]
        };
        sheet3(s, SLATE, &points, above);
    }
}

pub fn draw(s: &mut Scene) {
    let mid = |p: &Part| ((p.at[0] + p.at[2]) / 2.0, (p.at[1] + p.at[3]) / 2.0);
    slopes(s, &NAVE, true);
    slopes(s, &CROSS, false);
    slopes(s, &WING, true);
    // The porch roof runs back into the slope of the nave.
    let (x, _) = mid(&PORCH);
    let half = (PORCH.at[2] - PORCH.at[0]) / 2.0;
    for side in [-1.0, 1.0] {
        let edge = x + side * half;
        sheet3(
            s,
            SLATE,
            &[
                Vec3::new(edge, PORCH.eave + 0.02, PORCH.at[1] + 0.1),
                Vec3::new(edge, PORCH.eave + 0.02, PORCH.at[3] + 0.5),
                Vec3::new(x, PORCH.ridge, PORCH.at[3] + 2.2),
                Vec3::new(x, PORCH.ridge, PORCH.at[1] + 0.1),
            ],
            Vec3::new(x, 200.0, 1616.0),
        );
    }

    let (x, z) = mid(&NAVE);
    let half = (NAVE.at[3] - NAVE.at[1]) / 2.0;
    let west = Face::new(Vec3::new(NAVE.at[0], 0.0, z), Vec3::NEG_X);
    gable(s, west, half, NAVE.eave, NAVE.ridge);
    great_window(s, west, [-half, 5.1]);
    for u in [-4.2, -2.1, 0.0, 2.1, 4.2] {
        plain(s, west, u, 37.6, [0.9, 1.1]);
    }
    let east = Face::new(Vec3::new(NAVE.at[2], 0.0, z), Vec3::X);
    gable(s, east, half, NAVE.eave, NAVE.ridge);
    great_window(s, east, [-half, half]);
    let north = Face::new(Vec3::new(x, 0.0, NAVE.at[1]), Vec3::NEG_Z);
    for at in [-1224.6, -1221.6, -1218.8] {
        stained(s, north, (at - x) * north.right.x, 0.45, [41.0, 44.6]);
    }
    let (x, _) = mid(&CROSS);
    let half = (CROSS.at[2] - CROSS.at[0]) / 2.0;
    let north = Face::new(Vec3::new(x, 0.0, CROSS.at[1]), Vec3::NEG_Z);
    gable(s, north, half, CROSS.eave, CROSS.ridge);
    great_window(s, north, [-half, half - 0.5]);
    gable(
        s,
        Face::new(Vec3::new(x, 0.0, CROSS.at[3]), Vec3::Z),
        half,
        CROSS.eave,
        CROSS.ridge,
    );
    cross(
        s,
        Face::new(Vec3::new(x, CROSS.ridge + 0.5, CROSS.at[1] + 0.2), Vec3::NEG_Z),
        0.8,
    );
    cross(
        s,
        Face::new(Vec3::new(NAVE.at[0] + 0.2, NAVE.ridge + 0.5, z), Vec3::NEG_X),
        0.8,
    );
    porch(s);
    wing(s);
    tower(s);
}

/// A small cross on a stem.
fn cross(s: &mut Scene, f: Face, high: f32) {
    slab(s, CREAM, f, [-0.06, 0.06], [-0.3, high], [-0.06, 0.06]);
    slab(
        s,
        CREAM,
        f,
        [-high * 0.32, high * 0.32],
        [high * 0.55, high * 0.55 + 0.12],
        [-0.055, 0.055],
    );
}

/// A plain window with a sill.
fn plain(s: &mut Scene, f: Face, u: f32, v: f32, [wide, high]: [f32; 2]) {
    let h = wide / 2.0;
    slab(
        s,
        CREAM,
        f,
        [u - h - 0.08, u + h + 0.08],
        [v, v + high + 0.08],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - h, u + h], [v + 0.05, v + high], 0.06);
    slab(
        s,
        CREAM,
        f,
        [u - h, u + h],
        [v + high / 2.0 - 0.03, v + high / 2.0 + 0.03],
        [0.06, 0.08],
    );
    slab(s, CREAM, f, [u - h - 0.15, u + h + 0.15], [v - 0.15, v], [0.0, 0.12]);
}

/// Doors under a pointed window of bars, in a double arch of brick.
fn arched_door(s: &mut Scene, f: Face, half: f32, high: f32) {
    let curve = |more: f32| lancet(0.0, half + more, 0.0, high);
    band(s, DARK_BRICK, f, &curve(0.12), &curve(0.4), [0.0, 0.07]);
    band(s, BRICK, f, &curve(0.4), &curve(0.65), [0.0, 0.11]);
    band(s, CREAM, f, &curve(0.0), &curve(0.12), [0.0, 0.09]);
    poly(s, M(Mat::Glass), f, &curve(0.0), 0.02);
    for side in [-1.0, 1.0] {
        let u = side * half / 2.0;
        slab(
            s,
            C(0x2a2120),
            f,
            [u - half / 2.0 + 0.01, u + half / 2.0 - 0.01],
            [0.02, high - 0.06],
            [0.02, 0.07],
        );
        slab(
            s,
            C(0xb08d46),
            f,
            [side * 0.12 - 0.03, side * 0.12 + 0.03],
            [0.95, 1.2],
            [0.07, 0.11],
        );
        bar(
            s,
            CREAM,
            f,
            [side * half * 0.5, high],
            [-side * half * 0.3, high + half * 1.05],
            0.05,
            [0.02, 0.06],
        );
    }
    slab(s, CREAM, f, [-half, half], [high - 0.06, high + 0.06], [0.02, 0.09]);
}

fn porch(s: &mut Scene) {
    let [x0, z0, x1, _] = PORCH.at;
    let f = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
    let half = (x1 - x0) / 2.0;
    gable(s, f, half, PORCH.eave, PORCH.ridge);
    ring(s, CREAM, f, [0.0, 44.75], 0.42, 0.54, [0.0, 0.08]);
    disc(s, C(0x5d7180), f, [0.0, 44.75], 0.42, 0.02);
    for (u, v) in [(-0.17, 0.0), (0.17, 0.0), (0.0, 0.17), (0.0, -0.17)] {
        ring(s, CREAM, f, [u, 44.75 + v], 0.14, 0.19, [0.02, 0.05]);
    }
    arched_door(s, f.moved(0.0, corner::PORCH_SILL, 0.0), 0.95, 2.2);
    // The lamp by the door.
    let lamp = f.moved(1.55, corner::PORCH_SILL + 2.0, 0.0);
    slab(s, M(Mat::Metal), lamp, [-0.12, 0.12], [0.0, 0.42], [0.06, 0.3]);
    slab(s, M(Mat::SignGlow), lamp, [-0.09, 0.09], [0.06, 0.34], [0.04, 0.32]);
}

fn wing(s: &mut Scene) {
    let [x0, z0, x1, z1] = WING.at;
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let west = Face::new(Vec3::new(x0, 0.0, z), Vec3::NEG_X);
    gable(s, west, (z1 - z0) / 2.0, WING.eave, WING.ridge);
    for u in [-2.4, 0.0, 2.4] {
        stained(s, west, u, 0.45, [41.0, 44.2]);
        plain(s, west, u, 38.7, [0.9, 1.0]);
    }
    let south = Face::new(Vec3::new(x, 0.0, z1), Vec3::Z);
    for at in [-1247.3, -1244.4] {
        plain(s, south, at - x, 40.9, [1.0, 2.0]);
    }
    // The roof of the bay on the south comes to a point on the ridge.
    let tip = Vec3::new(-1238.0, WING.ridge + 0.15, 1637.4);
    let rim = [
        [-1242.4, 1641.4],
        [-1239.8, 1643.85],
        [-1236.2, 1643.85],
        [-1233.6, 1641.4],
    ];
    for pair in rim.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|[x, z]| Vec3::new(x, WING.eave + 0.03, z));
        sheet3(s, SLATE, &[a, b, tip], Vec3::new(-1238.0, 200.0, 1650.0));
    }
    plain(
        s,
        Face::new(Vec3::new(-1238.0, 0.0, 1643.5), Vec3::Z),
        0.0,
        40.9,
        [1.6, 2.2],
    );
    // The door of the low part between the nave and the wing.
    let [lx, z0, _, z1] = LINK;
    let f = Face::new(Vec3::new(lx, 0.0, (z0 + z1) / 2.0), Vec3::NEG_X);
    slab(s, CREAM, f, [-0.62, 0.62], [38.8, 41.35], [0.0, 0.06]);
    slab(s, C(0x2a2120), f, [-0.5, 0.5], [38.82, 41.2], [0.06, 0.09]);
    // Machines on the flat roof.
    for ([x, z], high) in [
        ([-1224.5, 1633.6], 0.9),
        ([-1221.2, 1634.4], 0.8),
        ([-1219.8, 1635.9], 0.8),
        ([-1219.8, 1637.8], 0.8),
        ([-1221.4, 1638.9], 0.8),
        ([-1220.6, 1645.2], 1.4),
    ] {
        cube(
            s,
            M(Mat::Steel),
            [x - 0.7, x + 0.7],
            [52.15, 52.2 + high],
            [z - 0.55, z + 0.55],
        );
    }
}

/// Which corners of the tower have buttresses: all but the one inside the church.
pub const BUTTRESSES: [[f32; 2]; 3] = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0]];

/// The plan of a buttress that stands `reach` metres out from both walls at a corner.
pub fn buttress([sx, sz]: [f32; 2], reach: f32, wide: f32) -> [f32; 4] {
    let (x, z) = ((TOWER[0] + TOWER[2]) / 2.0, (TOWER[1] + TOWER[3]) / 2.0);
    let away = (TOWER[2] - TOWER[0]) / 2.0 + reach - wide / 2.0;
    let (cx, cz) = (x + sx * away, z + sz * away);
    [cx - wide / 2.0, cz - wide / 2.0, cx + wide / 2.0, cz + wide / 2.0]
}

fn tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = TOWER;
    let (x, z, half) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0, (x1 - x0) / 2.0);
    let high = 2.45;
    let (eave, tip) = (55.8, 58.9);
    let side = |out: Vec3| Face::new(Vec3::new(x, 0.0, z) + out * half, out);
    cube(
        s,
        CREAM,
        [x0 - 0.12, x1 + 0.12],
        [TOWER_BAND - 0.05, TOWER_BAND + 0.25],
        [z0 - 0.12, z1 + 0.12],
    );
    cube(
        s,
        BRICK,
        [x - high, x + high],
        [TOWER_BAND + 0.25, eave],
        [z - high, z + high],
    );
    // Buttresses at the corners, in two steps, each with a pale cap.
    for side in BUTTRESSES {
        for (reach, top, wide) in [(0.45, 45.2, 1.15), (0.22, TOWER_BAND - 0.06, 1.0)] {
            let [a, b, c, d] = buttress(side, reach, wide);
            let (cx, cz) = ((a + c) / 2.0, (b + d) / 2.0);
            cube(s, BRICK, [a, c], [36.0, top], [b, d]);
            lathe(
                s,
                CREAM,
                [cx, cz],
                &[(top, wide * 0.74), (top + 0.12, wide * 0.74), (top + 0.65, 0.1)],
                4,
                std::f32::consts::FRAC_PI_4,
            );
        }
    }
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        // The posts of the belfry and their pinnacles.
        let (cx, cz) = (x + sx * (high - 0.15), z + sz * (high - 0.15));
        cube(
            s,
            BRICK,
            [cx - 0.42, cx + 0.42],
            [TOWER_BAND + 0.25, eave],
            [cz - 0.42, cz + 0.42],
        );
        lathe(
            s,
            CREAM,
            [cx, cz],
            &[
                (eave, 0.66),
                (eave + 0.25, 0.66),
                (eave + 0.26, 0.4),
                (eave + 1.7, 0.08),
                (eave + 1.72, 0.2),
                (eave + 1.9, 0.2),
                (eave + 2.3, 0.03),
            ],
            4,
            std::f32::consts::FRAC_PI_4,
        );
    }
    for out in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::X, Vec3::Z] {
        let f = Face::new(Vec3::new(x, 0.0, z) + out * high, out);
        let g = high - 0.35;
        prism(
            s,
            BRICK,
            f,
            &[[-g, eave - 0.01], [g, eave - 0.01], [0.0, tip]],
            [-1.6, 0.02],
        );
        for end in [-1.0, 1.0] {
            bar(
                s,
                CREAM,
                f,
                [end * (g + 0.1), eave - 0.05],
                [0.0, tip + 0.1],
                0.22,
                [-1.6, 0.16],
            );
        }
        cross(s, f.moved(0.0, tip + 0.25, -0.1), 0.85);
        ring(s, CREAM, f, [0.0, 57.0], 0.28, 0.4, [0.02, 0.1]);
        disc(s, C(0x39424a), f, [0.0, 57.0], 0.28, 0.04);
        // Two louvred openings.
        for u in [-0.78, 0.78] {
            let curve = |half: f32| lancet(u, half, 51.0, 54.3);
            band(s, CREAM, f, &curve(0.5), &curve(0.62), [0.0, 0.1]);
            poly(s, C(0x74787a), f, &curve(0.5), 0.02);
            for i in 0..15 {
                let v = 51.08 + i as f32 * 0.25;
                let wide = if v < 54.3 {
                    0.5
                } else {
                    0.5 * (1.0 - ((v - 54.3) / 0.75).powi(2)).max(0.1)
                };
                slab(s, CREAM, f, [u - wide, u + wide], [v, v + 0.12], [0.02, 0.07]);
            }
        }
    }
    // The spire, with pale ribs at its corners.
    let foot = eave + 0.2;
    let top = 64.4;
    lathe(
        s,
        SLATE,
        [x, z],
        &[(foot, 3.1), (top, 0.08)],
        4,
        std::f32::consts::FRAC_PI_4,
    );
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (a, b) = (Vec3::new(x + sx * 2.19, foot, z + sz * 2.19), Vec3::new(x, top, z));
        let way = (b - a).normalize();
        let out = Vec3::new(sx, 0.0, sz).normalize();
        ink(s, CREAM, |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                (out - way * out.dot(way)).normalize(),
                Vec3::new(a.distance(b), 0.12, 0.16),
            )
        });
    }
    lathe(
        s,
        CREAM,
        [x, z],
        &[(top - 0.2, 0.2), (top + 0.1, 0.24), (top + 0.35, 0.05)],
        8,
        0.0,
    );
    cross(s, Face::new(Vec3::new(x, top + 0.5, z), Vec3::NEG_Z), 1.5);

    // The faces to the street: three small windows, and a door on the north and a window on the west.
    for out in [Vec3::NEG_Z, Vec3::NEG_X] {
        let f = side(out);
        for u in [-0.55, 0.0, 0.55] {
            let curve = |half: f32| lancet(u, half, 45.9, if u == 0.0 { 47.3 } else { 47.0 });
            band(s, CREAM, f, &curve(0.17), &curve(0.23), [0.0, 0.05]);
            poly(s, M(Mat::Glass), f, &curve(0.17), 0.02);
        }
        slab(s, CREAM, f, [-0.95, 0.95], [45.7, 45.88], [0.0, 0.12]);
    }
    arched_door(s, side(Vec3::NEG_Z).moved(0.0, corner::TOWER_SILL, 0.0), 0.85, 2.3);
    stained(s, side(Vec3::NEG_X), 0.0, 0.55, [40.6, 43.3]);
    slab(s, CREAM, side(Vec3::NEG_X), [-0.85, 0.85], [40.4, 40.55], [0.0, 0.12]);
}
