//! The black shop front on Second Street, the painted brick on Poplar Street, the roof, and the tables outside.

use super::*;

/// How far off a place is that a sheet is turned to.
const FAR: f32 = 900.0;

const CREAM: Ink = C(0xd6c9b2);
const SHADE: Ink = C(0xb9ab93);
const COPING: Ink = C(0x8d5a48);
const BLACK: Ink = C(0x1d1e21);
const COAL: Ink = C(0x2a2b2f);
const PINK: Ink = C(0xb2705c);
const GLASS: Ink = C(0x4c5963);
/// The dim brown of the windows on Second Street.
const SHUTTER: Ink = C(0x6b5a4e);
const RED: Ink = C(0x8e1f2a);
const ROOF: Ink = C(0xd3cfc4);
const TOP: f32 = 9.4;
/// The top of the front on Second Street, between its posts.
const PEAK: f32 = 9.7;
/// The way in to the stair, along Poplar Street, and its head.
const WAY: [f32; 2] = [17.92, 18.98];
const HEAD: f32 = ENTRY + 2.2;

pub fn door() -> Door {
    Door {
        id: "olivers_perch",
        label: "Rooftop Wren",
        hinge: SITE.p3(WAY[0] + 0.05, ENTRY, 0.1),
        along: SITE.0.u,
        into: -SITE.0.v,
        width: 0.96,
        height: 2.1,
        mat: Mat::Charcoal,
        panes: 1,
        open: false,
    }
}

/// The windows of Perch as holes in the wall on Poplar Street.
pub fn windows() -> [Gap; 4] {
    WINDOWS.map(|u| Gap::new(u, 0.5, [UP + 0.75, 7.6], 0.16))
}

/// The same in the wall at the east end, by how far in from the street.
pub fn ends() -> [Gap; 2] {
    ENDS.map(|v| Gap::new(v, 0.5, [UP + 0.75, 7.6], 0.16))
}

pub fn draw(s: &mut Scene) {
    poplar(s);
    second(s);
    sides(s);
    roof(s);
}

