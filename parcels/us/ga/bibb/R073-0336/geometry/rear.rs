//! The taller part behind, the blind sides, and the roofs.

use super::*;

const TOP: f32 = 17.0;
const MEMBRANE: Ink = C(0xc4beb0);
const RUST: Ink = C(0x5e3d35);
/// The narrow windows on Poplar Street, and their heights on the four floors.
pub const NARROW: [f32; 9] = [48.3, 50.15, 52.0, 53.85, 55.7, 57.55, 59.4, 61.25, 63.1];
const ROWS: [[f32; 2]; 4] = [[-2.0, 0.7], [2.6, 5.7], [7.7, 10.75], [12.65, 15.7]];

pub fn draw(s: &mut Scene) {
    let f = SITE.right(SOUTH);
    let windows: Vec<Gap> = ROWS
        .iter()
        .flat_map(|&y| NARROW.iter().map(move |&v| Gap::new(v, 0.45, y, 0.2)))
        .collect();
    brickwork(s, BRICK, f, [MIDDLE, EAST], [FOOT, TOP], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.16,
            Sash {
                frame: PAINT,
                glass: GLASS,
                panes: [2, 2],
                blind: None,
            },
        );
        if w.foot > 7.0 {
            hood(s, WHITE, f, w, 0.16, 0.16, 0.07);
        } else {
            hood(s, DARK_BRICK, f, w, 0.18, 0.0, 0.03);
        }
    }
    for y in [[-2.3, -2.02], [2.3, 2.58], [7.4, 7.68], [12.35, 12.63]] {
        slab(s, WHITE, f, [47.2, 64.2], y, [0.0, 0.08]);
    }
    for u in [46.8, 65.15] {
        slab(s, BRICK, f, [u - 0.4, u + 0.4], [FOOT, 16.2], [0.0, 0.07]);
    }
    corbel_row(s, f, [47.3, 64.7]);
    // The three other sides.
    let plain = |at: &[f32]| -> Vec<Gap> {
        ROWS.iter()
            .flat_map(|&y| at.iter().map(move |&u| Gap::new(-u, 0.5, y, 0.2)))
            .collect()
    };
    let f = SITE.behind(EAST);
    let back = plain(&[2.6, 6.4, 10.2, 14.0, 17.8, 21.6, 25.4, 29.2]);
    brickwork(s, OLD_BRICK, f, [0.31 - SOUTH, 0.0], [FOOT, TOP], 0.3, &back);
    for w in &back {
        glazed(
            s,
            f,
            w,
            0.16,
            Sash {
                frame: PAINT,
                glass: GLASS,
                panes: [2, 2],
                blind: None,
            },
        );
        sill(s, WHITE, f, w);
    }
    let f = SITE.left(0.0);
    brickwork(s, OLD_BRICK, f, [0.31 - EAST, -MIDDLE], [FOOT, TOP], 0.3, &[]);
    brickwork(s, OLD_BRICK, f, [-MIDDLE, -0.3], [FOOT, 12.2], 0.3, &[]);
    for i in 0..5 {
        // The top of the north wall falls to the back in steps.
        let (from, to, top) = (
            0.31 + 9.21 * i as f32,
            0.31 + 9.21 * (i + 1) as f32,
            14.0 - 0.42 * i as f32,
        );
        slab(s, OLD_BRICK, f, [-to, -from], [12.2, top], [-0.3, 0.0]);
        slab(s, WHITE, f, [-to, -from], [top, top + 0.1], [-0.34, 0.04]);
    }
    let f = SITE.facing(MIDDLE);
    slab(s, OLD_BRICK, f, [0.3, SOUTH - 0.3], [11.0, TOP], [-0.3, 0.0]);
    for u in [[0.0, 0.34], [SOUTH - 0.34, SOUTH]] {
        SITE.cuboid(
            s,
            WHITE,
            [u[0] - 0.03, u[1] + 0.03],
            [TOP, TOP + 0.12],
            [MIDDLE - 0.03, EAST + 0.03],
        );
    }
    for v in [[MIDDLE, MIDDLE + 0.34], [EAST - 0.34, EAST]] {
        SITE.cuboid(
            s,
            WHITE,
            [0.37, SOUTH - 0.37],
            [TOP, TOP + 0.11],
            [v[0] - 0.02, v[1] + 0.02],
        );
    }
    roofs(s);
    skylight(s);
    huts(s);
}

