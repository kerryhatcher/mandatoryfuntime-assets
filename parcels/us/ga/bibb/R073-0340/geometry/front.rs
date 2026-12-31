//! The marble front on Poplar Street, the brick walls behind it, and the roof.

use super::{super::poplar_st_552::west::awning, *};

const MARBLE: Ink = C(0xcbc6b8);
const VEIN: Ink = C(0xb0aa9c);
const IRON: Ink = C(0x44494b);
const FRAME: Ink = C(0x33373a);
const GLASS: Ink = C(0x46525b);
const RED: Ink = C(0x7d4236);
const CREAM: Ink = C(0xc9b48f);
const CAP: Ink = C(0x8f8c86);
/// The piers of marble, and the shops between them.
const PIERS: [[f32; 2]; 3] = [[0.0, 0.75], [8.95, 9.9], [17.9, WIDE]];
/// The ways in from the street, and from the alley, along each wall.
const STREET: [f32; 3] = [1.37, 7.8, 10.1];
const ALLEY: [f32; 2] = [16.6, 19.25];
const WAY: f32 = 1.1;
/// The heads of the doors.
const DOOR: f32 = FLOOR + 2.24;
/// The foot of the marble over the shops, the cornice, and the top.
const SHOP: f32 = 2.95;
const CORNICE: f32 = 11.1;
const PEAK: f32 = 12.35;
/// Windows on the alley, on both floors.
const SIDE: [f32; 5] = [7.1, 9.9, 12.75, 14.9, 20.2];
/// The window of the offices on the alley.
pub const LOW: [f32; 4] = [10.6, 11.6, -0.6, 1.3];
/// The small window of the board room, in the back wall.
pub const BEHIND: [f32; 4] = [8.4, 9.1, -0.6, 1.1];
/// The brick wall that runs on behind, beside a gap that lets light down to the building next door.
const BEYOND: [f32; 4] = [7.55, REAR, 7.95, 35.0];

pub fn doors() -> Vec<Door> {
    let door = |id, label, hinge, along, into, panes| Door {
        id,
        label,
        hinge,
        along,
        into,
        width: 0.96,
        height: 2.2,
        mat: Mat::Charcoal,
        panes,
        open: false,
    };
    let (u, v) = (SITE.0.u, SITE.0.v);
    let street = |i: usize| SITE.p3(STREET[i] + 0.07, FLOOR, 0.12);
    let alley = |i: usize| SITE.p3(WIDE - 0.14, FLOOR, ALLEY[i] + 0.07);
    vec![
        door("johnson_lofts", "Pocket Park Lofts", street(0), u, v, 1),
        door("newtown_macon", "Porchlight Neighbors", street(1), u, v, 1),
        door("the_office", "The Pencil Room", street(2), u, v, 1),
        door("johnson_lofts_alley", "Pocket Park Lofts, stair", alley(0), v, -u, 0),
        door(
            "newtown_macon_alley",
            "Porchlight Neighbors, back door",
            alley(1),
            v,
            -u,
            0,
        ),
    ]
}

