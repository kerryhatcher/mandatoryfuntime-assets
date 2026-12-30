//! The old training things on the grass: the wooden tower, which nobody goes up any more, the pipes to crawl through, and the black post.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3, Vec3Swizzles};

use super::super::{
    five_star_stadium::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, drum, sheet3,
    },
};
use crate::{
    city::{
        Scene,
        world::{
            kit::{Model, wound},
            outdoors::round,
        },
    },
    map,
};

const WOOD: Ink = C(0x6b655b);
const DARK: Ink = C(0x4a453e);
const PIPE: Ink = C(0xa9adab);
const GUY: Ink = C(0xd9d8d2);

/// The tower's west, north, east and south side.
const TOWER: [f32; 4] = [1886.55, 9935.75, 1893.55, 9940.75];
/// The tops of its decks above the lab's floor, by the lidar. The highest is its roof.
const DECKS: [f32; 4] = [8.7, 11.7, 14.72, 18.12];
/// Where the boards end and the open bay begins, on the north side.
const BOARDS: f32 = 1891.2;
/// How far the stubs of the posts reach over the roof.
const STUB: f32 = 0.6;

/// The upright pipes of the maze, and the way through the lying ones.
const MAZE: [[f32; 2]; 4] = [[1890.25, 9941.8], [1895.0, 9947.5], [1889.3, 9951.9], [1884.8, 9946.2]];
/// The ends of the large pipe, which lies half in the ground.
const LARGE: [[f32; 2]; 2] = [[1882.9, 9951.7], [1885.0, 9955.3]];
/// The black post with a bar across it.
const CROSS: [f32; 2] = [1871.0, 9927.5];

fn posts() -> impl Iterator<Item = [f32; 2]> {
    let [x0, z0, x1, z1] = TOWER;
    (0..4).flat_map(move |i| {
        (0..3).map(move |j| {
            [
                x0 + 0.2 + (x1 - x0 - 0.4) * i as f32 / 3.0,
                z0 + 0.2 + (z1 - z0 - 0.4) * j as f32 / 2.0,
            ]
        })
    })
}

fn at(p: [f32; 2], y: f32) -> Vec3 {
    Vec3::new(p[0], y, p[1])
}

/// The foot and the head of each guy.
fn guys() -> [(Vec3, Vec3); 4] {
    let [x0, z0, x1, z1] = TOWER;
    [
        ([x1, z0], [1898.0, 9931.4]),
        ([x1, z1], [1899.5, 9941.0]),
        ([x0, z0], [1880.5, 9929.5]),
        ([x0, z1], [1879.5, 9946.0]),
    ]
    .map(|(corner, foot)| (at(foot, map::ground(foot.into())), at(corner, DECKS[2])))
}

/// A round pipe that lies from `a` to `b`, seen from outside: the part of it between two angles from its lowest line.
fn tube(s: &mut Scene, ink: Ink, a: Vec3, b: Vec3, r: f32) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize();
    let rim = |i: usize| (side * (i as f32 / 12.0 * TAU).cos() + Vec3::Y * (i as f32 / 12.0 * TAU).sin()) * r;
    for i in 0..12 {
        let (p, q) = (rim(i), rim(i + 1));
        sheet3(s, ink, &[a + p, b + p, b + q, a + q], (a + b) / 2.0 + (p + q) * 20.0);
    }
    for (end, out) in [(a, -along), (b, along)] {
        let mouth: Vec<Vec3> = (0..12).map(|i| end + rim(i)).collect();
        sheet3(s, C(0x2c2f30), &mouth, end + out * 9.0);
    }
}

pub fn build(m: &mut Model) {
    for p in posts() {
        let y = map::ground(p.into());
        m.felt.push((wound(round(p.into(), 0.17, 8)), y - 0.5, y + 3.0));
    }
    for (i, &p) in MAZE.iter().enumerate() {
        let y = map::ground(p.into());
        m.felt.push((wound(round(p.into(), 0.65, 10)), y - 0.5, y + 1.5));
        if i > 0 {
            m.edge(MAZE[i - 1].into(), p.into(), 0.85, y - 0.5, y + 1.1);
        }
    }
    let y = map::ground(LARGE[0].into());
    m.edge(LARGE[0].into(), LARGE[1].into(), 1.8, y - 0.5, y + 0.95);
    let y = map::ground(CROSS.into());
    m.felt.push((wound(round(CROSS.into(), 0.1, 6)), y - 0.5, y + 2.6));
    // Nobody walks through a guy, up to where it is over one's head.
    for (foot, head) in guys() {
        let on = |i: usize| foot.lerp(head, i as f32 / 100.0);
        let over = (1..100)
            .map(on)
            .find(|p| p.y > map::ground(p.xz()) + 2.1)
            .unwrap_or(head);
        m.edge(foot.xz(), over.xz(), 0.08, foot.y - 0.5, over.y);
    }
}

