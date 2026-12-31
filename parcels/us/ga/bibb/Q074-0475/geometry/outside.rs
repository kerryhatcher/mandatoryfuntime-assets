//! The walls, roofs, windows, entrance and sign.

use super::*;

const STUCCO: Ink = C(0x877270);
const PALE: Ink = C(0xd6cdbf);
const BRICK: Ink = C(0x8a4630);
const DARK_BRICK: Ink = C(0x743a2c);
const OLD_BRICK: Ink = C(0x9c5a44);
const CAPPED: Ink = C(0x5e2f28);
const WASHED: Ink = C(0xc3ad97);
const METAL: Ink = C(0x2b3038);
const BLUE: Ink = C(0x26384c);
const FRAME: Ink = C(0x17181a);
const TIMBER: Ink = C(0x9a5f34);
const STONES: [Ink; 4] = [C(0x8d7158), C(0x6f675f), C(0xa5815c), C(0x59524d)];
const PIPE: Ink = C(0x3a3f44);
const CONDUIT: Ink = C(0x8b8f94);
const RENDER: Ink = C(0xd0c6ac);
const MEMBRANE: Ink = C(0xe4e3dd);
const GLASS: Ink = M(Mat::ClearGlass);
pub const PLANKS: [Ink; 4] = [C(0x7a5a3f), C(0x9a7a55), C(0x5c4a3b), C(0x86705a)];

/// The windows of the house and of the hall, on the old fronts. `u` is from the left.
const HOUSE: [Gap; 6] = [
    Gap {
        u: 1.2,
        half: 0.42,
        foot: 19.7,
        spring: 20.3,
        rise: 0.0,
    },
    Gap {
        u: 3.35,
        half: 0.9,
        foot: 18.3,
        spring: 20.3,
        rise: 0.0,
    },
    Gap {
        u: 5.9,
        half: 0.9,
        foot: 18.3,
        spring: 20.3,
        rise: 0.0,
    },
    Gap {
        u: 2.7,
        half: 0.52,
        foot: 22.55,
        spring: 24.05,
        rise: 0.0,
    },
    Gap {
        u: 4.65,
        half: 0.66,
        foot: 22.55,
        spring: 24.05,
        rise: 0.0,
    },
    Gap {
        u: 6.7,
        half: 0.52,
        foot: 22.55,
        spring: 24.05,
        rise: 0.0,
    },
];
const HALL: [Gap; 5] = [
    Gap {
        u: 3.1,
        half: 1.3,
        foot: 18.15,
        spring: 19.95,
        rise: 0.0,
    },
    Gap {
        u: 6.35,
        half: 0.95,
        foot: 18.15,
        spring: 19.95,
        rise: 0.0,
    },
    Gap {
        u: 9.7,
        half: 1.35,
        foot: 18.15,
        spring: 19.95,
        rise: 0.0,
    },
    Gap {
        u: 2.95,
        half: 2.0,
        foot: 13.75,
        spring: 16.55,
        rise: 0.0,
    },
    Gap {
        u: 9.45,
        half: 2.15,
        foot: 13.45,
        spring: 16.55,
        rise: 0.0,
    },
];
/// And in the new front behind that.
const UPPER: [Gap; 3] = [
    Gap {
        u: 3.0,
        half: 1.4,
        foot: 21.95,
        spring: 23.45,
        rise: 0.0,
    },
    Gap {
        u: 6.5,
        half: 0.85,
        foot: 21.95,
        spring: 23.35,
        rise: 0.0,
    },
    Gap {
        u: 9.6,
        half: 1.0,
        foot: 21.95,
        spring: 23.2,
        rise: 0.0,
    },
];
/// The way in, how deep it goes back, and where its door is.
const ENTRY: Gap = Gap {
    u: 4.25,
    half: 1.75,
    foot: FLOOR,
    spring: 16.2,
    rise: 0.0,
};
const DEEP: f32 = 1.0;
const LEAF: [f32; 2] = [4.75, 5.95];

