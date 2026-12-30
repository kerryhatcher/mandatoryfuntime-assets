//! What is round the building: the steps on First Street, the terrace over the basement on Cherry Street with
//! its double stair, the stair at the northeast corner, the lane on the south, lamps and planting.

use super::{parts::*, *};

/// The north terrace, and the terrace along the east side with its landing at the northeast corner.
const NORTH: [[f32; 2]; 4] = [[-221.0, 164.8], [-184.0, 164.8], [-184.0, 176.5], [-221.0, 176.5]];
const EAST: [[f32; 2]; 12] = [
    [-184.0, 171.5],
    [-181.0, 171.5],
    [-176.3, 176.05],
    [-174.2, 178.2],
    [-170.0, 182.5],
    [-170.0, 229.0],
    [-174.85, 229.0],
    [-174.85, 183.5],
    [-179.1, 183.5],
    [-181.9, 180.65],
    [-181.9, 176.4],
    [-184.0, 176.4],
];

/// The steps to First Street: their top, how far each falls and reaches, and their ends.
const STEPS_X: f32 = -170.0;
const RISE: f32 = 0.175;
const TREAD: f32 = 0.3;
const STEPS_Z: [f32; 2] = [192.0, 213.0];
const RISERS: usize = 17;
const RAILS: [f32; 5] = [194.3, 198.3, 202.5, 206.8, 211.0];

/// The corner stair: where it starts and ends, as distances out from the corner door, and half its width.
const DOOR: Vec2 = Vec2::new(-180.5, 182.08);
const CORNER_OUT: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
const NE_FROM: f32 = 7.2;
const NE_TO: f32 = 14.2;
const NE_HALF: f32 = 1.5;
const NE_RISERS: usize = 20;

/// The Cherry Street stair: the middle of its landing, half the landing, the length of a flight, and its z.
const MIDDLE: f32 = -201.2;
const LANDING: f32 = 2.5;
const FLIGHT: f32 = 5.4;
const STAIR_Z: [f32; 2] = [161.6, 164.8];
const FLIGHT_RISERS: usize = 17;

/// The south lane's kerb, and the fenced yard with the cooling towers.
const KERB: [[f32; 2]; 4] = [[-212.0, 230.2], [-195.0, 235.3], [-180.0, 235.3], [-166.0, 230.2]];
const YARD: [f32; 4] = [-229.0, 222.3, -222.0, 231.0];

/// The pavement at the northeast corner, in two convex parts. The ground grid is smeared there, so it is cut
/// away and this is laid in its place: its lowest z, the height there, and how much it rises for each metre.
const CORNER_PLANS: [&[[f32; 2]]; 2] = [
    &[[-184.0, 164.8], [-181.0, 164.8], [-181.0, 171.5], [-184.0, 171.5]],
    &[
        [-181.0, 164.8],
        [-167.5, 164.8],
        [-167.5, 182.5],
        [-170.0, 182.5],
        [-181.0, 171.5],
    ],
];
const PAVE_Z: f32 = 164.8;
const PAVE: f32 = 1.45;
const PAVE_RISE: f32 = 0.05;

fn paving(z: f32) -> f32 {
    PAVE + (z - PAVE_Z) * PAVE_RISE
}

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    CORNER_PLANS.iter().map(|plan| (plan.to_vec(), PAVE)).collect()
}

/// The point on the corner stair's middle line, `d` metres out from the corner door.
pub(super) fn ne_stair(d: f32) -> Vec2 {
    DOOR + CORNER_OUT * d
}

/// A point beside the corner stair.
fn ne_at(d: f32, aside: f32) -> Vec2 {
    ne_stair(d) + CORNER_OUT.perp() * aside
}

/// A box from corner to corner of the corner stair, between two distances out and two to the side.
fn ne_plan([d0, d1]: [f32; 2], [a0, a1]: [f32; 2]) -> Vec<[f32; 2]> {
    vec![
        ne_at(d0, a0).into(),
        ne_at(d1, a0).into(),
        ne_at(d1, a1).into(),
        ne_at(d0, a1).into(),
    ]
}

