//! The grandstand of 1929: three bays round home plate, with a walkway behind the seats, tunnels under them, a roof on
//! steel trusses, the press box that hangs from it, and the two light towers on top.
//!
//! In each bay `s` runs along the back, from south to north, and `v` from the back edge of the roof to the field.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::shapes::{GROUND, Site, arch, square, up};
use crate::city::Mat;

/// The corners of the roof, fitted to the lidar to about 0.1 m: along the back, then along the field.
const BACK: [Vec2; 4] = [
    Vec2::new(1574.5, 15.3),
    Vec2::new(1565.3, -13.8),
    Vec2::new(1586.9, -56.1),
    Vec2::new(1616.2, -65.4),
];
const FRONT: [Vec2; 4] = [
    Vec2::new(1594.4, 9.4),
    Vec2::new(1587.6, -11.7),
    Vec2::new(1601.5, -38.7),
    Vec2::new(1622.6, -45.3),
];
/// How deep the roof is.
const DEEP: f32 = 21.0;
/// The roof from back to front: how far in, and how high. Measured.
const ROOF: [(f32, f32); 4] = [(0.0, 8.6), (2.6, 10.0), (19.3, 11.6), (DEEP, 11.2)];
pub const TOP: f32 = 11.6;

/// The walkway behind the seats, its edge, and the brick wall under it.
const WALKWAY: f32 = 6.3;
const EDGE: f32 = 0.9;
const WALL: f32 = 2.6;
/// The upper rows, from the cross aisle up to the walkway.
const AISLE: f32 = 2.0;
const ROWS: usize = 14;
const LOWEST: f32 = 15.2;
const HIGHEST: f32 = 3.6;
/// The rows below the cross aisle, next to the field.
const BOXES: usize = 4;
const BOX_FROM: f32 = 16.8;
const BOX_DEEP: f32 = 0.9;
const FIELD: f32 = BOX_FROM + BOX_DEEP * BOXES as f32;
/// Where a tunnel comes out from under the seats.
const MOUTH: f32 = 11.4;

/// One straight bay of the stand.
pub struct Bay {
    pub origin: Vec2,
    pub u: Vec2,
    pub v: Vec2,
    pub long: f32,
    /// How far along each end has moved at the field.
    skew: [f32; 2],
    /// The middle of its tunnel, and half its width.
    pub tunnel: f32,
    half: f32,
}

pub static BAYS: LazyLock<[Bay; 3]> = LazyLock::new(|| {
    // The centre tunnel is in the middle. The other two were measured on photos, to about a metre.
    [(0, 15.0, 1.5), (1, 23.75, 2.5), (2, 17.0, 1.5)].map(|(k, tunnel, half)| {
        let (a, b) = (BACK[k], BACK[k + 1]);
        let u = (b - a).normalize();
        Bay {
            origin: a,
            u,
            v: u.perp(),
            long: a.distance(b),
            skew: [(FRONT[k] - a).dot(u), (FRONT[k + 1] - b).dot(u)],
            tunnel,
            half,
        }
    })
});

/// The middle bay, whose axes the gate shares.
pub fn middle() -> &'static Bay {
    &BAYS[1]
}

impl Bay {
    pub fn at(&self, s: f32, v: f32) -> Vec2 {
        self.origin + self.u * s + self.v * v
    }

    /// From where to where the bay reaches, `v` metres in.
    fn span(&self, v: f32) -> [f32; 2] {
        [self.skew[0] * v / DEEP, self.long + self.skew[1] * v / DEEP]
    }

    /// The part between two depths and two places along, cut where the bay ends.
    pub fn strip(&self, v0: f32, v1: f32, s0: f32, s1: f32) -> Option<Vec<[f32; 2]>> {
        let edge = |v: f32| {
            let [low, high] = self.span(v);
            [s0.clamp(low, high), s1.clamp(low, high)]
        };
        let ([a, b], [d, c]) = (edge(v0), edge(v1));
        (b - a > 0.3 && c - d > 0.3).then(|| {
            vec![
                self.at(a, v0).into(),
                self.at(b, v0).into(),
                self.at(c, v1).into(),
                self.at(d, v1).into(),
            ]
        })
    }

    pub fn all(&self, v0: f32, v1: f32) -> Vec<[f32; 2]> {
        self.strip(v0, v1, f32::MIN, f32::MAX)
            .expect("a bay is longer than nothing")
    }

    /// A line along the whole bay.
    fn line(&self, v: f32) -> (Vec2, Vec2) {
        let [a, b] = self.span(v);
        (self.at(a, v), self.at(b, v))
    }