fn fronts() -> [(Face, f32); 2] {
    [side(SOUTH, MEET), side(MEET, NORTH)]
}

/// The new front of the upper hall, and the north wall.
fn upper() -> (Face, f32) {
    let [_, b] = moved([MEET, NORTH], -BACK);
    side(front(PARTY[0], BACK), b.lerp(front(PARTY[0], BACK), 0.05))
}

pub fn door() -> Door {
    let f = fronts()[0].0;
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    Door {
        id: "macon_rocks",

        label: "Crag & Cricket Climbing",
        hinge: f.p(LEAF[1] - 0.05, FLOOR, -DEEP - 0.05),
        along: -flat(f.right),
        into: -flat(f.out),
        width: LEAF[1] - LEAF[0] - 0.1,
        height: 2.2,
        mat: Mat::Charcoal,
        panes: 1,
        open: false,
    }
}

/// The plan of a strip along a wall, from its left as seen from outside.
fn strip(f: Face, [u0, u1]: [f32; 2], [d0, d1]: [f32; 2]) -> Vec<[f32; 2]> {
    [(u0, d0), (u1, d0), (u1, d1), (u0, d1)]
        .map(|(u, d)| {
            let p = f.p(u, 0.0, d);
            [p.x, p.z]
        })
        .to_vec()
}

pub fn build(m: &mut Model) {
    m.stops(&door(), true);
    let f = fronts()[0].0;
    // The floor of the way in, and a step to it from the pavement.
    m.floor(
        strip(f, [ENTRY.u - ENTRY.half, ENTRY.u + ENTRY.half], [-DEEP - 0.25, 0.0]),
        FLOOR + 0.02,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        strip(f, [ENTRY.u - ENTRY.half, ENTRY.u + ENTRY.half], [0.0, 0.45]),
        FLOOR - 0.12,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
}

/// The sharp north corner, where the front and the north wall meet: how far along each it goes, and its plan.
const CORNER: f32 = 0.83;

fn corner() -> Vec<[f32; 2]> {
    let ((f, long), (north, _)) = (fronts()[1], side(NORTH, NORTH_WEST));
    let flat = |p: Vec3| [p.x, p.z];
    wound(vec![
        NORTH.into(),
        flat(north.p(CORNER, 0.0, 0.0)),
        flat(f.p(long - CORNER, 0.0, -WALL)),
        flat(f.p(long - CORNER, 0.0, 0.0)),
    ])
}

/// A window of clear glass in a black frame, with bars at the places `across` and `up` it, each from 0 to 1.
pub fn pane(s: &mut Scene, f: Face, w: &Gap, deep: f32, across: &[f32], up: &[f32]) {
    let ([a, b], [low, high]) = ([w.u - w.half, w.u + w.half], [w.foot, w.top()]);
    slab(
        s,
        GLASS,
        f,
        [a + 0.05, b - 0.05],
        [low + 0.05, high - 0.05],
        [-deep - 0.012, -deep + 0.012],
    );
    let d = [-deep - 0.05, -deep + 0.05];
    for u in [[a, a + 0.07], [b - 0.07, b]] {
        slab(s, FRAME, f, u, [low, high], d);
    }
    for y in [[low, low + 0.07], [high - 0.07, high]] {
        slab(s, FRAME, f, [a + 0.07, b - 0.07], y, d);
    }
    for t in across {
        let u = a + (b - a) * t;
        slab(
            s,
            FRAME,
            f,
            [u - 0.03, u + 0.03],
            [low + 0.07, high - 0.07],
            [-deep - 0.04, -deep + 0.04],
        );
    }
    for t in up {
        let y = low + (high - low) * t;
        slab(
            s,
            FRAME,
            f,
            [a + 0.07, b - 0.07],
            [y - 0.02, y + 0.02],
            [-deep - 0.032, -deep + 0.032],
        );
    }
}

/// Rows of stones in four colours, a little uneven.
fn stones(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], d: f32) {
    let mut dice = crag::Dice(527);
    let rows = ((high - low) / 0.11).round() as usize;
    for i in 0..rows {
        let y = low + (high - low) * i as f32 / rows as f32;
        let mut u = a;
        while u < b - 0.01 {
            let to = (u + 0.14 + 0.2 * dice.roll()).min(b);
            let paint = STONES[(dice.roll() * 4.0) as usize % 4];
            slab(
                s,
                paint,
                f,
                [u, to],
                [y, y + (high - low) / rows as f32],
                [d, d + 0.02 + 0.025 * dice.roll()],
            );
            u = to;
        }
    }
}