fn poplar(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let west = [1.9, 4.4, 6.9, 9.4].map(|u| Gap::new(u, 0.5, [UP + 0.75, 7.6], 0.16));
    let way = Gap::new(
        (WAY[0] + WAY[1]) / 2.0,
        (WAY[1] - WAY[0]) / 2.0,
        [ENTRY - 0.02, HEAD],
        0.0,
    );
    let holes: Vec<_> = west.into_iter().chain(windows()).chain([way]).collect();
    brickwork(s, CREAM, f, [0.0, WIDE], [FOOT, TOP], 0.3, &holes);
    for w in west {
        glazed(
            s,
            f,
            &w,
            0.12,
            Sash {
                frame: PINK,
                glass: GLASS,
                panes: [1, 1],
                blind: Some((C(0xb8bcbc), 0.4)),
            },
        );
        sill(s, CREAM, f, &w);
    }
    for w in windows() {
        glazed(
            s,
            f,
            &w,
            0.12,
            Sash {
                frame: PINK,
                glass: M(Mat::ClearGlass),
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, CREAM, f, &w);
    }
    // Lines of the brick under its paint.
    for i in 0..30 {
        let y = 0.7 + 0.29 * i as f32;
        if !(4.95..7.85).contains(&y) && !(i < 9 && y < 2.6) {
            slab(s, SHADE, f, [0.02, WIDE - 0.02], [y, y + 0.014], [0.0, 0.004]);
        }
    }
    slab(s, COPING, f, [0.0, WIDE + 0.03], [TOP, TOP + 0.09], [-0.34, 0.06]);
    // The canopy over the door to the stair, on two chains.
    let [a, b] = [WAY[0] - 1.45, WAY[1] + 0.2];
    slab(s, BLACK, f, [a, b], [2.35, 2.5], [0.0, 1.25]);
    for u in [a + 0.15, b - 0.15] {
        let line = [
            f.p(u, 3.6, 0.0),
            f.p(u + 0.03, 3.6, 0.0),
            f.p(u + 0.03, 2.5, 1.1),
            f.p(u, 2.5, 1.1),
        ];
        sheet3(s, COAL, &line, line[0] + (f.out + Vec3::Y) * FAR);
        sheet3(s, COAL, &line, line[0] - (f.out + Vec3::Y) * FAR);
    }

    s.letters(
        Mat::Gold,
        "ROOFTOP WREN",
        f.p((a + b) / 2.0, 2.425, 1.256),
        f.right,
        f.out,
        0.015,
    );
    // The red door near the east end, which stays shut.
    let (u, foot) = (23.75, -0.5);
    slab(s, RED, f, [u - 0.6, u + 0.6], [foot, foot + 2.95], [0.0, 0.05]);
    slab(
        s,
        C(0x5f131c),
        f,
        [u - 0.46, u + 0.46],
        [foot + 0.04, foot + 2.15],
        [0.05, 0.06],
    );
    slab(
        s,
        GLASS,
        f,
        [u - 0.32, u + 0.32],
        [foot + 0.75, foot + 2.0],
        [0.06, 0.07],
    );
    slab(
        s,
        GLASS,
        f,
        [u - 0.46, u + 0.46],
        [foot + 2.27, foot + 2.83],
        [0.05, 0.06],
    );
    slab(
        s,
        M(Mat::Gold),
        f,
        [u + 0.36, u + 0.4],
        [foot + 1.0, foot + 1.12],
        [0.06, 0.11],
    );
    // Pipes from the roof.
    for u in [WIDE - 0.2, 11.0] {
        slab(s, CREAM, f, [u - 0.05, u + 0.05], [3.9, 8.7], [0.0, 0.1]);
        slab(s, BLACK, f, [u - 0.05, u + 0.05], [0.4, 3.9], [0.0, 0.1]);
        slab(s, CREAM, f, [u - 0.16, u + 0.16], [8.7, 8.95], [0.0, 0.22]);
    }
    // The shop front comes round the corner under its awning.
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: BLACK,
        line: COAL,
        rim: BLACK,
        glass: GLASS,
    };
    shopfront(
        s,
        f,
        [0.12, 0.07],
        Levels {
            foot: 0.1,
            sill: 1.05,
            bar: 2.95,
            head: 3.6,
        },
        coat,
        &[
            (Bay::Glass, 1.7, 0.07),
            (Bay::Glass, 1.7, 0.07),
            (Bay::Glass, 1.7, 0.07),
        ],
    );
    slab(s, BLACK, f, [0.0, 5.3], [3.6, 5.0], [0.0, 0.08]);
    slab(s, BLACK, f, [0.0, 5.3], [FOOT, 0.1], [0.0, 0.05]);
    awning(s, f, [0.05, 5.35], 1.15);
}