    pub fn rect(&self, [s0, v0, s1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
        [(s0, v0), (s1, v0), (s1, v1), (s0, v1)]
            .map(|(s, v)| self.at(s, v).into())
            .to_vec()
    }
}

/// The outline of the roof.
pub fn outline() -> Vec<[f32; 2]> {
    BACK.iter().chain(FRONT.iter().rev()).map(|&p| p.into()).collect()
}

/// How high the roof is, `v` metres in.
fn roof(v: f32) -> f32 {
    let i = (0..ROOF.len() - 2)
        .find(|&i| v < ROOF[i + 1].0)
        .unwrap_or(ROOF.len() - 2);
    let ((v0, y0), (v1, y1)) = (ROOF[i], ROOF[i + 1]);
    y0 + (y1 - y0) * (v - v0) / (v1 - v0)
}

/// The three slopes of the roof over each bay: the outline, and the plane as a place in it, its height and its slope.
pub fn roof_planes() -> Vec<(Vec<[f32; 2]>, Vec2, f32, Vec2)> {
    let slopes = ROOF.windows(2).map(|w| (w[0], w[1]));
    BAYS.iter()
        .flat_map(|bay| {
            slopes
                .clone()
                .map(|((v0, y0), (v1, y1))| (bay.all(v0, v1), bay.at(0.0, v0), y0, bay.v * (y1 - y0) / (v1 - v0)))
        })
        .collect()
}

/// The upper rows from the lowest: where each starts and ends, and how high its floor is.
fn rows() -> impl Iterator<Item = (f32, f32, f32)> {
    let deep = (LOWEST - HIGHEST) / ROWS as f32;
    (0..ROWS).map(move |i| {
        (
            LOWEST - deep * (i + 1) as f32,
            LOWEST - deep * i as f32,
            AISLE + (WALKWAY - AISLE) * (i + 1) as f32 / ROWS as f32,
        )
    })
}

fn boxes() -> impl Iterator<Item = (f32, f32, f32)> {
    (0..BOXES).map(|i| {
        (
            BOX_FROM + BOX_DEEP * i as f32,
            BOX_FROM + BOX_DEEP * (i + 1) as f32,
            AISLE - 0.2 * (i + 1) as f32,
        )
    })
}

pub fn build(m: &mut Site) {
    for (k, bay) in BAYS.iter().enumerate() {
        back_wall(m, k, bay);
        seats(m, k, bay);
        tunnel(m, bay);
        roof_steel(m, k, bay);
        for i in 0..2 {
            let p = bay.line(9.0);
            m.light(p.0.lerp(p.1, 0.25 + 0.5 * i as f32), 8.8, 260_000.0, 20.0);
        }
    }
    portico(m);
    for k in [0, 2] {
        tunnel_front(m, &BAYS[k]);
    }
    end(m, &BAYS[0], true);
    end(m, &BAYS[2], false);
    bends(m);
    press_box(m);
    tower(m, &BAYS[0], 12.3);
    tower(m, &BAYS[2], 17.9);
    locker_room(m);
    dugout(m, &BAYS[0], dugouts()[0].1);
    dugout(m, &BAYS[2], dugouts()[1].1);
}

/// The brick wall at the back, the walkway that hangs over it, and its red and white edge with a rail.
fn back_wall(m: &mut Site, k: usize, bay: &Bay) {
    let brick = if k == 1 { Mat::RedBrick } else { Mat::Maroon };
    let (a, b) = bay.line(WALL);
    let from = bay.span(WALL)[0];
    let half = if k == 1 { HALL } else { bay.half };
    let gap = [
        bay.tunnel - half - from,
        bay.tunnel + half - from,
        0.0,
        if k == 1 { 5.0 } else { 4.2 },
    ];
    m.wall(brick, a, b, 0.4, WALKWAY - 0.35, &[gap]);
    m.floor(bay.all(EDGE, HIGHEST), WALKWAY, 0.35, Mat::Concrete, Mat::Concrete);
    for (mat, low, high, out) in [
        (Mat::Maroon, 5.75, 6.05, 0.0),
        (Mat::Trim, 6.05, 6.45, 0.03),
        (Mat::Maroon, 6.45, 6.62, 0.0),
    ] {
        m.show(mat, bay.all(EDGE - 0.12 - out, EDGE + 0.05), low, high);
    }
    let (a, b) = bay.line(EDGE + 0.15);
    m.rail(Mat::Metal, (a, WALKWAY), (b, WALKWAY), 1.1);
    // The brackets that carry the walkway.
    let count = if k == 1 { 12 } else { 8 };
    for i in 0..=count {
        let s = bay.long * i as f32 / count as f32;
        if (s - bay.tunnel).abs() > half + 1.2 && s > 1.5 && s < bay.long - 1.5 {
            m.show(
                Mat::Maroon,
                bay.rect([s - 0.15, EDGE + 0.1, s + 0.15, WALL]),
                5.55,
                5.95,
            );
        }
    }
    if k != 1 {
        return;
    }
    // North of the entrance: a door, windows and a navy awning. South: the doors to the toilets.
    let face = WALL - 0.24;
    m.show(Mat::Navy, bay.rect([34.6, face - 1.1, 42.2, face]), 2.9, 3.2);
    m.show(Mat::Navy, bay.rect([34.6, face - 1.1, 42.2, face - 1.05]), 2.45, 2.95);
    for (s0, s1, low, high, mat) in [
        (35.2, 36.6, 0.05, 2.1, Mat::Charcoal),
        (37.4, 39.0, 0.9, 2.1, Mat::Glass),
        (39.8, 41.4, 0.9, 2.1, Mat::Glass),
        (32.0, 33.2, 0.05, 2.1, Mat::Charcoal),
        (13.6, 14.7, 0.05, 2.1, Mat::Charcoal),
        (8.6, 9.7, 0.05, 2.1, Mat::Charcoal),
    ] {
        m.show(mat, bay.rect([s0, face - 0.03, s1, face + 0.1]), low, high);
    }
    m.sign("WOMEN", Mat::Trim, bay.at(14.15, face - 0.05), 2.45, -bay.v, 0.035);
    m.sign("MEN", Mat::Trim, bay.at(9.15, face - 0.05), 2.45, -bay.v, 0.035);
    // Blank architectural Wall of Fame display frames flanking the center concourse tunnel
    // (copyrighted/trademarked plaques and artwork live in the private appearance layer, IMG_0411-0415).
    for s_mid in [17.4_f32, 19.6, 28.0, 30.2] {
        m.show(
            Mat::Charcoal,
            bay.rect([s_mid - 0.82, face - 0.06, s_mid + 0.82, face + 0.02]),
            1.15,
            2.35,
        );
        m.show(
            Mat::Trim,
            bay.rect([s_mid - 0.75, face - 0.08, s_mid + 0.75, face - 0.05]),
            1.22,
            2.28,
        );
    }
}

/// The steps that the seats stand on, the benches with their backs, and the wall to the field.
fn seats(m: &mut Site, k: usize, bay: &Bay) {
    let mouth = [bay.tunnel - bay.half, bay.tunnel + bay.half];
    // Aisles go down beside the tunnel, and about every 8 m from there.
    let beside = [mouth[0] - 0.9, mouth[1] + 0.9];
    let aisles: Vec<f32> = if k == 1 {
        vec![4.5, 12.6, beside[0], beside[1], 34.9, 43.0]
    } else {
        vec![5.5, beside[0], beside[1], bay.long - 5.0]
    };
    let benches = |m: &mut Site, v0: f32, y: f32, open: bool| {
        let mut from = f32::MIN;
        for to in aisles.iter().map(|s| s - 0.8).chain([f32::MAX]) {
            // The seats over the tunnel's mouth are left out.
            let over = open && from > beside[0] - 0.1 && to < beside[1] + 0.1;
            if !over {
                if let Some(plan) = bay.strip(v0 + 0.1, v0 + 0.5, from, to) {
                    m.show(Mat::PaleBlue, plan, y + 0.34, y + 0.42);
                }
                // It is in the way up to the top of its back. If only the seat were, a player could step over it from
                // the row above, and then stand in it.
                if let Some(plan) = bay.strip(v0 + 0.06, v0 + 0.5, from, to) {
                    m.felt.push((plan, GROUND + y + 0.3, GROUND + y + 0.8));
                }
                if let Some(plan) = bay.strip(v0 + 0.06, v0 + 0.11, from, to) {
                    m.show(Mat::PaleBlue, plan, y + 0.42, y + 0.8);
                }
                if let Some(plan) = bay.strip(v0 + 0.22, v0 + 0.32, from, to) {
                    m.show(Mat::Metal, plan, y, y + 0.34);
                }
            }
            from = to + 1.6;
        }
    };
    for (v0, v1, y) in rows() {
        let open = v1 > MOUTH + 0.1;
        let parts = if open {
            vec![[f32::MIN, mouth[0] - 0.1], [mouth[1] + 0.1, f32::MAX]]
        } else {
            vec![[f32::MIN, f32::MAX]]
        };
        for [s0, s1] in parts {
            if let Some(plan) = bay.strip(v0, v1, s0, s1) {
                m.floor(plan, y, 0.45, Mat::Concrete, Mat::Concrete);
            }
        }
        if v0 > HIGHEST + 0.1 {
            benches(m, v0, y, open);
        }
    }
    m.floor(bay.all(LOWEST, BOX_FROM), AISLE, 0.4, Mat::Concrete, Mat::Concrete);
    for (v0, v1, y) in boxes() {
        m.floor(bay.all(v0, v1), y, 0.5, Mat::Concrete, Mat::Concrete);
        benches(m, v0, y, false);
    }
    m.solid(Mat::Ivy, bay.all(FIELD, FIELD + 0.2), 0.0, 1.75);
    m.show(Mat::Metal, bay.all(FIELD + 0.05, FIELD + 0.13), 2.1, 2.16);
}

/// Half the width of the hall behind the centre arches, and how far in it goes.
const HALL: f32 = 6.0;
const HALL_END: f32 = 6.6;

/// A passage from the back, under the seats, then up a slope to the cross aisle.
fn tunnel(m: &mut Site, bay: &Bay) {
    let [s0, s1] = [bay.tunnel - bay.half, bay.tunnel + bay.half];
    let hall = bay.half > 2.0;
    for (v0, v1, y) in rows() {
        // The walls rise to the seats, and past them round the mouth, as a parapet.
        let high = if v1 > MOUTH + 0.1 { y + 0.95 } else { y - 0.44 };
        for (s, out) in [(s0, -1.0), (s1, 1.0)] {
            let (a, b) = (s, s + out * 0.2);
            if !hall || v0 > HALL_END - 0.9 {
                m.solid(Mat::Cream, bay.rect([a.min(b), v0, a.max(b), v1]), 0.0, high);
            }
        }
        if v1 < MOUTH + 0.1 && v0 < MOUTH - 0.7 && v0 + 0.9 > MOUTH - 0.75 {
            m.solid(Mat::Trim, bay.rect([s0, v1 - 0.15, s1, v1]), y - 0.44, y + 0.95);
        }
    }
    for s in [s0 - 0.1, s1 + 0.1] {
        m.solid(
            Mat::Cream,
            bay.rect([
                s - 0.1,
                if hall { HALL_END } else { WALL },
                s + 0.1,
                if hall { HALL_END + 0.2 } else { HIGHEST },
            ]),
            0.0,
            4.4,
        );
    }
    let foot = 9.6;
    m.ramp(
        (bay.at(bay.tunnel, foot), 0.0),
        (bay.at(bay.tunnel, LOWEST), AISLE),
        bay.half * 2.0,
        Mat::Concrete,
    );
    m.light(bay.at(bay.tunnel, 5.2), 3.4, 90_000.0, 12.0);
    if !hall {
        return;
    }
    // The hall, with a counter on each side.
    let c = bay.tunnel;
    for side in [-1.0, 1.0] {
        let wall = |a: f32, b: f32, v0: f32, v1: f32| {
            bay.rect([
                (c + side * a).min(c + side * b),
                v0,
                (c + side * a).max(c + side * b),
                v1,
            ])
        };
        m.solid(Mat::Cream, wall(HALL, HALL + 0.2, WALL, HALL_END + 0.2), 0.0, 4.9);
        m.solid(Mat::Cream, wall(bay.half, HALL, HALL_END, HALL_END + 0.2), 0.0, 4.7);
        m.solid(
            Mat::Maroon,
            wall(bay.half + 0.5, HALL - 0.4, HALL_END - 0.25, HALL_END),
            0.0,
            1.1,
        );
        m.show(
            Mat::LitWindow,
            wall(bay.half + 0.6, HALL - 0.5, HALL_END - 0.04, HALL_END),
            1.2,
            2.3,
        );
        m.sign(
            "CONCESSIONS",
            Mat::Maroon,
            bay.at(c + side * (bay.half + HALL) / 2.0, HALL_END - 0.05),
            2.8,
            -bay.v,
            0.045,
        );
    }
}

/// Little terracotta tiles along the top of a wall.
pub fn tiles(m: &mut Site, bay: &Bay, [s0, v0, s1, v1]: [f32; 4], y: f32) {
    m.show(Mat::Terracotta, bay.rect([s0, v0, s1, v1]), y, y + 0.1);
    let count = ((s1 - s0) / 0.3).round().max(1.0) as usize;
    for i in 0..count {
        let s = s0 + (s1 - s0) * (i as f32 + 0.5) / count as f32;
        m.show(
            Mat::Terracotta,
            bay.rect([s - 0.09, v0 - 0.05, s + 0.09, v1 + 0.05]),
            y + 0.1,
            y + 0.2,
        );
    }
}

/// A flat diamond on a wall that faces the back.
fn diamond(m: &mut Site, mat: Mat, bay: &Bay, s: f32, v: f32, y: f32, half: f32) {
    let (a, b) = (up(bay.at(s, v), y - half), up(bay.at(s, v), y + half));
    let steps = 7;
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let wide = half * (1.0 - (2.0 * t - 1.0).abs());
        let p = a.lerp(b, t);
        let along = Vec3::new(bay.u.x, 0.0, bay.u.y) * wide;
        m.beam(mat, p - along, p + along, 2.0 * half / steps as f32, 0.06);
    }
}

