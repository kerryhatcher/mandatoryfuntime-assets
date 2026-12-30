//! The long sides and roof of the church, and the education wing.

use super::front::{belt, pattern};
use super::*;

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = NAVE;
    let zm = (z0 + z1) / 2.0;
    let up = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    cube(s, BRICK, [x0, x1], [21.0, EAVES], [z0, z1]);
    let above = up((x0 + x1) / 2.0, 200.0, zm);
    for (z, side) in [(z0, -1.0f32), (z1, 1.0)] {
        let drop = 0.35;
        let slope = (RIDGE - EAVES) / (zm - z0);
        sheet3(
            s,
            SHINGLE,
            &[
                up(x0 - 0.1, EAVES - drop * slope, z + side * drop),
                up(x1 + 0.1, EAVES - drop * slope, z + side * drop),
                up(x1 + 0.1, RIDGE, zm),
                up(x0 - 0.1, RIDGE, zm),
            ],
            above,
        );
        // The gutter, and five small three-cornered dormers.
        cube(
            s,
            COPPER,
            [x0, x1],
            [EAVES - 0.55, EAVES - 0.3],
            [z + side * 0.3 - 0.12, z + side * 0.3 + 0.12],
        );
        for x in [-451.6, -447.4, -443.3, -439.2, -435.0] {
            let y = 38.6;
            let back = (y + 1.75 - EAVES) / slope;
            let front = z - side * ((y - EAVES) / slope - 0.05);
            let peak = up(x, y + 1.75, front);
            let (a, b, ridge) = (
                up(x - 1.0, y, front),
                up(x + 1.0, y, front),
                up(x, y + 1.75, z - side * back),
            );
            tri(s, STONE, [a, b, peak], Vec3::Z * side);
            tri(
                s,
                C(0x4c4a47),
                [
                    up(x - 0.62, y + 0.12, front + side * 0.03),
                    up(x + 0.62, y + 0.12, front + side * 0.03),
                    up(x, y + 1.25, front + side * 0.03),
                ],
                Vec3::Z * side,
            );
            sheet3(s, COPPER, &[a, peak, ridge], up(x - 9.0, 60.0, front));
            sheet3(s, COPPER, &[b, peak, ridge], up(x + 9.0, 60.0, front));
        }
        let f = Face::new(up((x0 + x1) / 2.0, 0.0, z), Vec3::Z * side);
        let half = (x1 - x0) / 2.0;
        for v in [27.4, 32.9] {
            belt(s, f, [-half, half], v, 0.25, 0.08);
        }
        // Seven bays, each with a tall window over a short one, and a buttress between.
        let bays = 7;
        for i in 0..bays {
            let x = -456.3 + i as f32 * 4.05;
            let u = if side < 0.0 {
                (x0 + x1) / 2.0 - x
            } else {
                x - (x0 + x1) / 2.0
            };
            sash(s, f, u, 28.4, 1.35, 3.6);
            slab(s, STONE, f, [u - 0.95, u + 0.95], [32.1, 32.45], [0.0, 0.1]);
            // Towards the east the street is higher, and a door takes one window's place.
            if side < 0.0 && i == 1 {
                door(s, f, u, 23.3);
            } else {
                sash(s, f, u, 24.3, 1.1, 1.8);
            }
            if i + 1 < bays {
                let b = u + side * 2.02;
                slab(s, BRICK, f, [b - 0.35, b + 0.35], [21.0, 32.0], [0.0, 0.5]);
                sheet3(
                    s,
                    STONE,
                    &[
                        f.p(b - 0.38, 32.0, 0.54),
                        f.p(b + 0.38, 32.0, 0.54),
                        f.p(b + 0.38, 32.8, 0.0),
                        f.p(b - 0.38, 32.8, 0.0),
                    ],
                    f.p(b, 60.0, 9.0),
                );
                slab(s, STONE, f, [b - 0.4, b + 0.4], [27.4, 27.65], [0.0, 0.56]);
            }
        }
    }
    cube(
        s,
        COPPER,
        [x0, x1],
        [RIDGE - 0.06, RIDGE + 0.12],
        [zm - 0.14, zm + 0.14],
    );
    // The back gable and the chimney on it.
    let back = Face::new(up(x0, 0.0, zm), -Vec3::X);
    let half = (z1 - z0) / 2.0;
    poly(s, BRICK, back, &[[-half, EAVES], [half, EAVES], [0.0, RIDGE]], 0.02);
    for side in [-1.0f32, 1.0] {
        bar(
            s,
            COPPER,
            back,
            [side * half, EAVES],
            [0.0, RIDGE + 0.1],
            0.3,
            [-0.2, 0.2],
        );
        sash(s, back, side * 4.5, 34.0, 1.2, 2.6);
    }
    let ([a, c, b, d], foot, top) = MASSES[9];
    cube(s, BRICK, [a, b], [foot, top - 0.8], [c, d]);
    cube(s, STONE, [a - 0.1, b + 0.1], [top - 0.8, top - 0.5], [c - 0.1, d + 0.1]);
    cube(s, BRICK, [a, b], [top - 0.5, top], [c, d]);
    for i in [6, 8] {
        let ([a, c, b, d], foot, top) = MASSES[i];
        cube(s, BRICK, [a, b], [foot, top], [c, d]);
        cube(s, LEAD, [a - 0.05, b + 0.05], [top, top + 0.08], [c - 0.05, d + 0.05]);
    }
    wing(s);
}

