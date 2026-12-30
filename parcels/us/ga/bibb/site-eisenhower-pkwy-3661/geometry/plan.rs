//! Lays out the mall from tables: the roofs, the outside walls and doors, the floors round their wells, the stairs,
//! the shops and the large stores.

use crate::batch::Batch;
use glam::{Vec2, Vec3};

use super::FRAME;
use crate::{
    city::{Mat, world::kit::Model},
    map,
};

pub const LOWER: f32 = 0.0;
pub const UPPER: f32 = 5.6;
/// Below the lowest ground round the mall.
pub const FOOT: f32 = -3.5;

/// How thick the outside walls are, and those inside.
const OUTER: f32 = 0.5;

/// A rectangle under one roof.
pub struct Roof {
    pub plan: [f32; 4],
    pub top: f32,
    pub mat: Mat,
}

const fn roof(plan: [f32; 4], top: f32, mat: Mat) -> Roof {
    Roof { plan, top, mat }
}

/// The roofs, which tile the whole floor of the mall. The first four after the concourse are the large stores.
pub const ROOFS: [Roof; 9] = [
    // West store, once Sears.
    roof([-202.0, -59.0, -131.0, 47.0], 11.8, Mat::Cream),
    // North store, once Belk.
    roof([-55.0, -140.0, 14.0, -31.0], 12.0, Mat::Buff),
    // South store, once Davison's and then Macy's.
    roof([-18.0, 22.0, 57.0, 126.0], 12.8, Mat::Trim),
    // East store, once JCPenney.
    roof([100.0, -68.0, 165.0, 50.0], 11.5, Mat::TanBrick),
    // The concourse and its shops, from west to east.
    roof([-131.0, -69.0, -55.0, 58.0], 11.1, Mat::Stucco),
    roof([-55.0, -31.0, 14.0, 22.0], 11.2, Mat::Stucco),
    roof([-55.0, 22.0, -18.0, 58.0], 11.1, Mat::Stucco),
    roof([14.0, -69.0, 57.0, 22.0], 11.1, Mat::Stucco),
    roof([57.0, -69.0, 100.0, 70.0], 11.1, Mat::Stucco),
];

/// A public or store door in an outside wall: where it is, which floor it opens on, how wide it is, the way out,
/// and what is written over it.
struct Way {
    at: [f32; 2],
    floor: f32,
    width: f32,
    out: [f32; 2],
    sign: &'static str,
}

const fn way(at: [f32; 2], floor: f32, width: f32, out: [f32; 2], sign: &'static str) -> Way {
    Way {
        at,
        floor,
        width,
        out,
        sign,
    }
}

const NORTH: [f32; 2] = [0.0, -1.0];
const SOUTH: [f32; 2] = [0.0, 1.0];
const WEST: [f32; 2] = [-1.0, 0.0];
const EAST: [f32; 2] = [1.0, 0.0];

const WAYS: [Way; 11] = [
    way([-113.0, -69.0], LOWER, 8.0, NORTH, "TWIN LANTERN MALL"),
    way([-113.0, 58.0], UPPER, 8.0, SOUTH, "TWIN LANTERN MALL"),
    way([85.0, -69.0], UPPER, 8.0, NORTH, "TWIN LANTERN MALL"),
    way([85.0, 70.0], LOWER, 8.0, SOUTH, "WHIRLIGIG LUNCH"),
    way([-165.0, 47.0], UPPER, 7.0, SOUTH, "BUTTON TRAIL"),
    way([-202.0, 0.0], UPPER, 7.0, WEST, "BUTTON TRAIL"),
    way([-20.0, -140.0], LOWER, 7.0, NORTH, "PADDLE PARADE COURTS"),
    way([-18.0, 88.0], UPPER, 7.0, WEST, ""),
    way([57.0, 100.0], LOWER, 7.0, EAST, ""),
    way([165.0, 0.0], LOWER, 7.0, EAST, ""),
    way([130.0, -68.0], UPPER, 7.0, NORTH, ""),
];

/// The walk up or down to a door, from the floor inside to the ground outside.
pub struct Apron {
    pub plan: Vec<[f32; 2]>,
    pub from: f32,
    pub to: f32,
    /// Its end at the door, and the one out on the ground.
    pub foot: Vec2,
    pub head: Vec2,
    wide: f32,
}

/// How far out from its door a walk meets the ground.
const APRON: f32 = 10.0;
const THICK: f32 = 0.3;