/// The main entrance: three arches between brick piers, under the panel with the park's old name.
fn portico(m: &mut Site) {
    let bay = middle();
    let c = bay.tunnel;
    let (front, thick) = (0.35, 0.5);
    let half = 6.5;
    let pier = 1.0;
    let gap = (2.0 * half - 4.0 * pier) / 3.0;
    let first = c - half + pier + gap / 2.0;
    let openings: Vec<[f32; 4]> = (0..3)
        .flat_map(|i| arch(first + (gap + pier) * i as f32 - (c - half), gap / 2.0 - 0.08, 2.7))
        .collect();
    m.wall(
        Mat::RedBrick,
        bay.at(c - half, front + thick / 2.0),
        bay.at(c + half, front + thick / 2.0),
        thick,
        4.75,
        &openings,
    );
    for i in 0..4 {
        let s = c - half + (gap + pier) * i as f32;
        m.solid(
            Mat::RedBrick,
            bay.rect([s, front - 0.18, s + pier, front + thick + 0.1]),
            0.0,
            5.95,
        );
        m.solid(
            Mat::Stone,
            bay.rect([s - 0.06, front - 0.26, s + pier + 0.06, front + thick + 0.16]),
            0.0,
            0.55,
        );
        m.show(
            Mat::Trim,
            bay.rect([s - 0.1, front - 0.05, s + pier + 0.1, front + thick + 0.05]),
            2.6,
            2.8,
        );
        m.show(
            Mat::Stone,
            bay.rect([s + 0.2, front - 0.2, s + pier - 0.2, front]),
            5.55,
            5.95,
        );
        m.show(
            Mat::SignGlow,
            bay.rect([s + pier / 2.0 - 0.1, front - 0.4, s + pier / 2.0 + 0.1, front - 0.2]),
            3.1,
            3.45,
        );
        if i < 3 {
            tiles(
                m,
                bay,
                [s + pier, front - 0.12, s + pier + gap, front + thick + 0.05],
                4.75,
            );
            let key = s + pier + gap / 2.0;
            m.show(
                Mat::Trim,
                bay.rect([key - 0.12, front - 0.06, key + 0.12, front + 0.1]),
                3.95,
                4.5,
            );
        }
    }
    // The white panel, with its letters and black diamonds.
    let face = front - 0.3;
    m.solid(Mat::Trim, bay.rect([c - half, face, c + half, face + 0.3]), 5.95, 7.6);
    for (y0, y1) in [(5.95, 6.1), (7.45, 7.6)] {
        m.show(
            Mat::Trim,
            bay.rect([c - half - 0.05, face - 0.08, c + half + 0.05, face]),
            y0,
            y1,
        );
    }
    // From the front, north is on the left.
    let ink = face - 0.03;
    for (text, s) in [("MACON", c + 4.25), ("BASE BALL", c), ("PARK", c - 4.45)] {
        m.sign(text, Mat::Metal, bay.at(s, ink), 6.77, -bay.v, 0.066);
    }
    for s in [c + 6.05, c + 2.4, c - 2.4, c - 6.05] {
        diamond(m, Mat::Metal, bay, s, ink, 6.77, 0.27);
    }
    // The floor between the portico and the wall is covered by the walkway. A white pipe runs down its south side.
    m.show(Mat::Trim, square(bay.at(c - half - 0.18, front - 0.1), 0.14), 0.0, 8.6);
    m.light(bay.at(c, 1.6), 5.2, 70_000.0, 10.0);
    for side in [-1.0, 1.0] {
        m.light(bay.at(c + side * 4.0, -3.5), 5.0, 90_000.0, 11.0);
    }
}