/// Boards laid level, each row in its own colours.
pub fn planks(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], d: f32, holes: &[Gap]) {
    let mut dice = crag::Dice(91);
    let rows = ((high - low) / 0.18).round().max(1.0) as usize;
    let tall = (high - low) / rows as f32;
    for i in 0..rows {
        let y = low + tall * i as f32;
        let mut u = a;
        while u < b - 0.01 {
            let to = (u + 0.8 + 1.6 * dice.roll()).min(b);
            let paint = PLANKS[(dice.roll() * 4.0) as usize % 4];
            let holes: Vec<_> = holes
                .iter()
                .filter(|h| h.top() > y && h.foot < y + tall)
                .copied()
                .collect();
            brickwork(s, paint, f.moved(0.0, 0.0, d), [u, to], [y, y + tall], 0.03, &holes);
            u = to;
        }
    }
}

fn entrance(s: &mut Scene, f: Face) {
    let (a, b) = (ENTRY.u - ENTRY.half, ENTRY.u + ENTRY.half);
    // The frame of heavy timber round the way in, on the face of the wall.
    for u in [[a - 0.3, a + 0.02], [b - 0.02, b + 0.3]] {
        slab(s, TIMBER, f, u, [12.9, 16.2], [-0.2, 0.06]);
    }
    slab(s, TIMBER, f, [a - 0.36, b + 0.36], [16.2, 16.5], [-0.2, 0.1]);
    // Its sides and ceiling: stones at the right.
    let (left, right) = (f.p(a, 0.0, 0.0), f.p(b, 0.0, 0.0));
    let (inner_left, inner_right) = (Face::new(left, f.right), Face::new(right, -f.right));
    slab(s, STUCCO, inner_left, [0.2, DEEP], [FLOOR, 16.25], [-0.1, 0.02]);
    stones(s, inner_right, [-DEEP, -0.2], [FLOOR, 16.2], 0.0);
    slab(s, STUCCO, f, [a, b], [16.21, 16.29], [-DEEP - 0.05, -0.2]);
    // The glass: a wide window over a panel of stones, a narrow one, and the door between that and the right side.
    let back = f.moved(0.0, 0.0, -DEEP);
    let window = Gap::new(3.875, 0.875, [FLOOR + 0.8, 16.2], 0.0);
    stones(s, back, [3.0, 4.75], [FLOOR, FLOOR + 0.8], 0.0);
    slab(s, FRAME, back, [3.0, 4.75], [FLOOR, FLOOR + 0.8], [-0.1, 0.0]);
    pane(s, back, &window, 0.05, &[0.5], &[]);
    pane(
        s,
        back,
        &Gap::new((a + 3.0) / 2.0, (3.0 - a) / 2.0, [FLOOR, 16.2], 0.0),
        0.05,
        &[],
        &[],
    );
    pane(
        s,
        back,
        &Gap::new((LEAF[0] + LEAF[1]) / 2.0, 0.6, [FLOOR + 2.27, 16.2], 0.0),
        0.05,
        &[],
        &[],
    );
    slab(s, FRAME, back, [LEAF[1], b], [FLOOR, 16.2], [-0.1, 0.0]);
    // The door with the number over it, and the one at the left.
    slab(s, FRAME, f, [6.72, 7.72], [13.25, 15.45], [0.0, 0.03]);
    slab(s, C(0x26282b), f, [6.78, 7.66], [13.27, 15.4], [0.03, 0.045]);
    slab(s, M(Mat::Steel), f, [7.52, 7.62], [14.3, 14.38], [0.045, 0.1]);
    slab(s, C(0x2d3a46), f, [6.72, 7.62], [16.02, 16.38], [0.0, 0.04]);
    s.letters(Mat::WhitePaint, "527", f.p(7.17, 16.2, 0.045), f.right, f.out, 0.027);
    slab(s, C(0x101113), f, [0.75, 1.6], [13.45, 16.2], [0.0, 0.02]);
    slab(s, FRAME, f, [0.7, 0.75], [13.45, 16.25], [0.0, 0.05]);
    slab(s, FRAME, f, [1.6, 1.65], [13.45, 16.25], [0.0, 0.05]);
    for u in [6.95, 7.2] {
        slab(s, C(0xe8e8e4), f, [u - 0.07, u + 0.07], [16.62, 16.78], [0.0, 0.14]);
    }
}

