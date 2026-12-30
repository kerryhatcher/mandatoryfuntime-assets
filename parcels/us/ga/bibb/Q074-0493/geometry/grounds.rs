//! The steps, walks and beds between the church and the corner of High Place and Washington Avenue.

use super::*;

/// The brick wall that holds the bed at the corner, from the tall tower round to the great steps.
const WALL: [[f32; 2]; 7] = [
    [-421.6, 318.6],
    [-418.0, 317.4],
    [-414.6, 317.5],
    [-411.8, 318.7],
    [-409.8, 320.6],
    [-408.8, 322.6],
    [-408.5, 324.0],
];
/// And on the other side of the steps, down along High Place.
const LOW_WALL: [[f32; 2]; 6] = [
    [-408.6, 332.6],
    [-411.0, 334.0],
    [-413.6, 337.0],
    [-415.6, 341.0],
    [-416.9, 345.0],
    [-417.7, 349.0],
];
/// The great steps from High Place: x at the foot and at the head, and z from and to.
const GREAT: [f32; 4] = [-407.9, -413.3, 324.3, 332.4];

fn ground(x: f32, z: f32) -> f32 {
    map::ground(Vec2::new(x, z))
}

pub fn build(m: &mut Model) {
    // Three flights of stone steps, up to the doors.
    for (z, wide, front) in [
        (NORTH_DOOR, 2.6, TALL[2]),
        (DOOR, 2.6, NARTHEX[2] + 0.5),
        (SOUTH_DOOR, 2.4, SMALL[2]),
    ] {
        let (a, b) = (z - wide / 2.0, z + wide / 2.0);
        let (head, foot) = (front + 1.35, front + 4.4);
        m.floor(rect([front, a, head, b]), FLOOR, 1.6, Mat::Stone, Mat::Stone);
        let low = ground(foot, z);
        m.ramp(
            Vec2::new(foot, z),
            Vec2::new(head, z),
            wide,
            low,
            FLOOR,
            0.05,
            Mat::Stone,
            Mat::Stone,
        );
        flight(m, [foot, head], [a, b], [low, FLOOR], Mat::Stone);
        for z in [a - 0.14, b + 0.14] {
            m.solid(
                Mat::RedBrick,
                rect([front, z - 0.14, head + 0.4, z + 0.14]),
                23.0,
                FLOOR + 0.2,
            );
            rail(m, [foot, head], z, [low, FLOOR]);
        }
    }
    let [foot, head, a, b] = GREAT;
    let (low, high) = (
        ground(foot + 0.2, (a + b) / 2.0) + 0.03,
        ground(head - 0.2, (a + b) / 2.0) + 0.05,
    );
    m.ramp(
        Vec2::new(foot, (a + b) / 2.0),
        Vec2::new(head, (a + b) / 2.0),
        b - a,
        low,
        high,
        0.05,
        Mat::Putty,
        Mat::Putty,
    );
    flight(m, [foot, head], [a, b], [low, high], Mat::Putty);
    for z in [a + 0.1, (a + b) / 2.0, b - 0.1] {
        rail(m, [foot, head], z, [low, high]);
    }
    for (line, tall) in [(&WALL[..], 0.35), (&LOW_WALL[..], 0.25)] {
        for pair in line.windows(2) {
            let (p, q) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            // The wall is as high as the bed that it holds.
            let inward = (Vec2::new(-421.0, 330.0) - (p + q) / 2.0).normalize();
            let bed = map::ground((p + q) / 2.0 + inward * 1.6);
            // Where the bed is low enough to step over, the wall would only trap a foot.
            let build = if p.y > 340.0 { Model::show } else { Model::solid };
            build(m, Mat::RedBrick, Model::band(p, q, 0.36), 20.5, bed + tall);
            build(m, Mat::Stone, Model::band(p, q, 0.44), bed + tall, bed + tall + 0.07);
        }
    }
}

/// The treads that show over a ramp.
fn flight(m: &mut Model, [foot, head]: [f32; 2], [a, b]: [f32; 2], [low, high]: [f32; 2], mat: Mat) {
    let count = ((high - low) / 0.16).round().max(1.0) as usize;
    for i in 0..count {
        let x = foot + (head - foot) * i as f32 / count as f32;
        m.show(
            mat,
            rect([head, a, x, b]),
            if i == 0 {
                low - 1.2
            } else {
                low + (high - low) * i as f32 / count as f32
            },
            low + (high - low) * (i + 1) as f32 / count as f32,
        );
    }
}

fn rail(m: &mut Model, [foot, head]: [f32; 2], z: f32, [low, high]: [f32; 2]) {
    // Many short pieces pass for one that slopes.
    let count = 40;
    for i in 0..count {
        let (x0, x1) = (
            foot + (head - foot) * i as f32 / count as f32,
            foot + (head - foot) * (i + 1) as f32 / count as f32,
        );
        let y = low + (high - low) * (i + 1) as f32 / count as f32;
        let step = (high - low) / count as f32;
        m.solid(
            Mat::Metal,
            rect([x1, z - 0.025, x0, z + 0.025]),
            y + 0.88 - step,
            y + 0.92,
        );
        if i % 13 == 0 {
            m.show(Mat::Metal, rect([x0 - 0.04, z - 0.02, x0, z + 0.02]), y - 0.3, y + 0.9);
        }
    }
}

