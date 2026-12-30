//! The roof, and the ceiling of narrow boards under it. Both cross in the middle of the church: at each place they are as high
//! as the higher of the two that meet there.

use super::*;

const BOARDS: Ink = C(0x8a5f38);
const GROOVE: Ink = C(0x5d3d22);
/// How far the ceiling is from the middle line at each of its bends, and how high.
const BENDS: [[f32; 2]; 4] = [[0.0, 44.5], [1.6, 44.5], [3.6, 42.3], [5.45, 40.0]];
/// From the crossing to the inner faces of the walls: at the street, at the back, to the west and to the east.
const ENDS: [f32; 4] = [CENTRE - 3.8, 29.2 - CENTRE, MIDDLE - 2.35, 14.6 - MIDDLE];

/// The eight parts of a roof between two distances from its ridges, each as four places on the plan.
fn parts([a, b]: [f32; 2]) -> Vec<[[f32; 2]; 4]> {
    let mut all = Vec::new();
    for (i, end) in ENDS.into_iter().enumerate() {
        let way = if i % 2 == 0 { -1.0 } else { 1.0 };
        for side in [-1.0, 1.0] {
            let place = |across: f32, along: f32| {
                if i < 2 {
                    [MIDDLE + side * across, CENTRE + way * along]
                } else {
                    [MIDDLE + way * along, CENTRE + side * across]
                }
            };
            all.push([place(a, a), place(b, b), place(b, end), place(a, end)]);
        }
    }
    all
}

/// The shingled slopes, and the gutters behind the walls.
pub fn roof() -> Vec<[Vec3; 4]> {
    const EDGE: f32 = 5.2;
    let height = |t: f32| RIDGE - PITCH * t.min(EDGE);
    [[0.0, EDGE], [EDGE, 5.45]]
        .into_iter()
        .flat_map(|[a, b]| {
            parts([a, b]).into_iter().map(move |c| {
                let y = [height(a), height(b), height(b), height(a)];
                std::array::from_fn(|i| SITE.p3(c[i][0], y[i], c[i][1]))
            })
        })
        .collect()
}

pub fn draw(s: &mut Scene) {
    for piece in roof() {
        sheet3(s, SHINGLE, &piece, piece[0] + Vec3::Y * 900.0);
    }
    for w in BENDS.windows(2) {
        let ([a, high], [b, low]) = (w[0], w[1]);
        let height = |t: f32| high + (low - high) * (t - a) / (b - a);
        let long = Vec2::new(b - a, high - low).length();
        let count = (long / 0.28).round() as usize;
        let mut sheet = |[a, b]: [f32; 2], paint: Ink, down: f32| {
            for c in parts([a, b]) {
                let y = [height(a), height(b), height(b), height(a)].map(|y| y - down);
                let corners: [Vec3; 4] = std::array::from_fn(|i| SITE.p3(c[i][0], y[i], c[i][1]));
                sheet3(s, paint, &corners, corners[0] - Vec3::Y * 900.0);
            }
        };
        sheet([a, b], BOARDS, 0.0);
        for i in 1..count {
            let t = a + (b - a) * i as f32 / count as f32;
            sheet([t - 0.009, t + 0.009], GROOVE, 0.012);
        }
    }
}
