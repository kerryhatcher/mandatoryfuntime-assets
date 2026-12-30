//! The front that joins the two houses: brick under a long low roof, blank boards above, and a gable at each end.

use super::*;

/// Before the two doors: the one in the west has a ramp, the one in the east steps.
pub const LANDINGS: [[f32; 4]; 2] = [[5.0, -2.2, 6.6, BRICKS], [11.8, -2.2, 13.4, BRICKS]];
const DOORS: [f32; 2] = [rooms::DOOR[0], 12.6];
/// The low walls of brick: a bed for plants along each end, and one beside each way in. `[u0, v0, u1, v1]` and the top.
const LOW: [([f32; 4], f32); 8] = [
    ([ENDS[0], -2.5, 4.4, -2.25], 28.6),
    ([ENDS[0], -2.25, ENDS[0] + 0.25, BRICKS], 28.6),
    ([4.4, -4.6, 4.7, BRICKS], 28.75),
    ([6.75, -2.4, 7.25, BRICKS], 28.75),
    ([11.1, -2.4, 11.6, BRICKS], 28.75),
    ([13.6, -4.6, 13.9, BRICKS], 28.75),
    ([13.9, -2.5, ENDS[1], -2.25], 28.6),
    ([ENDS[1] - 0.25, -2.25, ENDS[1], BRICKS], 28.6),
];
const BEDS: [[f32; 4]; 2] = [
    [ENDS[0] + 0.25, -2.25, 4.4, BRICKS],
    [13.9, -2.25, ENDS[1] - 0.25, BRICKS],
];
/// The long low roof: its edge and its head, from the wall outward and up.
const EDGE: [f32; 2] = [-1.5, 30.55];
const TOP: [f32; 2] = [-0.02, 32.3];
/// The thin pipe at its western end.
const PIPE: [f32; 2] = [ENDS[0] - 0.42, ENDS[0] - 0.34];

/// Black pots with tall grasses, at both sides of the garage.
const POTS: [[f32; 2]; 2] = [[7.05, -2.75], [11.2, -2.75]];
/// The frames for signs in the lawns: from, to, and the number.
const FRAMES: [([f32; 2], &str); 2] = [([1.9, 2.65], "971"), ([16.0, 16.75], "963")];

const SHRUBS: [(f32, f32, f32); 3] = [(-1.9, -2.4, 0.7), (18.8, -1.6, 1.0), (19.0, -3.2, 0.7)];

