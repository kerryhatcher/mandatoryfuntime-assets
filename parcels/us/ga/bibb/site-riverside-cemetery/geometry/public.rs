//! The Macon Public Mausoleum of 1918: a long house of white marble with a bay in its middle, and one hall through its whole length
//! with marble fronts on both sides. Whoever lies behind them is not named here.
//!
//! Places are `[u, v]` from the south-east corner of `HOUSE`: `u` along its front to the north, `v` in from the front.

use super::*;

pub static HOUSE: LazyLock<Site> = LazyLock::new(|| Site::new(-1592.56, -692.72, -91.4));

const LONG: f32 = 37.4;
const DEEP: f32 = 10.2;
/// The bay in the middle, and how far it stands out.
const BAY: [f32; 2] = [14.3, 23.1];
const PROUD: f32 = 0.5;
pub const FLOOR: f32 = 17.65;
/// The foot of the walls, the flat roof, and the top of the parapet at the wings and at the bay.
const FOOT: f32 = 15.6;
const ROOF: f32 = 22.0;
const TOP: [f32; 2] = [22.3, 22.75];
/// The hall: its two sides, where its ceiling starts and how far that rises.
const HALL: [f32; 2] = [3.6, 6.6];
const SPRING: f32 = 21.0;
const RISE: f32 = 0.5;
const THICK: f32 = 0.45;
const MIDDLE: f32 = (BAY[0] + BAY[1]) / 2.0;

const MARBLE: Ink = M(Mat::Trim);
const JOINT: Ink = C(0x9c9a92);
const WEATHERED: Ink = C(0x8f8d84);

const IRON: Ink = C(0x26282a);

const OUTSIDE: Side = Side {
    wall: MARBLE,
    trim: MARBLE,
    kind: Kind::Plain,
    floor: None,
};
const INSIDE: Side = Side {
    wall: C(0xd9d5c8),
    trim: C(0xe4e2da),
    kind: Kind::Plain,
    floor: Some(FLOOR),
};

pub fn runs() -> Vec<Run> {
    let bars = Leaf {
        id: "riverside_mausoleum",
        label: "Macon Public Mausoleum",
        mat: Mat::Metal,
        panes: 1,
        back: true,
        left: true,
        open: false,
    };
    let bay = |name: &'static str, id: &'static str| {
        let half = (BAY[1] - BAY[0]) / 2.0;
        vec![
            (half, 1.9, [0.0, 2.3], Fill::Pair(Leaf { id, ..bars }, name)),
            (half, 1.9, [2.38, 2.8], Fill::Glass(2)),
            (half - 2.0, 0.62, [0.75, 2.6], Fill::Glass(1)),
            (half + 2.0, 0.62, [0.75, 2.6], Fill::Glass(1)),
        ]
    };
    let end = || vec![(DEEP / 2.0 - THICK, 1.1, [0.8, 3.0], Fill::Glass(2))];
    let site = &*HOUSE;
    let faces = [OUTSIDE, INSIDE];
    let mut all = vec![
        wall(site, [0.0, 0.0], [BAY[0], 0.0], faces, THICK, [FOOT, TOP[0]], vec![]),
        wall(
            site,
            [BAY[0], -PROUD],
            [BAY[1], -PROUD],
            faces,
            THICK + PROUD,
            [FOOT, TOP[1]],
            bay("riverside_mausoleum_right", "riverside_mausoleum"),
        ),
        wall(site, [BAY[1], 0.0], [LONG, 0.0], faces, THICK, [FOOT, TOP[0]], vec![]),
        wall(site, [LONG, DEEP], [BAY[1], DEEP], faces, THICK, [FOOT, TOP[0]], vec![]),
        wall(
            site,
            [BAY[1], DEEP + PROUD],
            [BAY[0], DEEP + PROUD],
            faces,
            THICK + PROUD,
            [FOOT, TOP[1]],
            bay("riverside_mausoleum_rear_right", "riverside_mausoleum_rear"),
        ),
        wall(site, [BAY[0], DEEP], [0.0, DEEP], faces, THICK, [FOOT, TOP[0]], vec![]),
        wall(
            site,
            [LONG, THICK],
            [LONG, DEEP - THICK],
            faces,
            THICK,
            [FOOT, TOP[0]],
            end(),
        ),
        wall(
            site,
            [0.0, DEEP - THICK],
            [0.0, THICK],
            faces,
            THICK,
            [FOOT, TOP[0]],
            end(),
        ),
    ];
    // The two walls that part the middle room from the wings, each with a square opening.
    for u in [BAY[0], BAY[1] - 0.3] {
        all.push(wall(
            site,
            [u, THICK],
            [u, DEEP - THICK],
            [INSIDE; 2],
            0.3,
            [FLOOR - 0.04, SPRING + RISE + 0.1],
            vec![((DEEP - 2.0 * THICK) / 2.0, 1.7, [0.0, 2.6], Fill::Open)],
        ));
    }
    all
}