fn sign(s: &mut Scene, f: Face) {
    let middle = 4.25;
    slab(s, FRAME, f, [2.42, 6.08], [16.57, 17.38], [0.0, 0.14]);
    slab(s, PALE, f, [2.4, 6.1], [16.55, 17.4], [0.14, 0.17]);
    let ink = Mat::Charcoal;
    s.letters(ink, "CRAG &", f.p(3.36, 17.09, 0.172), f.right, f.out, 0.04);
    s.letters(
        Mat::Charcoal,
        "CRICKET",
        f.p(5.02, 17.09, 0.172),
        f.right,
        f.out,
        0.04,
    );
    s.letters(
        Mat::Charcoal,
        "CLIMBING + FITNESS",
        f.p(middle, 16.7, 0.172),
        f.right,
        f.out,
        0.018,
    );
    for u in [[2.6, 3.2], [5.3, 5.9]] {
        slab(s, C(0x4b5057), f, u, [16.69, 16.71], [0.17, 0.176]);
    }
    crest(s, f, middle);
}

fn crest(s: &mut Scene, f: Face, middle: f32) {
    // Three climbing holds with pale bolt heads on a clipped ivory panel.
    let panel = [
        [3.69, 17.38],
        [3.69, 17.86],
        [3.83, 18.0],
        [4.67, 18.0],
        [4.81, 17.86],
        [4.81, 17.38],
    ];
    prism(s, PALE, f, &panel, [0.02, 0.12]);
    for (x, y, tilt) in [
        (-0.32, 17.57, 0.35_f32),
        (0.0, 17.72, -0.4),
        (0.31, 17.83, 0.18),
    ] {
        let (sin, cos) = tilt.sin_cos();
        let hold = [
            [-0.14, 0.0],
            [-0.07, 0.085],
            [0.11, 0.06],
            [0.14, -0.02],
            [0.04, -0.08],
            [-0.1, -0.06],
        ];
        let rim = hold.map(|[u, v]| [middle + x + u * cos - v * sin, y + u * sin + v * cos]);
        prism(s, M(Mat::Charcoal), f, &rim, [0.12, 0.15]);
        disc(s, PALE, f, [middle + x, y], 0.022, 0.153);
    }
}