fn door(s: &mut Scene, f: Face, u: f32, foot: f32) {
    slab(s, WHITE, f, [u - 0.75, u + 0.75], [foot, foot + 2.6], [0.0, 0.1]);
    slab(s, C(0x23282b), f, [u - 0.55, u + 0.55], [foot, foot + 2.2], [0.1, 0.12]);
    prism(
        s,
        WHITE,
        f,
        &[[u - 1.1, foot + 2.7], [u + 1.1, foot + 2.7], [u, foot + 4.3]],
        [0.0, 0.55],
    );
}

fn wing(s: &mut Scene) {
    let [x0, z0, x1, z1] = WING;
    let [eaves, top] = WING_TOP;
    cube(s, BRICK, [x0, x1], [22.0, eaves], [z0, z1]);
    hip(s, SHINGLE, [x0, x1, z0, z1], (eaves, top), [3.0, 3.0]);
    cube(
        s,
        C(0xd9d9d4),
        [x0 + 3.0, x1 - 0.4],
        [top - 0.4, top + 0.03],
        [z0 + 3.0, z1 - 3.2],
    );
    for (x, z) in [(-446.9, 352.9), (-438.8, 352.9)] {
        lathe(
            s,
            LEAD,
            [x, z],
            &[
                (top, 0.3),
                (top + 0.5, 0.3),
                (top + 0.55, 0.65),
                (top + 0.9, 0.5),
                (top + 1.0, 0.1),
            ],
            12,
            0.0,
        );
    }
    for i in 0..6 {
        let (x, z) = (-444.8 + (i % 3) as f32 * 1.5, 355.0 + (i / 3) as f32 * 2.4);
        cube(s, LEAD, [x - 0.5, x + 0.5], [top, top + 0.9], [z - 0.5, z + 0.5]);
    }
    // The link beside the small tower.
    let [a, c, b, d] = LINK;
    cube(s, BRICK, [a, b], [23.0, 33.0], [c, d]);
    sheet3(
        s,
        SHINGLE,
        &[
            Vec3::new(b + 0.3, 33.0, c),
            Vec3::new(b + 0.3, 33.0, d),
            Vec3::new(b - 4.0, 35.2, d),
            Vec3::new(b - 4.0, 35.2, c),
        ],
        Vec3::new(b, 90.0, d),
    );
    sheet3(
        s,
        SHINGLE,
        &[
            Vec3::new(a - 0.3, 33.0, c),
            Vec3::new(a - 0.3, 33.0, d),
            Vec3::new(b - 4.0, 35.2, d),
            Vec3::new(b - 4.0, 35.2, c),
        ],
        Vec3::new(a, 90.0, d),
    );

    // Its front: a parapet of brick with taller piers, and windows with curved heads on the upper floor.
    let f = Face::new(Vec3::new(x1, 0.0, 0.0), Vec3::X);
    // To the right on this face is towards -z.
    let face = |z: f32| f.moved(-z, 0.0, 0.0);
    slab(s, BRICK, face(355.3), [-9.1, 9.1], [33.0, 36.3], [-0.4, 0.05]);
    slab(s, STONE, face(355.3), [-9.15, 9.15], [36.3, 36.5], [-0.45, 0.12]);
    for z in [346.6, 351.2, 356.0, 360.6, 364.0] {
        slab(s, BRICK, face(z), [-0.45, 0.45], [23.5, 37.0], [0.0, 0.28]);
        slab(s, STONE, face(z), [-0.52, 0.52], [37.0, 37.25], [-0.3, 0.36]);
    }
    belt(s, face(352.6), [-11.8, 11.8], 25.3, 0.3, 0.1);
    belt(s, face(352.6), [-11.8, 11.8], 29.6, 0.2, 0.07);
    for (z, curved) in [
        (343.6, false),
        (348.9, true),
        (353.6, true),
        (358.3, true),
        (362.3, true),
    ] {
        let f = face(z);
        let places: &[f32] = if z > 362.0 { &[-0.55, 0.55] } else { &[-1.05, 0.0, 1.05] };
        let half = places[places.len() - 1] + 0.5;
        slab(s, STONE, f, [-half - 0.1, half + 0.1], [30.1, 30.3], [0.0, 0.16]);
        if curved {
            let head: Vec<[f32; 2]> = (0..=10)
                .map(|i| i as f32 / 5.0 - 1.0)
                .map(|t| [half * t, 32.6 + 0.55 * (1.0 - t * t)])
                .collect();
            let rim: Vec<[f32; 2]> = head.iter().map(|&[u, v]| [u * 1.1, v + 0.3]).collect();
            band(s, STONE, f, &head, &rim, [0.0, 0.08]);
            poly(s, WHITE, f, &head, 0.05);
        } else {
            slab(s, STONE, f, [-half - 0.1, half + 0.1], [32.65, 32.9], [0.0, 0.1]);
        }
        for &u in places {
            sash(s, f, u, 30.4, 0.85, 2.15);
            if z != 353.6 {
                sash(s, f, u, 26.3, 0.85, 2.3);
            }
        }
    }
    // The door under a white canopy.
    let f = face(353.6);
    slab(s, WHITE, f, [-1.5, 1.5], [24.4, 27.5], [0.0, 0.1]);
    for u in [-0.62, 0.62] {
        slab(s, C(0x23282b), f, [u - 0.56, u + 0.56], [24.4, 26.8], [0.1, 0.13]);
        slab(s, M(Mat::LitWindow), f, [u - 0.4, u + 0.4], [25.2, 26.6], [0.13, 0.14]);
    }
    slab(s, WHITE, f, [-1.9, 1.9], [27.5, 27.75], [0.0, 2.1]);
    for u in [-1.8, 1.8] {
        slab(s, WHITE, f, [u - 0.06, u + 0.06], [24.0, 27.5], [1.9, 2.02]);
    }

    // The south and west walls: pairs of plain windows on three floors, where the ground is above the lowest at the front.
    let south = Face::new(Vec3::new(0.0, 0.0, z1), Vec3::Z);
    for x in [-442.0, -437.4, -432.8, -428.2] {
        for v in [25.8, 30.0] {
            sashes(s, south, &[x - 0.6, x + 0.6], v, 0.95, 2.2);
        }
    }
    belt(s, south, [x0, x1], 29.2, 0.2, 0.06);
    pattern(s, south, [x0, x1], [32.4, 32.8], 0.0);
    let west = Face::new(Vec3::new(x0, 0.0, 0.0), -Vec3::X);
    for z in [347.6, 352.0, 356.4, 360.8] {
        sashes(s, west, &[z - 0.6, z + 0.6], 29.6, 0.95, 2.2);
    }
    let [a, c, b, d] = PORCH;
    cube(s, BRICK, [a, b], [22.0, 32.6], [c, d]);
    cube(s, STONE, [a - 0.1, b + 0.1], [32.6, 33.0], [c, d + 0.1]);
    let f = Face::new(Vec3::new((a + b) / 2.0, 0.0, d), Vec3::Z);
    sashes(s, f, &[-2.4, 0.0, 2.4], 30.0, 1.1, 1.9);
    let foot = map::ground(Vec2::new((a + b) / 2.0, d + 0.3));
    slab(s, WHITE, f, [-1.1, 1.1], [foot, foot + 2.5], [0.0, 0.08]);
    slab(s, C(0x23282b), f, [-0.95, 0.95], [foot, foot + 2.25], [0.08, 0.1]);
}