pub fn build(m: &mut Model) {
    for plan in LANDINGS {
        m.floor(SITE.plan(plan), FLOOR, 1.2, Mat::Concrete, Mat::Concrete);
    }
    let [west, east] = LANDINGS.map(|[a, v, b, _]| ((a + b) / 2.0, v, b - a));
    let foot = SITE.at(west.0, -4.5);
    m.ramp(
        foot,
        SITE.at(west.0, west.1),
        west.2,
        map::ground(foot),
        FLOOR,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    let foot = SITE.at(east.0, -3.2);
    let y = [map::ground(foot), FLOOR];
    steps(m, foot, SITE.at(east.0, east.1), east.2, y, Mat::Concrete);
    for u in [east.0 - 0.72, east.0 + 0.72] {
        handrail(m, SITE.at(u, -3.2), SITE.at(u, -1.9), y, Mat::Charcoal);
    }
}

/// Glass in a black frame, from the ground up, with a door in it.
fn glazed(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    slab(s, BLACK, f, [a, b], [FLOOR, 30.5], [0.0, 0.04]);
    let wide = (b - a - 0.08) / 3.0;
    for i in 0..3 {
        let u = a + 0.04 + wide * i as f32;
        slab(
            s,
            GLASS,
            f,
            [u + 0.05, u + wide - 0.05],
            [FLOOR + 0.12, 30.38],
            [0.0, 0.047],
        );
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let f = site.facing(BRICKS);
    let [a, b] = ENDS;
    let [way, half, high] = rooms::DOOR;
    brickwork(
        s,
        BRICK,
        f,
        [a, b],
        [FOOT, 30.75],
        0.2,
        &[Gap::new(way, half, [FLOOR - 0.03, FLOOR + high], 0.0)],
    );
    for (own, u) in [(site.left(a), [0.0, -BRICKS]), (site.right(b), [BRICKS, 0.0])] {
        slab(s, BRICK, own, u, [FOOT, 30.75], [-0.2, 0.0]);
    }
    let openings = [
        [0.8, 3.1],
        [DOORS[0] - 0.56, DOORS[0] + 0.56],
        [7.7, 10.8],
        [DOORS[1] - 0.56, DOORS[1] + 0.56],
        [14.9, 16.7],
    ];
    let mut from = a;
    for [c, d] in openings.into_iter().chain([[b, b]]) {
        let mut y = YARD + 0.1;
        while y < 30.6 {
            panel(s, JOINT, f, [from, c], [y - 0.006, y + 0.006], 0.004);
            y += 0.076;
        }
        from = d;
    }
    glazed(s, f, openings[0]);
    glazed(s, f, openings[4]);
    // The western door opens, so only its frame is drawn here.
    for u in [[way - 0.56, way - half], [way + half, way + 0.56]] {
        slab(s, BLACK, f, u, [FLOOR, 30.5], [0.0, 0.04]);
    }
    slab(s, BLACK, f, [way - half, way + half], [FLOOR + high, 30.5], [0.0, 0.04]);
    for u in [DOORS[1]] {
        slab(s, BLACK, f, [u - 0.56, u + 0.56], [FLOOR, 30.5], [0.0, 0.04]);
        slab(
            s,
            C(0x2b2c31),
            f,
            [u - 0.47, u + 0.47],
            [FLOOR + 0.01, FLOOR + 2.1],
            [0.0, 0.05],
        );
        for y in [[0.15, 0.85], [1.0, 1.6]] {
            for x in [u - 0.22, u + 0.22] {
                slab(
                    s,
                    C(0x36373d),
                    f,
                    [x - 0.17, x + 0.17],
                    [FLOOR + y[0], FLOOR + y[1]],
                    [0.0, 0.056],
                );
            }
        }
        for x in [u - 0.22, u + 0.22] {
            slab(
                s,
                C(0x9aa3a8),
                f,
                [x - 0.14, x + 0.14],
                [FLOOR + 1.75, FLOOR + 1.95],
                [0.0, 0.056],
            );
        }
        slab(
            s,
            C(0xb0a588),
            f,
            [u + 0.37, u + 0.42],
            [FLOOR + 0.98, FLOOR + 1.03],
            [0.0, 0.1],
        );
    }
    // The rolled door of the garage.
    let [c, d] = openings[2];
    slab(s, BLACK, f, [c, d], [YARD - 0.6, 30.5], [0.0, 0.03]);
    for i in 0..13 {
        let y = YARD + 0.08 + 0.195 * i as f32;
        slab(s, C(0x26272b), f, [c + 0.1, d - 0.1], [y, y + 0.17], [0.0, 0.05]);
    }
    for u in [0.3, 3.7, 14.3, 17.3] {
        slab(s, BLACK, f, [u - 0.09, u + 0.09], [29.72, 30.12], [0.0, 0.18]);
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [u - 0.05, u + 0.05],
            [29.8, 30.02],
            [0.18, 0.186],
        );
    }
    for (plan, top) in LOW {
        let [u0, v0, u1, v1] = plan;
        site.cuboid(s, BRICK, [u0, u1], [FOOT, top - 0.06], [v0, v1]);
        site.cuboid(
            s,
            C(0x565a64),
            [u0 - 0.02, u1 + 0.02],
            [top - 0.06, top],
            [v0 - 0.02, v1 + 0.02],
        );
    }
    for [u0, v0, u1, v1] in BEDS {
        site.level(s, C(0x5a4636), &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], 28.5, true);
        let count = ((u1 - u0) / 0.55) as usize;
        for i in 0..count {
            let p = site.at(u0 + (u1 - u0) * (i as f32 + 0.5) / count as f32, (v0 + v1) / 2.0);
            s.mat(if i % 3 == 0 { Mat::Plum } else { Mat::DarkLeaf })
                .tuft(glam::Vec3::new(p.x, 28.6, p.y), glam::Vec3::new(0.26, 0.2, 0.26));
        }
    }
    for ([a, b], number) in FRAMES {
        for u in [a, b] {
            site.cuboid(s, BLACK, [u - 0.02, u + 0.02], [YARD - 0.3, 29.9], [-3.42, -3.38]);
        }
        site.cuboid(s, BLACK, [a, b], [29.86, 29.9], [-3.42, -3.38]);
        let (own, middle) = (site.facing(-3.43), (a + b) / 2.0);
        slab(
            s,
            C(0xd9dadb),
            own,
            [middle - 0.14, middle + 0.14],
            [29.64, 29.84],
            [-0.02, 0.0],
        );
        s.letters(
            Mat::Charcoal,
            number,
            own.p(middle, 29.74, 0.006),
            own.right,
            own.out,
            0.012,
        );
        // The board of the business, with three bars in blue and grey.
        slab(
            s,
            C(0xb4b6b8),
            own,
            [middle - 0.29, middle + 0.29],
            [28.65, 29.58],
            [-0.02, 0.0],
        );
        for (i, paint) in [C(0x33507c), C(0x6f7884), C(0x3a4149)].into_iter().enumerate() {
            let u = middle - 0.15 + 0.15 * i as f32;
            slab(s, paint, own, [u - 0.05, u + 0.05], [28.98, 29.48], [0.0, 0.006]);
        }
        s.letters(
            Mat::Charcoal,
            "BEY",
            own.p(middle, 28.82, 0.006),
            own.right,
            own.out,
            0.022,
        );
    }
    for [u, v] in POTS {
        let p = site.at(u, v);
        let y = map::ground(p);
        lathe(
            s,
            BLACK,
            [p.x, p.y],
            &[(y - 0.1, 0.17), (y + 0.55, 0.27), (y + 0.6, 0.27), (y + 0.56, 0.0)],
            12,
            0.0,
        );
        s.mat(Mat::Gold)
            .tuft(glam::Vec3::new(p.x, y + 0.95, p.y), glam::Vec3::new(0.42, 0.45, 0.42));
    }
    upper(s);
    for (u, v, size) in SHRUBS {
        shrub(s, site.at(u, v), size, Mat::DarkLeaf);
    }
}

