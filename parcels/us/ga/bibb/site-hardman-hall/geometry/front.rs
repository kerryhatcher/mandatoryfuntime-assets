//! The walls, cornices and roofs.

use super::*;

const LEAD: Ink = C(0xe9e4d6);
const ROOF: Ink = C(0x8b8d8e);
/// The underside of the great band of stone that the columns carry.
const LINTEL: f32 = 48.5;
/// The foot of the columns.
const PLINTH: f32 = 41.6;

/// A band all round a part, standing `out` from its walls.
fn belt(s: &mut Scene, paint: Ink, [x0, z0, x1, z1]: [f32; 4], out: f32, y: [f32; 2]) {
    cube(s, paint, [x0 - out, x1 + out], y, [z0 - out, z1 + out]);
}

/// The outline of an opening with a round head.
fn round_head(u: f32, half: f32, foot: f32, spring: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, spring, half, 7))
        .chain([[u + half, foot]])
        .collect()
}

/// A window with a round head, cut by `bars` mullions, with a moulding and a keystone.
fn arched(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], bars: usize) {
    let spring = top - half;
    band(
        s,
        PALE,
        f,
        &round_head(u, half, foot, spring),
        &round_head(u, half + 0.24, foot, spring),
        [0.0, 0.12],
    );
    poly(s, M(Mat::Glass), f, &round_head(u, half, foot, spring), 0.06);
    for i in 1..=bars {
        let x = (i as f32 / (bars + 1) as f32 * 2.0 - 1.0) * half;
        let head = spring + (half * half - x * x).max(0.0).sqrt();
        slab(
            s,
            LEAD,
            f,
            [u + x - 0.04, u + x + 0.04],
            [foot, head - 0.02],
            [0.06, 0.1],
        );
    }
    let mut v = foot + 0.55;
    while v < top - 0.25 {
        let wide = if v < spring {
            half
        } else {
            (half * half - (v - spring).powi(2)).sqrt()
        };
        slab(s, LEAD, f, [u - wide, u + wide], [v - 0.015, v + 0.015], [0.06, 0.085]);
        v += 0.55;
    }
    slab(
        s,
        PALE,
        f,
        [u - half - 0.35, u + half + 0.35],
        [foot - 0.18, foot],
        [0.0, 0.2],
    );
    prism(
        s,
        PALE,
        f,
        &[
            [u - 0.12, top - 0.02],
            [u + 0.12, top - 0.02],
            [u + 0.2, top + 0.42],
            [u - 0.2, top + 0.42],
        ],
        [0.0, 0.2],
    );
}

/// A square-headed window of `bars` mullions.
fn square(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], bars: usize) {
    slab(
        s,
        PALE,
        f,
        [u - half - 0.15, u + half + 0.15],
        [foot, top + 0.15],
        [0.0, 0.09],
    );
    panel(s, M(Mat::Glass), f, [u - half, u + half], [foot + 0.04, top], 0.1);
    for i in 1..=bars {
        let x = (i as f32 / (bars + 1) as f32 * 2.0 - 1.0) * half;
        slab(
            s,
            LEAD,
            f,
            [u + x - 0.04, u + x + 0.04],
            [foot + 0.04, top],
            [0.1, 0.13],
        );
    }
    let middle = (foot + top) / 2.0;
    slab(
        s,
        LEAD,
        f,
        [u - half, u + half],
        [middle - 0.03, middle + 0.03],
        [0.1, 0.125],
    );
    slab(
        s,
        PALE,
        f,
        [u - half - 0.25, u + half + 0.25],
        [foot - 0.16, foot],
        [0.0, 0.18],
    );
}

