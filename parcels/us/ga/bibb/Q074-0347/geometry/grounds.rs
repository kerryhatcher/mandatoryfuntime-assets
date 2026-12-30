//! What stands round the house: the deck behind it, the yard, the wall at the drive, lamps, bins, a stone post and a marker.

use super::*;
use crate::city::world::{outdoors::up, yard};

/// The deck behind, at the height of the main floor, and the stair down from it.
const DECK: [[f32; 4]; 2] = [[0.4, 12.9, 7.2, 16.9], [7.2, 13.6, 9.8, 16.9]];
const STAIR: [f32; 3] = [4.0, 16.9, 21.8];
const WIDE: f32 = 1.4;
const RAILS: [&[[f32; 2]]; 2] = [
    &[[0.46, 12.96], [0.46, 16.84], [3.2, 16.84]],
    &[[4.8, 16.84], [9.74, 16.84], [9.74, 13.66]],
];
const LEGS: [[f32; 2]; 7] = [
    [0.46, 13.1],
    [0.46, 16.84],
    [3.2, 16.84],
    [4.8, 16.84],
    [7.3, 16.84],
    [9.74, 16.84],
    [9.74, 13.9],
];
/// The swing on the porch, `[u, v]`.
const SWING: [f32; 2] = [10.45, 2.08];
/// The top of the brick wall beside the drive in the east.
const BANK: [f32; 4] = [17.6, -5.3, 17.86, 0.6];
const BANK_TOP: f32 = 22.6;
const COOLER: [f32; 2] = [17.05, 8.3];
/// Bushes: along the pavement, at the foot of the pole, and in the beds behind the house.
const SHRUBS: [(f32, f32, f32); 11] = [
    (4.0, -4.7, 0.6),
    (5.0, -4.6, 0.7),
    (5.2, -5.3, 0.4),
    (16.7, -3.6, 0.7),
    (11.2, 18.6, 0.6),
    (12.6, 20.1, 0.5),
    (14.3, 19.0, 0.85),
    (15.0, 17.4, 0.55),
    (9.3, 19.8, 0.6),
    (6.6, 20.0, 0.5),
    (15.6, 20.6, 0.6),
];
/// The lamps on the pavement, on the map.
const LAMPS: [Vec2; 2] = [Vec2::new(-421.2, 303.7), Vec2::new(-452.5, 303.3)];
/// At the drive in the east, on the map: bins, a stone post and the marker about the Green-Poe House.
const BINS: [(Vec2, u32); 2] = [
    (Vec2::new(-415.6, 303.4), 0x2f4a3c),
    (Vec2::new(-414.6, 303.4), 0xa02c36),
];
const POST: Vec2 = Vec2::new(-413.9, 301.9);
const MARKER: Vec2 = Vec2::new(-413.0, 299.4);
const MAILBOX: [f32; 2] = [5.3, -3.6];

/// The concrete behind the house, the drive along its western side, and the beds.
pub const PARKING: [f32; 4] = [-2.2, 21.9, 15.0, 30.1];
pub const DRIVE: [f32; 4] = [-2.9, -6.2, -0.3, 21.9];
pub const BEDS: [f32; 4] = [8.8, 17.3, 16.2, 21.4];

fn flight() -> ([Vec2; 2], [f32; 2]) {
    let [u, head, foot] = STAIR;
    let ends = [SITE.at(u, foot), SITE.at(u, head)];
    (ends, [map::ground(ends[0]), FLOOR])
}