/// The windows of one floor upstairs, as holes in the front.
pub fn street_windows(floor: f32) -> Vec<Gap> {
    WINDOWS
        .map(|u| Gap::new(u, 0.66, [floor + 0.8, floor + 3.0], 0.0))
        .to_vec()
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let windows: Vec<_> = [UP, TOP].into_iter().flat_map(street_windows).collect();
    brickwork(s, MARBLE, f, [0.0, WIDE], [SHOP, CORNICE], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
    }
    for y in [UP, TOP] {
        for u in [[1.0, 8.75], [9.95, 17.65]] {
            slab(s, MARBLE, f, u, [y + 0.62, y + 0.79], [0.0, 0.09]);
        }
    }
    // Joints of the marble blocks, and a few veins.
    for y in [3.35, 6.35, 7.0, 9.95, 10.5] {
        slab(s, VEIN, f, [0.85, WIDE - 0.85], [y, y + 0.012], [0.0, 0.006]);
    }
    for i in 0..26 {
        let u = 0.95 + 0.66 * i as f32;
        let y = [3.05, 6.45, 10.1][i % 3] + 0.05 * (i % 4) as f32;
        bar(s, VEIN, f, [u, y], [u + 0.35, y + 0.18], 0.02, [0.0, 0.005]);
    }
    for u in PIERS {
        let [a, b] = u;
        slab(s, MARBLE, f, u, [FOOT, CORNICE], [-0.3, 0.1]);
        slab(s, MARBLE, f, [a, b], [SHOP - 0.1, SHOP + 0.25], [0.1, 0.16]);
        slab(s, MARBLE, f, [a, b], [CORNICE - 0.45, CORNICE - 0.02], [0.1, 0.17]);
        slab(s, C(0x5d5c58), f, [a, b], [FOOT, FLOOR + 0.35], [0.1, 0.14]);
        for i in 0..11 {
            let y = -0.55 + 1.02 * i as f32;
            slab(s, VEIN, f, [a + 0.01, b - 0.01], [y, y + 0.014], [0.1, 0.106]);
        }
    }
    // The dark cornice, with the marble top over it.
    for (y, d) in [([0.0, 0.16], 0.24), ([0.16, 0.34], 0.42), ([0.34, 0.5], 0.6)] {
        slab(
            s,
            IRON,
            f,
            [-0.02, WIDE + d * 0.5],
            [CORNICE + y[0], CORNICE + y[1]],
            [-0.3, d],
        );
    }
    slab(s, MARBLE, f, [0.0, WIDE], [CORNICE + 0.5, PEAK], [-0.3, 0.02]);
    slab(s, CAP, f, [-0.02, WIDE + 0.04], [PEAK, PEAK + 0.08], [-0.34, 0.08]);
    for [a, b] in PIERS {
        slab(s, MARBLE, f, [a, b], [CORNICE + 0.5, PEAK], [0.02, 0.1]);
    }
    shops(s, f);
    blade(s);
    walls(s);
    roof(s);
}

fn shops(s: &mut Scene, f: Face) {
    let y = Levels {
        foot: FLOOR - 0.02,
        sill: -1.0,
        bar: DOOR + 0.07,
        head: 2.0,
    };
    let coat = Coat {
        post: C(0x9b9c98),
        frame: FRAME,
        field: FRAME,
        line: IRON,
        rim: FRAME,
        glass: M(Mat::ClearGlass),
    };
    let set = -0.12;
    let glass = |to: f32, from: f32, parts: usize| vec![(Bay::Glass, (to - from) / parts as f32, set); parts];
    let door = vec![(Bay::Open, WAY, set)];
    let [a, b, c] = STREET;
    let west = [
        glass(a, 0.75, 1),
        door.clone(),
        glass(b, a + WAY, 3),
        door.clone(),
        glass(8.95, b + WAY, 1)[..0].to_vec(),
    ]
    .concat();
    shopfront(s, f, [0.75, set], y, coat, &west);
    let east = [glass(c, 9.9, 1), door, glass(17.9, c + WAY, 4)].concat();
    shopfront(s, f, [9.9, set], y, coat, &east);
    for [a, b] in [[0.75, 8.95], [9.9, 17.9]] {
        slab(s, FRAME, f, [a, b], [2.0, SHOP], [-0.3, -0.04]);
        slab(s, FRAME, f, [a, b], [FOOT, FLOOR - 0.03], [-0.3, -0.04]);
        awning(s, &SITE, [a - 0.15, b + 0.15], [1.35, 2.9], 1.1);
    }
    slab(s, FRAME, f, [b + WAY, 8.95], [FLOOR - 0.03, 2.0], [-0.2, -0.05]);
    s.letters(
        Mat::Trim,
        "555",
        f.p(b + WAY / 2.0, DOOR + 0.3, -0.07),
        f.right,
        f.out,
        0.036,
    );
}