pub fn build(m: &mut Model) {
    let site = &*HOUSE;
    m.floor(
        site.plan([0.1, 0.1, LONG - 0.1, DEEP - 0.1]),
        FLOOR,
        0.4,
        Mat::Trim,
        Mat::Concrete,
    );
    for (v0, v1) in [(-PROUD - 0.01, 0.1), (DEEP - 0.1, DEEP + PROUD + 0.01)] {
        m.floor(
            site.plan([BAY[0] + 0.1, v0, BAY[1] - 0.1, v1]),
            FLOOR,
            0.4,
            Mat::Trim,
            Mat::Concrete,
        );
    }
    // The blocks behind the marble fronts.
    for [u0, u1] in WINGS {
        for [v0, v1] in [[THICK - 0.02, HALL[0]], [HALL[1], DEEP - THICK + 0.02]] {
            m.solid(Mat::Trim, site.plan([u0, v0, u1, v1]), FLOOR - 0.1, SPRING + 0.02);
        }
    }
    // The steps from the drive, a landing, and two steps of marble. At the back there are fewer.
    let foot = map::ground(site.at(MIDDLE, -6.1));
    outdoors::steps(
        m,
        site.at(MIDDLE, -5.9),
        site.at(MIDDLE, -2.75),
        2.6,
        [foot, LANDING],
        Mat::Concrete,
    );
    m.floor(
        site.plan([MIDDLE - 2.1, -2.75, MIDDLE + 2.1, -PROUD - 0.62]),
        LANDING,
        0.9,
        Mat::Concrete,
        Mat::Concrete,
    );
    outdoors::steps(
        m,
        site.at(MIDDLE, -PROUD - 0.64),
        site.at(MIDDLE, -PROUD),
        4.24,
        [LANDING, FLOOR],
        Mat::Trim,
    );
    let back = map::ground(site.at(MIDDLE, DEEP + 3.4));
    outdoors::steps(
        m,
        site.at(MIDDLE, DEEP + PROUD + 2.3),
        site.at(MIDDLE, DEEP + PROUD),
        2.6,
        [back, FLOOR],
        Mat::Concrete,
    );
    for side in [-1.0, 1.0] {
        let u = MIDDLE + side * 1.5;
        for i in 0..4 {
            let v = -5.9 + 0.8 * i as f32;
            let y = foot + (LANDING - foot) * (i as f32 + 1.0) / 4.0;
            m.solid(
                Mat::Concrete,
                site.plan([u - 0.18, v, u + 0.18, v + 0.8]),
                foot - 0.5,
                y + 0.14,
            );
        }
    }
}

const LANDING: f32 = 17.33;
/// Where the marble fronts are, in the south wing and in the north one.
const WINGS: [[f32; 2]; 2] = [[THICK - 0.02, BAY[0] + 0.02], [BAY[1] - 0.02, LONG - THICK + 0.02]];

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    vec![
        (HOUSE.plan([0.0, 0.0, LONG, DEEP]), FOOT, TOP[0]),
        (HOUSE.plan([BAY[0], -PROUD, BAY[1], DEEP + PROUD]), FOOT, TOP[1]),
    ]
}