/// A low gable of stone on a ledge, with its foot at `v`.
fn pediment(s: &mut Scene, f: Face, u: f32, half: f32, v: f32, rise: f32) {
    slab(s, PALE, f, [u - half, u + half], [v, v + 0.14], [0.0, 0.42]);
    prism(
        s,
        STONE,
        f,
        &[[u - half + 0.08, v + 0.14], [u + half - 0.08, v + 0.14], [u, v + rise]],
        [0.0, 0.2],
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            PALE,
            f,
            [u + side * half, v + 0.19],
            [u, v + rise + 0.08],
            0.14,
            [0.0, 0.42],
        );
    }
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = MAIN;
    let north = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
    let south = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z);
    let west = Face::new(Vec3::new(WING[0], 0.0, (WING[1] + WING[3]) / 2.0), Vec3::NEG_X);
    let wing_north = Face::new(Vec3::new((WING[0] + WING[2]) / 2.0, 0.0, WING[1]), Vec3::NEG_Z);
    let wing_south = Face::new(Vec3::new((WING[0] + WING[2]) / 2.0, 0.0, WING[3]), Vec3::Z);

    // The stone lies in broad courses with deep joints between them.
    for part in [MAIN, WING] {
        belt(s, STONE, part, 0.12, [FOOT, 40.6]);
        belt(s, PALE, part, 0.17, [40.6, 40.75]);
        for i in 0..13 {
            let v = 40.81 + i as f32 * 0.6;
            belt(s, STONE, part, 0.045, [v, v + 0.53]);
        }
        cornice(s, part);
    }
    belt(s, PALE, LOW, 0.12, [LOW_TOP - 0.35, LOW_TOP + 0.05]);
    ends_of_front(s);
    for f in [north, south] {
        for u in [-3.4, 3.4] {
            // The low part behind covers the lower window at the west of the south end.
            pair(s, f, u);
        }
    }
    for u in [-5.4, 0.0, 5.4] {
        pair(s, west, u);
    }
    for u in [-4.4, 0.0] {
        arched(s, wing_south, u, 1.15, [44.6 + 0.35, 47.6], 2);
    }
    for u in [-4.4, 0.0, 4.4] {
        arched(s, wing_north, u, 1.15, [44.95, 47.6], 2);
    }
    let low = Face::new(Vec3::new((LOW[0] + LOW[2]) / 2.0, 0.0, LOW[3]), Vec3::Z);
    for u in [-1.9, 1.9] {
        square(s, low, u, 0.6, [41.2, 43.2], 1);
    }
    let door = Face::new(Vec3::new(LOW[0], 0.0, 1688.6), Vec3::NEG_X);
    let g = map::ground(Vec2::new(LOW[0] - 0.6, 1688.6));
    slab(s, PALE, door, [-0.65, 0.65], [g - 0.2, g + 2.4], [0.0, 0.06]);
    slab(s, C(0x2b2624), door, [-0.5, 0.5], [g + 0.02, g + 2.25], [0.06, 0.1]);
    bay(s);
    roofs(s);
    shelter(s);
}

/// An arched window over a square one that has a pediment.
fn pair(s: &mut Scene, f: Face, u: f32) {
    arched(s, f, u, 1.15, [44.95, 47.6], 2);
    square(s, f, u, 1.1, [41.1, 43.2], 2);
    pediment(s, f, u, 1.65, 43.5, 0.8);
}

fn ends_of_front(s: &mut Scene) {
    let middle = (BAY[1] + BAY[3]) / 2.0;
    let f = Face::new(Vec3::new(MAIN[2], 0.0, middle), Vec3::X);
    for z in [(MAIN[1] + BAY[1]) / 2.0, (MAIN[3] + BAY[3]) / 2.0] {
        pair(s, f, (z - middle) * f.right.z);
    }
}

/// The band under the parapet: a moulding, blocks, and a ledge that stands far out.
fn cornice(s: &mut Scene, part: [f32; 4]) {
    belt(s, PALE, part, 0.08, [48.7, 48.85]);
    belt(s, PALE, part, 0.16, [49.55, 49.75]);
    belt(s, PALE, part, 0.62, [49.98, 50.2]);
    belt(s, PALE, part, 0.7, [50.2, 50.34]);
    belt(s, PALE, part, 0.06, [PARAPET, PARAPET + 0.1]);
    let [x0, z0, x1, z1] = part;
    let sides = [
        (Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z), x1 - x0),
        (Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z), x1 - x0),
        (Face::new(Vec3::new(x0, 0.0, (z0 + z1) / 2.0), Vec3::NEG_X), z1 - z0),
        (Face::new(Vec3::new(x1, 0.0, (z0 + z1) / 2.0), Vec3::X), z1 - z0),
    ];
    for (f, long) in sides {
        let count = (long / 0.72).round() as usize;
        for i in 0..=count {
            let u = (i as f32 / count as f32 - 0.5) * (long - 0.2);
            slab(s, PALE, f, [u - 0.13, u + 0.13], [49.75, 49.98], [0.0, 0.52]);
        }
    }
}