pub fn draw(s: &mut Scene) {
    let [(house, wide), (hall, long)] = fronts();
    // The house: stucco over brick, a groove under each upper storey, and a parapet that is higher in the middle.
    let way = Gap {
        u: ENTRY.u,
        half: ENTRY.half,
        foot: FOOT,
        spring: ENTRY.spring + 0.1,
        rise: 0.0,
    };
    let holes: Vec<_> = HOUSE.into_iter().chain([way]).collect();
    brickwork(s, STUCCO, house, [0.0, wide], [FOOT, 25.3], 0.14, &holes);
    // Bare brick inside, painted in the fitness room.
    for (paint, y) in [
        (DARK_BRICK, [FOOT, THIRD]),
        (C(0xa9b0ba), [THIRD, 24.4]),
        (DARK_BRICK, [24.4, 25.3]),
    ] {
        brickwork(
            s,
            paint,
            house.moved(0.0, 0.0, -0.14),
            [0.0, wide],
            y,
            WALL - 0.14,
            &holes,
        );
    }
    for w in &HOUSE {
        let small = w.half < 0.45;
        pane(
            s,
            house,
            w,
            0.12,
            if small { &[] } else { &[0.5] },
            if w.foot < 19.0 { &[0.4] } else { &[] },
        );
        // The pale surround.
        let (a, b, by) = (w.u - w.half, w.u + w.half, 0.2);
        for u in [[a - by, a], [b, b + by]] {
            slab(s, PALE, house, u, [w.foot - by, w.top() + by], [0.0, 0.05]);
        }
        for y in [[w.foot - by, w.foot], [w.top(), w.top() + by]] {
            slab(s, PALE, house, [a, b], y, [0.0, 0.05]);
        }
    }
    for y in [16.45, 21.35] {
        slab(s, C(0x5f4f4e), house, [0.0, wide], [y - 0.02, y + 0.02], [0.0, 0.012]);
    }
    slab(s, STUCCO, house, [2.4, 7.0], [25.3, 25.8], [-0.35, 0.0]);
    for (u, y) in [([-0.05, 2.4], 25.3), ([7.0, wide + 0.05], 25.3), ([2.35, 7.05], 25.8)] {
        slab(s, C(0x6e5f5e), house, u, [y, y + 0.08], [-0.4, 0.05]);
    }
    entrance(s, house);
    s.signage(|s| sign(s, house));
    // The pipe down the joint of the two fronts.
    slab(s, CAPPED, house, [wide - 0.45, wide - 0.1], [24.0, 24.35], [0.0, 0.28]);
    slab(s, CAPPED, house, [wide - 0.31, wide - 0.21], [13.2, 24.0], [0.0, 0.09]);

    // The hall: dark red brick, with rows on end over its openings and a higher part in the middle.
    let doorway = Gap::new(6.1, 0.5, [13.0, 15.3], 0.0);
    brickwork(s, BRICK, hall, [0.0, long - CORNER], [FOOT, 21.6], WALL, &HALL);
    ink(s, BRICK, |b| {
        b.walls(&corner(), FOOT, 21.6);
        b.sheet(&corner(), 21.6, true);
    });
    slab(s, BRICK, hall, [3.9, 8.0], [21.6, 22.25], [-WALL, 0.0]);
    for (u, y) in [([0.0, 3.9], 21.6), ([8.0, long - 0.3], 21.6), ([3.9, 8.0], 22.25)] {
        slab(s, DARK_BRICK, hall, [u[0], u[1]], [y, y + 0.09], [-WALL - 0.03, 0.04]);
    }
    for (i, w) in HALL.iter().enumerate() {
        pane(
            s,
            hall,
            w,
            0.2,
            if i == 1 {
                &[0.5]
            } else if i < 3 {
                &[0.33, 0.66]
            } else {
                &[0.25, 0.5, 0.75]
            },
            if i > 2 { &[0.72] } else { &[] },
        );
        slab(
            s,
            DARK_BRICK,
            hall,
            [w.u - w.half - 0.1, w.u + w.half + 0.1],
            [w.top(), w.top() + 0.24],
            [0.0, 0.02],
        );
        slab(
            s,
            DARK_BRICK,
            hall,
            [w.u - w.half - 0.06, w.u + w.half + 0.06],
            [w.foot - 0.12, w.foot + 0.012],
            [-0.12, 0.05],
        );
    }
    for i in 0..9 {
        let u = 4.75 + 0.3 * i as f32;
        slab(s, DARK_BRICK, hall, [u, u + 0.1], [21.2, 21.65], [0.0, 0.03]);
    }
    // Its own door is shut, under a hood of rusty copper.
    slab(
        s,
        FRAME,
        hall,
        [doorway.u - 0.56, doorway.u + 0.56],
        [12.85, 15.36],
        [0.0, 0.03],
    );
    slab(
        s,
        C(0x25272a),
        hall,
        [doorway.u - 0.48, doorway.u + 0.48],
        [12.9, 15.28],
        [0.03, 0.05],
    );
    slab(
        s,
        M(Mat::Steel),
        hall,
        [doorway.u + 0.3, doorway.u + 0.38],
        [13.8, 13.95],
        [0.05, 0.11],
    );
    let copper = C(0x9b4f31);
    let hood = [
        [5.35, 16.5, 0.02],
        [6.85, 16.5, 0.02],
        [6.95, 15.85, 0.75],
        [5.25, 15.85, 0.75],
    ]
    .map(|[u, y, d]| hall.p(u, y, d));
    sheet3(s, copper, &hood, hood[0] + Vec3::Y * 100.0 + hall.out * 60.0);
    sheet3(
        s,
        C(0x5e3222),
        &hood.map(|p| p - Vec3::Y * 0.02),
        hood[0] - Vec3::Y * 100.0,
    );
    for (u, v, way) in [(5.35, 5.25, -1.0), (6.85, 6.95, 1.0)] {
        let shape = [hall.p(u, 16.5, 0.02), hall.p(v, 15.85, 0.75), hall.p(u, 15.85, 0.02)];
        sheet3(s, copper, &shape, shape[0] + hall.right * way * 100.0);
        sheet3(
            s,
            copper,
            &shape.map(|p| p - hall.right * way * 0.012),
            shape[0] - hall.right * way * 100.0,
        );
    }

    // The new front behind and over it: dark metal with seams outside, boards inside.
    let (new, across) = upper();
    brickwork(s, METAL, new, [0.0, across], [21.2, 23.95], 0.2, &UPPER);
    for w in &UPPER {
        pane(s, new, w, 0.1, &[0.5], &[]);
    }
    let ends = |w: &Gap, u: f32| (u - w.u).abs() < w.half + 0.03;
    for i in 1..(across / 0.4) as usize {
        let u = 0.4 * i as f32;
        if !UPPER.iter().any(|w| ends(w, u)) {
            slab(s, FRAME, new, [u - 0.015, u + 0.015], [21.3, 23.9], [0.0, 0.03]);
        }
    }
    let behind = Face {
        at: new.p(0.0, 0.0, -0.2),
        right: -new.right,
        out: -new.out,
    };
    planks(
        s,
        behind,
        [-across, 0.0],
        [21.2, 23.5],
        0.03,
        &UPPER.map(|w| Gap { u: -w.u, ..w }),
    );
    // The low roof between the two fronts.
    let ledge = [
        front(PARTY[0], WALL),
        front(PARTY[0], BACK),
        front(386.4, BACK),
        front(386.4, WALL),
    ];
    for (y, paint, up) in [(21.3, MEMBRANE, 1.0), (21.18, METAL, -1.0)] {
        sheet3(
            s,
            paint,
            &ledge.map(|p| Vec3::new(p.x, y, p.y)),
            Vec3::new(ledge[0].x, y + up * 100.0, ledge[0].y),
        );
    }
    north(s);
    roofs(s);
    south_and_back(s);
}