fn second(s: &mut Scene) {
    let f = SITE.left(0.0);
    let windows = [1.35, 3.6, 5.95, 8.2].map(|v| Gap::new(-v, 0.48, [UP + 0.75, 7.65], 0.0));
    brickwork(s, CREAM, f, [-REAR, 0.0], [5.0, 8.35], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: SHUTTER,
                glass: GLASS,
                panes: [2, 1],
                blind: Some((C(0x9d8f80), 0.6)),
            },
        );
        slab(
            s,
            CREAM,
            f,
            [w.u - 0.6, w.u + 0.6],
            [w.foot - 0.14, w.foot],
            [0.0, 0.08],
        );
        slab(
            s,
            SHADE,
            f,
            [w.u - 0.56, w.u + 0.56],
            [w.spring, w.spring + 0.2],
            [0.0, 0.03],
        );
    }
    // The tall cornice of brick, painted red, that steps out as it goes up, between two posts with caps.
    for (y, d) in [
        ([8.35, 8.6], 0.05),
        ([8.6, 8.72], 0.12),
        ([8.72, 9.3], 0.08),
        ([9.3, 9.42], 0.16),
        ([9.42, 9.56], 0.24),
        ([9.56, 9.7], 0.32),
    ] {
        slab(s, COPING, f, [-REAR, 0.01], y, [-0.3, d]);
    }
    for i in 0..31 {
        let u = -REAR + 0.3 + 0.3 * i as f32;
        slab(s, COPING, f, [u - 0.07, u + 0.07], [9.16, 9.3], [0.08, 0.15]);
    }
    for v in [0.22, REAR - 0.22] {
        for (y, half, d) in [
            ([8.2, 9.85], 0.2, 0.3),
            ([9.85, 9.98], 0.28, 0.38),
            ([9.98, 10.2], 0.18, 0.28),
        ] {
            slab(s, COPING, f, [-v - half, -v + half], y, [-0.1, d]);
        }
    }
    slab(
        s,
        COPING,
        f,
        [-REAR / 2.0 - 0.16, -REAR / 2.0 + 0.16],
        [9.7, 9.95],
        [-0.2, 0.2],
    );
    slab(s, BLACK, f, [-REAR, 0.0], [3.75, 5.0], [-0.3, 0.09]);
    slab(s, BLACK, f, [-REAR, 0.0], [FOOT, 0.3], [-0.3, 0.05]);

    s.letters(
        Mat::Gold,
        "CORNER APRON BISTRO",
        f.p(-4.8, 4.5, 0.098),
        f.right,
        f.out,
        0.071,
    );
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: BLACK,
        line: COAL,
        rim: BLACK,
        glass: GLASS,
    };
    let y = Levels {
        foot: 0.3,
        sill: 1.05,
        bar: 2.95,
        head: 3.75,
    };
    let bays = [
        (Bay::Glass, 1.9, -0.1),
        (Bay::Glass, 1.9, -0.1),
        (Bay::Glass, 1.9, -0.1),
        (Bay::Pair, 1.9, -0.1),
        (Bay::Glass, 1.75, -0.1),
    ];
    shopfront(s, f, [0.1 - REAR, -0.1], y, coat, &bays);
    // The name again on the glass, under two rings.

    s.letters(
        Mat::Trim,
        "CORNER APRON BISTRO",
        f.p(-6.6, 1.55, -0.08),
        f.right,
        f.out,
        0.007,
    );
    for u in [-6.7, -6.5] {
        ring(s, M(Mat::Trim), f, [u, 2.0], 0.17, 0.19, [-0.085, -0.078]);
    }
    awning(s, f, [-REAR + 0.05, -0.05], 1.85);
    s.letters(Mat::Gold, "LUNCH", f.p(-8.0, 2.77, 1.858), f.right, f.out, 0.034);
}

/// The black awning with gold lines down it, from one place to another along a wall.
fn awning(s: &mut Scene, f: Face, [a, b]: [f32; 2], out: f32) {
    let (high, low, hem) = (3.85, 2.95, 2.6);
    let up = f.out + Vec3::Y;
    let strip = |s: &mut Scene, paint: Ink, [a, b]: [f32; 2], by: f32, toward: Vec3| {
        sheet3(
            s,
            paint,
            &[
                f.p(a, high + by, 0.1),
                f.p(b, high + by, 0.1),
                f.p(b, low + by, out),
                f.p(a, low + by, out),
            ],
            f.at + toward * FAR,
        );
    };
    strip(s, BLACK, [a, b], 0.0, up);
    strip(s, COAL, [a, b], -0.02, -up);
    let count = ((b - a) / 0.24) as usize;
    for i in 0..count {
        let u = a + 0.12 + 0.24 * i as f32;
        strip(s, C(0x9c8354), [u - 0.02, u + 0.02], 0.012, up);
    }
    slab(s, BLACK, f, [a, b], [hem, low], [out - 0.02, out]);
    for u in [a, b] {
        let end = [
            f.p(u, high, 0.1),
            f.p(u, hem, 0.1),
            f.p(u, hem, out - 0.02),
            f.p(u, low, out - 0.02),
        ];
        for way in [f.right, -f.right] {
            sheet3(s, BLACK, &end, end[0] + way * FAR);
        }
    }
}