fn ne_height(d: f32) -> f32 {
    F - (d - NE_FROM).clamp(0.0, NE_TO - NE_FROM) / (NE_TO - NE_FROM) * NE_RISERS as f32 * RISE
}

/// The edges of the terraces that drop to the street, each with a railing.
fn edges_of_terraces() -> Vec<[Vec2; 2]> {
    let p = |x: f32, z: f32| vec2(x, z);
    vec![
        [p(-221.0, 176.4), p(-221.0, 164.8)],
        [p(-221.0, 164.8), p(MIDDLE - LANDING, 164.8)],
        [p(MIDDLE + LANDING, 164.8), p(-184.0, 164.8)],
        [p(-184.0, 164.8), p(-184.0, 171.5)],
        [p(-184.0, 171.5), p(-181.0, 171.5)],
        [p(-181.0, 171.5), ne_at(NE_FROM, -NE_HALF)],
        [ne_at(NE_FROM, NE_HALF), p(-170.0, 182.5)],
        [p(-170.0, 182.5), p(-170.0, STEPS_Z[0] - 1.0)],
    ]
}

/// Black posts along the lane's kerb.
fn bollards() -> Vec<Vec2> {
    let mut all = Vec::new();
    for pair in KERB.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let count = (a.distance(b) / 2.8).round() as usize;
        all.extend((0..count).map(|i| a.lerp(b, (i as f32 + 0.5) / count as f32) - vec2(0.0, 0.4)));
    }
    all
}

/// Lamp posts that stand on the ground.
fn lamps() -> [Vec2; 4] {
    [
        vec2(-171.0, 228.0),
        vec2(-188.0, 233.8),
        vec2(-213.0, 162.4),
        vec2(-190.0, 160.8),
    ]
}

impl Scene {
    pub(super) fn auditorium_site(&mut self, detail: bool) {
        self.auditorium_corner_paving(detail);
        self.auditorium_terraces(detail);
        self.auditorium_front_steps(detail);
        self.auditorium_corner_stair(detail);
        self.auditorium_cherry_stair(detail);
        if detail {
            self.auditorium_corner_planters();
            self.auditorium_lane();
            self.auditorium_planting();
        }
    }

    pub(in crate::city) fn auditorium_ground(&mut self, tile: IVec2) {
        // Pale paving on the sidewalks and round the lane's side.
        for plan in [
            boxed([-222.0, 160.5, -176.0, 176.4]),
            vec![[-181.0, 165.0], [-163.8, 165.0], [-163.8, 190.0], [-174.0, 183.0]],
            boxed([-170.0, 182.0, -163.8, 229.0]),
            vec![
                [-222.0, 229.0],
                [-163.8, 228.0],
                [-166.0, 230.4],
                [-180.0, 235.5],
                [-195.0, 235.5],
                [-212.0, 230.4],
            ],
        ] {
            self.paint_in(tile, Mat::Concrete, &plan, 1);
        }
    }