pub fn draw(s: &mut Scene) {
    let site = &*HOUSE;
    site.level(
        s,
        C(0x75736d),
        &[
            [THICK, THICK],
            [LONG - THICK, THICK],
            [LONG - THICK, DEEP - THICK],
            [THICK, DEEP - THICK],
        ],
        ROOF,
        true,
    );
    // The front and the back are alike.
    for (f, flip) in [(site.facing(0.0), 1.0), (site.behind(DEEP), -1.0)] {
        let at = |a: f32, b: f32| if flip > 0.0 { [a, b] } else { [-b, -a] };
        for [a, b] in [[0.0, BAY[0]], [BAY[1], LONG]] {
            courses(s, f, at(a + 0.02, b - 0.02), TOP[0]);
            cornice(s, f, at(a - 0.2, b + 0.2), 0.0, TOP[0]);
            for u in [a + 0.45, b - 0.45] {
                pilaster(s, f, at(u - 0.38, u + 0.38), 0.0, TOP[0]);
            }
            for i in 1..5 {
                let u = a + (b - a) * i as f32 / 5.0;
                slab(
                    s,
                    C(0x3a3a38),
                    f,
                    at(u - 0.13, u + 0.13),
                    [21.25, 21.37],
                    [-0.01, 0.006],
                );
            }
        }
        courses(s, f.moved(0.0, 0.0, PROUD), at(BAY[0] + 0.02, BAY[1] - 0.02), TOP[1]);
        cornice(s, f, at(BAY[0] - 0.2, BAY[1] + 0.2), PROUD, TOP[1]);
        for u in [BAY[0] + 0.42, BAY[1] - 0.42] {
            pilaster(s, f, at(u - 0.4, u + 0.4), PROUD, TOP[1]);
        }
        for u in [MIDDLE - 2.75, MIDDLE - 1.3, MIDDLE + 1.3, MIDDLE + 2.75] {
            pilaster(s, f, at(u - 0.17, u + 0.17), PROUD, TOP[1]);
        }
        // The parapet steps up to a low point in the middle, and over the door is a blind arch with a keystone.
        let middle = MIDDLE * flip;
        prism(
            s,
            WEATHERED,
            f,
            &[
                [middle - 2.4, TOP[1] - 0.02],
                [middle + 2.4, TOP[1] - 0.02],
                [middle + 1.8, TOP[1] + 0.16],
                [middle, TOP[1] + 0.34],
                [middle - 1.8, TOP[1] + 0.16],
            ],
            [PROUD - 0.4, PROUD + 0.02],
        );
        let (sill, r) = (FLOOR + 2.86, 0.95);
        band(
            s,
            C(0xbdbab0),
            f,
            &circle(middle, sill, r - 0.12, 0.0, PI, 14),
            &circle(middle, sill, r + 0.02, 0.0, PI, 14),
            [PROUD, PROUD + 0.03],
        );
        slab(
            s,
            C(0xbdbab0),
            f,
            [middle - 0.12, middle + 0.12],
            [sill + r - 0.2, sill + r + 0.16],
            [PROUD - 0.01, PROUD + 0.07],
        );
        for u in [middle - 2.0, middle + 2.0] {
            slab(
                s,
                MARBLE,
                f,
                [u - 0.42, u + 0.42],
                [FLOOR + 0.62, FLOOR + 0.74],
                [PROUD - 0.01, PROUD + 0.07],
            );
        }
    }
    for (f, flip) in [(site.right(LONG), 1.0), (site.left(0.0), -1.0)] {
        let at = |a: f32, b: f32| if flip > 0.0 { [a, b] } else { [-b, -a] };
        courses(s, f, at(0.02, DEEP - 0.02), TOP[0]);
        cornice(s, f, at(-0.2, DEEP + 0.2), 0.0, TOP[0]);
        for v in [0.45, 3.5, DEEP - 3.5, DEEP - 0.45] {
            pilaster(s, f, at(v - 0.3, v + 0.3), 0.0, TOP[0]);
        }
        // The arch over the end window, its bars and the light above.
        let middle = DEEP / 2.0 * flip;
        disc(s, M(Mat::Glass), f, [middle, FLOOR + 3.0], 0.55, 0.012);
        band(
            s,
            C(0xbdbab0),
            f,
            &circle(middle, FLOOR + 3.0, 0.55, 0.0, PI, 12),
            &circle(middle, FLOOR + 3.0, 0.72, 0.0, PI, 12),
            [0.0, 0.035],
        );
        for i in 0..6 {
            let u = middle - 0.45 + 0.18 * i as f32;
            slab(
                s,
                IRON,
                f,
                [u - 0.012, u + 0.012],
                [
                    FLOOR + 0.82,
                    FLOOR + 2.98 + (0.3 - (u - middle).powi(2)).max(0.0).sqrt(),
                ],
                [0.014, 0.03],
            );
        }
    }
    // Pipes for the rain at the corners.
    for u in [0.98, LONG - 0.98] {
        site.cuboid(s, C(0x33302c), [u - 0.05, u + 0.05], [FOOT + 0.4, 21.3], [-0.12, -0.02]);
        site.cuboid(s, C(0x33302c), [u - 0.13, u + 0.13], [21.3, 21.55], [-0.2, -0.02]);
    }
    let foot = map::ground(site.at(MIDDLE, -6.1));
    for side in [-1.42, 1.42] {
        for (a, b) in [
            ([MIDDLE + side, foot + 0.9, -5.8], [MIDDLE + side, LANDING + 0.88, -2.8]),
            ([MIDDLE + side, foot + 0.5, -5.8], [MIDDLE + side, LANDING + 0.48, -2.8]),
        ] {
            beam(
                s,
                IRON,
                site.p3(a[0], a[1], a[2]),
                site.p3(b[0], b[1], b[2]),
                [0.04, 0.04],
            );
        }
        for (v, y) in [(-5.8, foot), (-4.3, (foot + LANDING) / 2.0), (-2.8, LANDING)] {
            site.cuboid(
                s,
                IRON,
                [MIDDLE + side - 0.02, MIDDLE + side + 0.02],
                [y, y + 0.9],
                [v - 0.02, v + 0.02],
            );
        }
    }
    let back = map::ground(site.at(MIDDLE, DEEP + 3.4));
    for u in [MIDDLE - 1.27, MIDDLE + 1.27] {
        let (a, b) = ([back, DEEP + PROUD + 2.25], [FLOOR, DEEP + PROUD + 0.08]);
        beam(
            s,
            IRON,
            site.p3(u, a[0] + 0.88, a[1]),
            site.p3(u, b[0] + 0.88, b[1]),
            [0.04, 0.04],
        );
        for [y, v] in [a, b] {
            site.cuboid(s, IRON, [u - 0.02, u + 0.02], [y - 0.1, y + 0.88], [v - 0.02, v + 0.02]);
        }
    }
    // The landing has rails at its sides too.
    for side in [-1.0, 1.0] {
        let u = |d: f32| MIDDLE + side * d;
        for line in [
            [[u(1.42), -2.72], [u(2.02), -2.72]],
            [[u(2.02), -2.72], [u(2.02), -PROUD - 0.04]],
        ] {
            let [a, b] = line.map(|[u, v]| site.p3(u, LANDING, v));
            for y in [0.48, 0.88] {
                beam(s, IRON, a + Vec3::Y * y, b + Vec3::Y * y, [0.04, 0.04]);
            }
        }
        for v in [-2.72, -1.6] {
            site.cuboid(
                s,
                IRON,
                [u(2.02) - 0.02, u(2.02) + 0.02],
                [LANDING - 0.05, LANDING + 0.88],
                [v - 0.02, v + 0.02],
            );
        }
    }

    for (u, v, half, leaf) in SHRUBS {
        graves::bush(s, site.at(u, v), half, leaf);
    }
}

