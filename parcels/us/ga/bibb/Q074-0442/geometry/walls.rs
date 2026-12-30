//! The walls outside with their windows, plaster on their inner sides, the cornice, the turret and the roof.

use super::*;

pub const BRICK: Ink = C(0x8f4334);
const DARK: Ink = C(0x6f3328);
const LOW: Ink = C(0x96675a);
pub const STONE: Ink = C(0x8f887a);
const PLASTER: Ink = C(0xbdb6a6);
const IRON: Ink = C(0x5f6764);
const RUST: Ink = C(0x8a7f70);
const ROOF: Ink = C(0x4b4d4e);
const TOP: f32 = 22.3;
/// The windows of the upper floors: foot and top on the second, and on the third with the rise of their arches.
const LOWER: [f32; 2] = [12.9, 15.4];
const UPPER: ([f32; 2], f32) = ([17.17, 19.65], 0.2);
const HALF: f32 = 0.533;
/// The groups of windows, by the middle of each: from the corner along First Street, and from the east along Poplar Street.
const FIRST_ST: [&[f32]; 7] = [
    &[2.515],
    &[6.405],
    &[8.84, 10.265],
    &[14.705, 16.13],
    &[19.835, 21.26],
    &[24.405, 25.83],
    &[28.535, 29.955],
];
const POPLAR_ST: [&[f32]; 3] = [&[2.285, 3.705], &[7.415, 8.84], &[12.535, 13.96]];
/// On the second floor a white door to a balcony that is gone stands in the place of one window.
const BALCONY: f32 = 8.84;

fn pair(u: f32) -> [Gap; 2] {
    [Gap::new(u, HALF, LOWER, 0.0), Gap::new(u, HALF, UPPER.0, UPPER.1)]
}

/// The openings of the wall on First Street, by `v`: windows first, then doors and the shop front.
fn west() -> Vec<Gap> {
    let ways = [
        Gap::new(21.37, 0.93, [FIRST - 0.1, 10.55], 0.0),
        Gap::new(27.0, 3.4, [FIRST - 0.1, 11.2], 0.0),
    ];
    FIRST_ST
        .iter()
        .flat_map(|g| g.iter())
        .flat_map(|&u| pair(u))
        .chain(ways)
        .collect()
}

/// Those of the wall on Poplar Street, by `u`: windows first, then the two shop fronts and the cut corner.
fn north() -> Vec<Gap> {
    let ways = [
        Gap::new(4.18, 3.23, [EASTERN - 0.5, 11.2], 0.0),
        Gap::new(10.95, 1.9, [7.55, 11.2], 0.0),
        Gap::new((CUT[0][0] + WIDE) / 2.0, (WIDE - CUT[0][0]) / 2.0, [FOOT, 11.38], 0.0),
    ];
    POPLAR_ST
        .iter()
        .flat_map(|g| g.iter())
        .flat_map(|&u| pair(u))
        .chain(ways)
        .collect()
}

/// Those of the wall on the yard, by `v`.
fn east() -> Vec<Gap> {
    let upper = [1.64, 2.9, 8.915, 10.23, 12.525, 13.8, 28.18, 29.4].map(|v| Gap::new(v, 0.5, [17.1, 19.5], 0.0));
    let rest = [(29.08, LOWER), (30.485, LOWER), (28.4, [7.75, 10.1])].map(|(v, y)| Gap::new(v, 0.485, y, 0.0));
    upper.into_iter().chain(rest).collect()
}

/// Those of the three walls of the light well, by the distance from the middle of each.
fn well(side: usize) -> Vec<Gap> {
    let levels = [[7.6, 9.7], [12.5, 14.7], [17.1, 19.3]];
    let places: [&[f32]; 3] = match side {
        0 => [&[-0.95, -0.1], &[-1.15, -0.05, 1.05], &[-1.15, -0.05, 1.05]],
        1 => [&[0.0]; 3],
        _ => [&[1.0]; 3],
    };
    let half = if side == 1 { 0.42 } else { 0.36 };
    levels
        .into_iter()
        .zip(places)
        .flat_map(|(y, us)| us.iter().map(move |&u| Gap::new(u, half, y, 0.0)))
        .collect()
}

/// The faces of the light well, from inside it, and half their lengths.
fn sides() -> [(Face, f32); 3] {
    [0, 1, 2].map(|i| SITE.between(WELL[i + 1], WELL[i]))
}