pub fn draw(s: &mut Scene) {
    // The walk across the front, and from it to the wing.
    for r in [
        [-419.0, 319.6, -413.3, 340.0],
        [-422.3, 351.6, -417.9, 355.6],
        [-419.2, 340.0, -417.9, 364.0],
    ] {
        cover(s, r, M(Mat::Concrete), 0.035);
    }
    // The beds.
    for r in [
        [-422.0, 326.2, -419.1, 329.6],
        [-422.6, 332.8, -419.1, 337.2],
        [-422.8, 340.2, -419.3, 351.4],
    ] {
        cover(s, r, M(Mat::Mulch), 0.05);
    }
    // Shrubs: yellow, wine red and green in turn.
    let colours = [
        Mat::DarkLeaf,
        Mat::Lemon,
        Mat::Plum,
        Mat::DarkLeaf,
        Mat::OrangeLeaf,
        Mat::Plum,
        Mat::Lemon,
    ];
    let line = |from: [f32; 2], to: [f32; 2], count: usize| {
        (0..count).map(move |i| Vec2::from(from).lerp(to.into(), i as f32 / (count - 1).max(1) as f32))
    };
    let places = line([-420.6, 327.0], [-420.4, 329.0], 3)
        .chain(line([-420.8, 333.4], [-420.8, 336.6], 3))
        .chain(line([-421.4, 341.0], [-421.2, 350.6], 9))
        .chain(line([-414.6, 334.8], [-418.0, 346.5], 13))
        .chain(line([-417.0, 318.8], [-411.4, 322.6], 8))
        .chain(line([-414.6, 320.2], [-412.2, 323.0], 4));
    for (i, p) in places.enumerate() {
        let r = 0.42 + 0.16 * (i % 3) as f32;
        let y = map::ground(p);
        s.mat(colours[i % colours.len()])
            .tuft(Vec3::new(p.x, y + r * 0.75, p.y), Vec3::new(r, r * 0.85, r));
    }
    // Two evergreens stand each side of the middle door.
    for (x, z, r) in [(-421.2, 328.3, 0.9), (-421.3, 334.6, 0.8)] {
        let y = ground(x, z);
        for (k, up) in [(1.0, 0.8), (0.85, 1.7), (0.55, 2.6)] {
            s.mat(Mat::DarkLeaf)
                .tuft(Vec3::new(x, y + up, z), Vec3::new(r * k, 0.75, r * k));
        }
    }
    for (x, z) in [(-413.8, 323.7), (-413.9, 333.0), (-418.4, 366.0)] {
        let y = ground(x, z);
        lathe(
            s,
            IRON,
            [x, z],
            &[(y - 0.1, 0.16), (y + 0.4, 0.07), (y + 3.0, 0.05), (y + 3.05, 0.13)],
            8,
            0.0,
        );
        lathe(
            s,
            M(Mat::LampPale),
            [x, z],
            &[(y + 3.05, 0.13), (y + 3.35, 0.21), (y + 3.65, 0.04)],
            8,
            0.0,
        );
    }
    // The church's name on the wall at the corner.
    let (p, q) = (Vec2::from(WALL[3]), Vec2::from(WALL[4]));
    let mid = (p + q) / 2.0;
    let along = (q - p).normalize();
    // Read from the street, so to the right is against the wall's own direction.
    let out = Vec3::new(along.y, 0.0, -along.x);
    let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), out);
    let y = map::ground(mid + (Vec2::new(-421.0, 330.0) - mid).normalize() * 1.6) + 0.1;
    slab(s, STONE, f, [-1.3, 1.3], [y - 0.62, y + 0.15], [0.0, 0.24]);
    let right = f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0);
    s.letters(
        Mat::Charcoal,
        "FIRST BAPTIST",
        f.p(0.0, y - 0.08, 0.25),
        right,
        out,
        0.028,
    );
    s.letters(Mat::Charcoal, "CHURCH", f.p(0.0, y - 0.38, 0.25), right, out, 0.028);
    // The historical marker of 2001.
    let (x, z) = (-416.0, 334.4);
    let y = ground(x, z);
    lathe(s, IRON, [x, z], &[(y - 0.1, 0.05), (y + 1.3, 0.05)], 8, 0.0);
    let f = Face::new(Vec3::new(x, 0.0, z), Vec3::X);
    prism(
        s,
        C(0x1f2426),
        f,
        &[
            [-0.55, y + 1.2],
            [0.55, y + 1.2],
            [0.55, y + 1.95],
            [0.25, y + 2.05],
            [0.0, y + 2.25],
            [-0.25, y + 2.05],
            [-0.55, y + 1.95],
        ],
        [-0.03, 0.03],
    );
    let right = f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0);
    for (text, v) in [
        ("FIRST BAPTIST", 1.88),
        ("CHURCH OF CHRIST", 1.76),
        ("FOUNDED 1826", 1.56),
        ("HERE SINCE 1883", 1.44),
        ("DEDICATED 1887", 1.32),
    ] {
        s.letters(Mat::Steel, text, f.p(0.0, y + v, 0.035), right, Vec3::X, 0.0105);
    }
}

/// Covers a piece of ground, following its slope.
fn cover(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], paint: Ink, up: f32) {
    let (nx, nz) = ((x1 - x0).ceil() as usize, (z1 - z0).ceil() as usize);
    let at = |i: usize, k: usize| {
        let (x, z) = (
            x0 + (x1 - x0) * i as f32 / nx as f32,
            z0 + (z1 - z0) * k as f32 / nz as f32,
        );
        Vec3::new(x, ground(x, z) + up, z)
    };
    for (i, k) in (0..nx).flat_map(|i| (0..nz).map(move |k| (i, k))) {
        sheet3(
            s,
            paint,
            &[at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)],
            Vec3::new(x0, 300.0, z0),
        );
    }
}
