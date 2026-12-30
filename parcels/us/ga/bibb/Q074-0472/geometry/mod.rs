//! 581 D.T. Walton Way: a low brick shop of about 1900 between the small park and the garden of the Walton Building. It stands empty,
//! and is closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `notes/dt-walton-way-509-581.md`
//! in the research cache.

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Bay, Coat, Gap, Levels, Sash, brickwork, glazed, shopfront, side},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0472"],
    address: "581 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the heights and the roof that falls to the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "The front, the plaster on the south side, the bare brick to the park, and the bollard",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026, and Street View of 2023, looked at only",
        },
        Evidence {
            what: "The back, which stands in the bank",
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
    at: Vec2::new(-307.0, 453.5),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(plan(), TOP)],

    contents: draw,
    ground: |_, _| {},
};

/// Its corners from the back on the south side: along the garden, up the street, and back along the park.
const CORNERS: [Vec2; 4] = [
    Vec2::new(-313.4, 457.3),
    Vec2::new(-301.95, 457.3),
    Vec2::new(-297.45, 450.25),
    Vec2::new(-313.2, 450.25),
];
const FOOT: f32 = 13.5;
const TOP: f32 = 20.3;
/// The top of the front, and the roof at the street and at the back.
const FRONT: f32 = 20.55;
const ROOF: [f32; 2] = [20.05, 19.6];
const BOLLARD: Vec2 = Vec2::new(-303.6, 460.6);

const BRICK: Ink = C(0x96452f);
const EDGE: Ink = C(0x7b3728);
const PLASTER: Ink = C(0xdcd6c6);
const METAL: Ink = C(0xc3c7c8);
const BOARD: Ink = C(0xe2d9c6);
const DARK: Ink = C(0x202224);
const BLIND: Ink = C(0xb4bfbd);

fn plan() -> Vec<[f32; 2]> {
    CORNERS.map(|p| p.to_array()).to_vec()
}

fn draw(s: &mut Scene) {
    front(s);
    for (i, paint) in [(0, PLASTER), (2, BRICK), (3, BRICK)] {
        let (f, long) = side(CORNERS[i], CORNERS[(i + 1) % 4]);
        brickwork(s, paint, f, [0.0, long], [FOOT, TOP], 0.3, &[]);
        slab(s, EDGE, f, [0.0, long], [TOP, TOP + 0.06], [-0.31, 0.02]);
    }
    for i in 0..4 {
        let (f, long) = side(CORNERS[i], CORNERS[(i + 1) % 4]);
        let inner = Face {
            out: -f.out,
            right: -f.right,
            at: f.p(0.0, 0.0, -0.3),
        };
        panel(s, BRICK, inner, [0.3 - long, -0.3], [ROOF[1], TOP], 0.0);
    }
    let high = |x: f32| ROOF[1] + (ROOF[0] - ROOF[1]) * ((x + 313.4) / 14.8).clamp(0.0, 1.0);
    let up: Vec<Vec3> = CORNERS.iter().map(|p| Vec3::new(p.x, high(p.x), p.y)).collect();
    sheet3(s, C(0xb9b6ad), &up, up[0] + Vec3::Y * 50.0);
    for [x, z] in [[-309.6, 452.2], [-305.3, 454.3]] {
        drum(
            s,
            C(0x9ea19f),
            [x, z],
            (high(x) - 0.1, 0.09),
            (high(x) + 0.35, 0.09),
            8,
            0.0,
        );
    }
    let y = map::ground(BOLLARD);
    drum(s, DARK, BOLLARD.into(), (y - 0.2, 0.085), (y + 0.82, 0.085), 12, 0.0);
    drum(s, DARK, BOLLARD.into(), (y + 0.82, 0.1), (y + 0.92, 0.07), 12, 0.0);
}