pub fn top() -> (Vec<[f32; 2]>, f32) {
    let [x0, z0, x1, z1] = TOWER;
    (vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]], DECKS[3] + STUB)
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = TOWER;
    let (middle, long, deep) = ((x0 + x1) / 2.0, x1 - x0, z1 - z0);
    let ground = map::ground(Vec2::new(middle, (z0 + z1) / 2.0));
    for p in posts() {
        let foot = map::ground(p.into()) - 0.3;
        drum(s, DARK, p, (foot, 0.16), (DECKS[3] + STUB, 0.14), 8, 0.0);
    }
    for (i, &deck) in DECKS.iter().enumerate() {
        block(
            s,
            WOOD,
            Vec3::new(middle, deck - 0.12, (z0 + z1) / 2.0),
            Vec3::X,
            Vec3::new(long, 0.24, deep),
        );
        let Some(&next) = DECKS.get(i + 1) else { break };
        let (low, high) = (deck, next - 0.24);
        // Boards on the north side, round a window.
        let (a, b, z) = (x0, BOARDS, z0 + 0.03);
        let (u, sill, head) = (x0 + 1.55, low + 0.95, low + 2.05);
        let mut board = |from: f32, to: f32, y0: f32, y1: f32| {
            block(
                s,
                WOOD,
                Vec3::new((from + to) / 2.0, (y0 + y1) / 2.0, z),
                Vec3::X,
                Vec3::new(to - from, y1 - y0, 0.06),
            );
        };
        board(a, b, low, sill);
        board(a, b, head, high);
        board(a, u - 0.45, sill, head);
        board(u + 0.45, b, sill, head);
        for x in [u - 0.5, u + 0.5] {
            block(
                s,
                DARK,
                Vec3::new(x, (sill + head) / 2.0, z - 0.05),
                Vec3::X,
                Vec3::new(0.12, head - sill + 0.24, 0.05),
            );
        }
        for y in [sill - 0.06, head + 0.06] {
            block(s, DARK, Vec3::new(u, y, z - 0.05), Vec3::X, Vec3::new(1.0, 0.12, 0.05));
        }
        // Rails before the open bays.
        for y in [low + 0.5, low + 1.0] {
            beam(
                s,
                DARK,
                Vec3::new(BOARDS, y, z0 + 0.1),
                Vec3::new(x1 - 0.1, y, z0 + 0.1),
                0.08,
                0.04,
            );
            beam(
                s,
                DARK,
                Vec3::new(x0 + 0.1, y, z1 - 0.1),
                Vec3::new(x1 - 0.1, y, z1 - 0.1),
                0.08,
                0.04,
            );
            for x in [x0 + 0.1, x1 - 0.1] {
                beam(
                    s,
                    DARK,
                    Vec3::new(x, y, z0 + 0.1),
                    Vec3::new(x, y, z1 - 0.1),
                    0.08,
                    0.04,
                );
            }
        }
    }
    // The guys, with a white pipe over the foot of each.
    for (foot, head) in guys() {
        beam(s, C(0x55585a), foot, head, 0.02, 0.02);
        beam(s, GUY, foot, foot + (head - foot).normalize() * 2.2, 0.08, 0.08);
    }
    let feet = MAZE.map(|p| map::ground(p.into()));
    for (p, foot) in MAZE.iter().zip(feet) {
        drum(s, PIPE, *p, (foot - 0.3, 0.62), (foot + 1.5, 0.62), 12, 0.0);
        let lid: Vec<Vec3> = (0..12)
            .map(|i| {
                at(*p, foot + 1.5) + Vec3::new((i as f32 / 12.0 * TAU).cos(), 0.0, (i as f32 / 12.0 * TAU).sin()) * 0.62
            })
            .collect();
        sheet3(s, PIPE, &lid, at(*p, ground + 90.0));
    }
    for i in 1..MAZE.len() {
        tube(
            s,
            PIPE,
            at(MAZE[i - 1], feet[i - 1] + 0.6),
            at(MAZE[i], feet[i] + 0.6),
            0.42,
        );
    }
    let [a, b] = LARGE.map(|p| at(p, map::ground(p.into())));
    tube(s, PIPE, a, b, 0.9);
    let foot = at(CROSS, map::ground(CROSS.into()));
    let black = C(0x26282a);
    beam(s, black, foot - Vec3::Y * 0.3, foot + Vec3::Y * 4.2, 0.12, 0.12);
    let bar = Vec3::new((PI * 0.15).cos(), 0.0, (PI * 0.15).sin()) * 1.3;
    beam(
        s,
        black,
        foot + Vec3::Y * 3.9 - bar,
        foot + Vec3::Y * 3.9 + bar,
        0.1,
        0.08,
    );
}