/// The long north wall: old brick with the marks of what stood against it, and blue metal over it.
fn north(s: &mut Scene) {
    let (f, long) = side(NORTH, NORTH_WEST);
    slab(s, OLD_BRICK, f, [CORNER, long], [FOOT, 18.6], [-WALL, 0.0]);
    slab(s, WASHED, f, [CORNER, long - 3.2], [18.6, 21.6], [-WALL, 0.0]);
    slab(s, OLD_BRICK, f, [long - 3.2, long], [18.6, 21.6], [-WALL, 0.0]);
    slab(s, OLD_BRICK, f, [4.6, 4.95], [19.5, 21.4], [0.0, 0.012]);
    for y in [16.0, 18.55] {
        slab(s, C(0x7e4636), f, [0.0, long], [y, y + 0.1], [0.0, 0.035]);
    }
    slab(s, DARK_BRICK, f, [0.3, 1.7], [21.6, 21.68], [-WALL, 0.03]);
    // The metal starts at the new front.
    let from = 1.75;
    prism(
        s,
        BLUE,
        f,
        &[[from, 21.6], [long, 21.6], [long, 23.55], [from, 23.55]],
        [-0.3, -0.06],
    );
    for i in 0..((long - from) / 0.45) as usize {
        let u = from + 0.2 + 0.45 * i as f32;
        slab(s, C(0x1b2a3b), f, [u - 0.015, u + 0.015], [21.6, 23.5], [-0.06, -0.03]);
    }
    slab(s, FRAME, f, [from - 0.05, long], [23.5, 23.62], [-0.3, 0.02]);
    // The drains of the roof go down over the brick, each with a bend.
    for u in [5.4, 11.0, 16.6, 22.2] {
        slab(s, PIPE, f, [u - 0.16, u + 0.16], [23.1, 23.45], [-0.03, 0.18]);
        slab(s, PIPE, f, [u - 0.06, u + 0.06], [18.75, 23.1], [0.0, 0.12]);
        slab(s, PIPE, f, [u - 0.06, u + 0.3], [18.63, 18.75], [0.0, 0.09]);
        slab(s, PIPE, f, [u + 0.18, u + 0.3], [13.0, 18.63], [0.0, 0.09]);
    }
    // Where the power comes in, near the street.
    slab(s, CONDUIT, f, [1.55, 1.65], [14.6, 18.4], [0.0, 0.1]);
    slab(s, CONDUIT, f, [2.75, 2.8], [13.6, 23.4], [0.0, 0.05]);
    for (u, y) in [
        ([1.1, 1.55], [13.4, 14.6]),
        ([1.65, 2.2], [13.5, 14.4]),
        ([2.3, 2.65], [13.6, 14.3]),
    ] {
        slab(s, CONDUIT, f, u, y, [0.0, 0.22]);
    }
    slab(s, C(0xe9e9e4), f, [8.8, 9.15], [15.2, 15.7], [0.0, 0.015]);
    // Ivy at the back.
    for (u, y, w, h) in [
        (24.2, 17.4, 0.9, 1.5),
        (25.2, 18.4, 1.0, 1.9),
        (25.8, 19.8, 0.8, 1.4),
        (23.6, 16.8, 0.6, 0.8),
    ] {
        s.mat(Mat::Ivy).tuft(f.p(u, y, 0.02), Vec3::new(w, h, 0.16));
    }
}