fn front(s: &mut Scene) {
    let (f, long) = side(CORNERS[1], CORNERS[2]);
    let window = Gap::new(0.95, 0.5, [15.3, 17.6], 0.0);
    let shop = Gap::new(4.2, 1.65, [14.8, 17.1], 0.0);
    brickwork(s, BRICK, f, [0.0, long], [FOOT, FRONT], 0.3, &[window, shop]);
    // The plaster of the side comes round the corner.
    slab(s, PLASTER, f, [0.0, 0.16], [FOOT, FRONT - 0.02], [-0.01, 0.03]);
    // The window has a blind, with a cooler in its top.
    let how = Sash {
        frame: METAL,
        glass: DARK,
        panes: [1, 1],
        blind: Some((BLIND, 1.0)),
    };
    glazed(s, f, &window, 0.16, how);
    slab(s, BOARD, f, [0.52, 1.38], [17.0, 17.52], [-0.15, -0.05]);
    slab(s, C(0xa59c8c), f, [0.62, 1.28], [17.08, 17.46], [-0.05, 0.22]);
    slab(s, C(0x6f6a60), f, [0.67, 1.23], [17.13, 17.41], [0.22, 0.225]);
    slab(s, EDGE, f, [0.4, 1.5], [15.18, 15.3], [-0.01, 0.06]);
    // Two show windows with a door between them, and the board with the number.
    slab(
        s,
        DARK,
        f,
        [shop.u - shop.half, shop.u + shop.half],
        [shop.foot, shop.top()],
        [-0.29, -0.26],
    );
    let coat = Coat {
        post: METAL,
        frame: METAL,
        field: BRICK,
        line: EDGE,
        rim: METAL,
        glass: BLIND,
    };
    let y = Levels {
        foot: shop.foot,
        sill: 15.35,
        bar: shop.top(),
        head: shop.top(),
    };
    shopfront(
        s,
        f,
        [shop.u - shop.half, -0.17],
        y,
        coat,
        &[
            (Bay::Glass, 1.1, -0.17),
            (Bay::Door, 1.1, -0.17),
            (Bay::Glass, 1.1, -0.17),
        ],
    );
    slab(s, BOARD, f, [2.5, 5.9], [17.1, 17.85], [-0.01, 0.06]);
    slab(s, METAL, f, [2.45, 5.95], [17.85, 17.92], [-0.01, 0.09]);
    s.letters(Mat::Charcoal, "581", f.p(4.2, 17.27, 0.068), f.right, f.out, 0.022);
    slab(s, C(0xaaa497), f, [3.3, 5.1], [FOOT, 14.8], [-0.01, 0.12]);
    // Four sunk panels, a row of bricks that stand out, and the metal on the top.
    for [a, b] in [[0.6, 1.65], [2.45, 3.8], [5.05, 6.1], [6.5, 7.35]] {
        slab(s, C(0x86402e), f, [a, b], [18.95, 19.3], [-0.01, 0.006]);
        slab(s, EDGE, f, [a, b], [19.3, 19.37], [-0.01, 0.03]);
    }
    for i in 0..26 {
        let u = 0.25 + 0.31 * i as f32;
        slab(s, BRICK, f, [u, u + 0.15], [19.68, 19.86], [-0.01, 0.07]);
    }
    slab(s, BRICK, f, [0.16, long], [19.86, 20.06], [-0.01, 0.08]);
    slab(s, EDGE, f, [0.16, long], [20.06, 20.3], [-0.01, 0.04]);
    slab(s, METAL, f, [-0.02, long + 0.02], [FRONT, FRONT + 0.1], [-0.33, 0.06]);
    let back = Face {
        out: -f.out,
        right: -f.right,
        at: f.p(0.0, 0.0, -0.31),
    };
    panel(s, BRICK, back, [0.3 - long, -0.3], [TOP - 0.05, FRONT], 0.0);
    // A small gray box to the right of the shop.
    slab(s, C(0xb8b5a8), f, [6.2, 6.42], [16.05, 16.3], [-0.01, 0.12]);
}