fn corbel_row(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let count = 38;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        slab(s, BRICK, f, [u - 0.1, u + 0.1], [16.2, 16.55], [0.0, 0.1]);
    }
    slab(s, BRICK, f, [a - 0.9, b + 0.85], [16.55, 16.75], [0.0, 0.13]);
}

/// The skylight: from and to along the hall, where its pointed end starts, and its eaves.
const SKY: [f32; 3] = [18.0, 43.8, 16.4];
const EAVES: [f32; 2] = [12.1, 18.2];

fn roofs(s: &mut Scene) {
    let high = |v: f32| 13.72 - 0.048 * v;
    let (a, b) = (0.31, MIDDLE - 0.01);
    let mut strip = |[p, q]: [f32; 2], v: [f32; 2]| {
        SITE.slope(
            s,
            [MEMBRANE; 2],
            &[
                [p, high(v[0]), v[0]],
                [q, high(v[0]), v[0]],
                [q, high(v[1]), v[1]],
                [p, high(v[1]), v[1]],
            ],
        );
    };
    strip([a, 10.3], [a, b]);
    strip([10.6, EAVES[0]], [a, b]);
    strip([EAVES[1], 19.2], [a, b]);
    strip(EAVES, [a, SKY[2]]);
    strip(EAVES, [SKY[1], b]);
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[
            [19.5, 12.75, a],
            [SOUTH - 0.31, 12.45, a],
            [SOUTH - 0.31, 12.2, b],
            [19.5, 12.45, b],
        ],
    );
    // The walls between the strips.
    for u in [10.45, 19.35] {
        for i in 0..5 {
            let (from, to) = (0.4 + 9.1 * i as f32, 0.4 + 9.1 * (i + 1) as f32);
            SITE.cuboid(s, MEMBRANE, [u - 0.15, u + 0.15], [11.2, high(from) + 0.35], [from, to]);
        }
    }
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[
            [0.31, 16.75, MIDDLE + 0.31],
            [SOUTH - 0.31, 16.75, MIDDLE + 0.31],
            [SOUTH - 0.31, 16.0, EAST - 0.31],
            [0.31, 16.0, EAST - 0.31],
        ],
    );
    // The back of the cornice.
    SITE.cuboid(s, MEMBRANE, [0.02, SOUTH - 0.02], [12.62, 14.0], [0.31, 0.36]);
    // Air conditioners.
    for (u, v) in [
        (1.6, 11.0),
        (3.1, 11.0),
        (3.2, 21.4),
        (4.8, 21.4),
        (5.9, 14.8),
        (7.5, 14.8),
        (9.6, 18.2),
        (4.9, 32.4),
        (4.9, 33.7),
        (3.1, 38.0),
        (6.0, 38.0),
        (17.4, 11.0),
        (18.7, 11.0),
        (24.9, 6.0),
        (24.9, 7.2),
        (24.7, 14.3),
        (24.7, 15.5),
        (26.1, 19.6),
        (26.1, 20.8),
        (26.3, 24.6),
        (26.3, 26.2),
        (27.0, 36.0),
        (27.0, 37.4),
        (28.1, 37.4),
    ] {
        unit(s, u, v, high(v) - if u > 19.0 { 0.9 } else { 0.0 });
    }
    for (u, v) in [
        (2.3, 49.0),
        (2.3, 50.4),
        (2.3, 51.6),
        (7.7, 56.8),
        (9.0, 56.8),
        (9.0, 58.0),
        (12.2, 51.9),
        (12.9, 55.0),
        (13.9, 55.0),
        (12.9, 57.2),
        (12.9, 58.4),
        (15.3, 56.5),
        (15.3, 57.9),
        (22.2, 56.6),
        (22.2, 57.8),
        (22.3, 61.9),
        (22.3, 63.2),
        (23.1, 54.8),
        (25.2, 54.8),
    ] {
        unit(s, u, v, 16.7 - 0.04 * (v - MIDDLE));
    }
}

fn unit(s: &mut Scene, u: f32, v: f32, y: f32) {
    SITE.cuboid(
        s,
        C(0x8f9491),
        [u - 0.4, u + 0.4],
        [y + 0.1, y + 0.85],
        [v - 0.4, v + 0.4],
    );
    let p = SITE.at(u, v);
    drum(s, C(0x33383a), [p.x, p.y], (y + 0.85, 0.32), (y + 0.88, 0.32), 10, 0.0);
}

