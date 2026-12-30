//! 535 Poplar Street: a narrow old shop of pinkish brick, long a hair salon, that stands alone between two car parks.
//!
//! Its own axes have `u` to the east along Poplar Street, from the corner by the car park at 543, and `v` in from the
//! street to the north. Heights are above the lab's floor, 103.0 m above sea level. It is closed: no picture shows its
//! inside. Sources are in `docs/research/poplar-st-535.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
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
    numbers: &["R073-0342"],
    address: "535 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the wider part at the back, the slope of the roof, and the heights of the walls",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: concrete top, stone bands, three windows, green cornice, white boards, sign, slanting shop window",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 3 December 2019, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "How far the shop window and the door stand back",
            known: Known::Measured,
            from: "The assessor's sketch, which gives the open porch its shape",
        },
        Evidence {
            what: "The side walls on the car parks, and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(124.4, 280.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 7.9), (SITE.plan(WING), 7.5)],

    contents: |s| {
        front(s);
        rest(s);
    },
    ground: |_, _| {},
};

/// How far the door stands back.
const RECESS: f32 = 1.25;
/// The part at the back that is wider to the east.
const WING: [f32; 4] = [7.0, 30.5, 7.9, 37.85];
static ROW: Row = Row {
    wide: 7.0,
    rear: 37.85,
    foot: -3.6,
    stoop: -2.42,
    roof: [7.75, 6.45],
    over: 0.85,
    doorways: &[([0.42, 6.62], [4.75, 6.12], RECESS)],
};