/// The joints between the blocks of a wall.
fn courses(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32) {
    let low = 16.2;
    let count = ((top - 0.9 - low) / 0.46) as usize;
    for i in 0..=count {
        let y = low + 0.46 * i as f32;
        // Not across the openings of the bay and the ends.
        if (b - a) > 13.0 {
            slab(s, JOINT, f, [a, b], [y - 0.006, y + 0.006], [-0.01, 0.004]);
            let every = 1.22;
            for k in 0..((b - a) / every) as usize {
                let u = a + every * (k as f32 + if i % 2 == 0 { 0.5 } else { 1.0 });
                if u < b && i < count {
                    slab(
                        s,
                        JOINT,
                        f,
                        [u - 0.005, u + 0.005],
                        [y + 0.006, y + 0.454],
                        [-0.01, 0.0035],
                    );
                }
            }
        }
    }
    slab(s, MARBLE, f, [a - 0.02, b + 0.02], [FOOT, 16.62], [-0.02, 0.06]);
}

fn cornice(s: &mut Scene, f: Face, [a, b]: [f32; 2], out: f32, top: f32) {
    for (y, d) in [
        ([top - 0.86, top - 0.74], 0.05),
        ([top - 0.5, top - 0.4], 0.12),
        ([top - 0.4, top - 0.28], 0.24),
    ] {
        slab(s, MARBLE, f, [a + 0.2 - d, b - 0.2 + d], y, [out - 0.02, out + d]);
    }
    slab(
        s,
        WEATHERED,
        f,
        [a + 0.17, b - 0.17],
        [top - 0.04, top + 0.04],
        [out - THICK + 0.03, out + 0.03],
    );
}