impl Apron {
    /// The cut follows the actual terrain across the width of the walk, but
    /// the slab slopes only along its length. Its fourth edge meets the mall.
    pub fn close_cut(&self, concrete: &mut Batch) {
        let along = self.head - self.foot;
        for edge in self.plan.windows(2) {
            let (a, b) = (Vec2::from(edge[0]), Vec2::from(edge[1]));
            let side = (b - a).normalize().perp();
            let out = Vec3::new(side.x, 0., side.y);
            // Split where the edge crosses a grid line or the diagonal
            // between the two triangles of a terrain square (map::in_square).
            let mut cuts = vec![0., 1.];
            for axis in [Vec2::X, Vec2::Y, Vec2::ONE] {
                let (u, v) = (a.dot(axis) / map::FINE, b.dot(axis) / map::FINE);
                for i in u.min(v).floor() as i32 + 1..v.max(u).ceil() as i32 {
                    cuts.push((i as f32 - u) / (v - u));
                }
            }
            cuts.sort_by(f32::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 0.0001);
            let section = |t| {
                let p = a.lerp(b, t);
                let y = self.from + (self.to - self.from) * (p - self.foot).dot(along) / along.length_squared();
                let ground = map::ground(p);
                let at = |h| Vec3::new(p.x, h, p.y);
                // Face the walk above the slab, and face out below it,
                // down past the lawn drawn 9 cm below ground.
                [
                    at(y.max(ground)),
                    at(y),
                    at(y - THICK),
                    at((y - THICK).min(ground - 0.10)),
                ]
            };
            let mut last = section(0.);
            for &t in &cuts[1..] {
                let next = section(t);
                for (i, normal) in [(0, -out), (2, out)] {
                    if last[i] != last[i + 1] {
                        concrete.triangle([last[i], last[i + 1], next[i]], normal);
                    }
                    if next[i] != next[i + 1] {
                        concrete.triangle([next[i], next[i + 1], last[i + 1]], normal);
                    }
                }
                last = next;
            }
        }
    }
}
pub fn aprons() -> impl Iterator<Item = Apron> {
    WAYS.iter().map(|way| {
        let (at, out) = (Vec2::from(way.at), Vec2::from(way.out));
        let foot = FRAME.at(at.x, at.y);
        let end = at + out * APRON;
        let head = FRAME.at(end.x, end.y);
        Apron {
            plan: Model::band(foot, head, way.width),
            from: way.floor,
            to: map::ground(head),
            foot,
            head,
            wide: way.width,
        }
    })
}

/// The corners of the outside wall, round from the north-west, and the height and colour of the wall that starts at
/// each.
const OUTLINE: [([f32; 2], f32, Mat); 26] = [
    ([-202.0, -59.0], 11.8, Mat::Cream),
    ([-131.0, -59.0], 11.8, Mat::Cream),
    ([-131.0, -69.0], 11.1, Mat::Stucco),
    ([-55.0, -69.0], 12.0, Mat::Buff),
    ([-55.0, -140.0], 12.0, Mat::Buff),
    ([14.0, -140.0], 12.0, Mat::Buff),
    ([14.0, -69.0], 11.1, Mat::Stucco),
    ([100.0, -69.0], 11.5, Mat::TanBrick),
    ([100.0, -68.0], 11.5, Mat::TanBrick),
    ([165.0, -68.0], 11.5, Mat::TanBrick),
    ([165.0, 50.0], 11.5, Mat::TanBrick),
    ([100.0, 50.0], 11.1, Mat::Stucco),
    ([100.0, 66.0], 11.1, Mat::Stucco),
    ([92.0, 70.0], 11.1, Mat::Stucco),
    ([78.0, 70.0], 11.1, Mat::Stucco),
    ([70.0, 66.0], 11.1, Mat::Stucco),
    ([57.0, 66.0], 12.8, Mat::Trim),
    ([57.0, 126.0], 12.8, Mat::Trim),
    ([-18.0, 126.0], 12.8, Mat::Trim),
    ([-18.0, 58.0], 11.1, Mat::Stucco),
    ([-55.0, 58.0], 11.1, Mat::Stucco),
    ([-75.0, 58.0], 11.1, Mat::Stucco),
    ([-131.0, 58.0], 11.1, Mat::Stucco),
    ([-131.0, 47.0], 11.8, Mat::Cream),
    ([-202.0, 47.0], 11.8, Mat::Cream),
    ([-202.0, -10.0], 11.8, Mat::Cream),
];

fn at([u, v]: [f32; 2]) -> Vec2 {
    FRAME.at(u, v)
}