/// The middle of the front.
fn bay(s: &mut Scene) {
    let middle = (BAY[1] + BAY[3]) / 2.0;
    let half = (BAY[3] - BAY[1]) / 2.0;
    let f = Face::new(Vec3::new(BAY[2], 0.0, middle), Vec3::X);
    // The band that the columns carry, the cornice, and the block over it.
    slab(s, STONE, f, [-half, half], [LINTEL + 0.05, 49.6], [0.0, 0.85]);
    slab(
        s,
        PALE,
        f,
        [-half - 0.05, half + 0.05],
        [LINTEL, LINTEL + 0.12],
        [0.0, 0.92],
    );
    s.letters(
        Mat::Charcoal,
        "THE HARDMAN LIBRARY",
        f.p(0.0, 49.32, 0.855),
        f.right,
        f.out,
        0.05,
    );
    slab(s, PALE, f, [-half - 0.1, half + 0.1], [49.6, 49.76], [-1.9, 1.0]);
    slab(s, PALE, f, [-half - 0.55, half + 0.55], [49.985, 50.21], [-1.9, 1.45]);
    slab(s, PALE, f, [-half - 0.63, half + 0.63], [50.21, 50.35], [-1.9, 1.53]);
    slab(s, STONE, f, [-half, half], [49.76, 50.9], [-1.9, 0.85]);
    for i in 0..=17 {
        let u = (i as f32 / 17.0 - 0.5) * (half * 2.0 - 0.2);
        slab(s, PALE, f, [u - 0.13, u + 0.13], [49.76, 49.985], [0.85, 1.35]);
    }
    slab(
        s,
        STONE,
        f,
        [-half + 0.25, half - 0.25],
        [50.9, ATTIC - 0.2],
        [-5.0, 0.5],
    );
    slab(
        s,
        PALE,
        f,
        [-half + 0.1, half - 0.1],
        [ATTIC - 0.2, ATTIC],
        [-5.1, 0.65],
    );

    // Two round columns with a square pier outside each, on blocks of stone, and flat piers at the ends.
    for side in [-1.0, 1.0] {
        let inner = if side < 0.0 { [-3.95, -1.55] } else { [1.55, 3.95] };
        slab(s, STONE, f, inner, [FOOT, PLINTH - 0.15], [0.0, 0.95]);
        slab(
            s,
            PALE,
            f,
            [inner[0] - 0.05, inner[1] + 0.05],
            [PLINTH - 0.15, PLINTH],
            [0.0, 1.0],
        );
        let p = f.p(side * 2.1, 0.0, 0.45);
        let at = [p.x, p.z];
        lathe(
            s,
            STONE,
            at,
            &[
                (PLINTH, 0.5),
                (PLINTH + 0.12, 0.5),
                (PLINTH + 0.13, 0.45),
                (PLINTH + 0.3, 0.45),
                (PLINTH + 0.34, 0.38),
                (LINTEL - 0.75, 0.33),
            ],
            16,
            0.0,
        );
        capital(s, at, 0.34);
        let u = side * 3.3;
        slab(
            s,
            STONE,
            f,
            [u - 0.42, u + 0.42],
            [PLINTH + 0.3, LINTEL - 0.75],
            [0.0, 0.8],
        );
        slab(s, STONE, f, [u - 0.5, u + 0.5], [PLINTH, PLINTH + 0.3], [0.0, 0.88]);
        leaves(s, f, u, 0.42, 0.8);
        let u = side * (half - 0.45);
        slab(s, STONE, f, [u - 0.42, u + 0.42], [40.75, LINTEL - 0.75], [0.0, 0.3]);
        leaves(s, f, u, 0.42, 0.3);
        // Three windows one over another between the piers.
        let u = side * 4.62;
        arched(s, f, u, 0.42, [45.1, 47.9], 1);
        square(s, f, u, 0.42, [42.9, 44.1], 1);
        square(s, f, u, 0.42, [41.0, 41.9], 1);
    }
    slab(s, PALE, f, [-half, half], [40.6, 40.75], [0.0, 0.1]);
    arched(s, f, 0.0, 1.0, [45.1, 47.5], 2);
    door(s, f.moved(0.0, grounds::SILL, 0.0));
}