/// The openings that lie in this part of a wall.
fn among(gaps: &[Gap], [a, b]: [f32; 2], [low, high]: [f32; 2]) -> Vec<Gap> {
    gaps.iter()
        .filter(|g| g.u + g.half > a && g.u - g.half < b && g.foot < high && g.top() > low)
        .copied()
        .collect()
}

fn mirrored(gaps: &[Gap]) -> Vec<Gap> {
    gaps.iter().map(|g| Gap { u: -g.u, ..*g }).collect()
}

pub fn draw(s: &mut Scene) {
    let (street, first) = (SITE.facing(0.0), SITE.right(WIDE));
    let (north, west, east) = (north(), west(), east());
    // Below the second floor the brick is paler, where paint was taken off.
    brickwork(s, BRICK, street, [0.0, WIDE], [FOOT, TOP], THICK, &north);
    brickwork(
        s,
        BRICK,
        first,
        [CUT[1][1], REAR],
        [12.75, TOP],
        THICK,
        &among(&west, [CUT[1][1], REAR], [12.75, TOP]),
    );
    brickwork(
        s,
        LOW,
        first,
        [CUT[1][1], REAR],
        [FOOT, 12.75],
        THICK,
        &among(&west, [CUT[1][1], REAR], [FOOT, 12.75]),
    );
    brickwork(
        s,
        BRICK,
        first,
        [THICK, CUT[1][1]],
        [11.38, TOP],
        THICK,
        &among(&west, [THICK, CUT[1][1]], [11.38, TOP]),
    );
    let yard = SITE.left(0.0);
    let holes = mirrored(&east);
    for (a, b, top) in [
        (THICK, 6.7, 23.1),
        (6.7, 13.1, 22.7),
        (13.1, WELL[0][1], 22.25),
        (WELL[3][1], REAR, 22.25),
    ] {
        brickwork(s, LOW, yard, [-b, -a], [FOOT, top], THICK, &holes);
        slab(s, RUST, yard, [-b, -a], [top, top + 0.06], [-THICK - 0.03, 0.04]);
    }
    brickwork(
        s,
        LOW,
        SITE.behind(REAR),
        [THICK - WIDE, -THICK],
        [FOOT, 22.9],
        THICK,
        &[],
    );
    slab(
        s,
        RUST,
        SITE.behind(REAR),
        [-WIDE, 0.0],
        [22.9, 22.96],
        [-THICK - 0.03, 0.04],
    );
    let how = |blind| Sash {
        frame: C(0x3a3f42),
        glass: M(Mat::ClearGlass),
        panes: [1, 1],
        blind,
    };
    for (i, (f, half)) in sides().into_iter().enumerate() {
        let holes = well(i);
        brickwork(s, LOW, f, [-half, half], [FOOT, 22.25], THICK, &holes);
        slab(s, RUST, f, [-half, half], [22.25, 22.31], [-THICK, 0.04]);
        for w in &holes {
            glazed(s, f, w, 0.16, how(None));
            sill(s, STONE, f, w);
        }
        // Shut doors to steps that are gone.
        for u in match i {
            0 => &[1.2][..],
            2 => &[-0.9][..],
            _ => &[],
        } {
            slab(
                s,
                C(0x8f8c84),
                f,
                [u - 0.45, u + 0.45],
                [FIRST, FIRST + 2.1],
                [0.0, 0.02],
            );
        }
    }
    for w in &holes {
        glazed(s, yard, w, 0.16, how(None));
        sill(s, STONE, yard, w);
    }
    // Some windows are papered or boarded behind the glass.
    for (f, groups) in [(first, &FIRST_ST[..]), (street, &POPLAR_ST[..])] {
        for (i, group) in groups.iter().enumerate() {
            for (j, &u) in group.iter().enumerate() {
                let [low, high] = pair(u);
                let paper = C([0xa8a294, 0x9aa0a0, 0xb3aa92][(i + j) % 3]);
                if f.out == street.out && u == BALCONY {
                    balcony_door(s, f, &low);
                } else {
                    glazed(s, f, &low, 0.16, how(((i + 2 * j) % 3 == 0).then_some((paper, 0.5))));
                }
                glazed(s, f, &high, 0.16, how(((2 * i + j) % 5 == 3).then_some((paper, 0.5))));
            }
            surround(s, f, group);
        }
    }
    plaster(s, &north, &west, &holes);
    base(s, street, first);
    crown(s, street, first);
    turret(s);
    roof(s);
}

