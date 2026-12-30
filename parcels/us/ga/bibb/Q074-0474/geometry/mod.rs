//! 563 D.T. Walton Way: a long brick building of about 1910 with a cut corner, where a lane meets the street. Its door is in that
//! corner, under a striped awning, and three tall shop windows look at the street. It holds offices, and is closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `notes/dt-walton-way-509-581.md`
//! in the research cache.

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, Sash, brickwork, cloth, glazed, hood, side, sill},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0474"],
    address: "563 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the roof, its walls and what stands on it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "The front, the cut corner with the door and its awning, and the sides to the park and to the lane",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026, and Street View of 2023, looked at only",
        },
        Evidence {
            what: "Where along the lane the closed windows are, and the whole of the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modeled, as no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-296.0, 427.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(plan(), TOP)],

    contents: draw,
    ground: |_, _| {},
};

/// Its corners from the back on the side to the park: along the park, up the street, across the cut corner, and back along the lane.
const CORNERS: [Vec2; 5] = [
    Vec2::new(-310.2, 432.3),
    Vec2::new(-285.0, 432.3),
    Vec2::new(-280.45, 425.5),
    Vec2::new(-281.6, 423.25),
    Vec2::new(-310.2, 423.25),
];
const FOOT: f32 = 12.5;
const TOP: f32 = 24.2;
const ROOF: f32 = 23.6;
/// The stone band between the floors.
const BAND: [f32; 2] = [20.25, 20.5];

const BRICK: Ink = C(0xa04b31);
const OLD: Ink = C(0x8c4733);
const EDGE: Ink = C(0x84392a);
const STONE: Ink = C(0xc6ae8a);
const WHITE: Ink = C(0xe9e7df);
const GREEN: Ink = C(0x4d5f49);
const DARK: Ink = C(0x202224);
const GLASS: Ink = C(0x39434a);
const WOOD: Ink = C(0x6e4427);

const PANES: Sash = Sash {
    frame: WHITE,
    glass: GLASS,
    panes: [2, 1],
    blind: None,
};

fn plan() -> Vec<[f32; 2]> {
    CORNERS.map(|p| p.to_array()).to_vec()
}

fn draw(s: &mut Scene) {
    front(s);
    corner(s);
    sides(s);
    for i in 0..5 {
        let (f, long) = side(CORNERS[i], CORNERS[(i + 1) % 5]);
        slab(s, EDGE, f, [0.0, long], [TOP, TOP + 0.07], [-0.33, 0.05]);
        let inner = Face {
            out: -f.out,
            right: -f.right,
            at: f.p(0.0, 0.0, -0.3),
        };
        panel(s, OLD, inner, [0.3 - long, -0.3], [ROOF, TOP], 0.0);
    }
    let up: Vec<Vec3> = CORNERS.iter().map(|p| Vec3::new(p.x, ROOF, p.y)).collect();
    sheet3(s, C(0xb1aea6), &up, up[0] + Vec3::Y * 50.0);
    // Four coolers in a row on the roof, a long pale box, and the chimney by the lane.
    for x in [-302.2, -300.9, -299.1, -297.8] {
        cube(
            s,
            C(0xa9aca8),
            [x - 0.45, x + 0.45],
            [ROOF - 0.05, ROOF + 0.95],
            [423.9, 424.8],
        );
        drum(s, DARK, [x, 424.35], (ROOF + 0.95, 0.34), (ROOF + 0.99, 0.34), 12, 0.0);
    }
    cube(
        s,
        C(0xd9d6cc),
        [-295.0, -291.4],
        [ROOF - 0.05, ROOF + 0.8],
        [423.8, 425.2],
    );
    cube(s, OLD, [-288.5, -287.7], [ROOF - 0.05, 25.0], [423.6, 424.2]);
    cube(s, EDGE, [-288.58, -287.62], [24.78, 24.92], [423.56, 424.28]);
}

/// Bricks laid so that every other few courses stand out, up both ends of a wall.
fn teeth(s: &mut Scene, f: Face, long: f32) {
    for i in 0..27 {
        let y = 14.9 + 0.33 * i as f32;
        if y + 0.16 > BAND[0] - 0.02 && y < BAND[1] + 0.02 {
            continue;
        }
        for u in [[0.0, 0.13], [long - 0.13, long]] {
            slab(s, EDGE, f, u, [y, y + 0.16], [-0.01, 0.045]);
        }
    }
}

