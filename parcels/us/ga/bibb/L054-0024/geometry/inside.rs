//! What is in the rooms: fireplaces, bookcases, the kitchen, the baths, furniture, lamps and plants. Places are `[u, v]`.

use super::*;

type Box = ([f32; 4], [f32; 2], Ink);

/// Large leaves on stems round one place.
pub fn leaves(s: &mut Scene, p: Vec3, size: f32, inks: [Mat; 2], count: usize) {
    for i in 0..count {
        let turn = i as f32 * 2.4;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let lean = 0.35 + 0.55 * (i % 4) as f32 / 4.0;
        let hold = p + (out * lean * 0.8 + Vec3::Y * (1.1 - lean * 0.5)) * size;
        beam(s, M(Mat::DarkLeaf), p, hold, [0.014, 0.014]);
        let tip = hold + (out * 0.42 - Vec3::Y * 0.16) * size;
        let wide = out.cross(Vec3::Y) * size * 0.2;
        let middle = hold.lerp(tip, 0.45) + Vec3::Y * 0.02;
        for way in [500.0, -500.0] {
            sheet3(
                s,
                M(inks[i % 2]),
                &[hold, middle - wide, tip, middle + wide],
                hold + Vec3::Y * way,
            );
        }
    }
}