    /// The pavement at the northeast corner, with a low wall where the ground round it stands higher.
    fn auditorium_corner_paving(&mut self, detail: bool) {
        for plan in CORNER_PLANS {
            for t in triangulate(plan) {
                let corners = t.map(|i| Vec3::new(plan[i][0], paving(plan[i][1]), plan[i][1]));
                self.mat(Mat::Concrete).triangle(corners, Vec3::Y);
            }
        }
        if !detail {
            return;
        }
        // The sides that are open to the city: the street's, and the east.
        for [a, b] in [
            [vec2(-184.0, 164.8), vec2(-167.5, 164.8)],
            [vec2(-167.5, 164.8), vec2(-167.5, 182.5)],
            [vec2(-167.5, 182.5), vec2(-170.0, 182.5)],
        ] {
            let count = a.distance(b).ceil() as usize;
            let inward = (b - a).normalize().perp();
            for i in 0..count {
                let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / count as f32));
                let [low_p, low_q] = [p, q].map(|p| Vec3::new(p.x, paving(p.y) - 0.3, p.y));
                let [high_p, high_q] = [p, q].map(|p| Vec3::new(p.x, map::ground(p).max(paving(p.y)) + 0.02, p.y));
                self.aud_flat_quad(WORN, [low_p, low_q, high_q, high_p], Vec3::new(inward.x, 0.0, inward.y));
                self.aud_flat_quad(
                    WORN,
                    [low_p, low_q, high_q, high_p],
                    -Vec3::new(inward.x, 0.0, inward.y),
                );
            }
        }
    }

    /// A stone cap along the top of a wall.
    fn aud_cap(&mut self, rgb: u32, a: Vec3, b: Vec3, tall: f32, wide: f32) {
        let along = (b - a).normalize();
        let up = along.with_y(0.0).normalize().cross(Vec3::Y).cross(along).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        self.tinted(rgb, |batch| {
            batch.tilted_block((a + b) / 2.0, along, up, Vec3::new(a.distance(b), tall, wide))
        });
    }

    fn auditorium_terraces(&mut self, detail: bool) {
        for plan in [&NORTH[..], &EAST[..]] {
            self.tinted(0xaaa598, |batch| batch.sheet(plan, F, true));
        }
        for (i, [a, b]) in edges_of_terraces().into_iter().enumerate() {
            // The winding of these runs, so that each face looks out.
            let out = (b - a).normalize().perp() * -1.0;
            let out = if contains(&NORTH, (a + b) / 2.0 + out * 0.4) || contains(&EAST, (a + b) / 2.0 + out * 0.4) {
                -out
            } else {
                out
            };
            let face = Face {
                at: (a + b) / 2.0,
                right: vec2(out.y, -out.x),
                out,
            };
            let half = a.distance(b) / 2.0;
            // The north wall has the basement's low, wide arches, clear of the stair.
            let mut arches: Vec<Arch> = Vec::new();
            if i == 1 || i == 2 {
                for bay in [0, 1, 7, 8] {
                    let x = face.along(vec2(COLUMN_X + BAY * (bay as f32 + 0.5), 164.8));
                    if x.abs() < half - 1.3 {
                        let p = face.point(x, 0.0, 0.3);
                        let earth = map::ground(vec2(p.x, p.z)) - F;
                        let sill = (earth + 0.25).min(-1.3);
                        arches.push(Arch {
                            at: x,
                            half: 1.3,
                            sill,
                            spring: (-0.45_f32 - 1.0).max(sill + 0.1),
                            rise: 1.0,
                        });
                    }
                }
                arches.sort_by(|a, b| a.at.total_cmp(&b.at));
            }
            self.aud_arched_wall(STUCCO, &face, [-half, half], [-4.5, -0.15], &arches, 0.35);
            for arch in &arches {
                self.aud_arch_fill(GLASS, &face, arch, 0.35);
                if detail {
                    // A red brick surround and an iron grille like a fan.
                    self.aud_archivolt(BRICK, &face, arch, 0.36, 0.05);
                    for side in [-1.0, 1.0] {
                        self.aud_slab(
                            BRICK,
                            &face,
                            arch.at + side * (arch.half + 0.18),
                            (arch.sill + arch.spring) / 2.0,
                            0.05,
                            [0.36, arch.spring - arch.sill, 0.08],
                        );
                    }
                    self.aud_fan_bars(IRON, &face, arch, 0.1, 13, 0.035);
                    let below = Arch {
                        spring: arch.sill,
                        rise: 0.0,
                        ..*arch
                    };
                    for k in 0..12 {
                        let x = arch.at - arch.half + arch.half * 2.0 * (k as f32 + 0.5) / 12.0;
                        self.aud_slab(
                            IRON,
                            &face,
                            x,
                            (below.sill + arch.spring) / 2.0,
                            -0.08,
                            [0.03, arch.spring - below.sill, 0.03],
                        );
                    }
                }
            }
            // Brick strips between the panels, and a brick band under the stone coping.
            if detail {
                let count = (half * 2.0 / BAY).round().max(1.0) as usize;
                for k in 0..=count {
                    let x = -half + 0.3 + (half * 2.0 - 0.6) * k as f32 / count as f32;
                    if !arches.iter().any(|arch| (x - arch.at).abs() < arch.half + 0.6) {
                        self.aud_slab(BRICK, &face, x, -2.3, 0.07, [0.55, 4.2, 0.1]);
                    }
                }
                self.aud_slab(BRICK, &face, 0.0, -0.3, 0.09, [half * 2.0, 0.3, 0.12]);
            }
            let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            self.aud_cap(PALE, at(a, F - 0.06), at(b, F - 0.06), 0.18, 0.45);
            if detail {
                self.aud_railing(at(a, F), at(b, F));
            }
        }
    }

    fn auditorium_front_steps(&mut self, detail: bool) {
        let [z0, z1] = STEPS_Z;
        for i in 0..RISERS {
            let (x0, top) = (STEPS_X + TREAD * i as f32, F - RISE * (i + 1) as f32);
            // The foot of the flight is buried where the street has climbed.
            let middle = Vec3::new(x0 + TREAD / 2.0, (top + 0.5) / 2.0, (z0 + z1) / 2.0);
            self.aud_cuboid(0xbab4a6, middle, Vec3::X, Vec3::new(TREAD, top - 0.5, z1 - z0));
            if detail {
                self.aud_cuboid(
                    PALE,
                    Vec3::new(x0 + TREAD - 0.04, top + 0.005, (z0 + z1) / 2.0),
                    Vec3::X,
                    Vec3::new(0.09, 0.02, z1 - z0),
                );
            }
        }
        // A pier at each end, with a lamp on it.
        for z in [z0 - 0.55, z1 + 0.55] {
            self.aud_cuboid(
                STONE,
                Vec3::new(-169.5, (F + 0.9 + 0.5) / 2.0, z),
                Vec3::X,
                Vec3::new(1.0, F + 0.4, 1.0),
            );
            self.aud_cuboid(PALE, Vec3::new(-169.5, F + 0.97, z), Vec3::X, Vec3::new(1.2, 0.16, 1.2));
            self.aud_acorn_lamp(Vec3::new(-169.5, F + 1.05, z));
        }
        // A sloped cheek runs down beside each end of the steps.
        for z in [z0 - 0.3, z1 + 0.3] {
            let reach = TREAD * RISERS as f32;
            let a = Vec3::new(STEPS_X + 0.4, F - 0.1, z);
            let b = Vec3::new(STEPS_X + reach, F - RISE * RISERS as f32 + 0.1, z);
            self.aud_cap(STONE, a, b, 0.5, 0.45);
        }
        if !detail {
            return;
        }
        let reach = TREAD * RISERS as f32;
        for z in RAILS {
            let fall = |x: f32| F - (x - STEPS_X) * RISE / TREAD;
            let at = |x: f32, y: f32| Vec3::new(x, fall(x) + y, z);
            self.aud_cap(IRON, at(STEPS_X, 0.95), at(STEPS_X + reach, 0.95), 0.06, 0.06);
            for i in 0..4 {
                let x = STEPS_X + 0.1 + (reach - 0.2) * i as f32 / 3.0;
                self.aud_cuboid(IRON, at(x, 0.45), Vec3::X, Vec3::new(0.05, 1.0, 0.05));
            }
        }
        // The music registry's plaque, left of the southernmost door.
        let face = Face::of(&PLAN, EAST_EDGE).0;
        let along = face.along(vec2(-174.85, 221.05));
        let shapes = plaque();
        let corner = face.point(along - 0.2, 2.0, 0.02);
        let place = crate::city::world::art::Place {
            corner,
            right: face.right3(),
            down: Vec3::NEG_Y,
            out: face.out3(),
        };
        self.picture(place, [160.0, 160.0], 0.0025, 1.0, &shapes);
    }

    fn auditorium_corner_stair(&mut self, detail: bool) {
        let along = Vec3::new(CORNER_OUT.x, 0.0, CORNER_OUT.y);
        let tread = (NE_TO - NE_FROM) / NE_RISERS as f32;
        for i in 0..NE_RISERS {
            let top = F - RISE * (i + 1) as f32;
            let p = ne_stair(NE_FROM + tread * (i as f32 + 0.5));
            self.aud_cuboid(
                0x9e9b93,
                Vec3::new(p.x, (top + 0.4) / 2.0, p.y),
                along,
                Vec3::new(tread, top - 0.4, NE_HALF * 2.0),
            );
            if detail {
                let nose = ne_stair(NE_FROM + tread * (i as f32 + 0.95));
                self.aud_cuboid(
                    PALE,
                    Vec3::new(nose.x, top + 0.005, nose.y),
                    along,
                    Vec3::new(0.08, 0.02, NE_HALF * 2.0),
                );
            }
        }
        // The landing from the door to the head of the stair.
        self.tinted(0xaaa598, |batch| {
            batch.sheet(&ne_plan([0.0, NE_FROM], [-NE_HALF, NE_HALF]), F + 0.002, true)
        });
        // Red brick cheek walls, and one black rail down the middle.
        for side in [-1.0, 1.0] {
            let a = side * (NE_HALF + 0.2);
            let slope = |d: f32| {
                let p = ne_at(d, a);
                Vec3::new(p.x, ne_height(d) + 0.2, p.y)
            };
            let (top, foot) = (slope(NE_FROM), slope(NE_TO - 0.6));
            for k in 0..8 {
                let (from, to) = (top.lerp(foot, k as f32 / 8.0), top.lerp(foot, (k + 1) as f32 / 8.0));
                let middle = (from + to) / 2.0;
                let high = from.y.max(to.y) - 0.1;
                self.aud_cuboid(
                    BRICK,
                    Vec3::new(middle.x, (high + 0.6) / 2.0, middle.z),
                    along,
                    Vec3::new(from.xz().distance(to.xz()), high - 0.6, 0.4),
                );
            }
            self.aud_cap(BRICK, top, foot, 0.28, 0.5);
        }
        if detail {
            let at = |d: f32| {
                let p = ne_stair(d);
                Vec3::new(p.x, ne_height(d) + 0.95, p.y)
            };
            self.aud_cap(IRON, at(NE_FROM), at(NE_TO), 0.06, 0.06);
            for i in 0..5 {
                let p = at(NE_FROM + 0.1 + (NE_TO - NE_FROM - 0.2) * i as f32 / 4.0);
                self.aud_cuboid(IRON, p - Vec3::Y * 0.5, along, Vec3::new(0.05, 1.0, 0.05));
            }
        }
    }

    /// Brick planters each side of the corner stair's foot.
    fn auditorium_corner_planters(&mut self) {
        for side in [-1.0, 1.0] {
            let [a, b] = [NE_HALF + 0.45, NE_HALF + 3.0].map(|aside| {
                let p = ne_at(12.2, side * aside);
                Vec3::new(p.x, paving(p.y) + 0.35, p.y)
            });
            self.aud_cap(BRICK, a, b, 0.9, 0.35);
            self.aud_cap(PALE, a + Vec3::Y * 0.48, b + Vec3::Y * 0.48, 0.08, 0.45);
            for i in 0..3 {
                let p = ne_at(11.2, side * (NE_HALF + 0.9 + i as f32 * 0.85));
                let at = Vec3::new(p.x, ne_height(11.2).min(paving(p.y) + 1.0), p.y);
                self.tinted(0x2c4424, |batch| batch.tuft(at, Vec3::new(0.55, 0.5, 0.55)));
                self.aud_cuboid(
                    0x4a3426,
                    at.with_y((at.y + paving(p.y)) / 2.0 - 0.15),
                    Vec3::X,
                    Vec3::new(0.7, (at.y - paving(p.y)).max(0.1), 0.7),
                );
            }
        }
    }

    /// Two flights against the basement wall, falling outwards from a landing over a door.
    fn auditorium_cherry_stair(&mut self, detail: bool) {
        let [z0, z1] = STAIR_Z;
        let z = (z0 + z1) / 2.0;
        self.aud_cuboid(
            0xaaa598,
            Vec3::new(MIDDLE, F - 0.2, z),
            Vec3::X,
            Vec3::new(LANDING * 2.0, 0.4, z1 - z0),
        );
        for side in [-1.0_f32, 1.0] {
            // The landing stands on piers each side of the door.
            self.aud_cuboid(
                STUCCO,
                Vec3::new(MIDDLE + side * 1.95, (F - 0.4) / 2.0, z),
                Vec3::X,
                Vec3::new(1.1, F - 0.4, z1 - z0),
            );
            let tread = FLIGHT / FLIGHT_RISERS as f32;
            for i in 0..FLIGHT_RISERS {
                let top = F - RISE * (i + 1) as f32;
                let x = MIDDLE + side * (LANDING + tread * (i as f32 + 0.5));
                self.aud_cuboid(
                    STUCCO,
                    Vec3::new(x, (top + 0.4) / 2.0, z),
                    Vec3::X,
                    Vec3::new(tread, top - 0.4, z1 - z0),
                );
                self.aud_cuboid(
                    0xaaa598,
                    Vec3::new(x, top + 0.005, z),
                    Vec3::X,
                    Vec3::new(tread, 0.02, z1 - z0),
                );
            }
            let rail = z0 + 0.1;
            let top = Vec3::new(MIDDLE + side * LANDING, F, rail);
            let foot = Vec3::new(
                MIDDLE + side * (LANDING + FLIGHT),
                F - RISE * FLIGHT_RISERS as f32,
                rail,
            );
            self.aud_cap(PALE, top + Vec3::Y * 0.05, foot + Vec3::Y * 0.05, 0.2, 0.3);
            if detail {
                self.aud_railing(top, foot);
            }
        }
        if detail {
            self.aud_railing(
                Vec3::new(MIDDLE - LANDING, F, z0 + 0.1),
                Vec3::new(MIDDLE + LANDING, F, z0 + 0.1),
            );
        }
        // The door under the landing, in an arch of brick.
        let face = Face {
            at: vec2(MIDDLE, z1 - 0.05),
            right: vec2(-1.0, 0.0),
            out: vec2(0.0, -1.0),
        };
        let earth = map::ground(vec2(MIDDLE, z0)) - F;
        let door = Arch {
            at: 0.0,
            half: 0.8,
            sill: earth - 0.1,
            spring: -1.3,
            rise: 0.75,
        };
        self.aud_arch_fill(0x2a2420, &face, &door, -0.02);
        self.aud_archivolt(BRICK, &face, &door, 0.3, 0.08);
    }

    fn auditorium_lane(&mut self) {
        for at in bollards() {
            let base = on_ground(at.into());
            self.aud_cuboid(IRON, base + Vec3::Y * 0.45, Vec3::X, Vec3::new(0.16, 0.9, 0.16));
            self.aud_cuboid(IRON, base + Vec3::Y * 0.95, Vec3::X, Vec3::new(0.22, 0.12, 0.22));
        }
        // The kerb, edged with brick.
        for pair in KERB.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|p| on_ground(p) + Vec3::Y * 0.05);
            self.aud_cap(BRICK, a, b, 0.16, 0.45);
        }
        for at in lamps() {
            self.aud_acorn_lamp(on_ground(at.into()));
        }
        // The cooling towers in their fenced yard.
        let [x0, z0, x1, z1] = YARD;
        let corners = boxed(YARD).into_iter().map(on_ground).collect::<Vec<_>>();
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let count = (a.distance(b) / 0.2) as usize;
            for k in 0..count {
                let p = a.lerp(b, k as f32 / count as f32);
                self.aud_cuboid(IRON, p + Vec3::Y * 1.0, Vec3::X, Vec3::new(0.03, 2.0, 0.03));
            }
            self.aud_cap(IRON, a + Vec3::Y * 1.9, b + Vec3::Y * 1.9, 0.07, 0.07);
        }
        let middle = vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        for side in [-1.7, 1.7] {
            let base = on_ground((middle + vec2(0.71, 0.71) * side).into());
            self.aud_cuboid(
                0x9a9e9c,
                base + Vec3::Y * 1.1,
                Vec3::new(0.71, 0.0, 0.71),
                Vec3::new(3.0, 2.2, 3.0),
            );
            for i in 0..4 {
                let turn = Vec3::new((i as f32 * 0.785).cos(), 0.0, (i as f32 * 0.785).sin());
                self.aud_cuboid(0x333838, base + Vec3::Y * 2.24, turn, Vec3::new(2.4, 0.06, 0.2));
            }
        }
    }

    fn auditorium_planting(&mut self) {
        let stands = |x: f32, z: f32| {
            let base = on_ground([x, z]);
            if CORNER_PLANS.iter().any(|plan| contains(plan, vec2(x, z))) {
                base.with_y(paving(z))
            } else {
                base
            }
        };
        let shrub = |scene: &mut Scene, x: f32, z: f32, wide: f32, tall: f32| {
            let base = stands(x, z);
            scene.tinted(0x2c4424, |batch| {
                batch.tuft(base + Vec3::Y * tall * 0.5, Vec3::new(wide, tall * 0.55, wide))
            });
        };
        // Clipped box beside the southernmost doors, behind a pale kerb.
        for i in 0..8 {
            let (x, z) = (if i % 2 == 0 { -169.4 } else { -168.6 }, 216.4 + i as f32 * 1.45);
            shrub(self, x, z, 0.72, 0.95);
        }
        let kerb = |scene: &mut Scene, a: [f32; 2], b: [f32; 2], rgb: u32| {
            let [a, b] = [a, b].map(|p| on_ground(p) + Vec3::Y * 0.12);
            scene.aud_cap(rgb, a, b, 0.3, 0.25);
        };
        kerb(self, [-167.8, 215.2], [-167.8, 227.5], PALE);
        // Beds under the north wall, each side of the stair, and round the corner stair.
        for (from, to) in [(-220.0, -210.2), (-192.2, -185.0)] {
            let count = ((to - from) / 1.6) as usize;
            for i in 0..=count {
                let x = from + (to - from) * i as f32 / count as f32;
                let tall = 0.7 + self.random() * 0.5;
                shrub(self, x, 163.9, 0.6, tall);
            }
            kerb(self, [from - 0.8, 162.6], [to + 0.8, 162.6], BRICK);
        }
        for (x, z) in [
            (-181.6, 170.0),
            (-179.8, 171.2),
            (-178.2, 172.6),
            (-172.3, 179.6),
            (-171.0, 181.2),
            (-169.0, 184.0),
            (-169.0, 186.0),
            (-169.0, 188.0),
        ] {
            let tall = 0.8 + self.random() * 0.6;
            shrub(self, x, z, 0.75, tall);
        }
        kerb(self, [-168.0, 182.5], [-168.0, 190.8], BRICK);
        // Two young trees, bare in winter, by the corner.
        for (x, z) in [(-182.8, 167.5), (-168.6, 180.4)] {
            let base = stands(x, z);
            self.aud_cuboid(0x544438, base + Vec3::Y * 1.4, Vec3::X, Vec3::new(0.16, 2.8, 0.16));
            for i in 0..9 {
                let turn = i as f32 * 2.4;
                let tip = Vec3::new(turn.cos() * 1.2, 1.0 + (i % 3) as f32 * 0.6, turn.sin() * 1.2);
                let from = base + Vec3::Y * (1.8 + 0.12 * i as f32);
                let way = tip.normalize();
                let up = way.cross(Vec3::Y).normalize().cross(way);
                self.tinted(0x544438, |batch| {
                    batch.tilted_block(from + tip / 2.0, way, up, Vec3::new(tip.length(), 0.05, 0.05))
                });
            }
        }
    }
}

/// The round plaque: cream words on dark grey-green.
fn plaque() -> Vec<crate::city::world::art::Shape> {
    use crate::city::world::art::Shape;
    let cream = 0xe4dcc0;
    let mut shapes = vec![
        Shape::Ellipse(cream, [80.0, 80.0], [79.0, 79.0], 0.0),
        Shape::Ellipse(0x33463e, [80.0, 80.0], [75.0, 75.0], 0.0),
    ];
    for (text, y) in [
        ("HISTORIC", 24.0),
        ("MACON MUSIC", 34.0),
        ("REGISTRY", 44.0),
        ("CITY AUDITORIUM", 58.0),
        ("LITTLE RICHARD", 74.0),
        ("OTIS REDDING", 84.0),
        ("AND THE ALLMAN", 94.0),
        ("BROTHERS BAND", 104.0),
        ("PERFORMED HERE", 114.0),
        ("THE CHARLES COX", 130.0),
        ("FAMILY TRUST", 140.0),
    ] {
        shapes.push(Shape::Text(cream, text, [80.0, y], 1.0));
    }
    shapes
}
