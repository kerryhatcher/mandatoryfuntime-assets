//! The round corner and the canopy that goes from the street round it and along the side, where the buses stood.

use super::*;
use crate::city::world::outdoors::round;

/// The corner is an arc about this place, and then runs straight back at a slant.
const HUB: Vec2 = Vec2::new(5.0, 4.0);
const SLANT: Vec2 = Vec2::new(0.457, 0.889);
const TURN: f32 = 2.045;
/// The brick wall, the band of keys over it, and the edge of the canopy, by the radius of each.
const BRICK: f32 = 3.4;
const BAND: f32 = 4.15;
const EDGE: f32 = 5.7;
const SOFFIT: f32 = -1.55;
const TOP: f32 = -1.05;
const KEYS: f32 = 0.2;
pub const PILLAR: [f32; 2] = [-0.6, -1.9];

/// A line round the corner at a radius: from the street front at `u` to where the slant reaches `to`.
fn line(r: f32, from: f32, to: f32) -> Vec<Vec2> {
    let mut all = vec![Vec2::new(from, HUB.y - r)];
    let steps = 16;
    for i in 0..=steps {
        let a = TURN * i as f32 / steps as f32;
        all.push(HUB - Vec2::new(a.sin(), a.cos()) * r);
    }
    let last = *all.last().unwrap();
    all.push(last + SLANT * (to - last.x) / SLANT.x);
    all
}

fn at(p: &Vec2) -> [f32; 2] {
    SITE.at(p.x, p.y).into()
}

/// Everything within a radius of the corner, up to the long side.
pub fn outline(r: f32) -> Vec<[f32; 2]> {
    let mut all: Vec<_> = line(r, NORTH, if r > 5.0 { 5.3 } else { 5.4 }).iter().map(at).collect();
    let last = line(r, NORTH, if r > 5.0 { 5.3 } else { 5.4 }).last().unwrap().y;
    all.push(SITE.at(NORTH, last - if r > 5.0 { 0.0 } else { 1.6 }).into());
    all
}

/// The room in the corner.
pub fn room() -> Vec<[f32; 2]> {
    outline(BRICK - 0.1)
}