/// What runs along the street and round the corner: the stone band, the steps of brick under the top, and the stone at the foot.
fn bands(s: &mut Scene, f: Face, long: f32) {
    slab(s, STONE, f, [0.0, long], BAND, [-0.01, 0.06]);
    for ([low, high], out) in [([23.2, 23.32], 0.05), ([23.62, 23.76], 0.08), ([23.9, TOP], 0.12)] {
        slab(s, EDGE, f, [0.0, long], [low, high], [-0.01, out]);
    }
    slab(s, C(0xb5ae9e), f, [0.0, long], [FOOT, 14.72], [-0.01, 0.09]);
}

fn front(s: &mut Scene) {
    let (f, long) = side(CORNERS[1], CORNERS[2]);
    let shop = [1.8, 3.85, 5.9].map(|u| Gap::new(u, 0.88, [15.5, 18.25], 0.0));
    let upper = [1.75, 3.8, 5.85].map(|u| Gap::new(u, 0.52, [20.68, 22.9], 0.18));
    let all: Vec<Gap> = shop.iter().chain(&upper).copied().collect();
    brickwork(s, BRICK, f, [0.0, long], [FOOT, TOP], 0.3, &all);
    bands(s, f, long);
    teeth(s, f, long);
    for w in &upper {
        glazed(s, f, w, 0.17, PANES);
        hood(s, EDGE, f, w, 0.2, 0.0, 0.03);
        sill(s, STONE, f, w);
    }
    // The green front of the shop, with a white panel under each window.
    for w in &shop {
        glazed(s, f, w, 0.1, PANES);
        slab(
            s,
            GREEN,
            f,
            [w.u - w.half - 0.14, w.u + w.half + 0.14],
            [14.72, 15.5],
            [-0.01, 0.05],
        );
        slab(s, WHITE, f, [w.u - 0.78, w.u + 0.78], [14.84, 15.36], [0.0, 0.075]);
        slab(s, GREEN, f, [w.u - w.half, w.u + w.half], [15.42, 15.5], [0.05, 0.1]);
    }
    for u in [0.85, 2.825, 4.875, 6.85] {
        slab(s, GREEN, f, [u - 0.13, u + 0.13], [14.72, 18.45], [-0.01, 0.12]);
        slab(s, GREEN, f, [u - 0.17, u + 0.17], [18.25, 18.45], [0.0, 0.17]);
    }
    slab(s, GREEN, f, [0.72, 6.98], [18.25, 18.62], [-0.01, 0.09]);
    slab(s, GREEN, f, [0.64, 7.06], [18.62, 18.7], [-0.01, 0.19]);
    slab(s, GREEN, f, [0.58, 7.12], [18.7, 18.8], [-0.01, 0.26]);
    // A bronze plate by the corner.
    slab(s, C(0x5d4632), f, [7.25, 7.65], [16.35, 16.85], [-0.01, 0.03]);
}