/// The long low roof, the blank boards over it, and the gables.
fn upper(s: &mut Scene) {
    let site = &*SITE;
    let [a, b] = ENDS;
    let ink = [BLACK, BLACK];
    let (low, high) = (EDGE[1], TOP[1]);
    let (out, wall) = (EDGE[0], TOP[0]);
    let (c, d) = (a - 0.5, b + 0.5);
    site.slope(
        s,
        ink,
        &[
            [c, low, out],
            [d, low, out],
            [d - 1.7, high, wall],
            [c + 1.7, high, wall],
        ],
    );
    site.slope(s, ink, &[[c, low, out], [c + 1.7, high, wall], [c, low, wall]]);
    site.slope(s, ink, &[[d, low, out], [d - 1.7, high, wall], [d, low, wall]]);
    site.cuboid(s, BLACK, [c, d], [low - 0.15, low - 0.055], [out, out + 0.08]);
    // The ribs of the metal, and the thin pipe at its western end.
    let count = ((d - c) / 0.42) as usize;
    for i in 1..count {
        let u = c + (d - c) * i as f32 / count as f32;
        // At the slanted ends a rib stops where that side meets it.
        let far = ((u - c).min(d - u) / 1.7).min(1.0);
        let at = |t: f32, over: f32| {
            let p = site.at(u, out + (wall - out) * t);
            glam::Vec3::new(p.x, low + (high - low) * t + over, p.y)
        };
        let half = site.0.u * 0.014;
        let half = glam::Vec3::new(half.x, 0.0, half.y);
        sheet3(
            s,
            C(0x3a3b40),
            &[
                at(0.0, 0.02) - half,
                at(0.0, 0.02) + half,
                at(far, 0.02) + half,
                at(far, 0.02) - half,
            ],
            at(0.0, 900.0),
        );
    }
    site.cuboid(s, BLACK, PIPE, [YARD - 0.6, low - 0.1], [out + 0.02, out + 0.1]);
    let f = site.facing(0.0);
    slab(s, GREY, f, [a, b], [30.75, EAVES], [-0.2, 0.0]);
    boards(s, f, [a, b], [31.0, EAVES - 0.2]);
    slab(
        s,
        BLACK,
        f,
        [a - 0.25, b + 0.25],
        [EAVES - 0.22, EAVES + 0.02],
        [0.0, 0.3],
    );
    for (i, (middle, half)) in [(1.2, 2.5), (15.0, 2.6)].into_iter().enumerate() {
        let ink = [SHINGLES[i], BLACK];
        let tip = 37.8;
        let f = site.facing(-0.02);
        prism(
            s,
            GREY,
            f,
            &[
                [middle - half, EAVES + 0.02],
                [middle + half, EAVES + 0.02],
                [middle, tip - 0.08],
            ],
            [-0.15, 0.0],
        );
        let mut y = EAVES + 0.2;
        while y < tip - 0.3 {
            let wide = half * (tip - 0.08 - y) / (tip - 0.08 - EAVES) - 0.02;
            panel(
                s,
                LINE,
                f,
                [middle - wide, middle + wide],
                [y - 0.012, y + 0.012],
                0.004,
            );
            y += 0.2;
        }
        slab(
            s,
            BLACK,
            f,
            [middle - 0.3, middle + 0.3],
            [EAVES + 0.75, EAVES + 1.4],
            [0.0, 0.04],
        );
        for way in [-1.0, 1.0] {
            let u = middle + way * (half + 0.12);
            let foot = EAVES + 0.03 - 0.12 * (tip - EAVES) / half;
            // It runs back into the roof of the house behind it.
            site.slope(
                s,
                ink,
                &[
                    [u, foot, -0.32],
                    [middle, tip, -0.32],
                    [middle, tip, 2.6],
                    [u, foot, 0.0],
                ],
            );
            bar(s, BLACK, f, [middle, tip - 0.13], [u, foot - 0.13], 0.22, [0.2, 0.3]);
        }
    }
}