pub fn build(m: &mut Model) {
    // The canopy in three parts: on the street, round the corner, and along the side.
    let slab = |m: &mut Model, plan: Vec<[f32; 2]>| m.solid(Mat::Putty, plan, SOFFIT, TOP);
    slab(m, SITE.plan([NORTH, -1.7, 20.1, -0.02]));
    slab(m, outline(EDGE));
    slab(
        m,
        [
            [5.3, 17.06],
            [5.3, 56.6],
            [5.7, 57.8],
            [6.8, 58.7],
            [10.3, 58.7],
            [10.3, MID],
            [NORTH, MID],
            [NORTH, 17.06],
        ]
        .map(|[u, v]| SITE.at(u, v).into())
        .to_vec(),
    );
    // The brick of the corner, and plaster inside it.
    let brick = line(BRICK, NORTH + 1.0, 5.4);
    for w in brick.windows(2) {
        m.solid(
            Mat::RedBrick,
            Model::band(SITE.at(w[0].x, w[0].y), SITE.at(w[1].x, w[1].y), 0.2),
            FOOT,
            SOFFIT,
        );
    }
    let last = *brick.last().unwrap();
    let back = [NORTH, last.y - 1.6];
    m.solid(
        Mat::RedBrick,
        Model::band(SITE.at(last.x, last.y), SITE.at(back[0], back[1]), 0.2),
        FOOT,
        SOFFIT,
    );
    m.floor(room(), FLOOR, 0.3, Mat::Navy, Mat::Concrete);
    // Rows of seats before a screen, where the film about the city is shown.
    let f = -SITE.0.v;
    for row in 0..3 {
        for i in 0..4 {
            chair(
                m,
                SITE.at(5.2 + 0.75 * i as f32, 4.4 + 1.25 * row as f32),
                f,
                FLOOR,
                Mat::RedCloth,
                Mat::Charcoal,
            );
        }
    }
    firm(m, Mat::Charcoal, [4.6, 1.5, 8.6, 1.58], [FLOOR + 0.8, FLOOR + 2.9]);
    show(m, Mat::PaleBlue, [4.7, 1.57, 8.5, 1.6], [FLOOR + 0.9, FLOOR + 2.8]);
    m.light(SITE.at(6.6, 3.4), FLOOR + 2.6, 26_000.0, 6.0);
    m.light(SITE.at(7.6, 8.4), FLOOR + 2.7, 26_000.0, 6.0);
    // Round lamps under the canopy.
    for [u, v] in [
        [17.0, -0.9],
        [13.6, -0.9],
        [9.0, -0.6],
        [5.0, -0.7],
        [2.0, 0.6],
        [0.7, 3.4],
        [1.5, 7.2],
        [4.0, 12.0],
        [7.6, 20.0],
        [7.6, 28.0],
        [7.6, 36.0],
        [7.6, 44.0],
        [7.6, 52.0],
    ] {
        m.show(Mat::Trim, round(SITE.at(u, v), 0.17, 12), SOFFIT - 0.34, SOFFIT);
        m.show(
            Mat::SignGlow,
            round(SITE.at(u, v), 0.13, 12),
            SOFFIT - 0.36,
            SOFFIT - 0.33,
        );
    }
    for [u, v] in [
        [14.0, -0.9],
        [5.0, -0.7],
        [1.0, 5.0],
        [7.6, 20.0],
        [7.6, 34.0],
        [7.6, 48.0],
    ] {
        m.light(SITE.at(u, v), SOFFIT - 0.6, 26_000.0, 8.0);
    }
    // Posts that hold it up along the side.
    for v in [20.0, 29.0, 38.0, 47.0, 55.5] {
        m.solid(Mat::Metal, round(SITE.at(6.0, v), 0.09, 10), FOOT, SOFFIT);
    }
    // The pillar in its round bed.
    let c = SITE.at(PILLAR[0], PILLAR[1]);
    m.solid(Mat::RedBrick, round(c, 1.05, 18), FOOT, -4.25);
    m.show(Mat::Mulch, round(c, 0.95, 18), -4.4, -4.23);
    let square = |h: f32| turned(c, turn(Vec2::new(1.0, 1.0).normalize()), [-h, -h, h, h]);
    m.solid(Mat::Buff, square(0.36), -4.3, 0.25);
    m.solid(Mat::Buff, square(0.41), 0.25, 1.75);
    m.solid(Mat::Navy, square(0.44), 1.75, 2.1);
}

/// The keys of a piano, painted on the band over the canopy.
fn keys(s: &mut Scene, line: &[Vec2]) {
    let wide = 0.3_f32;
    let mut done = 0.0_f32;
    for w in line.windows(2) {
        let long = w[0].distance(w[1]);
        let f = face(w[0], w[1], 0.0);
        // The face may run the other way from the line.
        let forward = f.right.dot(SITE.p3(w[1].x, 0.0, w[1].y) - SITE.p3(w[0].x, 0.0, w[0].y)) > 0.0;
        let place = |a: f32, b: f32| if forward { [a, b] } else { [long - b, long - a] };
        slab(s, C(0xdfe0e2), f, [-0.01, long + 0.01], [TOP - 0.04, KEYS], [-0.1, 0.0]);
        slab(
            s,
            C(0x8c3b31),
            f,
            [-0.02, long + 0.02],
            [KEYS, KEYS + 0.05],
            [-0.1, 0.03],
        );
        let first = (done / wide).ceil() as i32;
        let mut k = first;
        while (k as f32) * wide < done + long {
            let a = k as f32 * wide - done;
            let line = place(a - 0.008, a + 0.008);
            slab(s, C(0x6d6f73), f, line, [TOP + 0.02, KEYS - 0.02], [0.0, 0.012]);
            // Black keys stand in twos and threes.
            if [1, 2, 4, 5, 6].contains(&k.rem_euclid(7)) && a > 0.09 && a < long - 0.09 {
                slab(
                    s,
                    C(0x232428),
                    f,
                    place(a - 0.09, a + 0.09),
                    [TOP + 0.52, KEYS - 0.02],
                    [0.0, 0.026],
                );
            } else if [1, 2, 4, 5, 6].contains(&k.rem_euclid(7)) {
                slab(
                    s,
                    C(0x232428),
                    f,
                    place((a - 0.09).max(0.0), (a + 0.09).min(long)),
                    [TOP + 0.52, KEYS - 0.02],
                    [0.0, 0.026],
                );
            }
            k += 1;
        }
        done += long;
    }
}