/// The leafy head of a round column.
fn capital(s: &mut Scene, at: [f32; 2], r: f32) {
    let y = LINTEL - 0.75;
    lathe(
        s,
        PALE,
        at,
        &[
            (y, r + 0.04),
            (y + 0.07, r + 0.04),
            (y + 0.08, r),
            (y + 0.3, r + 0.1),
            (y + 0.31, r + 0.02),
            (y + 0.6, r + 0.16),
        ],
        12,
        0.0,
    );
    cube(
        s,
        PALE,
        [at[0] - 0.48, at[0] + 0.48],
        [y + 0.6, LINTEL],
        [at[1] - 0.48, at[1] + 0.48],
    );
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let p = Vec3::new(at[0] + a.cos() * (r + 0.1), y + 0.42, at[1] + a.sin() * (r + 0.1));
        ink(s, PALE, |batch| batch.tuft(p, Vec3::new(0.1, 0.16, 0.1)));
    }
}

/// The leafy head of a square pier.
fn leaves(s: &mut Scene, f: Face, u: f32, half: f32, out: f32) {
    let y = LINTEL - 0.75;
    slab(
        s,
        PALE,
        f,
        [u - half - 0.03, u + half + 0.03],
        [y, y + 0.6],
        [0.0, out + 0.03],
    );
    slab(
        s,
        PALE,
        f,
        [u - half - 0.12, u + half + 0.12],
        [y + 0.6, LINTEL],
        [0.0, out + 0.12],
    );
    for i in 0..4 {
        let x = u + (i as f32 / 3.0 - 0.5) * half * 1.8;
        prism(
            s,
            SHADE,
            f,
            &[
                [x - 0.1, y + 0.08],
                [x + 0.1, y + 0.08],
                [x + 0.07, y + 0.38],
                [x, y + 0.48],
                [x - 0.07, y + 0.38],
            ],
            [out + 0.03, out + 0.08],
        );
    }
}

/// The black doors, the stone round them, and the sign and small gable over them.
fn door(s: &mut Scene, f: Face) {
    let black = C(0x1d1a1c);
    slab(s, PALE, f, [-1.25, 1.25], [0.0, 3.75], [0.0, 0.12]);
    slab(s, black, f, [-0.92, 0.92], [0.0, 2.95], [0.12, 0.15]);
    for side in [-1.0, 1.0] {
        let u = side * 0.46;
        let curve = round_head(u, 0.28, 1.15, 1.85);
        poly(s, M(Mat::LitWindow), f, &curve, 0.16);
        slab(s, black, f, [u - 0.02, u + 0.02], [1.15, 2.1], [0.16, 0.175]);
        bar(s, C(0x39343a), f, [u - 0.3, 0.2], [u + 0.3, 0.85], 0.06, [0.15, 0.175]);
        bar(s, C(0x39343a), f, [u - 0.3, 0.85], [u + 0.3, 0.2], 0.06, [0.15, 0.17]);
        slab(
            s,
            M(Mat::Steel),
            f,
            [side * 0.1 - 0.025, side * 0.1 + 0.025],
            [0.95, 1.3],
            [0.15, 0.22],
        );
        panel(s, M(Mat::Glass), f, [u - 0.38, u + 0.38], [2.42, 2.85], 0.16);
        slab(
            s,
            PALE,
            f,
            [side * 1.15 - 0.16, side * 1.15 + 0.16],
            [3.05, 3.75],
            [0.12, 0.36],
        );
    }
    slab(s, C(0x39343a), f, [-0.92, 0.92], [2.28, 2.34], [0.15, 0.19]);
    s.letters(Mat::Charcoal, "FINE ARTS", f.p(0.0, 3.53, 0.126), f.right, f.out, 0.034);
    pediment(s, f, 0.0, 1.6, 3.75, 0.75);
}

