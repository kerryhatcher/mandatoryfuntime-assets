//! 552 New Street: a small brick building of one storey at the corner of the lane, made into a home. It is closed, as people
//! live there.
//!
//! Its own axes have `u` to the south along New Street and `v` in from its front to the east. Heights are above the lab's
//! floor, 103.0 m above sea level. Sources are in `docs/research/new-st-552.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{
        facade::{Gap, Sash, brickwork, glazed},
        house::Site,
        kit::Model,
        outdoors::rect,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0484"],
    address: "552 New St",
    evidence: &[
        Evidence {
            what: "The plan, the hipped roof behind its low walls, the chimney, and the heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "One storey of red brick, two sash windows and a door on the street, and rows of brick stepped out at the top",
            known: Known::Seen,
            from: "The county assessor's photo, as read for the game's first street walls on 22 December 2026",
        },
        Evidence {
            what: "The grass, the walk to the door, the street tree and the yard",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025",
        },
        Evidence {
            what: "Where the windows and the door are in the front, their sizes and colours, and all of the other sides",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-318.0, 427.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || PARTS.iter().map(|&plan| (SITE.plan(plan), TOP)).collect(),

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &rect(GRASS), 1);
        s.lay(tile, Mat::Concrete, &rect(WALK), 1);
        s.lay(tile, Mat::RedPaver, &rect(YARD), 1);
    },
};

/// The front part, and the narrower one behind it, as `[u0, v0, u1, v1]`.
const PARTS: [[f32; 4]; 2] = [[0.0, 0.0, 7.6, 7.6], [0.0, 7.6, 6.9, 10.9]];
const CHIMNEY: [f32; 4] = [-0.3, 2.8, 0.0, 3.7];
const FOOT: f32 = 15.0;
/// The top of the low walls round the roof, the edge of the roof behind them, and its ridge.
const TOP: f32 = 22.0;
const EAVES: f32 = 21.15;
const RIDGE: f32 = 21.85;
/// The floor inside, a step over the sidewalk.
const FLOOR: f32 = 17.2;

/// On the map: the grass before the windows, the walk to the door, and the strip of old brick on the south side.
const GRASS: [f32; 4] = [-324.6, 424.0, -322.15, 428.7];
const WALK: [f32; 4] = [-324.6, 428.75, -322.15, 430.8];
const YARD: [f32; 4] = [-322.0, 430.9, -314.4, 432.3];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-322.1, 423.2, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    // One low step before the door.
    let (out, wall) = (SITE.at(DOOR, -0.55), SITE.at(DOOR, 0.0));
    m.solid(Mat::Concrete, Model::band(out, wall, 1.5), FOOT, FLOOR - 0.11);
    m.floor(Model::band(out, wall, 1.5), FLOOR, 0.1, Mat::Concrete, Mat::Concrete);
    m
});

const DOOR: f32 = 6.35;
const BRICK: Ink = C(0x8a4634);
const STONE: Ink = C(0xb7ada0);
const WHITE: Ink = C(0xe2e0d8);
const GLASS: Ink = C(0x33424a);
const MEMBRANE: Ink = C(0xdcdbd4);
const DARK: Ink = C(0x2a2826);

fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let windows = [1.5, 3.95].map(|u| Gap::new(u, 0.5, [18.0, 19.9], 0.12));
    let door = Gap::new(DOOR, 0.5, [FLOOR, 19.9], 0.12);
    brickwork(
        s,
        BRICK,
        f,
        [0.0, 7.6],
        [FOOT, TOP],
        0.3,
        &[
            windows[0],
            windows[1],
            Gap {
                foot: FLOOR - 0.02,
                ..door
            },
        ],
    );
    for w in &windows {
        window(s, f, w);
    }
    // The door, with four panels and a light over it.
    slab(s, DARK, f, [door.u - 0.5, door.u + 0.5], [FLOOR, 19.92], [-0.24, -0.2]);
    slab(
        s,
        C(0x3d5a4c),
        f,
        [door.u - 0.44, door.u + 0.44],
        [FLOOR + 0.02, 19.25],
        [-0.2, -0.15],
    );
    slab(
        s,
        GLASS,
        f,
        [door.u - 0.42, door.u + 0.42],
        [19.35, 19.78],
        [-0.2, -0.17],
    );
    for u in [-0.21, 0.21] {
        for y in [[0.2, 0.85], [1.0, 1.85]] {
            slab(
                s,
                C(0x32493e),
                f,
                [door.u + u - 0.15, door.u + u + 0.15],
                [FLOOR + y[0], FLOOR + y[1]],
                [-0.15, -0.14],
            );
        }
    }
    slab(
        s,
        C(0xb09a55),
        f,
        [door.u - 0.38, door.u - 0.33],
        [18.15, 18.22],
        [-0.15, -0.08],
    );
    s.letters(Mat::Trim, "552", f.p(door.u, 20.15, 0.012), f.right, f.out, 0.02);
    // The other walls, each behind the corner of the one before.
    let sides = [
        (SITE.left(0.0), [-10.9, 0.0], vec![-1.7, -5.6, -8.9]),
        (SITE.right(7.6), [0.0, 7.6], vec![1.9, 5.4]),
        (SITE.behind(10.9), [-6.9, 0.0], vec![-4.9]),
        (SITE.right(6.9), [7.6, 10.9], vec![]),
        (SITE.behind(7.6), [-7.6, -6.9], vec![]),
    ];
    for (f, span, at) in sides {
        let holes: Vec<_> = at.into_iter().map(|u| Gap::new(u, 0.45, [18.3, 19.9], 0.12)).collect();
        brickwork(s, BRICK, f, span, [FOOT, TOP], 0.3, &holes);
        for w in &holes {
            window(s, f, w);
        }
    }
    // Bricks stepped out under the top of the front, in two rows and with teeth between them.
    slab(s, BRICK, f, [0.0, 7.6], [21.2, 21.32], [0.0, 0.06]);
    slab(s, BRICK, f, [-0.02, 7.62], [21.62, TOP], [0.0, 0.14]);
    for i in 0..19 {
        let u = 0.2 + 0.4 * i as f32;
        slab(s, BRICK, f, [u - 0.1, u + 0.1], [21.32, 21.62], [0.0, 0.1]);
    }
    // A pale coping on all the walls.
    for [u0, v0, u1, v1] in [
        [-0.04, -0.18, 7.64, 0.32],
        [-0.04, 0.32, 0.32, 10.6],
        [7.28, 0.32, 7.64, 7.64],
        [6.58, 7.64, 6.94, 10.6],
        [-0.04, 10.6, 6.94, 10.94],
    ] {
        SITE.cuboid(s, STONE, [u0, u1], [TOP, TOP + 0.08], [v0, v1]);
    }
    // The low hipped roof, on a flat edge that also covers the strip along the back.
    for plan in [[0.3, 0.3, 7.3, 7.3], [0.3, 7.3, 6.6, 10.6]] {
        SITE.cuboid(
            s,
            MEMBRANE,
            [plan[0], plan[2]],
            [EAVES - 0.1, EAVES],
            [plan[1], plan[3]],
        );
    }
    let (n, so, w, e) = (0.4, 6.55, 0.4, 9.5);
    let (a, b) = ([3.45, RIDGE, 3.9], [3.45, RIDGE, 7.6]);
    let y = EAVES + 0.01;
    let faces: [&[[f32; 3]]; 4] = [
        &[[n, y, w], [so, y, w], a],
        &[[so, y, w], [so, y, e], b, a],
        &[[so, y, e], [n, y, e], b],
        &[[n, y, e], [n, y, w], a, b],
    ];
    for face in faces {
        SITE.slope(s, [MEMBRANE, MEMBRANE], face);
    }
    for [u, v] in [[3.65, 2.1], [0.9, 6.8], [3.2, 8.4]] {
        drum(
            s,
            DARK,
            SITE.at(u, v).into(),
            (EAVES, 0.06),
            (RIDGE + 0.3, 0.06),
            8,
            0.0,
        );
    }
    // The chimney on the side to the lane.
    let [u0, v0, _, v1] = CHIMNEY;
    SITE.cuboid(s, BRICK, [u0, 0.35], [FOOT, TOP + 0.75], [v0, v1]);
    SITE.cuboid(
        s,
        STONE,
        [u0 - 0.05, 0.4],
        [TOP + 0.75, TOP + 0.85],
        [v0 - 0.05, v1 + 0.05],
    );
}

/// A sash window under a low arch, with a stone sill.
fn window(s: &mut Scene, f: Face, w: &Gap) {
    glazed(
        s,
        f,
        w,
        0.16,
        Sash {
            frame: WHITE,
            glass: GLASS,
            panes: [2, 1],
            blind: Some((C(0xcfc9ba), 0.45)),
        },
    );
    slab(
        s,
        STONE,
        f,
        [w.u - w.half - 0.08, w.u + w.half + 0.08],
        [w.foot - 0.13, w.foot + 0.01],
        [-0.12, 0.07],
    );
}