/// Glass in a frame of white bars over the hall, which is seen from both sides.
fn skylight(s: &mut Scene) {
    let (ridge, low) = (14.5, 13.55);
    let middle = (EAVES[0] + EAVES[1]) / 2.0;
    let glass = C(0x5c6a70);
    let frame = C(0xa9aeab);
    for (side, &eave) in EAVES.iter().enumerate() {
        SITE.slope(
            s,
            [glass, C(0x3d4a58)],
            &[
                [middle, ridge, SKY[0]],
                [middle, ridge, SKY[1]],
                [eave, low, SKY[1]],
                [eave, low, SKY[0]],
            ],
        );
        SITE.slope(
            s,
            [glass, C(0x3d4a58)],
            &[[middle, ridge, SKY[0]], [eave, low, SKY[0]], [middle, low, SKY[2]]],
        );
        for i in 0..=21 {
            let v = SKY[0] + 0.03 + (SKY[1] - SKY[0] - 0.06) * i as f32 / 21.0;
            let (a, b) = (SITE.p3(middle, ridge, v), SITE.p3(eave, low, v));
            block(s, frame, (a + b) / 2.0, b - a, Vec3::new((b - a).length(), 0.14, 0.05));
        }
        // The curb, down to the roof boards inside.
        let u = if side == 0 {
            [eave - 0.12, eave - 0.01]
        } else {
            [eave + 0.01, eave + 0.12]
        };
        SITE.cuboid(s, WHITE, u, [ROOF + 0.05, low + 0.04], [SKY[2], SKY[1]]);
    }
    SITE.cuboid(
        s,
        frame,
        [middle - 0.06, middle + 0.06],
        [ridge - 0.03, ridge + 0.05],
        [SKY[0], SKY[1]],
    );
    poly(
        s,
        C(0x5c6a70),
        SITE.behind(SKY[1]),
        &[[-EAVES[1], low], [-EAVES[0], low], [-middle, ridge]],
        0.0,
    );
    SITE.cuboid(s, WHITE, EAVES, [ROOF + 0.05, low], [SKY[1], SKY[1] + 0.1]);
}

fn huts(s: &mut Scene) {
    for (u, y, v) in [
        ([6.0, 8.1], [12.0, 14.7], [23.8, 27.6]),
        ([23.7, 25.9], [11.8, 14.7], [23.8, 27.8]),
        ([19.55, 22.5], [11.8, 14.0], [31.2, 34.8]),
        ([1.0, 5.3], [16.0, 18.0], [56.5, 59.6]),
    ] {
        SITE.cuboid(s, RUST, u, y, v);
        SITE.cuboid(
            s,
            C(0x74504a),
            [u[0] - 0.08, u[1] + 0.08],
            [y[1], y[1] + 0.08],
            [v[0] - 0.08, v[1] + 0.08],
        );
    }
    // The brick house of the lift, by the wall on Poplar Street.
    SITE.cuboid(s, OLD_BRICK, [28.1, SOUTH - 0.31], [11.8, 15.0], [28.2, 34.2]);
    SITE.cuboid(s, C(0x4d4a48), [28.0, SOUTH - 0.29], [15.0, 15.12], [28.1, 34.3]);
    for v in [29.6, 32.2] {
        let p = SITE.at(30.2, v);
        lathe(
            s,
            C(0x5a4a42),
            [p.x, p.y],
            &[(15.1, 0.22), (15.5, 0.22), (15.55, 0.42), (15.7, 0.42), (15.85, 0.1)],
            10,
            0.0,
        );
    }
    // Ribbed metal over a frame, on the taller part.
    SITE.slope(
        s,
        [C(0x9aa09c); 2],
        &[
            [17.2, 17.9, 47.3],
            [27.5, 17.75, 47.3],
            [27.5, 18.05, 54.0],
            [17.2, 18.2, 54.0],
        ],
    );
    for (u, v) in [
        (17.4, 47.6),
        (27.3, 47.6),
        (17.4, 53.7),
        (27.3, 53.7),
        (22.3, 47.6),
        (22.3, 53.7),
    ] {
        SITE.cuboid(s, C(0x6c7270), [u - 0.06, u + 0.06], [16.0, 17.8], [v - 0.06, v + 0.06]);
    }
}