const BRICK: Ink = C(0x9a5f52);
const STONE: Ink = C(0xc4b290);
const GREEN: Ink = C(0x2f7a5e);
const PALE: Ink = C(0x58a084);
const WHITE: Ink = C(0xd3d2ce);
const STEEL: Ink = C(0xb4b8ba);
const GLASS: Ink = C(0x2b343c);
const CONCRETE: Ink = C(0x8d8f88);
/// The top of the front, and the head of the shop window.
const TOP: f32 = 8.82;
const HEAD: f32 = 0.12;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(121.0, 299.05, 0.0));

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    let windows = [1.45, 3.5, 5.55].map(|u| Gap::new(u, 0.68, [3.68, 5.95], 0.0));
    brickwork(s, BRICK, f, [0.02, wide], [2.9, 7.9], 0.3, &windows);
    for w in &windows {
        casing(s, STEEL, f, w, 0.07);
        glazed(
            s,
            f,
            &w.inset(0.07),
            0.15,
            Sash {
                frame: STEEL,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        slab(s, STONE, f, [w.u - 0.86, w.u + 0.86], [5.96, 6.32], [-0.05, 0.045]);
    }
    // Bands of stone under the windows, between their heads, and higher up.
    slab(s, STONE, f, [0.0, wide + 0.02], [3.44, 3.67], [-0.05, 0.07]);
    for u in [[0.0, 0.59], [2.31, 2.64], [4.36, 4.69], [6.41, wide + 0.02]] {
        slab(s, STONE, f, u, [5.86, 6.06], [-0.05, 0.03]);
    }
    slab(s, STONE, f, [0.0, wide + 0.02], [6.98, 7.18], [-0.05, 0.035]);
    // The top of concrete in long blocks, with streaks.
    slab(s, CONCRETE, f, [0.0, wide + 0.02], [7.9, TOP], [-0.3, 0.05]);
    for i in 1..5 {
        let u = wide * i as f32 / 5.0;
        slab(
            s,
            C(0x6b6e69),
            f,
            [u - 0.015, u + 0.015],
            [7.92, TOP - 0.02],
            [0.05, 0.057],
        );
    }
    for (u, tall) in [
        (0.5, 0.5),
        (1.1, 0.3),
        (2.2, 0.6),
        (3.3, 0.4),
        (4.7, 0.65),
        (5.2, 0.3),
        (6.4, 0.55),
    ] {
        slab(
            s,
            C(0x767972),
            f,
            [u, u + 0.09],
            [TOP - tall, TOP - 0.02],
            [0.05, 0.055],
        );
    }
    // The green cornice, held by a scroll at each end.
    slab(s, GREEN, f, [0.02, wide], [2.3, 2.9], [-0.3, 0.06]);
    for (y, d) in [
        ([2.34, 2.42], 0.1),
        ([2.66, 2.76], 0.16),
        ([2.76, 2.9], 0.24),
        ([2.9, 3.02], 0.34),
        ([3.02, 3.1], 0.42),
    ] {
        slab(
            s,
            if d > 0.3 { PALE } else { GREEN },
            f,
            [0.38, wide - 0.36],
            y,
            [0.06, d],
        );
    }
    for u in [[-0.01, 0.38], [wide - 0.36, wide + 0.03]] {
        slab(s, PALE, f, u, [2.96, 3.2], [-0.3, 0.44]);
        slab(s, GREEN, f, u, [2.42, 2.96], [0.06, 0.26]);
        for i in 0..3 {
            let a = u[0] + 0.05 + 0.1 * i as f32;
            slab(s, PALE, f, [a, a + 0.06], [2.28, 2.9], [0.26, 0.33]);
        }
    }
    // White boards over the shop and at its sides.
    slab(s, WHITE, f, [0.02, wide], [HEAD, 2.3], [-0.3, 0.03]);
    for u in [[0.02, 0.42], [6.62, wide]] {
        slab(s, WHITE, f, u, [ROW.foot, HEAD], [-0.3, 0.03]);
    }
    for u in [2.3, 4.6] {
        slab(
            s,
            C(0xb9b8b4),
            f,
            [u - 0.008, u + 0.008],
            [HEAD + 0.02, 2.28],
            [0.03, 0.036],
        );
    }
    let [a, b, low, high] = [1.25, 4.45, 0.68, 1.95];
    slab(s, C(0x4f8f80), f, [a, b], [low, high], [0.03, 0.07]);
    slab(
        s,
        C(0xe2e1dd),
        f,
        [a + 0.05, b - 0.05],
        [low + 0.05, high - 0.05],
        [0.07, 0.085],
    );
    s.letters(Mat::Metal, "HOUSE OF", f.p(2.4, 1.6, 0.1), f.right, f.out, 0.045);
    s.letters(Mat::Metal, "JOHNSON", f.p(3.1, 1.05, 0.1), f.right, f.out, 0.058);
    s.letters(Mat::Gold, "535", f.p(2.85, 0.42, 0.045), f.right, f.out, 0.034);
    slab(s, C(0x3c3f42), f, [5.55, 5.85], [1.6, 1.75], [0.03, 0.2]);
    shop(s, f);
}

/// The window slants back to the door, under a flat white ceiling.
fn shop(s: &mut Scene, f: Face) {
    let far = RECESS + 0.14;
    let y = HEAD - 0.02;
    SITE.slope(
        s,
        [WHITE; 2],
        &[[0.42, y, 0.02], [6.62, y, 0.02], [6.12, y, far], [4.75, y, far]],
    );
    let levels = Levels {
        foot: ROW.stoop - 0.02,
        sill: -1.75,
        bar: y - 0.03,
        head: y - 0.03,
    };
    let coat = Coat {
        post: STEEL,
        frame: STEEL,
        field: C(0x23433a),
        line: C(0x2d5448),
        rim: STEEL,
        glass: GLASS,
    };
    let part = |k: f32| -0.08 - (RECESS - 0.08) * k / 4.0;
    let bays = [1.0, 2.0, 3.0, 4.0].map(|k| (Bay::Glass, 4.33 / 4.0, part(k)));
    shopfront(s, f, [0.42, part(0.0)], levels, coat, &bays);
    let door = Levels { bar: -0.2, ..levels };
    shopfront(
        s,
        f,
        [4.75, -RECESS],
        door,
        Coat {
            field: GLASS,
            line: STEEL,
            ..coat
        },
        &[
            (Bay::Tall, 0.12, -RECESS),
            (Bay::Door, 1.13, -RECESS),
            (Bay::Tall, 0.12, -RECESS),
        ],
    );
    // Wood on the other side.
    let (p, q) = (f.p(6.12, 0.0, -RECESS), f.p(6.62, 0.0, -0.02));
    let own = Face {
        at: p,
        right: (q - p).normalize(),
        out: (q - p).normalize().cross(glam::Vec3::Y),
    };
    let long = p.distance(q);
    slab(s, C(0x6b4128), own, [0.02, long], [levels.foot, y - 0.02], [-0.12, 0.0]);
    for i in 1..6 {
        let u = long * i as f32 / 6.0;
        slab(
            s,
            C(0x4e2e1c),
            own,
            [u - 0.008, u + 0.008],
            [levels.foot + 0.04, y - 0.04],
            [0.0, 0.006],
        );
    }
    // Tall blinds behind the glass, as they show from the street.
    let (p, q) = (f.p(0.42, 0.0, part(0.0)), f.p(4.75, 0.0, -RECESS));
    let along = (q - p).normalize();
    let glass = Face {
        at: p,
        right: along,
        out: along.cross(glam::Vec3::Y),
    };
    let long = p.distance(q);
    for i in 0..34 {
        let u = 1.35 + 0.09 * i as f32;
        if u < long - 0.1 && (0..5).all(|k| (u + 0.03 - long * k as f32 / 4.0).abs() > 0.09) {
            slab(s, C(0xa9adac), glass, [u, u + 0.06], [-1.62, -0.05], [-0.035, -0.02]);
        }
    }
    slab(s, M(Mat::SignGlow), f, [3.9, 4.3], [y - 0.09, y - 0.03], [-0.55, -0.25]);
}

/// The roof, the sides, the back, and the wider part behind.
fn rest(s: &mut Scene) {
    let old = C(0x8a4a3c);
    let (cap, frame) = (C(0x8d8f88), C(0x9da09c));
    let windows = [2.0, 5.0].map(|u| Gap::new(-u, 0.5, [2.6, 4.4], 0.0));
    ROW.draw(
        s,
        &SITE,
        &Paints {
            brick: old,
            cap,
            roof: C(0xc2c3c0),
            frame,
            glass: GLASS,
        },
        TOP - 0.02,
        &windows,
    );
    let back = SITE.behind(ROW.rear);
    slab(s, old, back, [0.31 - ROW.wide, -0.02], [6.64, 7.3], [-0.3, -0.01]);
    slab(s, cap, back, [0.31 - ROW.wide, -0.02], [7.3, 7.36], [-0.32, 0.03]);
    slab(s, C(0x5a5f62), back, [-3.9, -2.9], [ROW.foot, 0.3], [0.0, 0.05]);
    let [u0, v0, u1, v1] = WING;
    SITE.cuboid(s, old, [u0 + 0.01, u1], [ROW.foot, 7.2], [v0, v1 - 0.02]);
    SITE.cuboid(s, cap, [u0 + 0.05, u1 + 0.03], [7.2, 7.27], [v0 - 0.03, v1]);
    // Three round vents and an air conditioner on the roof.
    for [u, v] in [[3.8, 8.2], [3.9, 20.0], [4.0, 31.6]] {
        let at = SITE.at(u, v);
        let y = ROW.at(v);
        drum(s, C(0x9da2a4), [at.x, at.y], (y - 0.1, 0.35), (y + 0.55, 0.35), 12, 0.0);
        drum(s, C(0x8a8f91), [at.x, at.y], (y + 0.55, 0.5), (y + 0.75, 0.15), 12, 0.0);
    }
    for [u, v] in [[5.6, 13.6], [5.9, 26.7]] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - 0.45, u + 0.45],
            [y - 0.1, y + 0.8],
            [v - 0.4, v + 0.4],
        );
    }
}
