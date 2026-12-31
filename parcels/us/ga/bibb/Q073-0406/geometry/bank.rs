// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! Two levels of the church playground, seen from Forsyth Street. Coordinates are in the map block.
use crate::{
    city::{
        Mat, Scene,
        world::{
            kit::Model,
            outdoors::{self, up},
        },
    },
    map,
};
use glam::{Vec2, Vec3, vec2};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_stairs_clear_the_mesh_and_have_a_walking_surface() {
        let m = model();
        for (a, b, _, _) in FLIGHTS {
            for i in 1..40 {
                let p = a.lerp(b, i as f32 / 40.0);
                assert!(
                    m.slabs
                        .iter()
                        .any(|slab| crate::batch::contains(&slab.plan, p))
                );
                for line in LINES {
                    assert!(outdoors::from_line(p, line) > 0.32, "fence in stair at {p}");
                }
            }
        }
        assert!(LOWER_EAST.last().unwrap().distance(LOWER_WEST[0]) > 1.1);
        assert_eq!(UPPER_EAST[0], LOWER_EAST[0]);
    }

    fn paved(p: Vec2) -> bool {
        let home = &super::super::HOME;
        let frame = home.site().0;
        let delta = p - frame.origin;
        let local = vec2(delta.dot(frame.u), delta.dot(frame.v));
        home.yard
            .paved
            .iter()
            .any(|(_, plan)| crate::batch::contains(plan, local))
    }

    #[test]
    fn lot_reaches_the_steel_steps_and_tree_clears_the_concrete_flight() {
        let (foot, head, width, _) = FLIGHTS[0];
        let uphill = (head - foot).normalize();
        for across in [-0.45, 0.0, 0.45] {
            let p = foot + uphill.perp() * (across * width);
            for back in [0.02, 0.5, 1.0] {
                assert!(paved(p - uphill * back));
            }
        }
        assert!(paved(vec2(-894.0, 859.0)));
        assert!(!paved(vec2(-894.0, 862.0)));
        let (a, b, wide, _) = FLIGHTS[1];
        for &[x, z, ..] in crate::city::world::parcels::college_st_753::HOME.yard.trees {
            assert!(outdoors::from_line(vec2(x, z), &[a, b]) > wide / 2.0 + 0.3);
        }
    }
}

const HIGH: f32 = 1.2;
const LOWER_EAST: &[Vec2] = &[
    vec2(-878.8, 862.8),
    vec2(-886.0, 862.6),
    vec2(-894.0, 864.0),
    vec2(-898.3, 865.0),
];
const LOWER_WEST: &[Vec2] = &[
    vec2(-899.7, 865.4),
    vec2(-906.0, 867.0),
    vec2(-913.2, 868.7),
    vec2(-925.1, 871.5),
];
const UPPER_EAST: &[Vec2] = &[
    LOWER_EAST[0],
    vec2(-882.0, 867.0),
    vec2(-889.0, 873.0),
    vec2(-893.5, 876.1),
    vec2(-895.7, 877.6),
];
const UPPER_WEST: &[Vec2] = &[
    vec2(-897.2, 879.9),
    vec2(-901.0, 881.0),
    vec2(-907.5, 883.0),
];
const RETURN: &[Vec2] = &[UPPER_EAST[3], vec2(-891.0, 880.2)];
// The leaf is swung into the yard, keeping the gate usable from either side.
const LEAF: &[Vec2] = &[LOWER_WEST[0], vec2(-899.4, 866.7)];
const LINES: [&[Vec2]; 6] = [LOWER_EAST, LOWER_WEST, UPPER_EAST, UPPER_WEST, RETURN, LEAF];
const FLIGHTS: [(Vec2, Vec2, f32, Mat); 2] = [
    (
        vec2(-899.8, 862.1),
        vec2(-899.0, 865.2),
        1.18,
        Mat::Charcoal,
    ),
    (
        vec2(-902.7, 875.0),
        vec2(-896.5, 878.7),
        1.75,
        Mat::Concrete,
    ),
];
const WALK: Vec2 = vec2(-887.5, 883.2);
const SWINGS: Vec2 = vec2(-882.9, 870.5);
const TREES: &[(Vec2, f32)] = &[
    (vec2(-902.2, 866.6), 4.2),
    (vec2(-912.7, 870.2), 5.0),
    (vec2(-889.4, 871.1), 4.6),
];
const PIPE: &[Vec2] = &[vec2(-975.0, 841.5), vec2(-945.0, 835.5), POSTS[0]];
const POSTS: [Vec2; 2] = [vec2(-918.0, 829.7), vec2(-914.9, 829.0)];

