//! Terraces, beds, a lawn of turf and the lit sign at the point between the two streets.

use super::*;

/// The low walls round the terraces: line and height over the higher ground.
#[rustfmt::skip]
const WALLS: [([f32; 2], [f32; 2]); 9] = [
    ([-105.0, 166.1], [-111.9, 169.6]), ([-105.0, 166.1], [-107.7, 160.6]), ([-118.4, 166.7], [-115.6, 171.6]), ([-110.0, 161.9], [-114.6, 164.4]),
    ([-145.0, 206.0], [-144.8, 221.8]), ([-134.2, 211.0], [-141.6, 221.8]), ([-117.8, 179.3], [-117.8, 184.4]), ([-117.8, 184.4], [-116.9, 185.1]), ([-116.9, 185.1], [-112.9, 179.3]),
];
const PLANTERS: [[f32; 2]; 3] = [[-136.4, 212.6], [-139.2, 216.5], [-141.4, 219.4]];
const TABLES: [[f32; 2]; 7] = [
    [-141.8, 208.4],
    [-139.4, 210.4],
    [-142.4, 212.4],
    [-142.6, 216.2],
    [-125.0, 163.6],
    [-122.0, 163.6],
    [-119.4, 163.4],
];
const SIGN: Vec2 = Vec2::new(-143.6, 223.6);
const TURF: [[f32; 2]; 5] = [
    [-105.6, 166.0],
    [-111.6, 169.0],
    [-114.8, 164.9],
    [-110.2, 162.4],
    [-107.9, 161.4],
];
const BEDS: [&[[f32; 2]]; 3] = [
    &[[-117.6, 179.5], [-117.6, 184.2], [-116.9, 184.8], [-113.2, 179.5]],
    &[
        [-118.6, 171.6],
        [-115.8, 172.0],
        [-110.6, 174.6],
        [-110.6, 177.6],
        [-118.6, 178.0],
    ],
    &[[-105.0, 167.0], [-111.6, 170.4], [-110.6, 173.4], [-105.4, 171.6]],
];

fn ends(line: &([f32; 2], [f32; 2])) -> (Vec2, Vec2, f32) {
    let (a, b) = (Vec2::from(line.0), Vec2::from(line.1));
    (a, b, map::ground(a).max(map::ground(b)) + 0.45)
}
fn square(p: [f32; 2], half: f32) -> Vec<[f32; 2]> {
    outdoors::rect([p[0] - half, p[1] - half, p[0] + half, p[1] + half])
}

/// Where the shrubs of the beds stand: one in from each corner.
fn shrubs() -> impl Iterator<Item = Vec2> {
    BEDS.into_iter().flat_map(|bed| {
        let middle = bed.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / bed.len() as f32;
        bed.iter().map(move |&p| Vec2::from(p).lerp(middle, 0.35))
    })
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(
        tile,
        Mat::RedPaver,
        &[[-104.6, 158.4], [-148.0, 158.4], [-148.0, 160.2], [-105.4, 160.2]],
        2,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &[[-119.0, 187.8], [-116.2, 189.8], [-121.6, 197.6], [-124.2, 195.6]],
        2,
    );
    s.lay(
        tile,
        Mat::Dirt,
        &[[-117.6, 160.6], [-130.0, 160.6], [-130.0, 168.0], [-117.6, 166.4]],
        2,
    );
    s.lay(
        tile,
        Mat::Dirt,
        &[
            [-134.4, 204.6],
            [-144.7, 204.6],
            [-144.7, 221.6],
            [-141.8, 221.6],
            [-134.6, 211.0],
        ],
        2,
    );
    s.lay(tile, Mat::Green, &TURF, 2);
    for bed in BEDS {
        s.lay(tile, Mat::Mulch, bed, 2);
    }
    for p in TABLES {
        s.lay(tile, Mat::RedPaver, &square(p, 0.9), 3);
    }
}

pub fn draw(s: &mut Scene) {
    for line in &WALLS {
        let (a, b, top) = ends(line);
        level_wall(s, [C(0xb9b2a3), C(0xc9c3b4)], a, b, 0.3, top);
    }
    for p in PLANTERS {
        let y = map::ground(p.into());
        block(s, C(0x3a3d40), vec3(p[0], y + 0.3, p[1]), Vec3::X, vec3(0.9, 0.7, 0.9));
        lathe(
            s,
            M(Mat::DarkLeaf),
            p,
            &[(y + 0.62, 0.36), (y + 0.9, 0.46), (y + 1.15, 0.3), (y + 1.25, 0.02)],
            8,
            0.0,
        );
    }
    for (i, p) in TABLES.into_iter().enumerate() {
        let y = map::ground(p.into());
        block(
            s,
            C(0x2b2d30),
            vec3(p[0], y + 0.73, p[1]),
            Vec3::X,
            vec3(0.8, 0.04, 0.8),
        );
        drum(s, C(0x2b2d30), p, (y - 0.05, 0.05), (y + 0.71, 0.05), 6, 0.0);
        // Umbrellas over those on the south terrace.
        if i < 4 {
            drum(s, C(0x2b2d30), p, (y + 0.75, 0.025), (y + 2.5, 0.025), 6, 0.0);
            lathe(s, C(0x23252a), p, &[(y + 2.1, 1.35), (y + 2.55, 0.05)], 8, 0.3);
        }
    }
    shrubs().for_each(|p| outdoors::shrub(s, p, 0.45, Mat::DarkLeaf));
    sign(s);
}

/// A white box with the number, which is lit at night.
fn sign(s: &mut Scene) {
    let y = map::ground(SIGN);
    let along = vec2(0.7, 0.4).normalize();
    let out = vec3(-along.y, 0.0, along.x);
    block(
        s,
        C(0x6d7276),
        vec3(SIGN.x, y + 0.05, SIGN.y),
        vec3(along.x, 0.0, along.y),
        vec3(1.5, 0.3, 0.4),
    );
    for way in [out, -out] {
        let f = Face::new(vec3(SIGN.x, y + 0.2, SIGN.y), way);
        slab(s, M(Mat::LampWarm), f, [-0.7, 0.7], [0.0, 1.4], [0.0, 0.13]);
        // A 4 and a 5 in one square.
        for r in [
            [-0.6, -0.5, 0.65, 1.3],
            [-0.5, -0.05, 0.65, 0.75],
            [-0.15, -0.05, 0.1, 1.3],
            [0.05, 0.15, 0.7, 1.3],
            [0.15, 0.6, 1.2, 1.3],
            [0.15, 0.6, 0.65, 0.75],
            [0.5, 0.6, 0.1, 0.65],
            [0.05, 0.5, 0.1, 0.2],
        ] {
            slab(s, C(0xb8683c), f, [r[0], r[1]], [r[2], r[3]], [0.13, 0.15]);
        }
    }
}
