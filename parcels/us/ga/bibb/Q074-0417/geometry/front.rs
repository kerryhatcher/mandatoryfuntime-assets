//! The front on Second Street with its doors, the other walls, and the roof.

use super::*;

const TAN: Ink = C(0x9a876d);
const JOINT: Ink = C(0x877560);
const WHITE: Ink = C(0xcfcabd);
const MARBLE: Ink = C(0xc4c4c2);
const BLACK: Ink = C(0x1c1d20);
const GLASS: Ink = C(0x45525c);
const ROOF: Ink = C(0xcfcbc0);
/// The marble piers.
const PIERS: [[f32; 2]; 3] = [[0.0, 0.5], [7.1, 7.75], [WIDE - 0.55, WIDE]];
/// The sill and the head of the shop windows, and how far they stand back.
const SILL: f32 = 1.25;
const HEAD: f32 = 3.75;
const SET: f32 = 0.12;
const LINTEL: f32 = FLOOR + 2.24;

pub fn doors() -> [Door; 2] {
    let leaf = |id, side: f32| Door {
        id,
        label: "Ocmulgee",
        hinge: SITE.p3(MEET - side * (LEAF + 0.005), FLOOR, DEEP),
        along: SITE.0.u * side,
        into: SITE.0.v,
        width: LEAF,
        height: 2.2,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    };
    [leaf("ocmulgee_north", 1.0), leaf("ocmulgee_south", -1.0)]
}