fn balcony_door(s: &mut Scene, f: Face, w: &Gap) {
    let white = C(0xc2bfb5);
    slab(
        s,
        white,
        f,
        [w.u - w.half, w.u + w.half],
        [w.foot, w.top()],
        [-0.14, -0.08],
    );
    for u in [w.u - 0.24, w.u + 0.24] {
        for y in [[13.05, 13.5], [13.65, 14.5], [14.7, 15.2]] {
            slab(s, C(0xa7a499), f, [u - 0.17, u + 0.17], y, [-0.08, -0.07]);
        }
    }
}

/// Round a group of windows on both floors: raised brick, stone sills and a lattice of brick between them.
fn surround(s: &mut Scene, f: Face, group: &[f32]) {
    let (a, b) = (group[0] - HALF, group[group.len() - 1] + HALF);
    for u in [[a - 0.36, a - 0.26], [b + 0.26, b + 0.36]] {
        slab(s, DARK, f, u, [LOWER[0], 20.05], [0.0, 0.06]);
    }
    slab(s, DARK, f, [a - 0.36, b + 0.36], [20.05, 20.15], [0.0, 0.06]);
    for &u in group {
        let o = Gap::new(u, HALF, UPPER.0, UPPER.1);
        hood(s, DARK, f, &o, 0.24, 0.0, 0.04);
    }
    for (y, out) in [([17.03, 17.17], 0.08), ([15.4, 15.52], 0.05), ([12.76, 12.9], 0.09)] {
        slab(s, STONE, f, [a - 0.1, b + 0.1], y, [0.0, out]);
    }
    slab(s, DARK, f, [a, b], [15.52, 17.03], [0.0, 0.012]);
    let count = ((b - a) / 0.17).round() as usize;
    let step = (b - a) / count as f32;
    for i in 0..count {
        for j in 0..9 {
            if (i + j) % 2 == 0 {
                let (u, y) = (a + step * i as f32, 15.56 + 0.16 * j as f32);
                slab(s, BRICK, f, [u + 0.01, u + step - 0.01], [y, y + 0.14], [0.006, 0.05]);
            }
        }
    }
}

/// The inner sides of all outer walls.
fn plaster(s: &mut Scene, north: &[Gap], west: &[Gap], yard: &[Gap]) {
    let out = THICK + 0.015;
    let thin = 0.014;
    let mut skin = |f: Face, u: [f32; 2], y: [f32; 2], holes: &[Gap]| brickwork(s, PLASTER, f, u, y, thin, holes);
    skin(
        SITE.behind(out),
        [-WIDE + THICK, -THICK],
        [EASTERN - 0.05, CEILING],
        &mirrored(north),
    );
    skin(
        SITE.left(WIDE - out),
        [-REAR + THICK, -CUT[1][1]],
        [FIRST - 0.02, CEILING],
        &mirrored(&among(west, [CUT[1][1], REAR], [FIRST, CEILING])),
    );
    skin(
        SITE.left(WIDE - out),
        [-CUT[1][1], -THICK],
        [11.38, CEILING],
        &mirrored(&among(west, [0.0, CUT[1][1]], [11.38, CEILING])),
    );
    let east = mirrored(yard);
    skin(
        SITE.right(out),
        [THICK, WELL[0][1] + 0.15],
        [EASTERN - 0.02, CEILING],
        &east,
    );
    skin(
        SITE.right(out),
        [WELL[3][1] - 0.15, REAR - THICK],
        [FIRST - 0.02, CEILING],
        &east,
    );
    skin(
        SITE.facing(REAR - out),
        [THICK, WIDE - THICK],
        [FIRST - 0.02, CEILING],
        &[],
    );
    for (i, (f, half)) in sides().into_iter().enumerate() {
        let inner = Face::new(f.p(0.0, 0.0, -out), -f.out);
        let longer = if i == 1 { 0.13 } else { 0.0 };
        skin(
            inner,
            [-half - longer, half + longer],
            [EASTERN - 0.02, CEILING],
            &mirrored(&well(i)),
        );
    }
}

