// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! Street signs from the December walk, photos 6830, 6837, 6848, 7490–91 and 7502.
use super::*;

/// Two groups at right angles. Letter both sides so the blades read from either approach.
pub(super) fn directions(s: &mut Scene, base: Vec3, tall: f32, f: Face) {
    let xz = [base.x, base.z];
    lathe(
        s,
        BLACK,
        xz,
        &[
            (base.y - 0.22, 0.12),
            (base.y + 0.26, 0.12),
            (base.y + 0.34, 0.07),
            (base.y + 0.42, 0.09),
            (base.y + 0.51, 0.052),
            (base.y + tall, 0.052),
            (base.y + tall + 0.06, 0.085),
            (base.y + tall + 0.14, 0.035),
        ],
        10,
        0.,
    );
    for along in [-f.right, -f.out] {
        let blade = Face::new(base, along.cross(Vec3::Y));
        for (i, text) in ["MACON", "DOWNTOWN", "VISITOR CENTER", "P PARKING"]
            .into_iter()
            .enumerate()
        {
            let y = tall - 0.19 - i as f32 * 0.355;
            slab(
                s,
                BLACK,
                blade,
                [0.035, 1.62],
                [y - 0.141, y + 0.141],
                [-0.024, 0.024],
            );
            for side in [-1., 1.] {
                let face = Face::new(blade.p(0.83, y, 0.), blade.out * side);
                slab(
                    s,
                    if i == 3 { C(0x285585) } else { WHITE },
                    face,
                    [-0.76, 0.76],
                    [-0.115, 0.115],
                    [0.024, 0.028],
                );
                let shift = if i == 0 {
                    0.
                } else {
                    let x = -0.635 * side;
                    slab(
                        s,
                        C(0xad3936),
                        face,
                        [x - 0.125, x + 0.125],
                        [-0.115, 0.115],
                        [0.028, 0.031],
                    );
                    poly(
                        s,
                        WHITE,
                        face,
                        &[
                            [x - 0.066 * side, -0.08],
                            [x + 0.084 * side, 0.],
                            [x - 0.066 * side, 0.08],
                        ],
                        0.033,
                    );
                    0.12 * side
                };
                let pixel = (1.21 / (6. * text.len() as f32)).min(0.025);
                s.letters(
                    if i == 3 { Mat::WhitePaint } else { Mat::Navy },
                    text,
                    face.p(shift, 0., 0.034),
                    face.right,
                    face.out,
                    pixel,
                );
            }
        }
    }
}

pub(super) fn banner(s: &mut Scene, f: Face, top: f32) {
    for y in [top, top - 0.92] {
        slab(
            s,
            BLACK,
            f,
            [-0.76, 0.0],
            [y - 0.016, y + 0.016],
            [-0.018, 0.018],
        );
    }
    slab(
        s,
        C(0x743885),
        f,
        [-0.73, -0.11],
        [top - 0.91, top - 0.01],
        [-0.01, 0.01],
    );
    for side in [-1., 1.] {
        let face = Face::new(f.p(-0.42, top - 0.34, 0.), f.out * side);
        poly(
            s,
            WHITE,
            face,
            &circle(0., 0., 0.205, 0., std::f32::consts::TAU, 20)[..20],
            0.012,
        );
        let line = "COLLEGE";
        for angle in [0., std::f32::consts::FRAC_PI_2] {
            let (a, b) = (0.15 * angle.cos(), 0.15 * angle.sin());
            bar(
                s,
                C(0x743885),
                face,
                [-a, -b],
                [a, b],
                0.035,
                [0.013, 0.016],
            );
        }
        s.letters(
            Mat::WhitePaint,
            line,
            face.p(0., -0.35, 0.013),
            face.right,
            face.out,
            0.011,
        );
    }
}

pub(super) fn junction(s: &mut Scene, f: Face, y: f32) {
    for (r, paint, d) in [(0.44, BLACK, 0.012), (0.416, C(0xe6a11f), 0.016)] {
        prism(
            s,
            paint,
            f,
            &[[-r, y], [0., y - r], [r, y], [0., y + r]],
            [d - 0.012, d],
        );
    }
    bar(
        s,
        BLACK,
        f,
        [0., y - 0.235],
        [0., y + 0.235],
        0.086,
        [0.016, 0.019],
    );
    bar(
        s,
        BLACK,
        f,
        [0., y + 0.041],
        [0.17, y - 0.12],
        0.074,
        [0.019, 0.022],
    );
}