/// The tall red front of a side tunnel: an arch under a panel with two white diamonds.
fn tunnel_front(m: &mut Site, bay: &Bay) {
    let c = bay.tunnel;
    let (front, half) = (0.5, 2.5);
    m.wall(
        Mat::Maroon,
        bay.at(c - half, front + 0.35),
        bay.at(c + half, front + 0.35),
        0.5,
        4.85,
        &arch(half, 1.6, 2.8),
    );
    for side in [-1.0, 1.0] {
        let (a, b) = (c + side * (half - 0.85), c + side * half);
        let (a, b) = (a.min(b), a.max(b));
        m.solid(Mat::Maroon, bay.rect([a, front - 0.1, b, front + 0.75]), 0.0, 5.8);
        // The passage is closed at its sides, with the wall behind.
        m.solid(
            Mat::Maroon,
            bay.rect([
                b.min(c + side * half) - 0.3 * side.max(0.0),
                front + 0.6,
                b.min(c + side * half) + 0.3 * (-side).max(0.0),
                WALL,
            ]),
            0.0,
            4.6,
        );
        m.show(
            Mat::Trim,
            bay.rect([c + side * 1.6 - 0.3, front - 0.04, c + side * 1.6 + 0.3, front + 0.7]),
            2.65,
            2.85,
        );
        diamond(m, Mat::Trim, bay, c + side * 1.95, front - 0.14, 6.6, 0.24);
    }
    tiles(m, bay, [c - 1.65, front, c + 1.65, front + 0.7], 4.85);
    m.solid(
        Mat::Maroon,
        bay.rect([c - half, front - 0.1, c + half, front + 0.35]),
        5.8,
        7.4,
    );
    m.show(
        Mat::Maroon,
        bay.rect([c - half - 0.08, front - 0.18, c + half + 0.08, front + 0.4]),
        7.3,
        7.45,
    );
    // A white pipe goes up the wall and past the roof beside it.
    let s = c - half - 3.0;
    m.show(Mat::Trim, square(bay.at(s, -0.25), 0.28), 5.0, 9.9);
    m.bar(
        Mat::Trim,
        up(bay.at(s, -0.25), 5.1),
        up(bay.at(s - 0.6, WALL), 4.4),
        0.28,
    );
}