fn roofs(s: &mut Scene) {
    // The hall's roof falls to the north. Under it are joists of steel.
    let (hi, lo) = (24.0, 23.5);
    let y = |z: f32| lo + (hi - lo) * (z - 386.4) / (PARTY[0] - 386.4);
    let line = |z: f32| front(z, BACK).x;
    let corner = |x: f32, z: f32, d: f32| Vec3::new(x, y(z) + d, z);
    let sheet = |d: f32| {
        [
            corner(-281.3, 386.5, d),
            corner(-281.3, PARTY[0], d),
            corner(line(PARTY[0]), PARTY[0], d),
            corner(line(386.5), 386.5, d),
        ]
    };
    let up = Vec3::Y * 200.0;
    sheet3(s, MEMBRANE, &sheet(0.03), sheet(0.0)[0] + up);
    sheet3(s, C(0x3f4550), &sheet(-0.12), sheet(0.0)[0] - up);
    for i in 0..13 {
        let x = -280.2 + 1.6 * i as f32;
        let far = if x > line(386.9) - 0.3 {
            continue;
        } else {
            386.9_f32.max(386.5)
        };
        let near = if x > line(PARTY[0]) - 0.3 {
            NORTH.y + (NORTH.x - BACK * 1.2 - 0.4 - x) * 1.52
        } else {
            PARTY[0] - 0.02
        };
        if near - far < 1.0 {
            continue;
        }
        for d in [-0.16, -0.5] {
            let (a, b) = (corner(x, far, d), corner(x, near, d));
            ink(s, C(0x4a515c), |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    (b - a).normalize(),
                    Vec3::Y,
                    Vec3::new(a.distance(b), 0.05, 0.07),
                )
            });
        }
        let count = ((near - far) / 0.7) as usize;
        for j in 0..count {
            let (z0, z1) = (
                far + (near - far) * j as f32 / count as f32,
                far + (near - far) * (j + 1) as f32 / count as f32,
            );
            let (a, b) = if j % 2 == 0 {
                (corner(x, z0, -0.5), corner(x, z1, -0.16))
            } else {
                (corner(x, z0, -0.16), corner(x, z1, -0.5))
            };
            ink(s, C(0x4a515c), |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    (b - a).normalize(),
                    Vec3::X,
                    Vec3::new(a.distance(b), 0.03, 0.03),
                )
            });
        }
    }
    // The flat roofs of the house and the block, and the machines on them.
    let level = |s: &mut Scene, paint: Ink, plan: &[[f32; 2]], y: f32| {
        ink(s, paint, |b| b.sheet(&wound(plan.to_vec()), y, true))
    };
    level(s, MEMBRANE, &house(0.0), 24.85);
    level(s, C(0x33373d), &BLOCK.map(|p| p.to_array()), 24.45);
    for (x, z, w, h) in [(-274.6, 392.4, 0.75, 1.0), (-266.0, 391.4, 0.75, 1.0)] {
        let low = y(z);
        cube(s, CONDUIT, [x - w, x + w], [low, low + h], [z - 0.6, z + 0.6]);
        drum(s, FRAME, [x + 0.3, z], (low + h, 0.35), (low + h + 0.05, 0.35), 12, 0.0);
    }
    for (x, z) in [(-273.4, 400.2), (-271.8, 400.0), (-271.6, 402.1)] {
        cube(s, CONDUIT, [x - 0.5, x + 0.5], [24.85, 25.75], [z - 0.45, z + 0.45]);
        drum(s, FRAME, [x, z], (25.75, 0.36), (25.8, 0.36), 12, 0.0);
    }
    cube(s, C(0xb9bab6), [-276.1, -275.0], [24.85, 25.3], [402.9, 403.9]);
}