/// The back and the east end.
fn sides(s: &mut Scene) {
    let f = SITE.right(WIDE);
    brickwork(s, CREAM, f, [0.0, REAR], [FOOT, TOP], 0.3, &ends());
    for w in ends() {
        glazed(
            s,
            f,
            &w,
            0.12,
            Sash {
                frame: BLACK,
                glass: M(Mat::ClearGlass),
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, CREAM, f, &w);
    }
    slab(s, COPING, f, [0.0, REAR], [TOP, TOP + 0.09], [-0.34, 0.06]);
    slab(s, CREAM, SITE.behind(REAR), [-WIDE, 0.0], [FOOT, TOP], [-0.3, 0.0]);
}

fn roof(s: &mut Scene) {
    let (a, b, ridge) = (0.3, WIDE - 0.3, 5.3);
    SITE.slope(
        s,
        [ROOF; 2],
        &[[a, 9.0, 0.3], [b, 9.0, 0.3], [b, 9.65, ridge], [a, 9.65, ridge]],
    );
    SITE.slope(
        s,
        [ROOF; 2],
        &[[a, 9.65, ridge], [b, 9.65, ridge], [b, 9.15, REAR], [a, 9.15, REAR]],
    );
    slab(
        s,
        SHADE,
        SITE.right(0.31),
        [0.31, REAR],
        [9.0, PEAK - 0.01],
        [-0.02, 0.0],
    );
    let [u0, v0, u1, v1] = PLANT;
    SITE.cuboid(s, C(0x9ba0a0), [u0, u1], [9.0, 11.7], [v0, v1]);
    SITE.cuboid(
        s,
        C(0xb1b5b4),
        [u0 - 0.08, u1 + 0.08],
        [11.7, 11.8],
        [v0 - 0.08, v1 + 0.08],
    );
    // The chimneys along Poplar Street, one with its pot, and what else stands on the roof.
    for (u, top) in [(3.3, 10.0), (12.9, 10.1), (21.3, 10.3)] {
        SITE.cuboid(s, CREAM, [u - 0.55, u + 0.55], [9.0, top], [0.36, 0.86]);
        SITE.cuboid(s, COPING, [u - 0.6, u + 0.6], [top, top + 0.08], [0.31, 0.91]);
    }
    let pot = SITE.at(21.3, 0.61);
    lathe(
        s,
        COPING,
        [pot.x, pot.y],
        &[(10.38, 0.17), (10.75, 0.13), (10.8, 0.19), (10.86, 0.19)],
        12,
        0.0,
    );
    for ([u, v], half, top) in [
        ([6.2, 3.6], [0.6, 0.45], 10.6),
        ([10.4, 3.5], [0.4, 0.4], 10.6),
        ([18.1, 7.4], [0.6, 0.7], 10.2),
    ] {
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - half[0], u + half[0]],
            [9.2, top],
            [v - half[1], v + half[1]],
        );
    }
}

/// The tables on the pavement of Second Street, under pale umbrellas.
pub fn terrace(m: &mut Model) {
    for [x, z] in [
        [34.6, 292.2],
        [31.9, 293.3],
        [33.6, 293.9],
        [34.2, 295.7],
        [34.0, 297.7],
    ] {
        let at = Vec2::new(x, z);
        let y = crate::map::ground(at);
        furniture::table(m, at, SITE.0.u, Vec2::new(0.75, 0.75), y, Mat::Pine, Mat::Charcoal);
        m.solid(Mat::Charcoal, outdoors::round(at, 0.025, 8), y + 0.75, y + 2.5);
        for (i, r) in [1.05, 0.72, 0.38].into_iter().enumerate() {
            m.show(
                Mat::PaleBlue,
                outdoors::round(at, r, 8),
                y + 2.2 + 0.11 * i as f32,
                y + 2.31 + 0.11 * i as f32,
            );
        }
    }
}