/// Steel troughs with green plants, on the pavement.
pub fn troughs(m: &mut Model) {
    for [a, b] in [[2.9, 4.7], [12.4, 13.7]] {
        firm(m, Mat::Steel, [a, -0.72, b, -0.18], [0.3, 1.12]);
        for i in 0..((b - a) / 0.2) as usize {
            let u = a + 0.05 + 0.2 * i as f32;
            show(
                m,
                [Mat::Ivy, Mat::Green, Mat::DarkLeaf][i % 3],
                [u, -0.66 + 0.05 * (i % 2) as f32, u + 0.17, -0.24],
                [1.12, 1.24 + 0.05 * (i % 3) as f32],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let groups = [2.55, 9.7].map(|u| [0.0, 1.32, 2.64, 3.96].map(|d| u - 0.35 + d));
    let windows = groups.map(|g| g.map(|u| Gap::new(u, 0.5, [5.35, 8.0], 0.0)));
    let all: Vec<_> = windows.iter().flatten().copied().collect();
    brickwork(s, TAN, f, [0.0, WIDE], [4.35, TOP - 0.5], 0.3, &all);
    for w in &all {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: BLACK,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
    }
    // White stone round each group: a sill, a head with its ends turned down, and the piers between the windows.
    for g in groups {
        let (a, b) = (g[0] - 0.5, g[3] + 0.5);
        slab(s, WHITE, f, [a - 0.12, b + 0.12], [5.2, 5.36], [-0.12, 0.08]);
        slab(s, WHITE, f, [a - 0.22, b + 0.22], [8.0, 8.24], [0.0, 0.05]);
        for u in [[a - 0.22, a], [b, b + 0.22]] {
            slab(s, WHITE, f, u, [7.6, 8.0], [0.0, 0.05]);
        }
        for pair in g.windows(2) {
            slab(s, WHITE, f, [pair[0] + 0.52, pair[1] - 0.52], [5.36, 7.99], [0.0, 0.03]);
        }
    }
    // The white band, and the top that steps up in the middle and at the ends.
    for (y, d) in [
        ([9.75, 9.9], 0.1),
        ([9.9, 10.15], 0.05),
        ([10.15, 10.32], 0.2),
        ([10.32, 10.42], 0.28),
    ] {
        slab(s, WHITE, f, [0.0, WIDE], y, [0.0, d]);
    }
    let middle = WIDE / 2.0;
    let steps = [
        ([0.0, 0.7], TOP + 0.1),
        ([0.7, middle - 2.6], TOP - 0.45),
        ([middle - 2.6, middle - 1.3], TOP - 0.15),
        ([middle - 1.3, middle + 1.3], TOP + 0.15),
        ([middle + 1.3, middle + 2.6], TOP - 0.15),
        ([middle + 2.6, WIDE - 0.7], TOP - 0.45),
        ([WIDE - 0.7, WIDE], TOP + 0.1),
    ];
    for ([a, b], top) in steps {
        slab(s, TAN, f, [a, b], [TOP - 0.5, top], [-0.3, 0.0]);
        slab(s, WHITE, f, [a - 0.02, b + 0.02], [top, top + 0.08], [-0.34, 0.05]);
    }
    // The joint between the halves, and a few lines of the brick.
    slab(s, JOINT, f, [middle - 0.015, middle + 0.015], [4.6, 9.7], [0.0, 0.006]);
    for i in 0..18 {
        let y = 4.5 + 0.3 * i as f32;
        if !(5.1..8.3).contains(&y) {
            slab(s, JOINT, f, [0.03, WIDE - 0.03], [y, y + 0.014], [0.0, 0.004]);
        }
    }
    shop_front(s, f);
    rest(s);
    hanging_sign(s, f);
    // White pipes at both ends.
    for u in [0.1, WIDE - 0.1] {
        slab(s, WHITE, f, [u - 0.05, u + 0.05], [4.4, 9.7], [0.0, 0.1]);
    }
}

/// Glass in a black frame, from `a` to `b` as seen from outside, in so many panes.
fn window(s: &mut Scene, a: [f32; 2], b: [f32; 2], [low, high]: [f32; 2], panes: usize) {
    let (f, half) = SITE.between(a, b);
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [0.03 - half, half - 0.03],
        [low + 0.05, high - 0.05],
        [-0.01, 0.01],
    );
    for y in [[low, low + 0.07], [high - 0.07, high]] {
        slab(s, BLACK, f, [-half, half], y, [-0.05, 0.05]);
    }
    for i in 0..=panes {
        let u = (-half + 0.045) + (2.0 * half - 0.09) * i as f32 / panes as f32;
        slab(
            s,
            BLACK,
            f,
            [u - 0.045, u + 0.045],
            [low + 0.07, high - 0.07],
            [-0.045, 0.045],
        );
    }
}

fn shop_front(s: &mut Scene, f: Face) {
    // Piers of white marble in courses.
    for u in PIERS {
        for (i, y) in [[FOOT, 1.0], [1.0, 1.6], [1.6, 2.2], [2.2, 2.8], [2.8, 3.4], [3.4, 4.0]]
            .into_iter()
            .enumerate()
        {
            slab(
                s,
                if i % 2 == 0 { MARBLE } else { C(0xbdbec0) },
                f,
                u,
                [y[0], y[1] - 0.008],
                [-0.3, 0.05],
            );
        }
        slab(s, MARBLE, f, [u[0] - 0.02, u[1] + 0.02], [4.0, 4.16], [-0.3, 0.09]);
    }
    // White walls under the windows and a white board over them.
    let (north, south) = ([PIERS[0][1], PIERS[1][0]], [WAY[1], PIERS[2][0]]);
    for u in [north, south] {
        slab(s, WHITE, f, u, [FOOT, SILL], [-0.3, 0.0]);
    }
    for u in [north, [WAY[0], PIERS[2][0]]] {
        slab(s, WHITE, f, u, [HEAD, 4.3], [-0.3, 0.02]);
    }
    slab(s, WHITE, f, [0.0, WIDE], [4.16, 4.35], [-0.3, 0.08]);
    window(s, [north[0], SET], [north[1], SET], [SILL, HEAD], 4);
    window(s, [WAY[1] - 0.05, SET], [south[1], SET], [SILL, HEAD], 2);
    // The way in: a wall to the north, glass to the south, and a light over the doors with the number.
    SITE.cuboid(s, WHITE, [WAY[0] - 0.18, WAY[0]], [FOOT, HEAD], [0.31, DEEP + 0.06]);
    SITE.cuboid(
        s,
        WHITE,
        [WAY[1] - 0.05, WAY[1] + 0.05],
        [FLOOR - 0.1, SILL],
        [0.31, DEEP - 0.06],
    );
    window(s, [WAY[1], DEEP - 0.06], [WAY[1], SET + 0.06], [SILL, HEAD], 1);
    window(s, [WAY[0], DEEP], [MEET + LEAF + 0.08, DEEP], [LINTEL - 0.02, HEAD], 1);
    window(s, [MEET + LEAF + 0.08, DEEP], [WAY[1] + 0.05, DEEP], [FLOOR, HEAD], 1);
    for u in [[WAY[0], MEET - LEAF - 0.01], [MEET + LEAF + 0.01, MEET + LEAF + 0.08]] {
        SITE.cuboid(s, BLACK, u, [FLOOR, LINTEL - 0.02], [DEEP - 0.05, DEEP + 0.05]);
    }
    let way = SITE.facing(DEEP);
    s.letters(Mat::Charcoal, "484", way.p(MEET, 3.36, 0.03), way.right, way.out, 0.034);
    // The ceiling of the way in, which is a box to those inside.
    SITE.cuboid(
        s,
        WHITE,
        [WAY[0] - 0.18, WAY[1] + 0.06],
        [HEAD, CEILING - 0.05],
        [0.31, DEEP + 0.07],
    );
    SITE.slope(
        s,
        [C(0x8b6f5c); 2],
        &[
            [WAY[0], FLOOR + 0.012, 0.0],
            [WAY[1] - 0.05, FLOOR + 0.012, 0.0],
            [WAY[1] - 0.05, FLOOR + 0.012, DEEP - 0.05],
            [WAY[0], FLOOR + 0.012, DEEP - 0.05],
        ],
    );
    // The name.
    s.letters(Mat::Charcoal, NAME, f.p(3.9, 4.0, 0.03), f.right, f.out, 0.04);
}

/// The round wooden sign that hangs from a bracket over the middle pier: an arrowhead with a tree over a river.
fn hanging_sign(s: &mut Scene, f: Face) {
    let u = 7.42;
    slab(s, BLACK, f, [u - 0.045, u + 0.045], [5.0, 5.09], [0.0, 1.6]);
    slab(s, BLACK, f, [u - 0.18, u + 0.18], [4.8, 5.16], [0.0, 0.03]);
    for d in [0.55, 1.25] {
        slab(s, BLACK, f, [u - 0.01, u + 0.01], [4.62, 5.0], [d - 0.01, d + 0.01]);
    }
    for (own, way) in [(SITE.left(u - 0.05), 1.0), (SITE.right(u + 0.05), -1.0)] {
        let g = own.moved(way * 0.9, 4.18, 0.0);
        disc(s, C(0xb07a45), g, [0.0, 0.0], 0.56, 0.0);
        ring(s, BLACK, g, [0.0, 0.0], 0.52, 0.58, [-0.05, 0.012]);
        ring(s, BLACK, g, [0.0, 0.0], 0.36, 0.38, [0.0, 0.01]);
        emblem(s, BLACK, C(0xb07a45), g.moved(0.0, 0.0, 0.004), 0.3);
        slab(s, BLACK, g, [-0.36, 0.36], [-0.41, -0.29], [0.0, 0.014]);
        s.letters(Mat::Butter, NAME, g.p(0.0, -0.35, 0.02), g.right, g.out, 0.011);
    }
}

/// An arrowhead with a tree and a river in it, so far from its middle to its point.
pub fn emblem(s: &mut Scene, ink: Ink, field: Ink, f: Face, r: f32) {
    let at = |[x, y]: [f32; 2]| [x * r, y * r];
    poly(
        s,
        ink,
        f,
        &[
            [0.0, 1.0],
            [-0.42, 0.25],
            [-0.62, -0.45],
            [-0.36, -0.8],
            [0.36, -0.8],
            [0.62, -0.45],
            [0.42, 0.25],
        ]
        .map(at),
        0.004,
    );
    for (y, half) in [(0.12, 0.2), (-0.06, 0.26), (-0.26, 0.32)] {
        poly(
            s,
            field,
            f,
            &[[0.05 - half, y], [0.05 + half, y], [0.05, y + 0.36]].map(at),
            0.008,
        );
    }
    poly(
        s,
        field,
        f,
        &[
            [-0.5, -0.36],
            [0.1, -0.44],
            [0.5, -0.36],
            [0.44, -0.5],
            [0.0, -0.6],
            [-0.46, -0.52],
        ]
        .map(at),
        0.008,
    );
}

fn rest(s: &mut Scene) {
    let windows = [-12.4, -9.1, -5.8, -2.5].map(|u| Gap::new(u, 0.5, [5.6, 7.6], 0.0));
    ROW.draw(
        s,
        &SITE,
        &Paints {
            brick: C(0x8a5a45),
            cap: WHITE,
            roof: ROOF,
            frame: BLACK,
            glass: GLASS,
        },
        TOP - 0.45,
        &windows,
    );
    // The roof rises to the front wall.
    SITE.slope(
        s,
        [ROOF; 2],
        &[
            [0.3, 11.3, 0.32],
            [WIDE - 0.3, 11.3, 0.32],
            [WIDE - 0.3, ROW.at(2.9), 2.9],
            [0.3, ROW.at(2.9), 2.9],
        ],
    );
    // The wall on the side of number 496 stands higher.
    slab(
        s,
        C(0x8a5a45),
        SITE.right(WIDE + 0.001),
        [0.32, REAR - 0.31],
        [9.6, 11.15],
        [-0.3, 0.0],
    );
    slab(
        s,
        WHITE,
        SITE.right(WIDE),
        [0.32, REAR - 0.31],
        [11.15, 11.22],
        [-0.33, 0.03],
    );
    // Machines and vents.
    for ([u, v], half, top) in [
        ([1.95, 19.0], [0.55, 0.9], 12.35),
        ([10.0, 19.9], [0.35, 0.7], 11.6),
        ([10.4, 24.2], [0.5, 0.5], 11.9),
        ([7.6, 24.2], [0.45, 0.45], 11.6),
        ([12.9, 22.8], [0.4, 0.5], 11.4),
        ([13.4, 24.3], [0.4, 0.5], 11.4),
    ] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - half[0], u + half[0]],
            [y - 0.05, top],
            [v - half[1], v + half[1]],
        );
    }
    for [u, v] in [[3.4, 9.1], [3.4, 20.6], [11.0, 9.1], [11.0, 20.6]] {
        let (p, y) = (SITE.at(u, v), ROW.at(v));
        lathe(
            s,
            C(0x74797b),
            [p.x, p.y],
            &[(y - 0.05, 0.14), (y + 0.4, 0.14), (y + 0.42, 0.24), (y + 0.55, 0.05)],
            10,
            0.0,
        );
    }
}
