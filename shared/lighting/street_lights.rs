//! The street lights that Macon-Bibb County lists, from `data/street-lights.txt`, whose head explains its lines. They stand among the lamps
//! of the map, whose other ones are guesses at an even distance. Lights that were measured one by one are in `devices.rs`, and win over these.

use std::{collections::HashSet, sync::LazyLock};

use super::{
    devices::{light_arm, light_post},
    world::shapes::{
        Ink::{self, C, M},
        block, lathe,
    },
    *,
};

const LINES: &str = include_str!("../../tools/exteriors/rust/data/street-lights.txt");

/// The place of a line, which follows its kind.
fn place(line: &str) -> [f32; 2] {
    let mut words = line
        .split_whitespace()
        .skip(1)
        .map(|word| word.parse().unwrap_or_else(|_| panic!("a bad place in {line}")));
    [words.next().unwrap(), words.next().unwrap()]
}

/// The places in the files have one decimal.
fn tenths(p: [f32; 2]) -> [i32; 2] {
    p.map(|v| (v * 10.0).round() as i32)
}

/// Where the listed lights stand. The map asks before it is ready, so this asks nothing of it.
pub fn places() -> impl Iterator<Item = [f32; 2]> {
    LINES.lines().filter(|line| line.starts_with("light ")).map(place)
}

/// Whether the guess at `p`, as it is in the files of the map, goes for a real light on the same street.
pub fn takes(p: [f32; 2]) -> bool {
    static GONE: LazyLock<HashSet<[i32; 2]>> = LazyLock::new(|| {
        LINES
            .lines()
            .filter(|line| line.starts_with("dark "))
            .map(|line| tenths(place(line)))
            .collect()
    });
    GONE.contains(&tenths(p))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    /// A tall post with an arm over the road.
    Road,
    /// The historic post, with a head like an acorn.
    Post,
    /// Beside a highway, with its heads in a ring at the top.
    Mast,
}

/// One light of the list. The county gives its height, kind and finish. The arms' length and the way that two heads of a historic post
/// stand, beside each other along the kerb, are guesses.
pub struct Light {
    style: Style,
    tall: f32,
    heads: usize,
    finish: Ink,
    /// The way to the road, in degrees.
    arm: f32,
    /// What its head is made of, which says how it shines.
    pub paint: Mat,
}

/// How far the arm of a road light reaches, as those that were measured, that of a mast, and how far from the post the two heads of a historic one are.
const REACH: f32 = 2.4;
const SHORT: f32 = 0.9;
const APART: f32 = 0.42;

static LIGHTS: LazyLock<Vec<Light>> = LazyLock::new(|| {
    LINES
        .lines()
        .filter(|line| line.starts_with("light "))
        .map(|line| {
            let of = |name: &str| {
                line.split_whitespace()
                    .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
                    .unwrap_or_else(|| panic!("no {name}: {line}"))
            };
            let number = |name: &str| {
                of(name)
                    .parse::<f32>()
                    .unwrap_or_else(|_| panic!("a bad {name}: {line}"))
            };
            let style = match of("style") {
                "road" => Style::Road,
                "post" => Style::Post,
                "mast" => Style::Mast,
                other => panic!("no such style as {other}"),
            };
            let finish = match of("finish") {
                "silver" => C(0x8f9496),
                "black" => C(0x17181a),
                "green" => C(0x1f3a2c),
                "brown" => C(0x4a3526),
                "wood" => C(0x5d5044),
                "concrete" => C(0xa9a69c),
                other => panic!("no such finish as {other}"),
            };
            let paint = match of("glow") {
                "white" => Mat::LampWhite,
                "orange" => Mat::LampOrange,
                "gas" => Mat::LampGas,
                other => panic!("no such glow as {other}"),
            };
            Light {
                style,
                tall: number("tall"),
                heads: number("heads") as usize,
                finish,
                arm: number("arm"),
                paint,
            }
        })
        .collect()
});

/// The listed light that stands at a place of the map's lamps. None for a guess.
pub fn get(index: usize) -> &'static Light {
    &LIGHTS[index]
}

impl Light {
    /// Where its light comes from: from the head over the road, or from between its heads.
    pub fn head(&self, at: [f32; 2]) -> Vec3 {
        let arm = match self.style {
            Style::Road if self.heads == 1 => REACH + 0.34,
            Style::Mast if self.heads == 1 => SHORT + 0.34,
            _ => 0.0,
        };
        let over = Vec2::from_angle(self.arm.to_radians()) * arm;
        let down = if self.style == Style::Post { 0.45 } else { 0.1 };
        on_ground(at) + Vec3::new(over.x, self.tall - down, over.y)
    }