/// The iron band over the shops, the stone at the foot, a row of teeth under the windows, and windows bricked up.
fn base(s: &mut Scene, street: Face, first: Face) {
    let blue = C(0x5c6b76);
    for (f, u) in [(street, [0.0, WIDE + 0.16]), (first, [-0.16, 6.1])] {
        slab(s, blue, f, u, [11.4, 11.72], [0.0, 0.1]);
        slab(s, C(0x718190), f, u, [11.72, 11.85], [0.0, 0.2]);
    }
    for (f, long) in [(street, WIDE), (first, REAR)] {
        let count = (long / 0.34) as usize;
        for i in 0..count {
            let u = 0.17 + 0.34 * i as f32;
            slab(s, DARK, f, [u - 0.08, u + 0.08], [12.6, 12.72], [0.0, 0.04]);
        }
    }
    for (f, u) in [
        (street, [0.0, 0.95]),
        (street, [7.4, 9.05]),
        (street, [12.85, 14.46]),
        (first, [1.89, 3.2]),
        (first, [5.6, 16.45]),
        (first, [17.9, 20.4]),
        (first, [22.35, 23.5]),
        (first, [30.5, REAR]),
    ] {
        slab(s, STONE, f, u, [FOOT, 7.62], [0.0, 0.05]);
        slab(s, C(0x9c9586), f, u, [7.62, 7.72], [0.0, 0.09]);
        for y in [6.75, 7.05, 7.35] {
            slab(s, C(0x6f695e), f, u, [y, y + 0.02], [0.05, 0.054]);
        }
    }
    // On First Street one is painted white and two are bare brick.
    slab(s, C(0xb9b3a6), first, [3.2, 5.6], [FOOT, 10.85], [0.0, 0.03]);
    for (u, y) in [([10.2, 11.6], [7.85, 8.95]), ([18.3, 20.1], [7.72, 10.4])] {
        slab(s, C(0x865a4d), first, u, y, [0.0, 0.012]);
        slab(
            s,
            STONE,
            first,
            [u[0] - 0.08, u[1] + 0.08],
            [y[1], y[1] + 0.12],
            [0.0, 0.04],
        );
    }
    // White steel doors under a white board.
    let white = C(0xbcb8ad);
    slab(s, white, first, [16.45, 17.9], [9.3, 10.2], [0.0, 0.03]);
    slab(s, white, first, [16.5, 17.85], [6.7, 9.3], [0.0, 0.05]);
    slab(s, C(0x6d6b65), first, [17.165, 17.185], [6.75, 9.25], [0.05, 0.054]);
    for u in [17.08, 17.27] {
        slab(s, C(0x77787a), first, [u - 0.02, u + 0.02], [7.75, 8.0], [0.05, 0.1]);
    }
}

/// The iron cornice with a bracket every metre and a fan between two, and the board with the name.
fn crown(s: &mut Scene, street: Face, first: Face) {
    for (f, from, to, count) in [(street, 0.0, WIDE - 0.4, 15), (first, 0.4, REAR, 28)] {
        slab(s, IRON, f, [from, to], [TOP, 22.95], [-THICK, 0.06]);
        slab(
            s,
            RUST,
            f,
            [from, to + if from == 0.0 { 1.0 } else { 0.0 }],
            [22.95, 23.12],
            [-0.4, 0.6],
        );
        let step = (to - from) / count as f32;
        for i in 0..count {
            let u = from + step * i as f32;
            slab(s, IRON, f, [u + 0.02, u + 0.16], [22.35, 22.95], [0.06, 0.3]);
            slab(s, IRON, f, [u + 0.02, u + 0.16], [22.7, 22.95], [0.3, 0.52]);
            let fan = circle(u + 0.09 + step / 2.0, 22.42, 0.26, 0.0, std::f32::consts::PI, 8);
            poly(s, C(0x757d79), f, &fan, 0.075);
        }
    }
    slab(s, BRICK, street, [5.9, 10.3], [23.12, 23.95], [-0.4, -0.05]);
    slab(s, RUST, street, [5.9, 10.3], [23.95, 24.02], [-0.44, 0.0]);
    for u in [[5.21, 5.9], [10.3, 10.99]] {
        slab(s, BRICK, street, u, [23.12, 24.05], [-0.45, 0.02]);
        slab(
            s,
            STONE,
            street,
            [u[0] - 0.04, u[1] + 0.04],
            [24.05, 24.12],
            [-0.49, 0.06],
        );
        let c = street.p((u[0] + u[1]) / 2.0, 0.0, -0.2);
        lathe(
            s,
            STONE,
            [c.x, c.z],
            &[(24.12, 0.2), (24.22, 0.12), (24.35, 0.16), (24.46, 0.0)],
            10,
            0.0,
        );
    }
    s.letters(
        Mat::Trim,
        "M. NEWMAN",
        street.p(8.1, 23.53, -0.04),
        street.right,
        street.out,
        0.062,
    );
    // Raised strips of brick between the bays.
    for u in [5.55, 10.65] {
        slab(s, DARK, street, [u - 0.34, u - 0.28], [20.9, TOP], [0.0, 0.05]);
        for d in [-0.24, 0.0, 0.24] {
            slab(
                s,
                DARK,
                street,
                [u + d - 0.05, u + d + 0.05],
                [17.0 + d.abs(), 20.5 - d.abs()],
                [0.0, 0.05],
            );
        }
        slab(s, DARK, street, [u - 0.08, u + 0.08], [21.1, 21.4], [0.0, 0.04]);
    }
    // Pots on the ledge along First Street.
    for v in [9.2, 14.9, 23.0] {
        let c = first.p(v, 0.0, -0.2);
        lathe(
            s,
            C(0xa0654c),
            [c.x, c.z],
            &[(23.1, 0.17), (23.45, 0.15), (23.5, 0.23), (23.65, 0.22), (23.66, 0.0)],
            10,
            0.0,
        );
    }
}