fn pilaster(s: &mut Scene, f: Face, [a, b]: [f32; 2], out: f32, top: f32) {
    slab(s, C(0xd3d1c8), f, [a, b], [16.6, top - 0.86], [out - 0.02, out + 0.05]);
    slab(
        s,
        C(0xd3d1c8),
        f,
        [a - 0.05, b + 0.05],
        [top - 1.08, top - 0.87],
        [out - 0.02, out + 0.08],
    );
    slab(
        s,
        C(0xd3d1c8),
        f,
        [a - 0.05, b + 0.05],
        [16.6, 16.8],
        [out - 0.02, out + 0.08],
    );
}

/// What grows by the walls, on both sides of the steps.
#[rustfmt::skip]
const SHRUBS: [(f32, f32, [f32; 2], Mat); 16] = [
    (13.4, -1.7, [0.95, 1.7], Mat::DarkLeaf), (24.1, -1.7, [0.95, 1.7], Mat::DarkLeaf), (12.0, -1.6, [0.7, 0.55], Mat::DarkLeaf), (25.4, -1.6, [0.7, 0.55], Mat::DarkLeaf),
    (15.2, -1.9, [0.7, 0.6], Mat::RedLeaf), (16.2, -3.2, [0.75, 0.6], Mat::RedLeaf), (15.6, -4.4, [0.7, 0.5], Mat::RedLeaf), (14.4, -3.4, [0.7, 0.5], Mat::RedLeaf),
    (22.2, -1.9, [0.7, 0.6], Mat::RedLeaf), (21.2, -3.2, [0.75, 0.6], Mat::RedLeaf), (21.8, -4.4, [0.7, 0.5], Mat::RedLeaf), (23.0, -3.4, [0.7, 0.5], Mat::RedLeaf),
    (9.6, 11.6, [0.9, 1.2], Mat::DarkLeaf), (11.2, 11.5, [0.9, 1.2], Mat::DarkLeaf), (25.6, 11.6, [0.9, 1.2], Mat::DarkLeaf), (27.2, 11.5, [0.9, 1.0], Mat::DarkLeaf),
];
