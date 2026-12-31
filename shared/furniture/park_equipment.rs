// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
use super::{
    outdoors::{round, up},
    shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{city::*, map};

pub enum Seats {
    Supported,
    Infant,
}

pub fn swings(s: &mut Scene, a: Vec2, b: Vec2, seats: Seats) {
    s.place("swing-bay", "furniture/playground/swings", |s| {
        let level = (b - a).normalize();
        let along = Vec3::new(level.x, 0.0, level.y);
        let across = Vec3::new(-level.y, 0.0, level.x);
        let top = map::ground(a.lerp(b, 0.5)) + 2.5;
        let level_at = |p: Vec2, below| Vec3::new(p.x, top - below, p.y);
        s.mat(Mat::Ivy).block(
            level_at(a.lerp(b, 0.5), 0.0),
            along,
            Vec3::new(a.distance(b), 0.1, 0.1),
        );
        for p in [a, a.lerp(b, 0.5), b] {
            for lean in [-0.7, 0.7] {
                let (from, to) = (up(p, 0.0) + across * lean, level_at(p, 0.0));
                let way = (to - from).normalize();
                s.mat(Mat::Ivy).tilted_block(
                    (from + to) / 2.0,
                    way,
                    along,
                    Vec3::new(from.distance(to), 0.09, 0.09),
                );
            }
        }
        for i in 0..4 {
            let p = a.lerp(b, (i as f32 + 0.5) / 4.0);
            // The plan specifies one supported and two infant seats. Order estimated.
            let supported = matches!(seats, Seats::Supported) && i == 3;
            let infant = matches!(seats, Seats::Infant) && i < 2;
            let half = if supported { 0.34 } else { 0.24 };
            let drop = if infant { 1.83 } else { 2.03 };
            let seat = level_at(p, drop);
            for sign in [-1.0, 1.0] {
                let side = along * (half * sign);
                s.mat(Mat::Metal).block(
                    level_at(p, drop * 0.5) + side,
                    along,
                    Vec3::new(0.02, drop, 0.02),
                );
                if infant || supported {
                    s.mat(Mat::Charcoal).block(
                        seat + side + Vec3::Y * 0.15,
                        along,
                        Vec3::new(0.04, 0.3, 0.36),
                    );
                }
            }
            if infant || supported {
                let high = if supported { 0.77 } else { 0.32 };
                s.mat(Mat::Charcoal).block(
                    seat + across * 0.17 + Vec3::Y * (high * 0.5),
                    along,
                    Vec3::new(half * 2.0, high, 0.045),
                );
                s.mat(Mat::Yellow).block(
                    seat - across * 0.17 + Vec3::Y * 0.25,
                    along,
                    Vec3::new(half * 2.0, 0.07, 0.065),
                );
            }
            s.mat(Mat::Charcoal).block(
                seat,
                along,
                Vec3::new(
                    half * 2.0,
                    0.05,
                    if infant || supported { 0.39 } else { 0.18 },
                ),
            );
        }
    });
}

const GREEN: Ink = C(0x29443e);
const STEEL: Ink = C(0xb8c1c9);
const DARK: Ink = C(0x26313a);

fn button(s: &mut Scene, face: Face, height: f32) {
    ring(s, STEEL, face, [0.0, height], 0.026, 0.041, [0.14, 0.162]);
    disc(s, DARK, face, [0.0, height], 0.027, 0.158);
    disc(s, M(Mat::Metal), face, [0.0, height], 0.019, 0.16);
}

fn drain(s: &mut Scene, at: Vec2, y: f32) {
    drum(s, STEEL, at.into(), (y, 0.039), (y + 0.004, 0.039), 12, 0.0);
    for i in 0..7 {
        let p = at
            + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3)
                * if i == 6 { 0.0 } else { 0.021 };
        s.mat(Mat::Charcoal)
            .sheet(&round(p, 0.006, 6), y + 0.006, true);
    }
}

fn basin(s: &mut Scene, at: Vec2, y: f32, r: f32) {
    // Leave the top open. The steel slopes inward to the drain.
    let rim = round(at, r, 16);
    ink(s, GREEN, |b| {
        b.walls(&rim, y - 0.16, y);
        b.sheet(&rim, y - 0.16, false);
    });
    let center = Vec3::new(at.x, y, at.y);
    let edge = |i: usize| {
        let [x, z] = rim[i % rim.len()];
        Vec3::new(x, y, z)
    };
    let bottom = center - Vec3::Y * 0.044;
    for i in 0..rim.len() {
        let (a, b) = (edge(i), edge(i + 1));
        let normal = (a - bottom).cross(b - bottom).normalize();
        tri(s, STEEL, [bottom, a, b], normal * normal.y.signum());
    }
    drain(s, at, bottom.y + 0.012);
    let tap = at - Vec2::X * (r - 0.041);
    lathe(
        s,
        M(Mat::Metal),
        tap.into(),
        &[(y - 0.02, 0.039), (y + 0.02, 0.03), (y + 0.045, 0.022)],
        10,
        0.0,
    );
    let guard = Face::new(Vec3::new(tap.x, y, tap.y), Vec3::X);
    ring(s, STEEL, guard, [0.0, 0.051], 0.021, 0.033, [-0.012, 0.013]);
}

pub fn drinking(s: &mut Scene, post: Vec2) {
    s.place(
        "drinking-fountain",
        "furniture/fountains/bottle-filler",
        |s| {
            let bowl = post - Vec2::Y * 0.52;
            let dog = post - Vec2::X * 0.36;
            let base = up(post, 0.0);
            let y = base.y;
            let front = Face::new(base, Vec3::X);
            drum(
                s,
                GREEN,
                post.into(),
                (y - 0.09, 0.15),
                (y + 1.05, 0.15),
                20,
                0.0,
            );
            button(s, front, 0.91);
            // Recess for a bottle, with a stainless back and a downward spout.
            slab(
                s,
                GREEN,
                front,
                [-0.119, 0.119],
                [1.04, 1.57],
                [-0.108, -0.02],
            );
            panel(s, STEEL, front, [-0.054, 0.054], [1.17, 1.42], -0.018);
            disc(s, STEEL, front, [0.0, 1.17], 0.054, -0.017);
            panel(s, STEEL, front, [-0.031, 0.031], [1.42, 1.48], -0.018);
            s.tinted(0x172a26, |b| {
                b.sheet(&round(post, 0.15, 20), y + 1.55, false)
            });
            drum(
                s,
                GREEN,
                post.into(),
                (y + 1.55, 0.15),
                (y + 1.66, 0.15),
                20,
                0.0,
            );
            let tap = post + Vec2::X * 0.064;
            drum(
                s,
                DARK,
                tap.into(),
                (y + 1.52, 0.019),
                (y + 1.555, 0.019),
                10,
                0.0,
            );
            drain(s, tap, y + 1.05);
            // Right arm, then the dog bowl behind the post.
            slab(s, GREEN, front, [0.12, 0.42], [0.72, 0.82], [-0.066, 0.066]);
            basin(s, bowl, y + 0.85, 0.15);
            button(s, Face::new(Vec3::new(bowl.x, y, bowl.y), -Vec3::Z), 0.77);
            slab(s, GREEN, front, [-0.05, 0.05], [0.11, 0.20], [-0.27, -0.12]);
            basin(s, dog, y + 0.24, 0.125);
        },
    );
}