pub(super) fn model() -> Model {
    let mut m = super::HOME.model();
    for (i, (foot, head, width, mat)) in FLIGHTS.into_iter().enumerate() {
        // The ground bows up by 10 to 20 cm above a straight ramp. Follow the bank in
        // short sections so the center treads and the landing stay above it.
        for (a, b) in outdoors::pieces(&[foot, head], 2.5) {
            let levels = [a, b].map(|at| map::ground(at) + 0.095);
            if i == 0 {
                outdoors::steps_open(&mut m, a, b, width, levels, mat);
            } else {
                outdoors::steps(&mut m, a, b, width, levels, mat);
            }
            for side in [-1.0, 1.0] {
                let offset = (head - foot).normalize().perp() * side * (width / 2.0 - 0.04);
                outdoors::handrail(&mut m, a + offset, b + offset, levels, Mat::Charcoal);
            }
        }
    }
    let head = FLIGHTS[1].1;
    for (a, b) in outdoors::pieces(&[head, WALK], 1.0) {
        m.ramp(
            a,
            b,
            1.65,
            map::ground(a) + 0.095,
            map::ground(b) + 0.095,
            0.08,
            Mat::RedPaver,
            Mat::RedBrick,
        );
    }
    m
}

fn rod(s: &mut Scene, mat: Mat, a: Vec3, b: Vec3, width: f32) {
    let along = (b - a).normalize();
    let normal = if along.y.abs() > 0.999 {
        Vec3::X
    } else {
        (Vec3::Y - along * along.y).normalize()
    };
    s.mat(mat).tilted_block(
        (a + b) * 0.5,
        along,
        normal,
        Vec3::new(a.distance(b), width, width),
    );
}

fn post(s: &mut Scene, p: Vec2, width: f32) {
    rod(s, Mat::Steel, up(p, -0.12), up(p, HIGH + 0.05), width);
    s.mat(Mat::Steel).lantern(up(p, HIGH + 0.06), width * 0.65);
}

// Give each strand two faces instead of a solid bar. No transparent material or extra texture.
fn mesh(s: &mut Scene, a: Vec2, b: Vec2) {
    let (from, to) = (up(a, 0.0), up(b, 0.0));
    let length = a.distance(b);
    let at = |u: f32, h: f32| from.lerp(to, u / length) + Vec3::Y * h;
    rod(s, Mat::Steel, at(0.0, HIGH), at(length, HIGH), 0.047);
    rod(s, Mat::Steel, at(0.0, 0.055), at(length, 0.055), 0.014);
    let way = (b - a).normalize();
    let n = Vec3::new(-way.y, 0.0, way.x);
    let batch = s.mat(Mat::Metal);
    let mut u = -1.12_f32;
    while u < length {
        let (lo, hi) = (u.max(0.0), (u + 1.12).min(length));
        if hi - lo > 0.02 {
            for dir in [-1.0, 1.0] {
                let wire = |x: f32| at(x, 0.62 + dir * (x - u - 0.56));
                let (p, q) = (wire(lo) + n * (dir * 0.004), wire(hi) + n * (dir * 0.004));
                let side = n.cross(q - p).normalize() * 0.004;
                batch.quad([p - side, q - side, q + side, p + side], n);
                batch.quad([p + side, q + side, q - side, p - side], -n);
            }
        }
        u += 0.15;
    }
}

