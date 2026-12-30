//! The two ways in for emergencies beside building B: the walk-in canopy and the ambulances' roof. Seen in Google's Street View on 28 December
//! 2026, with places from the county aerial photo of early 2025 and heights from the lidar survey of 2019.

use std::sync::LazyLock;

use super::{blocks::CREAM, *};
use crate::city::world::{kit::Model, park::*};

const DARK: Ink = C(0x26292d);

pub static PARK: Park = Park {
    name: "the emergency entrances of Hospital Drive",
    areas: &[
        Area(
            Mat::Concrete,
            2,
            &[
                [186.6, -1384.6],
                [184.2, -1386.6],
                [206.5, -1397.6],
                [214.8, -1400.4],
                [220.6, -1391.2],
                [222.2, -1387.8],
                [213.6, -1384.6],
                [202.0, -1376.4],
            ],
        ),
        Area(
            Mat::Concrete,
            2,
            &[
                [212.4, -1381.8],
                [221.6, -1388.0],
                [226.6, -1383.0],
                [232.4, -1373.6],
                [233.6, -1368.4],
                [230.6, -1365.8],
                [221.0, -1364.0],
                [209.0, -1366.0],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [219.6, -1377.6],
                [222.6, -1380.2],
                [226.2, -1380.0],
                [228.0, -1377.0],
                [227.8, -1374.4],
                [225.6, -1372.4],
                [221.6, -1372.6],
                [219.4, -1374.4],
            ],
        ),
        Area(
            Mat::Lawn,
            4,
            &[
                [223.4, -1377.8],
                [227.0, -1377.2],
                [226.6, -1374.4],
                [224.6, -1373.4],
                [222.4, -1374.2],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [202.4, -1377.2],
                [206.6, -1377.6],
                [213.0, -1382.6],
                [221.4, -1388.8],
                [219.8, -1389.0],
                [213.4, -1385.4],
                [207.2, -1382.0],
            ],
        ),
        Area(
            Mat::Lawn,
            3,
            &[
                [197.6, -1372.0],
                [203.0, -1376.4],
                [207.4, -1377.0],
                [211.0, -1376.6],
                [208.4, -1367.4],
                [204.2, -1368.6],
            ],
        ),
    ],
    lows: &[
        Low(
            0.16,
            0.16,
            Mat::YellowPaint,
            &[
                [219.4, -1374.4],
                [219.6, -1377.6],
                [222.6, -1380.2],
                [226.2, -1380.0],
                [228.0, -1377.0],
                [227.8, -1374.4],
                [225.6, -1372.4],
                [221.6, -1372.6],
                [219.4, -1374.4],
            ],
        ),
        Low(
            0.16,
            0.16,
            Mat::YellowPaint,
            &[
                [207.2, -1382.0],
                [213.4, -1385.4],
                [219.8, -1389.2],
                [221.8, -1388.8],
                [213.2, -1382.4],
            ],
        ),
    ],
    set: &[
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [220.4, -1379.6, 0.0]),
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [217.4, -1364.2, 0.0]),
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [203.2, -1376.8, 0.0]),
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [195.8, -1389.8, 0.0]),
        Fix(Set::Sign(0.6, 1.9, "WALK-IN"), [226.8, -1378.6, 62.0]),
        Fix(Set::Sign(0.6, 1.9, "WALK-IN"), [220.4, -1387.6, 62.0]),
    ],
    walk: ([232.0, -1392.0], [212.0, -1380.0], 30.0),
    ..Park::EMPTY
};

pub static MODEL: LazyLock<Model> = LazyLock::new(|| PARK.model());

/// A wall between two places in the frame of the whole, seen from its left hand as one goes from `a` to `b`.
fn between(a: [f32; 2], b: [f32; 2]) -> (Face, f32) {
    let [a, b] = [a, b].map(|p| FRAME.at(p[0], p[1]));
    let (mid, way) = ((a + b) / 2.0, (b - a).normalize());
    (
        Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(way.y, 0.0, -way.x)),
        a.distance(b) / 2.0,
    )
}

pub fn draw(s: &mut Scene) {
    PARK.draw(s, &MODEL, &[]);
    // The walk-in roof, with red words on the side of the drive, and the glass doors under it.
    let (f, half) = between([106.5, 30.0], [93.9, 41.0]);
    slab(s, CREAM, f, [-half, half], [11.0, 12.3], [0.0, 0.22]);
    s.letters(Mat::Maroon, "EMERGENCY", f.p(0.0, 11.65, 0.24), f.right, f.out, 0.11);
    // The roof over the ambulances.
    let (f, half) = between([87.0, 8.0], [87.0, 22.8]);
    slab(s, CREAM, f, [-half, half], [12.0, 13.4], [0.0, 0.22]);
    s.letters(Mat::Maroon, "AMBULANCE", f.p(0.0, 12.75, 0.24), f.right, f.out, 0.09);
    // The way in for stretchers behind it.
    let (f, _) = between([74.5, 8.6], [74.5, 16.2]);
    let y = map::ground(FRAME.at(75.4, 12.4));
    slab(s, DARK, f, [-2.0, 2.0], [y, y + 2.6], [0.0, 0.04]);
    slab(s, M(Mat::Steel), f, [-0.04, 0.04], [y, y + 2.6], [0.04, 0.08]);
    // The numbers of the buildings, white on dark boards.
    for (a, b, number, name, low) in [
        ([100.0, 4.5], [74.5, 4.5], "380", "A", 19.0),
        ([105.5, 46.2], [105.5, 70.3], "310", "B", 13.8),
    ] {
        let (f, half) = between(a, b);
        let u = if name == "A" { half - 4.0 } else { half - 6.0 };
        slab(s, DARK, f, [u - 0.75, u + 0.75], [low, low + 1.5], [0.0, 0.08]);
        slab(s, DARK, f, [u - 0.75, u + 0.75], [low + 1.9, low + 2.6], [0.0, 0.08]);
        s.letters(Mat::Trim, name, f.p(u, low + 0.75, 0.1), f.right, f.out, 0.15);
        s.letters(Mat::Trim, number, f.p(u, low + 2.25, 0.1), f.right, f.out, 0.065);
    }
    // Words on the ground, for those who drive in.
    let up = -Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);
    let right = up.cross(Vec3::Y);
    for v in [11.5, 18.5f32] {
        for (u, words) in [(94.0, "AMBULANCE"), (95.6, "VEHICLES"), (97.2, "ONLY")] {
            let p = FRAME.at(u, v);
            s.letters_along(
                Mat::Maroon,
                words,
                Vec3::new(p.x, map::ground(p) + 0.05, p.y),
                (right, up),
                Vec3::Y,
                0.075,
            );
        }
    }
}
