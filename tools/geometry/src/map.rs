// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
fn in_square([first, right, down, last]: [f32; 4], u: f32, v: f32) -> f32 {
    if u + v <= 1.0 {
        first + (right - first) * u + (down - first) * v
    } else {
        last + (down - last) * (1.0 - u) + (right - last) * (1.0 - v)
    }
}
pub fn ground_normal(p: Vec2) -> Vec3 {
    let reach = 1.0;
    let slope = |step: Vec2| (ground(p - step) - ground(p + step)) / (2.0 * reach);
    Vec3::new(slope(Vec2::X * reach), 1.0, slope(Vec2::Y * reach)).normalize()
}
pub fn distance_to_line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}

// Same signed centimetre grid and triangle diagonal as the game.
pub fn ground(p: Vec2) -> f32 {
    let data = include_bytes!("../../../parcels/us/ga/bibb/Q073-0648/ground.bin");
    let field = |i: usize| i32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
    let (x, z) = (p.x.floor() as i32 - field(1), p.y.floor() as i32 - field(2));
    assert!(field(0) == 1 && x >= 0 && z >= 0 && x + 1 < field(3) && z + 1 < field(4));
    let at = |a: i32, b: i32| {
        let i = 20 + 2 * ((z + b) * field(3) + x + a) as usize;
        -0.05 + i16::from_le_bytes([data[i], data[i + 1]]) as f32 / 100.
    };
    let uv = p - p.floor();
    in_square([at(0, 0), at(1, 0), at(0, 1), at(1, 1)], uv.x, uv.y)
}