pub fn build(m: &mut Model) {
    for plan in DECK {
        m.floor(SITE.plan(plan), FLOOR, 0.16, Mat::PaintGrey, Mat::Trim);
    }
    let ([foot, head], y) = flight();
    outdoors::steps_open(m, foot, head, WIDE, y, Mat::PaintGrey);
    for way in [-0.72, 0.72] {
        let by = Vec2::new(way, 0.0);
        handrail(m, foot + by, head + by, y, Mat::Trim);
    }
    for [u, v] in LEGS {
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.06, v - 0.06, u + 0.06, v + 0.06]),
            FOOT,
            FLOOR - 0.16,
        );
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let out = -SITE.0.v;
    for line in RAILS {
        balusters(s, TRIM, site, line, FLOOR);
        for &[u, v] in line {
            site.cuboid(
                s,
                TRIM,
                [u - 0.065, u + 0.065],
                [FLOOR, FLOOR + 1.02],
                [v - 0.065, v + 0.065],
            );
        }
    }
    porch::door(s, site.behind(12.9), -5.7, 0.48, 1);
    swing(s);
    let [a, b, c, d] = BANK;
    site.cuboid(s, BRICK, [a, c], [FOOT, BANK_TOP - 0.07], [b, d]);
    site.cuboid(
        s,
        C(0xa9634d),
        [a - 0.02, c + 0.02],
        [BANK_TOP - 0.07, BANK_TOP],
        [b - 0.02, d + 0.02],
    );
    // The low edge behind the parking.
    yard::low_wall(
        s,
        &[SITE.at(-1.1, 32.6), SITE.at(15.1, 32.6)],
        0.22,
        [0.5, 0.25],
        Mat::Concrete,
    );
    let at = SITE.at(COOLER[0], COOLER[1]);
    yard::cooler(s, at, map::ground(at), SITE.0.u);
    for (u, v, size) in SHRUBS {
        shrub(s, site.at(u, v), size, Mat::DarkLeaf);
    }
    for at in LAMPS {
        yard::acorn(s, at);
    }
    for (at, rgb) in BINS {
        yard::cart(s, at, out, rgb);
    }
    // The rough stone post with a board across it.
    s.mat(Mat::Stone)
        .block(up(POST, 0.6), Vec3::X, Vec3::new(0.24, 2.0, 0.24));
    s.mat(Mat::BrownShingle).block(
        up(POST + Vec2::new(0.0, 0.15), 1.3),
        Vec3::X,
        Vec3::new(0.62, 0.17, 0.04),
    );
    marker(s);
    // A black letter box on a post beside the walk.
    let at = site.at(MAILBOX[0], MAILBOX[1]);
    s.mat(Mat::Metal)
        .block(up(at, 0.5), Vec3::X, Vec3::new(0.09, 1.2, 0.09));
    s.mat(Mat::Charcoal)
        .block(up(at, 1.12), Vec3::X, Vec3::new(0.24, 0.26, 0.44));
}

/// A bench that hangs from the porch's ceiling.
fn swing(s: &mut Scene) {
    let site = &*SITE;
    let [u, v] = SWING;
    let mut part = |x: [f32; 2], y: [f32; 2], z: [f32; 2], ink: Ink| {
        site.cuboid(
            s,
            ink,
            [u + x[0], u + x[1]],
            [FLOOR + y[0], FLOOR + y[1]],
            [v + z[0], v + z[1]],
        )
    };
    for i in 0..4 {
        let z = -0.26 + 0.125 * i as f32;
        part([-0.68, 0.68], [0.43, 0.46], [z, z + 0.1], TRIM);
    }
    for i in 0..4 {
        let y = 0.56 + 0.13 * i as f32;
        part([-0.68, 0.68], [y, y + 0.09], [0.24, 0.27], TRIM);
    }
    for x in [-0.7, 0.67] {
        part([x, x + 0.03], [0.38, 0.72], [-0.26, 0.27], TRIM);
        for z in [-0.24, 0.24] {
            part(
                [x + 0.005, x + 0.025],
                [0.72, porch::CEILING - FLOOR],
                [z - 0.01, z + 0.01],
                SHADE,
            );
        }
    }
}

/// The marker's panel, which slopes on two legs. Its words are in `src/city/markers.rs`.
fn marker(s: &mut Scene) {
    for x in [-0.36, 0.36] {
        s.mat(Mat::Charcoal).block(
            up(MARKER + Vec2::new(x, 0.0), 0.35),
            Vec3::X,
            Vec3::new(0.07, 1.1, 0.07),
        );
    }
    let above = Vec3::new(0.0, 0.82, 0.57).normalize();
    s.mat(Mat::Charcoal)
        .tilted_block(up(MARKER, 0.95), Vec3::X, above, Vec3::new(0.98, 0.04, 0.66));
    s.mat(Mat::Cream).tilted_block(
        up(MARKER, 0.95) + above * 0.022,
        Vec3::X,
        above,
        Vec3::new(0.9, 0.012, 0.58),
    );
    s.mat(Mat::Teal).tilted_block(
        up(MARKER, 0.95) + above * 0.026 - Vec3::X * 0.24,
        Vec3::X,
        above,
        Vec3::new(0.34, 0.012, 0.4),
    );
}