/// The sign that hangs out over the pavement at the corner.
fn blade(s: &mut Scene) {
    let (a, b) = (18.42, 18.52);
    SITE.cuboid(s, C(0x5a6166), [a, b], [3.2, 5.95], [-1.0, -0.14]);
    SITE.cuboid(s, C(0x23282c), [a - 0.01, b + 0.01], [5.95, 6.75], [-1.0, -0.14]);
    for y in [3.6, 6.2] {
        SITE.cuboid(s, IRON, [a + 0.02, b - 0.02], [y, y + 0.05], [-0.14, 0.02]);
    }
    for (f, u) in [(SITE.right(b), -0.57), (SITE.left(a), 0.57)] {
        for i in 0..4 {
            let way = std::f32::consts::PI * i as f32 / 4.0;
            let (x, y) = (0.2 * way.cos(), 0.2 * way.sin());
            bar(
                s,
                M(Mat::Trim),
                f,
                [u - x, 6.35 - y],
                [u + x, 6.35 + y],
                0.035,
                [0.011, 0.02 + 0.002 * i as f32],
            );
        }
        s.letters(Mat::Trim, "555", f.p(u, 5.72, 0.012), f.right, f.out, 0.028);
        for (i, letter) in ["P", "O", "P", "L", "A", "R"].into_iter().enumerate() {
            s.letters(
                Mat::Trim,
                letter,
                f.p(u, 5.3 - 0.36 * i as f32, 0.012),
                f.right,
                f.out,
                0.038,
            );
        }
    }
}

/// Old brick at the sides and the back. The corner by the street is painted.
fn walls(s: &mut Scene) {
    let top = ROOF + 0.4;
    let f = SITE.right(WIDE);
    let ways = ALLEY.map(|v| Gap::new(v + WAY / 2.0, WAY / 2.0, [FOOT, DOOR], 0.0));
    let mut gaps: Vec<_> = [UP, TOP]
        .into_iter()
        .flat_map(|y| SIDE.map(|v| Gap::new(v, 0.5, [y + 0.8, y + 2.9], 0.0)))
        .collect();
    gaps.push(Gap::new((LOW[0] + LOW[1]) / 2.0, 0.5, [LOW[2], LOW[3]], 0.0));
    let all: Vec<_> = gaps.iter().chain(&ways).copied().collect();
    brickwork(s, CREAM, f, [0.31, 6.0], [FOOT, top], 0.3, &[]);
    brickwork(s, RED, f, [6.0, REAR], [FOOT, top], 0.3, &all);
    for (i, w) in gaps.iter().enumerate() {
        let glass = if i + 1 == gaps.len() { M(Mat::ClearGlass) } else { GLASS };
        glazed(
            s,
            f,
            w,
            0.16,
            Sash {
                frame: C(0xd8d3c4),
                glass,
                panes: [2, 1],
                blind: None,
            },
        );
        sill(s, CAP, f, w);
        // A flat arch of brick on end.
        slab(
            s,
            C(0x64352b),
            f,
            [w.u - 0.6, w.u + 0.6],
            [w.top(), w.top() + 0.24],
            [0.0, 0.025],
        );
    }
    for v in ALLEY {
        for x in [[v, v + 0.045], [v + WAY - 0.045, v + WAY]] {
            slab(s, FRAME, f, x, [FLOOR - 0.02, DOOR], [-0.26, -0.02]);
        }
        slab(s, FRAME, f, [v, v + WAY], [DOOR - 0.02, DOOR + 0.1], [-0.28, 0.02]);
        slab(s, CAP, f, [v, v + WAY], [FOOT, FLOOR - 0.012], [-0.34, 0.05]);
        // A small black awning over each.
        let (low, high) = (DOOR + 0.12, DOOR + 0.8);
        SITE.slope(
            s,
            [C(0x1d1e20); 2],
            &[
                [WIDE + 0.02, high, v - 0.2],
                [WIDE + 0.02, high, v + WAY + 0.2],
                [WIDE + 1.1, low, v + WAY + 0.2],
                [WIDE + 1.1, low, v - 0.2],
            ],
        );
        SITE.cuboid(
            s,
            C(0x1d1e20),
            [WIDE + 1.08, WIDE + 1.11],
            [low - 0.05, low + 0.02],
            [v - 0.2, v + WAY + 0.2],
        );
    }
    // Lamps on bent necks.
    for v in [3.4, 8.4, 13.9, 22.4] {
        let black = C(0x1d1e20);
        slab(s, black, f, [v - 0.08, v + 0.08], [2.1, 2.3], [0.0, 0.05]);
        bar(s, black, f, [v - 0.02, 2.2], [v - 0.02, 2.75], 0.035, [0.05, 0.085]);
        SITE.cuboid(s, black, [WIDE + 0.05, WIDE + 0.62], [2.73, 2.765], [v - 0.04, v]);
        let p = SITE.at(WIDE + 0.6, v - 0.02);
        lathe(
            s,
            black,
            [p.x, p.y],
            &[(2.35, 0.24), (2.5, 0.2), (2.6, 0.07), (2.75, 0.04)],
            12,
            0.0,
        );
        lathe(
            s,
            M(Mat::SignGlow),
            [p.x, p.y],
            &[(2.33, 0.02), (2.34, 0.15), (2.4, 0.15)],
            10,
            0.0,
        );
    }
    slab(
        s,
        RED,
        SITE.left(0.0),
        [-(REAR - 0.01), -0.31],
        [FOOT, top],
        [-0.3, 0.0],
    );
    let back = SITE.behind(REAR);
    let mut behind: Vec<_> = [UP, TOP].into_iter().flat_map(flats::back_windows).collect();
    let [a, b, foot, high] = BEHIND;
    behind.push(Gap::new(-(a + b) / 2.0, (b - a) / 2.0, [foot, high], 0.0));
    brickwork(s, RED, back, [0.31 - WIDE, -0.31], [FOOT, top], 0.3, &behind);
    for w in &behind {
        let glass = if w.foot < 0.0 { M(Mat::ClearGlass) } else { GLASS };
        glazed(
            s,
            back,
            w,
            0.16,
            Sash {
                frame: C(0xd8d3c4),
                glass,
                panes: [if w.half > 0.6 { 3 } else { 2 }, 2],
                blind: None,
            },
        );
        sill(s, CAP, back, w);
    }
    for (f, u) in [
        (f, [0.33, TOWER[1]]),
        (SITE.left(0.0), [-REAR, -0.33]),
        (back, [-TOWER[0], -0.36]),
    ] {
        slab(s, CAP, f, u, [top, top + 0.07], [-0.33, 0.04]);
    }
}

