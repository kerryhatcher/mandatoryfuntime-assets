//! Four roofs: two low gables, and two flat ones that fall to the boulevard.

use super::*;

const WHITE: Ink = C(0xd9d6cc);
const GREY: Ink = C(0x8d8c88);

pub fn draw(s: &mut Scene) {
    // Gables over numbers 530 and 548, each between two parapets.
    for ([a, b], [near, far], eaves, ridge) in [
        ([0.2, NORTH - 0.2], [0.2, SHORT - 0.2], 6.35, 7.25),
        ([SOUTH + 0.2, LONG - 0.2], [0.2, DEEP - 0.2], 4.45, 5.3),
    ] {
        let middle = (a + b) / 2.0;
        for u in [a, b] {
            quad(
                s,
                GREY,
                [
                    SITE.p3(u, eaves, near),
                    SITE.p3(middle, ridge, near),
                    SITE.p3(middle, ridge, far),
                    SITE.p3(u, eaves, far),
                ],
                Vec3::Y,
            );
        }
    }
    // The flat roof of number 536, which goes on behind 540, and the lower one of 540.
    for ([a, near, b, far], from, to) in [
        ([NORTH + 0.05, 0.3, MIDDLE, DEEP - 0.2], 4.65, 5.6),
        ([MIDDLE, 13.2, SOUTH - 0.1, DEEP - 0.2], 5.09, 5.6),
        ([MIDDLE + 0.2, 0.2, SOUTH - 0.1, 13.2], 4.15, 4.7),
    ] {
        quad(
            s,
            WHITE,
            [
                SITE.p3(a, from, near),
                SITE.p3(b, from, near),
                SITE.p3(b, to, far),
                SITE.p3(a, to, far),
            ],
            Vec3::Y,
        );
    }
    let brick = M(Mat::RedBrick);
    SITE.cuboid(s, brick, [MIDDLE - 0.1, MIDDLE + 0.2], [3.7, 5.4], [0.3, 13.2]);
    SITE.cuboid(s, brick, [MIDDLE + 0.2, SOUTH - 0.1], [4.2, 5.4], [13.0, 13.25]);
    SITE.cuboid(s, brick, [SOUTH - 0.1, SOUTH + 0.2], [3.8, 5.0], [0.3, 13.0]);
    SITE.cuboid(s, brick, [SOUTH - 0.1, SOUTH + 0.2], [3.8, 5.75], [13.0, DEEP - 0.2]);
    SITE.cuboid(s, M(Mat::Charcoal), [NORTH, NORTH + 0.23], [4.5, 4.97], [0.3, SHORT]);
    // Copings.
    let stone = C(0x9b968b);
    for (u, v, y) in [
        ([-0.08, 0.28], [0.3, SHORT - 0.25], 7.55),
        ([NORTH - 0.28, NORTH + 0.08], [0.3, SHORT - 0.25], 7.55),
        ([-0.08, NORTH + 0.08], [SHORT - 0.25, SHORT + 0.08], 7.4),
        ([NORTH - 0.08, NORTH + 0.28], [SHORT + 0.08, DEEP - 0.25], 6.1),
        ([NORTH - 0.08, SOUTH + 0.2], [DEEP - 0.25, DEEP + 0.08], 5.95),
        ([LONG - 0.28, LONG + 0.08], [0.0, DEEP - 0.25], 4.9),
        ([SOUTH + 0.2, LONG + 0.08], [DEEP - 0.25, DEEP + 0.08], 5.0),
    ] {
        SITE.cuboid(s, stone, u, [y - 0.02, y + 0.07], v);
    }
    // The solar panels that feed the console in studio A, on a slant across the roof.
    let level = |v: f32| 4.65 + 0.95 * (v - 0.3) / 27.6;
    let (from, to) = (Vec2::new(15.4, 15.6), Vec2::new(20.2, 21.6));
    let along = (to - from).normalize();
    let side = along.perp();
    for i in 0..6 {
        let a = from + (to - from) * i as f32 / 6.0 + along * 0.03;
        let b = from + (to - from) * (i + 1) as f32 / 6.0 - along * 0.03;
        let p = |q: Vec2, up: f32| SITE.p3(q.x, level(q.y) + up, q.y);
        let corners = [
            p(a - side * 0.85, 0.25),
            p(b - side * 0.85, 0.25),
            p(b + side * 0.85, 0.85),
            p(a + side * 0.85, 0.85),
        ];
        quad(s, C(0x27303f), corners, Vec3::Y);
        quad(s, GREY, corners.map(|c| c - Vec3::Y * 0.03), -Vec3::Y);
        for q in [a + side * 0.8, b + side * 0.8] {
            SITE.cuboid(
                s,
                M(Mat::Metal),
                [q.x - 0.03, q.x + 0.03],
                [level(q.y) - 0.05, level(q.y) + 0.8],
                [q.y - 0.03, q.y + 0.03],
            );
        }
    }
    // Machines, in rows over the middle and by the lobby's wall.
    for i in 0..4 {
        for k in 0..3 {
            panels_machine(s, [23.2 + 1.25 * i as f32, 15.2 + 1.5 * k as f32], level(16.7));
        }
    }
    for at in [[10.0, 4.5], [11.2, 4.5], [9.8, 13.0], [11.0, 13.2], [12.2, 13.0]] {
        panels_machine(s, at, level(at[1]));
    }
    SITE.cuboid(
        s,
        M(Mat::PaintGrey),
        [23.4, 26.0],
        [level(21.0) - 0.05, 7.2],
        [20.0, 23.0],
    );
    SITE.cuboid(s, C(0x6e3a30), [9.5, 10.3], [level(15.2) - 0.05, 5.6], [14.6, 15.9]);
    SITE.cuboid(s, M(Mat::Metal), [24.6, 25.4], [4.4, 4.75], [6.2, 7.0]);
    SITE.cuboid(s, M(Mat::PaintGrey), [3.7, 4.5], [7.1, 7.4], [7.9, 8.7]);
}

fn panels_machine(s: &mut Scene, at: [f32; 2], y: f32) {
    super::super::mlk_blvd_520::roof::machine(&SITE, s, at, y);
}