/// The closed end of the stand under the seats, the rail up its slope, and the way down from the cross aisle.
fn end(m: &mut Site, bay: &Bay, south: bool) {
    let (s, out) = if south { (0.0, -1.0) } else { (bay.long, 1.0) };
    let across = |v0: f32, v1: f32, thick: f32| {
        let (a, b) = (s, s - out * thick);
        bay.rect([a.min(b), v0, a.max(b), v1])
    };
    for (v0, v1, y) in rows().chain([(LOWEST, BOX_FROM, AISLE)]).chain(boxes()) {
        m.solid(Mat::Maroon, across(v0, v1, 0.35), 0.0, y - 0.9);
        m.solid(Mat::Concrete, across(v0, v1, 0.4), (y - 0.9).max(0.05), y + 0.12);
        let p = (bay.at(s - out * 0.2, v0), y);
        if v0 < LOWEST - 0.1 {
            let q = (bay.at(s - out * 0.2, v1), (y - 0.307).max(AISLE));
            m.rail(Mat::Metal, p, q, 1.05);
        } else if v0 > LOWEST + 0.1 {
            m.rail(Mat::Metal, p, (bay.at(s - out * 0.2, v1), y), 1.05);
        }
    }
    m.solid(Mat::Maroon, across(WALL, HIGHEST, 0.35), 0.0, WALKWAY - 0.35);
    m.rail(
        Mat::Metal,
        (bay.at(s - out * 0.2, EDGE + 0.15), WALKWAY),
        (bay.at(s - out * 0.2, HIGHEST), WALKWAY),
        1.05,
    );
    m.show(Mat::Trim, across(EDGE, WALL, 0.2), 5.75, 6.5);
    m.solid(Mat::Trim, across(WALL - 0.2, WALL + 0.3, 0.45), 0.0, WALKWAY - 0.3);
    // The landing at the cross aisle, and the ramp down along the end.
    let beyond = |a: f32| s + out * a;
    let deck =
        |a: f32, b: f32, v0: f32, v1: f32| bay.rect([beyond(a).min(beyond(b)), v0, beyond(a).max(beyond(b)), v1]);
    m.floor(
        deck(-0.1, 2.0, LOWEST - 0.2, BOX_FROM + 0.1),
        AISLE,
        0.25,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.ramp(
        (bay.at(beyond(1.1), LOWEST - 0.2), AISLE),
        (bay.at(beyond(1.1), 5.0), 0.0),
        1.7,
        Mat::Concrete,
    );
    m.rail(
        Mat::Metal,
        (bay.at(beyond(2.0), LOWEST - 0.2), AISLE),
        (bay.at(beyond(2.0), 5.0), 0.0),
        1.05,
    );
    m.rail(
        Mat::Metal,
        (bay.at(beyond(2.0), LOWEST - 0.2), AISLE),
        (bay.at(beyond(2.0), BOX_FROM + 0.1), AISLE),
        1.05,
    );
    m.rail(
        Mat::Metal,
        (bay.at(beyond(0.1), BOX_FROM + 0.1), AISLE),
        (bay.at(beyond(2.0), BOX_FROM + 0.1), AISLE),
        1.05,
    );
    // It is filled in where it is too low to walk under.
    m.solid(
        Mat::Concrete,
        deck(0.05, 1.95, LOWEST - 0.2, BOX_FROM + 0.05),
        0.0,
        AISLE - 0.26,
    );
    m.solid(Mat::Concrete, deck(0.27, 1.93, 12.5, LOWEST - 0.2), 0.0, 1.2);
    m.show(Mat::Concrete, square(bay.at(beyond(1.1), 9.0), 0.35), 0.0, 0.55);
}

/// A steel truss from the back columns to the edge over the field. `at` gives the place `v` metres in.
fn truss(m: &mut Site, at: impl Fn(f32) -> Vec2) {
    // The lower chord is nearly level to the front column, then rises to the edge.
    let low = |v: f32| {
        if v < COLUMN {
            8.75 + 0.55 * (v - WALL) / (COLUMN - WALL)
        } else {
            9.3 + 1.75 * (v - COLUMN) / (20.7 - COLUMN)
        }
    };
    let high = |v: f32| roof(v) - 0.28;
    for (a, b) in [(WALL, COLUMN), (COLUMN, 20.7)] {
        m.beam(Mat::Metal, up(at(a), low(a)), up(at(b), low(b)), 0.16, 0.14);
    }
    for (a, b) in [(0.15, WALL), (WALL, 19.3), (19.3, 20.8)] {
        m.beam(Mat::Metal, up(at(a), high(a)), up(at(b), high(b)), 0.16, 0.14);
    }
    let joints = [WALL, 5.1, 7.6, 10.1, 12.6, COLUMN, 16.9, 18.8, 20.5];
    for (i, w) in joints.windows(2).enumerate() {
        let (p, q) = if i % 2 == 0 {
            (up(at(w[0]), low(w[0])), up(at(w[1]), high(w[1])))
        } else {
            (up(at(w[0]), high(w[0])), up(at(w[1]), low(w[1])))
        };
        m.bar(Mat::Metal, p, q, 0.09);
        m.bar(Mat::Metal, up(at(w[1]), low(w[1])), up(at(w[1]), high(w[1])), 0.08);
    }
}

/// How far in the front columns stand.
const COLUMN: f32 = 15.0;

/// The columns, trusses and long beams of a bay, and the seams of its roof.
fn roof_steel(m: &mut Site, k: usize, bay: &Bay) {
    let count = if k == 1 { 12 } else { 8 };
    for i in 0..=count {
        let s = bay.long * i as f32 / count as f32;
        let [low, high] = bay.span(WALL);
        let s = s.clamp(low + 0.15, high - 0.15);
        m.post(Mat::Metal, bay.at(s, WALL + 0.05), 0.26, WALKWAY, roof(WALL) - 0.3);
        m.bar(
            Mat::Metal,
            up(bay.at(s, WALL), 8.4),
            up(bay.at(s, 0.5), roof(0.5) - 0.2),
            0.09,
        );
    }
    let fronts: &[f32] = match k {
        0 => &[0.5, 9.0, 18.4],
        1 => &[13.0, 20.2, 27.3, 34.5],
        _ => &[12.3, 21.6, 30.1],
    };
    for &s in fronts {
        m.post(Mat::Metal, bay.at(s, COLUMN), 0.34, AISLE, 9.4);
        truss(m, |v| bay.at(s, v));
        for side in [-1.0, 1.0] {
            let far = (s + side * 1.9).clamp(bay.span(COLUMN)[0], bay.span(COLUMN)[1]);
            m.bar(
                Mat::Metal,
                up(bay.at(s, COLUMN), 7.5),
                up(bay.at(far, COLUMN), 9.3),
                0.14,
            );
        }
    }
    let (a, b) = bay.line(COLUMN);
    m.beam(Mat::Metal, up(a, 9.35), up(b, 9.35), 0.28, 0.2);
    let (a, b) = bay.line(WALL);
    m.beam(Mat::Metal, up(a, 8.75), up(b, 8.75), 0.22, 0.16);
    for v in [1.3, 5.1, 7.6, 10.1, 12.6, 15.0, 16.9, 18.8, 20.7] {
        let (a, b) = bay.line(v);
        m.beam(Mat::Metal, up(a, roof(v) - 0.17), up(b, roof(v) - 0.17), 0.14, 0.09);
    }
    for (v, y) in [(0.0, 8.52), (DEEP, 11.12)] {
        let (a, b) = bay.line(v);
        m.beam(Mat::Olive, up(a, y), up(b, y), 0.2, 0.12);
    }
    for (plan, at, high, slope) in roof_planes().into_iter().skip(k * 3).take(3) {
        m.sheet(plan, at, high, slope, Mat::PaintGrey, Mat::Charcoal);
    }
    // The standing seams run up the slope, and stop where the next bay begins.
    let seams = (bay.long / 0.9) as i32;
    for i in -12..=seams + 12 {
        let s = i as f32 * 0.9 + 0.4;
        let inside = |v: f32| s > bay.span(v)[0] && s < bay.span(v)[1];
        for w in ROOF.windows(2) {
            let (v0, v1) = (w[0].0, w[1].0);
            let steps: Vec<f32> = (0..=20)
                .map(|j| v0 + (v1 - v0) * j as f32 / 20.0)
                .filter(|&v| inside(v))
                .collect();
            if let (Some(&a), Some(&b)) = (steps.first(), steps.last())
                && b - a > 0.3
            {
                m.bar(
                    Mat::PaintGrey,
                    up(bay.at(s, a), roof(a) + 0.03),
                    up(bay.at(s, b), roof(b) + 0.03),
                    0.07,
                );
            }
        }
    }
}

/// The trusses and columns where two bays meet.
fn bends(m: &mut Site) {
    for i in [1, 2] {
        let at = |v: f32| BACK[i].lerp(FRONT[i], v / DEEP);
        m.post(Mat::Metal, at(COLUMN), 0.36, AISLE, 9.4);
        truss(m, at);
        for (a, b) in [(0.0, 2.6), (2.6, 19.3), (19.3, DEEP)] {
            m.beam(
                Mat::PaintGrey,
                up(at(a), roof(a) + 0.04),
                up(at(b), roof(b) + 0.04),
                0.08,
                0.35,
            );
        }
    }
}

/// The press box, which hangs from the trusses behind home plate, with windows to the field.
fn press_box(m: &mut Site) {
    let bay = middle();
    let (c, half) = (bay.tunnel, 4.5);
    let (v0, v1) = (15.7, 19.6);
    m.solid(Mat::Charcoal, bay.rect([c - half, v0, c + half, v1]), 8.1, 8.9);
    m.solid(Mat::Charcoal, bay.rect([c - half, v0, c + half, v1 - 0.1]), 8.9, 10.8);
    m.show(
        Mat::Glass,
        bay.rect([c - half + 0.15, v1 - 0.1, c + half - 0.15, v1 - 0.04]),
        8.95,
        10.5,
    );
    m.show(
        Mat::Charcoal,
        bay.rect([c - half, v1 - 0.1, c + half, v1 + 0.02]),
        10.5,
        10.9,
    );
    for i in 0..=9 {
        let s = c - half + i as f32;
        m.show(
            Mat::TowerWall,
            bay.rect([s - 0.05, v1 - 0.1, s + 0.05, v1 + 0.03]),
            8.9,
            10.5,
        );
    }
}

/// A light tower on the roof: an upright frame over the front columns, held up from behind by raking legs, with a
/// platform and two rows of lamps on top. Heights, width and rake are from the lidar.
fn tower(m: &mut Site, bay: &Bay, s: f32) {
    let steel = Mat::TowerWall;
    let deck = 19.3;
    let at = |ds: f32, v: f32, y: f32| up(bay.at(s + ds, v), y);
    let rake = |ds: f32, y: f32| {
        let t = (y - 10.6) / (deck - 10.6);
        at(ds * (4.2 + (2.8 - 4.2) * t), 8.8 + (13.6 - 8.8) * t, y)
    };
    let front = |ds: f32, y: f32| at(ds * 2.8, 15.2, y);
    for side in [-1.0, 1.0] {
        m.bar(steel, front(side, 11.2), front(side, 21.3), 0.2);
        m.bar(steel, at(side * 2.8, 13.6, 11.0), at(side * 2.8, 13.6, deck), 0.16);
        m.bar(steel, rake(side, 10.6), rake(side, deck), 0.18);
        for (y0, y1) in [(11.2, 14.0), (14.0, 16.7), (16.7, deck)] {
            m.bar(steel, front(side, y0), rake(side, y1), 0.09);
            m.bar(steel, front(side, y1), rake(side, y1), 0.09);
        }
    }
    for (y0, y1) in [(11.2, 14.0), (14.0, 16.7), (16.7, deck)] {
        for (a, b) in [(-1.0, 1.0), (1.0, -1.0)] {
            m.bar(steel, front(a, y0), front(b, y1), 0.09);
            m.bar(steel, rake(a, y0), rake(b, y1), 0.09);
        }
        m.bar(steel, front(-1.0, y1), front(1.0, y1), 0.12);
        m.bar(steel, rake(-1.0, y1), rake(1.0, y1), 0.12);
    }
    m.show(steel, bay.rect([s - 3.1, 13.4, s + 3.1, 15.5]), deck, deck + 0.12);
    for y in [deck + 0.55, deck + 1.05] {
        let ring = [(-3.1, 13.4), (3.1, 13.4), (3.1, 15.5), (-3.1, 15.5)];
        for i in 0..4 {
            let (a, b) = (ring[i], ring[(i + 1) % 4]);
            m.bar(steel, at(a.0, a.1, y), at(b.0, b.1, y), 0.06);
        }
    }
    for y in [20.1, 21.2] {
        m.bar(steel, at(-3.0, 15.5, y), at(3.0, 15.5, y), 0.12);
        for i in 0..8 {
            let ds = -2.8 + 0.8 * i as f32;
            m.show(
                Mat::Metal,
                bay.rect([s + ds - 0.22, 15.55, s + ds + 0.22, 15.9]),
                y - 0.25,
                y + 0.2,
            );
            m.show(
                Mat::LampPale,
                bay.rect([s + ds - 0.19, 15.9, s + ds + 0.19, 15.94]),
                y - 0.22,
                y + 0.17,
            );
        }
    }
}

/// The locker room that was added to the south end in 1994: brick, with a roof that slopes away from the stand.
fn locker_room(m: &mut Site) {
    let bay = &BAYS[0];
    let (long, out) = (12.4, -4.5);
    let roof = |v: f32| 4.0 + (v - out) * 0.245;
    let steps = 7;
    for i in 0..steps {
        let at = |i: usize| out + (WALL - 0.2 - out) * i as f32 / steps as f32;
        m.solid(
            Mat::RedBrick,
            bay.rect([0.0, at(i), long, at(i + 1)]),
            0.0,
            roof(at(i)) - 0.05,
        );
    }
    m.sheet(
        bay.rect([-0.3, out - 0.3, long + 0.3, WALL - 0.2]),
        bay.at(0.0, out),
        4.1,
        bay.v * 0.245,
        Mat::Slate,
        Mat::Charcoal,
    );
    m.show(Mat::Charcoal, bay.rect([7.4, out - 0.04, 8.4, out + 0.1]), 0.0, 2.1);
}

/// The dugouts, each with its bay's number: how far along each reaches. Measured.
pub fn dugouts() -> [(usize, [f32; 2]); 2] {
    [(0, [-2.6, 9.6]), (2, [21.2, 33.4])]
}

const DUG: [f32; 2] = [FIELD + 0.35, 24.3];
pub const DUG_FLOOR: f32 = -0.65;

/// The floor of each dugout, which is a step below the field.
pub fn pits() -> Vec<(Vec<[f32; 2]>, f32)> {
    dugouts()
        .map(|(k, [s0, s1])| (BAYS[k].rect([s0, DUG[0], s1, DUG[1]]), GROUND + DUG_FLOOR))
        .to_vec()
}

/// A low concrete dugout with an open front.
fn dugout(m: &mut Site, bay: &Bay, [s0, s1]: [f32; 2]) {
    let [v0, v1] = DUG;
    m.model.floor(
        bay.rect([s0, v0, s1, v1]),
        GROUND + DUG_FLOOR,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    let deep = |m: &mut Site, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32| {
        m.model.solid(mat, plan, GROUND + low, GROUND + high)
    };
    deep(
        m,
        Mat::Ivy,
        bay.rect([s0, v0 - 0.15, s1, v0 + 0.05]),
        DUG_FLOOR - 0.2,
        1.25,
    );
    for s in [s0, s1 - 0.2] {
        deep(m, Mat::Ivy, bay.rect([s, v0, s + 0.2, v1]), DUG_FLOOR - 0.2, 1.25);
    }
    m.solid(
        Mat::Ivy,
        bay.rect([s0 - 0.1, v0 - 0.2, s1 + 0.1, v1 + 0.15]),
        1.22,
        1.38,
    );
    deep(
        m,
        Mat::Pine,
        bay.rect([s0 + 0.4, v0 + 0.1, s1 - 0.4, v0 + 0.5]),
        DUG_FLOOR + 0.4,
        DUG_FLOOR + 0.48,
    );
    let posts = 4;
    for i in 0..=posts {
        let s = s0 + 0.1 + (s1 - s0 - 0.2) * i as f32 / posts as f32;
        deep(m, Mat::Metal, square(bay.at(s, v1 - 0.1), 0.12), DUG_FLOOR, 1.25);
    }
}