fn roof(s: &mut Scene) {
    let [a, near, b, far] = BEYOND;
    SITE.cuboid(s, RED, [a, b], [FOOT, 5.3], [near + 0.01, far]);
    SITE.cuboid(s, CAP, [a - 0.03, b + 0.03], [5.3, 5.37], [near + 0.01, far + 0.03]);
    let pale = C(0xd3d2cd);
    SITE.level(
        s,
        pale,
        &[
            [0.3, 0.3],
            [WIDE - 0.3, 0.3],
            [WIDE - 0.3, REAR - 0.3],
            [0.3, REAR - 0.3],
        ],
        ROOF,
        true,
    );
    slab(
        s,
        CAP,
        SITE.behind(0.31),
        [0.31 - WIDE, -0.31],
        [ROOF, PEAK - 0.02],
        [-0.02, 0.0],
    );
    // Struts that hold the top of the front.
    for i in 0..12 {
        let u = 1.3 + 1.45 * i as f32;
        crate::city::world::poplar_parks::beam(
            s,
            Mat::Metal,
            SITE.p3(u, PEAK - 0.35, 0.33),
            SITE.p3(u - 0.5, ROOF + 0.02, 2.2),
            0.06,
        );
    }
    let [u0, v0, u1, v1] = TOWER;
    SITE.cuboid(s, RED, [u0, u1 - 0.004], [ROOF - 0.05, 14.5], [v0, v1 - 0.004]);
    SITE.cuboid(s, CAP, [u0 - 0.04, u1 + 0.04], [14.5, 14.6], [v0 - 0.04, v1 + 0.04]);
    for [u, v] in [
        [3.4, 3.9],
        [3.4, 5.2],
        [7.0, 5.6],
        [8.3, 5.6],
        [10.6, 6.0],
        [12.6, 6.4],
        [8.0, 11.0],
        [8.0, 12.4],
        [9.4, 11.8],
        [3.2, 21.0],
        [12.6, 22.4],
    ] {
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - 0.4, u + 0.4],
            [ROOF, ROOF + 0.9],
            [v - 0.35, v + 0.35],
        );
        let p = SITE.at(u, v);
        drum(
            s,
            C(0x4b5052),
            [p.x, p.y],
            (ROOF + 0.9, 0.28),
            (ROOF + 0.92, 0.28),
            12,
            0.0,
        );
    }
    SITE.cuboid(s, C(0x8a4a3a), [3.4, 4.6], [ROOF, ROOF + 0.25], [17.0, 17.8]);
}