fn swings(s: &mut Scene) {
    let top = up(SWINGS, 2.35);
    rod(
        s,
        Mat::Navy,
        top - Vec3::X * 1.95,
        top + Vec3::X * 1.95,
        0.085,
    );
    for side in [-1.0, 1.0] {
        for across in [-1.0, 1.0] {
            rod(
                s,
                Mat::Navy,
                up(SWINGS + vec2(side * 1.85, across * 1.05), -0.1),
                top + Vec3::X * side * 1.85,
                0.065,
            );
            let p = top + Vec3::X * (side * 0.85 + across * 0.24);
            rod(s, Mat::Steel, p, p - Vec3::Y * 1.88, 0.014);
        }
        s.mat(Mat::Rubber).block(
            top + Vec3::X * side * 0.85 - Vec3::Y * 1.88,
            Vec3::X,
            Vec3::new(0.52, 0.055, 0.22),
        );
    }
}

pub(super) fn draw(s: &mut Scene) {
    for line in LINES {
        for (p, q) in outdoors::pieces(line, 2.8) {
            mesh(s, p, q);
            if p != LEAF[0] && p != RETURN[0] && !(p == LOWER_EAST[0] && line == UPPER_EAST) {
                post(s, p, 0.06);
            }
        }
        post(s, *line.last().unwrap(), 0.075);
    }
    let [a, b] = [up(LEAF[0], 0.06), up(LEAF[1], HIGH)];
    rod(s, Mat::Steel, a, b, 0.028);
    // Blank face of the small notice on the wire.
    let sign = LOWER_WEST[0].lerp(LOWER_WEST[1], 0.48);
    let face = up(sign, 0.95) - Vec3::Z * 0.045;
    let along = Vec3::new(0.97, 0.0, -0.246).normalize();
    s.mat(Mat::Cream)
        .block(face, along, Vec3::new(0.45, 0.52, 0.025));
    s.mat(Mat::Maroon).block(
        face + Vec3::Y * 0.17 - Vec3::Z * 0.021,
        along,
        Vec3::new(0.42, 0.06, 0.02),
    );
    // The steel stair interrupts the coping. Its eastern end disappears under the tree.
    let west = &[
        vec2(-957.0, 873.5),
        vec2(-935.0, 869.5),
        vec2(-920.0, 866.0),
        vec2(-903.0, 862.2),
        vec2(-900.45, 861.96),
    ];
    let east = &[
        vec2(-899.15, 861.93),
        vec2(-896.0, 860.9),
        vec2(-892.0, 859.5),
    ];
    for (a, b) in [west.as_slice(), east.as_slice()]
        .into_iter()
        .flat_map(|edge| outdoors::pieces(edge, 1.0))
    {
        let (p, q) = (up(a, 0.0), up(b, 0.0));
        let slope = (q - p).normalize();
        s.mat(Mat::RedBrick).tilted_block(
            (p + q) * 0.5,
            slope,
            (Vec3::Y - slope * slope.y).normalize(),
            Vec3::new(p.distance(q), 0.32, 0.21),
        );
    }
    // The county lamp is already drawn by street_lights (list 2071).
    for (a, b) in outdoors::pieces(PIPE, 2.5) {
        rod(s, Mat::Charcoal, up(a, -0.08), up(a, 0.86), 0.06);
        for high in [0.38, 0.83] {
            rod(s, Mat::Charcoal, up(a, high), up(b, high), 0.045);
        }
    }
    for p in POSTS {
        rod(s, Mat::Charcoal, up(p, -0.1), up(p, 0.93), 0.09);
    }
    let [p, q] = POSTS.map(|at| up(at, 0.68));
    for i in 0..16 {
        let t = i as f32 / 16.0;
        rod(
            s,
            if i % 2 == 0 {
                Mat::Charcoal
            } else {
                Mat::WhitePaint
            },
            p.lerp(q, t),
            p.lerp(q, t + 1.0 / 16.0),
            0.048,
        );
    }
    for &(p, h) in TREES {
        outdoors::young_tree(s, p, h, Mat::FreshLeaf);
    }
    swings(s);
}