fn outside(m: &mut Model) {
    for (i, &(a, top, mat)) in OUTLINE.iter().enumerate() {
        let (a, b) = (Vec2::from(a), Vec2::from(OUTLINE[(i + 1) % OUTLINE.len()].0));
        let along = (b - a).normalize();
        // The doors that are in this stretch of wall.
        let gaps: Vec<[f32; 4]> = WAYS
            .iter()
            .filter_map(|way| {
                let off = Vec2::from(way.at) - a;
                let (s, aside) = (off.dot(along), off.perp_dot(along).abs());
                (aside < 0.1 && s > 0.0 && s < a.distance(b)).then(|| {
                    [
                        s - way.width / 2.0,
                        s + way.width / 2.0,
                        way.floor - 0.1,
                        way.floor + 3.4,
                    ]
                })
            })
            .collect();
        m.wall(mat, at(a.into()), at(b.into()), OUTER, FOOT, top + 0.4, &gaps);
    }
    for way in &WAYS {
        let (door, out) = (Vec2::from(way.at), Vec2::from(way.out));
        let side = out.perp() * (way.width / 2.0 + 0.5);
        let canopy = [
            door + side,
            door - side,
            door - side + out * 3.0,
            door + side + out * 3.0,
        ];
        let red = way.sign == "TWIN LANTERN MALL";
        m.show(
            if red { Mat::RedCloth } else { Mat::Charcoal },
            FRAME.outline(&canopy.map(Into::into)),
            way.floor + 3.4,
            way.floor + 3.8,
        );
        if !way.sign.is_empty() {
            let face = [
                door + side + out * 2.92,
                door - side + out * 2.92,
                door - side + out * 3.05,
                door + side + out * 3.05,
            ];
            m.show(
                Mat::Navy,
                FRAME.outline(&face.map(Into::into)),
                way.floor + 3.8,
                way.floor + 5.0,
            );
            let out = FRAME.u * out.x + FRAME.v * out.y;

            let pixel = ((way.width + 0.6) / (6 * way.sign.len()) as f32).min(0.11);
            m.sign(
                way.sign,
                Mat::LitSign,
                at(door.into()) + out * 3.1,
                way.floor + 4.4,
                out,
                pixel,
            );
        }
        m.light(at((door - out * 2.0).into()), way.floor + 3.2, 120_000.0, 12.0);
    }
    for apron in aprons() {
        m.ramp(
            apron.foot,
            apron.head,
            apron.wide,
            apron.from,
            apron.to,
            THICK,
            Mat::Concrete,
            Mat::Concrete,
        );
        // Where the ground stands above the walk, a low wall holds it back on each side.
        if apron.to > apron.from + 0.3 {
            let side = (apron.head - apron.foot).normalize().perp() * (apron.wide / 2.0 + 0.1);
            for side in [side, -side] {
                m.solid(
                    Mat::Concrete,
                    Model::band(apron.foot + side, apron.head + side, 0.2),
                    apron.from - 0.3,
                    apron.to + 0.2,
                );
            }
        }
    }
}

/// The white round drum at the corner of the south store, the two green domes, and the raised boxes on the roofs.
fn roofline(m: &mut Model) {
    for roof in &ROOFS {
        m.show(Mat::Roof, FRAME.rect(roof.plan), roof.top - 0.2, roof.top);
    }
    let ring = |m: &mut Model, mat: Mat, [u, v]: [f32; 2], r: f32, low: f32, high: f32| {
        let corners: Vec<[f32; 2]> = (0..16)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 16.0;
                [u + r * a.cos(), v + r * a.sin()]
            })
            .collect();
        m.show(mat, FRAME.outline(&corners), low, high);
    };
    ring(m, Mat::Trim, [53.0, 127.0], 10.0, FOOT, 12.4);
    ring(m, Mat::Glass, [53.0, 127.0], 10.1, 7.0, 9.4);
    for dome in [[-112.0, -5.0], [84.0, -4.0]] {
        for (i, r) in [6.0, 5.0, 3.6, 2.0, 0.6].into_iter().enumerate() {
            let low = 11.1 + i as f32 * 1.1;
            ring(m, Mat::Sage, dome, r, low, low + 1.1);
        }
    }
    for (plan, low, top) in [
        ([-48.0, -44.0, 4.0, -33.0], 12.0, 18.2),
        ([110.0, -66.0, 155.0, -46.0], 11.5, 18.8),
    ] {
        m.show(Mat::TanBrick, FRAME.rect(plan), low, top);
    }
    // The higher roof along the concourse, its skylights, and the raised middle of the centre court.
    m.show(Mat::Roof, FRAME.rect([-93.0, -13.0, -40.0, 5.0]), 11.1, 13.4);
    m.show(Mat::Roof, FRAME.rect([40.0, -13.0, 72.0, 5.0]), 11.1, 13.4);
    m.show(Mat::Roof, FRAME.rect([-30.0, -24.0, 30.0, 20.0]), 11.2, 14.2);
    for u in (-87..-45).step_by(5).chain((42..68).step_by(5)) {
        m.show(
            Mat::Glass,
            FRAME.rect([u as f32, -7.0, u as f32 + 3.0, -1.0]),
            13.4,
            14.0,
        );
    }
    for u in (-24..24).step_by(7) {
        for v in [-9.0, -2.0, 5.0] {
            m.show(
                Mat::Glass,
                FRAME.rect([u as f32, v, u as f32 + 3.0, v + 3.0]),
                14.2,
                14.9,
            );
        }
    }
}

pub fn build() -> Model {
    let mut m = Model::default();
    outside(&mut m);
    roofline(&mut m);
    m
}

#[test]
fn every_entrance_closes_the_gap_to_the_terrain() {
    assert_eq!(aprons().count(), 11);
    for apron in aprons() {
        let mut b = Batch::default();
        apron.close_cut(&mut b);
        assert!(!b.indices.is_empty());
        assert!(b.positions.iter().flatten().all(|n| n.is_finite()));
    }
    let mut model = Model::default();
    roofline(&mut model);
    for roof in &ROOFS {
        assert!(model.parts.iter().any(|part| part.plan == FRAME.rect(roof.plan)));
    }
}