    pub fn draw(&self, s: &mut Scene, at: [f32; 2]) {
        let model = match self.style {
            Style::Road => "lighting/posts/road",
            Style::Post => "lighting/posts/historic",
            Style::Mast => "lighting/masts/highway",
        };
        s.place("county-light", model, |s| self.draw_fixture(s, at));
    }

    fn draw_fixture(&self, s: &mut Scene, at: [f32; 2]) {
        let base = on_ground(at);
        let top = base + Vec3::Y * self.tall;
        // Several heads go round the post, the first one over the road.
        let turned = |i: usize| self.arm + i as f32 * 360.0 / self.heads as f32;
        match self.style {
            Style::Road => {
                light_post(s, self.finish, base, self.tall, 0.12);
                (0..self.heads).for_each(|i| light_arm(s, self.finish, self.paint, top, turned(i), REACH));
            }
            Style::Mast => {
                light_post(s, self.finish, base, self.tall, 0.12 + self.tall * 0.008);
                (0..self.heads).for_each(|i| light_arm(s, self.finish, self.paint, top, turned(i), SHORT));
            }
            Style::Post => self.historic(s, base),
        }
    }

    /// The black post of the old streets, as in photos of Orange Street (2023) and College Street (2025): a foot like a bell, a slim shaft with a
    /// ring, a cup, and a head of milky glass that is widest near its top.
    fn historic(&self, s: &mut Scene, base: Vec3) {
        let (at, y) = ([base.x, base.z], |up: f32| base.y + up);
        let cup = self.tall - 0.85;
        let foot = [
            (y(-0.2), 0.2),
            (y(0.08), 0.2),
            (y(0.14), 0.15),
            (y(0.4), 0.09),
            (y(0.46), 0.06),
        ];
        lathe(s, self.finish, at, &foot, 8, 0.0);
        let ring = cup * 0.72;
        lathe(
            s,
            self.finish,
            at,
            &[
                (y(0.46), 0.06),
                (y(ring), 0.05),
                (y(ring + 0.03), 0.08),
                (y(ring + 0.1), 0.05),
                (y(cup), 0.05),
            ],
            8,
            0.0,
        );
        let mut acorn = |x: f32, z: f32| {
            lathe(
                s,
                self.finish,
                [x, z],
                &[(y(cup), 0.05), (y(cup + 0.1), 0.12), (y(cup + 0.14), 0.12)],
                8,
                0.0,
            );
            lathe(
                s,
                M(self.paint),
                [x, z],
                &[
                    (y(cup + 0.14), 0.11),
                    (y(cup + 0.52), 0.2),
                    (y(cup + 0.62), 0.19),
                    (y(cup + 0.76), 0.09),
                ],
                8,
                0.0,
            );
            lathe(
                s,
                M(self.paint),
                [x, z],
                &[(y(cup + 0.76), 0.04), (y(cup + 0.85), 0.0)],
                8,
                0.0,
            );
        };
        if self.heads == 1 {
            return acorn(base.x, base.z);
        }
        let along = Vec2::from_angle(self.arm.to_radians()).perp() * APART;
        for side in [-1.0, 1.0] {
            acorn(base.x + along.x * side, base.z + along.y * side);
        }
        block(
            s,
            self.finish,
            Vec3::new(base.x, y(cup), base.z),
            Vec3::new(along.x, 0.0, along.y).normalize(),
            Vec3::new(APART * 2.0 + 0.1, 0.06, 0.06),
        );
    }
}

impl Scene {
    /// A simple black pole with a glowing head.
    pub(super) fn lamp(&mut self, [x, z]: [f32; 2]) {
        self.place("lamp", "lighting/posts/simple", |s| {
            let base = on_ground([x, z]);
            s.mat(Mat::Metal)
                .block(base + Vec3::Y * 2.1, Vec3::X, Vec3::new(0.12, 4.2, 0.12));
            s.mat(Mat::Metal)
                .block(base + Vec3::Y * 0.3, Vec3::X, Vec3::new(0.3, 0.6, 0.3));
            s.mat(Mat::LampWhite)
                .block(base + Vec3::Y * 4.4, Vec3::X, Vec3::new(0.34, 0.45, 0.34));
            s.mat(Mat::Metal)
                .block(base + Vec3::Y * 4.67, Vec3::X, Vec3::new(0.44, 0.08, 0.44));
        });
    }
}