fn corner(s: &mut Scene) {
    let (f, long) = side(CORNERS[2], CORNERS[3]);
    let middle = long / 2.0;
    let door = Gap::new(middle, 0.72, [14.72, 17.75], 0.0);
    let upper = Gap::new(middle, 0.58, [20.68, 22.95], 0.2);
    brickwork(s, BRICK, f, [0.0, long], [FOOT, TOP], 0.3, &[door, upper]);
    bands(s, f, long);
    teeth(s, f, long);
    glazed(s, f, &upper, 0.17, PANES);
    hood(s, EDGE, f, &upper, 0.2, 0.0, 0.03);
    sill(s, STONE, f, &upper);
    // Two leaves of wood with a tall pane in each, in a white frame.
    slab(
        s,
        DARK,
        f,
        [middle - 0.72, middle + 0.72],
        [door.foot, door.top()],
        [-0.29, -0.26],
    );
    for way in [-1.0, 1.0] {
        let span = |a: f32, b: f32| {
            let (a, b) = (middle + way * a, middle + way * b);
            [a.min(b), a.max(b)]
        };
        slab(s, WHITE, f, span(0.6, 0.72), [door.foot, door.top()], [-0.26, -0.02]);
        slab(s, WOOD, f, span(0.01, 0.6), [door.foot + 0.02, 17.2], [-0.24, -0.18]);
        slab(s, C(0x2b3034), f, span(0.17, 0.44), [15.75, 16.95], [-0.18, -0.17]);
        slab(s, C(0x5a3620), f, span(0.13, 0.48), [14.95, 15.5], [-0.18, -0.165]);
        slab(s, M(Mat::Gold), f, span(0.05, 0.08), [15.62, 15.82], [-0.18, -0.13]);
        // A green lantern on each side.
        let at = |low: f32, high: f32, half: f32, d: [f32; 2], paint: Ink, s: &mut Scene| {
            slab(s, paint, f, span(1.0 - half, 1.0 + half), [low, high], d)
        };
        at(16.55, 17.35, 0.03, [-0.01, 0.05], GREEN, s);
        at(16.6, 16.68, 0.13, [0.05, 0.31], GREEN, s);
        at(16.68, 17.1, 0.1, [0.08, 0.28], M(Mat::SignGlow), s);
        at(17.1, 17.18, 0.14, [0.04, 0.32], GREEN, s);
        at(17.18, 17.34, 0.07, [0.11, 0.25], GREEN, s);
    }
    slab(
        s,
        WHITE,
        f,
        [middle - 0.6, middle + 0.6],
        [17.2, door.top()],
        [-0.26, -0.03],
    );
    // The awning, in stripes.
    for i in 0..9 {
        let a = middle - 0.99 + 0.22 * i as f32;
        let paint = if i % 2 == 0 { C(0x9c6a58) } else { C(0xcdb29d) };
        cloth(s, paint, f, [a, a + 0.22], [18.55, 17.55, 17.3], 0.75);
    }
    // One stone step.
    let y = map::ground(Vec2::new(f.p(middle, 0.0, 0.3).x, f.p(middle, 0.0, 0.3).z));
    slab(
        s,
        C(0xb5ae9e),
        f,
        [middle - 0.85, middle + 0.85],
        [y - 0.4, y + 0.17],
        [0.09, 0.45],
    );
}

fn sides(s: &mut Scene) {
    // To the park.
    let (f, long) = side(CORNERS[0], CORNERS[1]);
    let holes: Vec<Gap> = [7.9, 11.2, 15.7]
        .iter()
        .map(|&u| Gap::new(u, 0.46, [15.9, 17.95], 0.13))
        .chain([9.4, 20.1].map(|u| Gap::new(u, 0.5, [19.6, 21.7], 0.15)))
        .collect();
    brickwork(s, OLD, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    for w in &holes {
        glazed(s, f, w, 0.14, PANES);
        hood(s, EDGE, f, w, 0.18, 0.0, 0.02);
        sill(s, WHITE, f, w);
    }
    slab(s, C(0x8f897b), f, [0.0, long], [FOOT, 15.2], [-0.01, 0.12]);
    slab(s, EDGE, f, [0.0, long], [23.95, TOP], [-0.01, 0.06]);
    // To the lane, whose windows are closed but for the first one. The foot is under plaster.
    let (f, long) = side(CORNERS[3], CORNERS[4]);
    let open = Gap::new(1.9, 0.42, [20.68, 22.75], 0.16);
    let shut = [6.4, 10.6, 14.4, 18.6].map(|u| Gap::new(u, 0.36, [20.2, 22.0], 0.12));
    let holes: Vec<Gap> = shut.iter().copied().chain([open]).collect();
    brickwork(s, OLD, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    glazed(s, f, &open, 0.14, PANES);
    sill(s, STONE, f, &open);
    hood(s, EDGE, f, &open, 0.18, 0.0, 0.02);
    for w in &shut {
        slab(
            s,
            C(0xcbc3b2),
            f,
            [w.u - w.half, w.u + w.half],
            [w.foot, w.top()],
            [-0.12, -0.07],
        );
        sill(s, STONE, f, w);
    }
    for (u, high) in [
        ([0.35, 4.0], 15.7),
        ([4.0, 9.0], 16.2),
        ([9.0, 16.0], 16.6),
        ([16.0, long], 16.9),
    ] {
        slab(s, C(0xb3a183), f, u, [FOOT, high], [-0.01, 0.03]);
    }
    slab(s, EDGE, f, [0.0, long], [23.95, TOP], [-0.01, 0.06]);
    // The back.
    let (f, long) = side(CORNERS[4], CORNERS[0]);
    brickwork(s, OLD, f, [0.0, long], [FOOT, TOP], 0.3, &[]);
}
