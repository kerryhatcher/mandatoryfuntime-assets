//! 524 Poplar Street: two storeys of brick painted cream, with two broad windows over a set-back door.
//!
//! Its own axes have `u` to the west along Poplar Street from number 516, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/poplar-st-524.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{
        facade::*,
        house::Site,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0374"],
    address: "524 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the slope of the roof and the raised part at its front, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: sunk panel, two windows with keys, ledge, shop front with wooden doors set back",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 5 December 2019, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The back wall",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(142.0, 370.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.02, 0.0, ROW.wide, ROW.rear]), 8.0)],

    contents: |s| {
        front(s);
        ROW.draw(
            s,
            &SITE,
            &Paints {
                brick: C(0x8d5b49),
                cap: C(0x98938a),
                roof: C(0xc6c7c4),
                frame: TAUPE,
                glass: GLASS,
            },
            7.95,
            &[2.2, 5.4].map(|u| Gap::new(-u, 0.6, [2.0, 4.0], 0.0)),
        );
        slab(
            s,
            C(0x4b5258),
            SITE.behind(ROW.rear),
            [-4.3, -3.2],
            [-3.3, -1.0],
            [0.0, 0.05],
        );
        // What stands up behind the front on the west, and the machines on the roof.
        SITE.cuboid(s, C(0xb4b2a9), [5.0, 7.25], [6.6, 8.15], [1.2, 5.6]);
        for [u, v] in [[2.4, 12.0], [2.4, 14.0], [4.6, 22.0]] {
            let y = ROW.at(v);
            SITE.cuboid(
                s,
                C(0x8f9391),
                [u - 0.4, u + 0.4],
                [y - 0.05, y + 0.85],
                [v - 0.4, v + 0.4],
            );
        }
    },
    ground: |_, _| {},
};

/// How far the doors stand back.
const RECESS: f32 = 1.4;
static ROW: Row = Row {
    wide: 7.6,
    rear: 31.9,
    foot: -4.0,
    stoop: -3.0,
    roof: [7.0, 5.6],
    over: 0.3,
    doorways: &[([1.62, 5.28], [1.72, 5.18], RECESS)],
};

const CREAM: Ink = C(0xcdc9bc);
const SHADE: Ink = C(0xb3ae9f);
const TAUPE: Ink = C(0x6f625c);
const DARK_TAUPE: Ink = C(0x574c48);
const PINK: Ink = C(0xb39a8e);
const GLASS: Ink = C(0x37424a);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(146.0, 353.75, 180.0));

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    let windows = [(2.05, 1.27), (5.55, 1.2)].map(|(u, half)| Gap::new(u, half, [2.2, 4.72], 0.18));
    brickwork(s, CREAM, f, [0.02, wide], [1.5, 7.9], 0.3, &windows);
    slab(s, SHADE, f, [0.0, wide], [7.9, 8.0], [-0.34, 0.06]);
    for (y, d) in [(6.6, 0.05), (6.75, 0.1), (6.9, 0.15), (7.55, 0.05)] {
        slab(s, CREAM, f, [0.02, wide], [y, y + 0.09], [0.0, d]);
    }
    // Pilasters round two sunk panels.
    for (a, b) in [(0.02, 0.55), (3.5, 4.12), (wide - 0.53, wide)] {
        slab(s, CREAM, f, [a, b], [1.62, 6.1], [0.0, 0.07]);
        slab(s, SHADE, f, [a, b], [5.85, 5.93], [0.0, 0.1]);
    }
    slab(s, CREAM, f, [0.02, wide], [6.1, 6.6], [0.0, 0.07]);
    for w in &windows {
        casing(s, TAUPE, f, w, 0.12);
        let inner = w.inset(0.12);
        glazed(
            s,
            f,
            &inner,
            0.17,
            Sash {
                frame: PINK,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        // A broad post in the middle, a bar under the top panes, and curtains.
        slab(
            s,
            TAUPE,
            f,
            [w.u - 0.12, w.u + 0.12],
            [inner.foot, w.spring],
            [-0.16, -0.04],
        );
        for side in [-1.0, 1.0] {
            let (p, q) = (w.u + side * 0.13, w.u + side * inner.half);
            slab(s, PINK, f, [p.min(q), p.max(q)], [4.02, 4.12], [-0.16, -0.05]);
            for u in [p + side * 0.14, q - side * 0.16] {
                slab(
                    s,
                    C(0xa9b7bd),
                    f,
                    [u - 0.12, u + 0.12],
                    [inner.foot + 0.08, 4.0],
                    [-0.166, -0.155],
                );
            }
        }
        hood(s, CREAM, f, w, 0.14, 0.0, 0.03);
        prism(
            s,
            TAUPE,
            f,
            &[
                [w.u - 0.1, 4.95],
                [w.u + 0.1, 4.95],
                [w.u + 0.13, 5.38],
                [w.u - 0.13, 5.38],
            ],
            [0.0, 0.1],
        );
        slab(s, TAUPE, f, [w.u - 0.19, w.u + 0.19], [5.38, 5.46], [0.0, 0.14]);
    }
    shop(s, f);
}

fn shop(s: &mut Scene, f: Face) {
    let wide = ROW.wide;
    slab(s, TAUPE, f, [0.02, wide], [0.72, 1.3], [-0.3, 0.06]);
    slab(s, DARK_TAUPE, f, [0.02, wide], [0.95, 1.0], [0.06, 0.09]);
    slab(s, TAUPE, f, [0.0, wide], [1.3, 1.42], [-0.3, 0.2]);
    slab(s, C(0xb9bcbd), f, [0.0, wide], [1.42, 1.5], [-0.3, 0.27]);
    // The ceiling over the doors.
    slab(s, TAUPE, f, [0.05, wide - 0.05], [0.66, 0.72], [-RECESS - 0.3, -0.02]);
    let coat = Coat {
        post: TAUPE,
        frame: TAUPE,
        field: TAUPE,
        line: DARK_TAUPE,
        rim: PINK,
        glass: C(0x46545c),
    };
    let y = Levels {
        foot: -3.02,
        sill: -2.72,
        bar: -0.3,
        head: 0.66,
    };
    let set = -0.08;
    shopfront(
        s,
        f,
        [0.06, set],
        y,
        coat,
        &[
            (Bay::Glass, 0.78, set),
            (Bay::Glass, 0.78, set),
            (Bay::Blind, 0.1, -RECESS),
        ],
    );
    let wood = Coat {
        frame: C(0x5f3626),
        field: C(0x46545c),
        line: C(0x44261b),
        rim: C(0x5f3626),
        ..coat
    };
    shopfront(s, f, [1.72, -RECESS], y, coat, &[(Bay::Glass, 0.85, -RECESS)]);
    shopfront(s, f, [2.57, -RECESS], y, wood, &[(Bay::Pair, 1.75, -RECESS)]);
    shopfront(
        s,
        f,
        [4.32, -RECESS],
        y,
        coat,
        &[(Bay::Glass, 0.86, -RECESS), (Bay::Blind, 0.1, set)],
    );
    shopfront(
        s,
        f,
        [5.28, set],
        y,
        coat,
        &[
            (Bay::Glass, 0.75, set),
            (Bay::Glass, 0.75, set),
            (Bay::Glass, 0.76, set),
        ],
    );
    // A lantern beside the door.
    slab(s, C(0x2a2724), f, [1.52, 1.62], [-0.9, -0.6], [set + 0.05, 0.08]);
}