pub fn draw(s: &mut Scene) {
    let mut band = line(BAND, 20.9, 5.4);
    let end = *band.last().unwrap();
    band.push(Vec2::new(NORTH, end.y - 1.6));
    keys(s, &band);
    // The flat roof inside the band, and the darker edge of the canopy.
    let roof: Vec<_> = outline(BAND - 0.1)
        .iter()
        .map(|&[x, z]| Vec3::new(x, TOP + 0.05, z))
        .collect();
    poly_up(s, C(0xd8d4c8), &roof);
    for w in line(EDGE, 20.1, 5.3).windows(2) {
        let f = face(w[0], w[1], 0.0);
        slab(
            s,
            C(0x7d6a60),
            f,
            [-0.01, w[0].distance(w[1]) + 0.01],
            [SOFFIT - 0.03, TOP + 0.03],
            [-0.04, 0.03],
        );
    }
    let side = SITE.left(5.3);
    slab(
        s,
        C(0x7d6a60),
        side,
        [-56.6, -17.06],
        [SOFFIT - 0.03, TOP + 0.03],
        [-0.04, 0.03],
    );
    // The words on the front, and the number on the brick.
    let f = SITE.facing(HUB.y - BAND);

    s.letters(
        Mat::Orange,
        "WELCOME TO MACON",
        f.p(16.3, -0.75, 0.06),
        f.right,
        f.out,
        0.062,
    );
    let f = SITE.facing(HUB.y - BRICK - 0.1);
    s.letters(Mat::Cream, "450", f.p(7.4, -2.9, 0.02), f.right, f.out, 0.07);
    s.letters(
        Mat::Cream,
        "MACON VISITORS",
        f.p(8.3, -3.35, 0.02),
        f.right,
        f.out,
        0.028,
    );
    // The pillar's words run upward, and each of its sides has two small signs.
    let c = SITE.p3(PILLAR[0], 0.0, PILLAR[1]);
    for d in [
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
    ] {
        let d = turn(d.normalize());
        let out = Vec3::new(d.x, 0.0, d.y);
        s.letters(
            Mat::Charcoal,
            "VISITORS CENTER",
            c + out * 0.37 + Vec3::Y * -2.0,
            Vec3::Y,
            out,
            0.034,
        );
        let f = Face::new(c + out * 0.41, out);
        for (i, y) in [1.38, 0.68].into_iter().enumerate() {
            slab(s, C(0xb9b5ad), f, [-0.28, 0.28], [y - 0.28, y + 0.28], [0.0, 0.03]);
            ring(
                s,
                C(0x4a4a4e),
                f,
                [0.0, y],
                0.13 + 0.05 * i as f32,
                0.17 + 0.05 * i as f32,
                [0.03, 0.045],
            );
        }
        slab(s, C(0x4a4a4e), f, [-0.03, 0.03], [1.28, 1.42], [0.03, 0.046]);
    }
    for i in 0..9 {
        let way = Vec2::from_angle(i as f32 * 0.7) * 0.72;
        let p = SITE.at(PILLAR[0], PILLAR[1]) + way;
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, -4.0, p.y), Vec3::new(0.32, 0.3, 0.32));
    }
}

/// A flat shape that faces up.
fn poly_up(s: &mut Scene, paint: Ink, points: &[Vec3]) {
    let middle = points.iter().sum::<Vec3>() / points.len() as f32;
    for i in 0..points.len() {
        tri(s, paint, [points[i], points[(i + 1) % points.len()], middle], Vec3::Y);
    }
}