/// The wall of the house over the low office next door, and the block behind.
fn south_and_back(s: &mut Scene) {
    let (f, long) = side(SOUTH_WEST, SOUTH);
    slab(s, RENDER, f, [0.0, long], [FOOT, 21.9], [-WALL, 0.0]);
    slab(s, DARK_BRICK, f, [0.0, long], [21.9, 25.3], [-WALL, 0.0]);
    slab(s, CAPPED, f, [0.0, long - 0.4], [25.3, 25.38], [-WALL, 0.05]);
    slab(s, C(0xb0673f), f, [long - 6.6, long - 3.4], [20.3, 21.3], [0.0, 0.015]);
    slab(s, FRAME, f, [long - 1.5, long - 1.38], [22.7, 25.1], [0.0, 0.12]);
    let block = [
        side(BLOCK[1], BLOCK[2]),
        side(BLOCK[0], BLOCK[1]),
        side(BLOCK[5], BLOCK[0]),
    ];
    for (f, long) in block {
        slab(s, OLD_BRICK, f, [0.0, long], [FOOT, 24.8], [-0.35, 0.0]);
        slab(s, CAPPED, f, [0.0, long], [24.8, 24.88], [-0.38, 0.04]);
    }
    let (east, tall) = side(Vec2::new(-281.3, 396.9), BLOCK[5]);
    slab(s, OLD_BRICK, east, [0.0, tall], [21.5, 24.8], [-0.35, 0.0]);
    slab(s, CAPPED, east, [0.0, tall], [24.8, 24.88], [-0.38, 0.04]);
    slab(s, OLD_BRICK, east, [tall - 2.05, tall], [FOOT, 21.5], [-0.35, 0.0]);
    // A window in it that is walled up, on the side to the lot.
    let (f, _) = block[2];
    slab(s, C(0x7a4334), f, [3.2, 4.3], [20.6, 22.6], [0.0, 0.015]);
    slab(s, C(0x8b8a84), f, [0.0, 8.1], [15.5, 17.6], [0.0, 0.05]);
}