/// Eight-sided, on stone that steps out of the corner of the third floor.
fn turret(s: &mut Scene) {
    let at = SITE.at(WIDE + 0.15, -0.15).into();
    let turn = std::f32::consts::FRAC_PI_8;
    lathe(
        s,
        STONE,
        at,
        &[
            (16.9, 0.0),
            (17.0, 0.3),
            (17.2, 0.36),
            (17.2, 0.5),
            (17.5, 0.52),
            (17.5, 0.64),
            (17.8, 0.66),
            (17.8, 0.74),
            (18.05, 0.74),
            (18.05, 0.6),
        ],
        8,
        turn,
    );
    lathe(s, BRICK, at, &[(18.05, 0.6), (22.3, 0.6)], 8, turn);
    for i in 0..8 {
        let way = Vec2::from_angle(turn + std::f32::consts::FRAC_PI_4 * i as f32) * 0.585;
        for j in 0..13 {
            let y = 18.15 + 0.32 * j as f32;
            cube(
                s,
                DARK,
                [at[0] + way.x - 0.05, at[0] + way.x + 0.05],
                [y, y + 0.16],
                [at[1] + way.y - 0.05, at[1] + way.y + 0.05],
            );
        }
    }
    lathe(
        s,
        IRON,
        at,
        &[
            (22.3, 0.6),
            (22.3, 0.72),
            (22.8, 0.74),
            (22.95, 1.05),
            (23.15, 1.08),
            (23.2, 0.55),
        ],
        8,
        turn,
    );
    lathe(
        s,
        STONE,
        at,
        &[(23.18, 0.52), (23.9, 0.52), (24.05, 0.76), (24.2, 0.78), (24.24, 0.7)],
        8,
        turn,
    );
    lathe(
        s,
        C(0x6d8272),
        at,
        &[
            (24.22, 0.72),
            (24.5, 0.62),
            (24.85, 0.46),
            (25.2, 0.28),
            (25.5, 0.07),
            (25.56, 0.1),
            (25.66, 0.1),
            (25.74, 0.0),
        ],
        8,
        turn,
    );
}

/// Four slopes up to a ridge, cut out round the light well.
fn roof(s: &mut Scene) {
    let (t, r, e) = (THICK, REAR - THICK, WIDE - THICK);
    let [near, far] = [6.6, 24.6];
    let (low, high) = (21.6, 22.95);
    let mut sheet = |corners: &[[f32; 2]], y: &dyn Fn([f32; 2]) -> f32| {
        let corners: Vec<_> = corners.iter().map(|&p| [p[0], y(p), p[1]]).collect();
        SITE.slope(s, [ROOF; 2], &corners);
    };
    let east = |p: [f32; 2]| low + (high - low) * (p[0] - t) / (PARTY - t);
    let hip = PARTY - (WELL[3][1] - far) / (r - far) * (PARTY - t);
    sheet(&[[t, t], [PARTY, near], [PARTY, 19.5], [t, 19.5]], &east);
    sheet(&[[t, 19.5], [PARTY, 19.5], [PARTY, 21.94], [2.98, 21.94]], &east);
    sheet(&[[2.98, 21.94], [PARTY, 21.94], [PARTY, 23.88], [2.98, 23.88]], &east);
    sheet(
        &[[2.98, 23.88], [PARTY, 23.88], [PARTY, far], [hip, 26.2], [t, 26.2]],
        &east,
    );
    sheet(&[[t, 26.2], [hip, 26.2], [t, r]], &east);
    sheet(&[[e, t], [PARTY, near], [PARTY, far], [e, r]], &|p| {
        low + (high - low) * (e - p[0]) / (e - PARTY)
    });
    sheet(&[[t, t], [e, t], [PARTY, near]], &|p| {
        low + (high - low) * (p[1] - t) / (near - t)
    });
    sheet(&[[t, r], [e, r], [PARTY, far]], &|p| {
        low + (high - low) * (r - p[1]) / (r - far)
    });
}