fn roofs(s: &mut Scene) {
    let ridge = 54.1;
    let above = Vec3::new(-1232.0, 200.0, 1676.8);
    // The flat roof inside each parapet, and the slopes that start on it.
    let flat = PARAPET + 0.105;
    for [x0, z0, x1, z1] in [MAIN, WING] {
        cube(s, ROOF, [x0 + 0.4, x1 - 0.4], [PARAPET, flat], [z0 + 0.4, z1 - 0.4]);
    }
    cube(
        s,
        ROOF,
        [LOW[0] + 0.2, LOW[2]],
        [LOW_TOP - 0.1, LOW_TOP + 0.06],
        [LOW[1], LOW[3] - 0.2],
    );
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let ([x0, z0, x1, z1], x) = ([-1235.4, 1663.0, -1223.6, 1690.4], -1229.5);
    let (n, so) = (z0 + 6.0, z1 - 6.0);
    sheet3(s, ROOF, &[at(x0, flat, z0), at(x1, flat, z0), at(x, ridge, n)], above);
    sheet3(s, ROOF, &[at(x0, flat, z1), at(x1, flat, z1), at(x, ridge, so)], above);
    for edge in [x0, x1] {
        sheet3(
            s,
            ROOF,
            &[
                at(edge, flat, z0),
                at(edge, flat, z1),
                at(x, ridge, so),
                at(x, ridge, n),
            ],
            above,
        );
    }
    let (x0, z0, z1, z, tip) = (-1243.7, 1669.4, 1684.0, 1676.7, -1236.8);
    sheet3(s, ROOF, &[at(x0, flat, z0), at(x0, flat, z1), at(tip, ridge, z)], above);
    for edge in [z0, z1] {
        sheet3(
            s,
            ROOF,
            &[
                at(x0, flat, edge),
                at(-1235.4, flat, edge),
                at(x, ridge, z),
                at(tip, ridge, z),
            ],
            above,
        );
    }
    for ([x, z], top) in [
        ([-1246.6, 1672.1], 51.9),
        ([-1246.6, 1680.3], 51.9),
        ([-1236.0, 1680.4], 53.4),
        ([-1231.0, 1687.4], 53.2),
    ] {
        lathe(
            s,
            M(Mat::Steel),
            [x, z],
            &[(flat, 0.16), (top, 0.16), (top, 0.3), (top + 0.15, 0.3)],
            10,
            0.0,
        );
    }
}

/// The shelter on the north-west: metal slats on posts, over a paved yard.
fn shelter(s: &mut Scene) {
    let [x0, z0, x1, z1] = grounds::SHELTER;
    for p in grounds::posts() {
        let y = map::ground(p);
        cube(
            s,
            M(Mat::Metal),
            [p.x - 0.07, p.x + 0.07],
            [y - 0.2, 44.0],
            [p.y - 0.07, p.y + 0.07],
        );
    }
    for z in [z0 + 0.1, z1 - 0.3] {
        cube(
            s,
            M(Mat::Metal),
            [x0 - 0.3, x1 + 0.3],
            [43.8, 44.0],
            [z - 0.06, z + 0.06],
        );
    }
    let count = ((z1 - z0) / 0.4) as usize;
    for i in 0..count {
        let z = z0 + 0.2 + i as f32 * 0.4;
        cube(
            s,
            C(0xb9b5a8),
            [x0 - 0.2, x1 + 0.2],
            [44.0, 44.08],
            [z - 0.15, z + 0.15],
        );
    }
}
