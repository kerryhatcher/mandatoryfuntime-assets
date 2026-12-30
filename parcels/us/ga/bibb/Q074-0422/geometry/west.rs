//! What 552 and 566 Poplar Street share: bays of brown Roman brick, each with three arched windows under linked hoods,
//! a cornice on stone brackets, and a sloping edge of copper-coloured metal between piers with stone finials.

use crate::city::{
    Scene,
    world::{
        facade::*,
        house::Site,
        parcels::st_joseph_church::shapes::{
            Ink::{self, C},
            *,
        },
    },
};

pub const BRICK: Ink = C(0x97775c);
pub const DARK_BRICK: Ink = C(0x7f644e);
pub const STONE: Ink = C(0xcdbb9b);
pub const COPING: Ink = C(0x5f574d);
const COPPER: Ink = C(0x845a43);
const SEAM: Ink = C(0x6c4937);
const LEAD: Ink = C(0x8b959d);
const PANE: Ink = C(0x7d8f9c);

/// The heights that both share: the foot of the brick, the band under the windows, the shelf of the cornice, and the top.
pub const LINTEL: f32 = 2.7;
const BAND: [f32; 2] = [4.08, 4.3];
const SHELF: [f32; 2] = [8.32, 8.58];
pub const TOP: f32 = 9.45;
const HEADS: f32 = 6.6;
const OUT: f32 = 0.62;

/// One bay of the upper storey, between the piers at `a` and `b`.
pub fn arches(s: &mut Scene, site: &Site, [a, b]: [f32; 2], frame: Ink) {
    let f = site.facing(0.0);
    // Narrower windows in a narrower bay, so that the hoods still meet.
    let middle = (a + b) / 2.0;
    let apart = (((b - a) / 2.0 - 0.2) / 1.5).min(2.22);
    let half = (apart / 2.0 - 0.31).min(0.7);
    let hood = apart / 2.0 - half - 0.02;
    let spring = HEADS - half;
    let windows = [-1.0, 0.0, 1.0].map(|i| Gap::new(middle + i * apart, half, [BAND[1], HEADS], half));
    brickwork(s, BRICK, f, [a, b], [LINTEL, TOP], 0.32, &windows);
    slab(s, STONE, f, [a, b], BAND, [-0.1, 0.07]);
    // Bricks on end, and lines between the courses.
    slab(s, DARK_BRICK, f, [a, b], [LINTEL, LINTEL + 0.24], [0.0, 0.02]);
    for y in [3.12, 3.3, 3.48, 3.66, 3.84] {
        slab(s, DARK_BRICK, f, [a, b], [y, y + 0.02], [0.0, 0.008]);
    }
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.16,
            Sash {
                frame,
                glass: PANE,
                panes: [1, 1],
                blind: Some((C(0xb7bcbc), 0.45)),
            },
        );
        band(s, DARK_BRICK, f, &w.head(0.05), &w.head(hood - 0.09), [0.0, 0.03]);
        band(s, STONE, f, &w.head(hood - 0.09), &w.head(hood), [0.0, 0.08]);
        let top = w.top();
        prism(
            s,
            STONE,
            f,
            &[
                [w.u - 0.14, top - 0.02],
                [w.u + 0.14, top - 0.02],
                [w.u + 0.24, top + 0.78],
                [w.u - 0.24, top + 0.78],
            ],
            [0.0, 0.13],
        );
        slab(
            s,
            STONE,
            f,
            [w.u - 0.29, w.u + 0.29],
            [top + 0.78, top + 0.88],
            [0.0, 0.18],
        );
    }
    // Carved blocks where the arches meet, with leaves under them.
    let ends = [
        windows[0].u - apart / 2.0,
        windows[0].u + apart / 2.0,
        windows[1].u + apart / 2.0,
        windows[2].u + apart / 2.0,
    ];
    for u in ends {
        slab(
            s,
            STONE,
            f,
            [u - 0.19, u + 0.19],
            [spring - 0.12, spring + 0.03],
            [0.0, 0.11],
        );
        for (x, y) in [(-0.1, spring - 0.3), (0.1, spring - 0.3), (0.0, spring - 0.42)] {
            slab(s, STONE, f, [u + x - 0.065, u + x + 0.065], [y, y + 0.14], [0.0, 0.06]);
        }
        // The long brackets of the cornice are over them.
        for (y, d) in [([7.55, 7.75], 0.1), ([7.75, 7.98], 0.2), ([7.98, SHELF[0]], 0.42)] {
            slab(s, STONE, f, [u - 0.09, u + 0.09], y, [0.0, d]);
        }
    }
    slab(s, STONE, f, [a, b], [8.0, 8.06], [0.0, 0.05]);
    let count = ((b - a) / 0.37).round() as usize;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        if ends.iter().all(|e| (e - u).abs() > 0.17) {
            slab(s, STONE, f, [u - 0.07, u + 0.07], [8.12, SHELF[0]], [0.0, 0.3]);
        }
    }
    slab(s, STONE, f, [a - 0.12, b + 0.12], [SHELF[0], 8.44], [-0.1, OUT - 0.1]);
    slab(s, STONE, f, [a - 0.16, b + 0.16], [8.44, SHELF[1]], [-0.1, OUT]);
    // The metal slope over it, with its seams, and grey sheets at both ends.
    let (low, high) = (SHELF[1] - 0.01, TOP - 0.1);
    let edge = 0.32;
    let line = |u: f32, up: f32| [u, low + (high - low) * up, -(OUT - 0.05) * (1.0 - up) - 0.1 * up];
    site.slope(
        s,
        [COPPER; 2],
        &[
            line(a + edge, 0.0),
            line(b - edge, 0.0),
            line(b - edge, 1.0),
            line(a + edge, 1.0),
        ],
    );
    for (u, far) in [(a, a + edge), (b, b - edge)] {
        site.slope(
            s,
            [LEAD; 2],
            &[[u, low, 0.02], line(far, 0.0), line(far, 1.0), [u, high, 0.02]],
        );
    }
    let seams = ((b - a) / 0.42).round() as usize;
    for i in 1..seams {
        let u = a + edge + (b - a - 2.0 * edge) * i as f32 / seams as f32;
        let own = site.right(u);
        let (p, q) = (line(u, 0.0), line(u, 1.0));
        bar(s, SEAM, own, [p[2], p[1] + 0.01], [q[2], q[1]], 0.05, [-0.012, 0.012]);
    }
    slab(s, COPING, f, [a, b], [TOP - 0.12, TOP], [0.0, 0.12]);
    slab(s, COPING, f, [a, b], [TOP, TOP + 0.09], [-0.36, 0.14]);
}

/// A pier from the pavement to over the roof, with a carved shield, and a stone ball on its head.
pub fn pier(s: &mut Scene, site: &Site, [a, b]: [f32; 2], foot: f32) {
    let f = site.facing(0.0);
    let u = (a + b) / 2.0;
    slab(s, BRICK, f, [a, b], [foot, TOP], [-0.3, 0.1]);
    for i in 0..19 {
        let y = foot + 0.9 + (TOP - foot - 1.2) * i as f32 / 19.0;
        if !(2.85..3.7).contains(&y) {
            slab(s, DARK_BRICK, f, [a + 0.004, b - 0.004], [y, y + 0.02], [0.0, 0.108]);
        }
    }
    let shield = |y: f32| {
        [
            [u - 0.24, y + 0.72],
            [u - 0.27, y + 0.3],
            [u, y],
            [u + 0.27, y + 0.3],
            [u + 0.24, y + 0.72],
        ]
    };
    for y in [2.95, 8.55] {
        prism(s, STONE, f, &shield(y), [0.1, 0.2]);
        disc(s, STONE, f, [u, y + 0.42], 0.13, 0.25);
        for side in [-1.0, 1.0] {
            disc(s, STONE, f, [u + side * 0.24, y + 0.68], 0.09, 0.22);
        }
    }
    slab(s, COPING, f, [a - 0.05, b + 0.05], [TOP, TOP + 0.75], [-0.5, 0.18]);
    slab(s, STONE, f, [a - 0.1, b + 0.1], [TOP + 0.75, TOP + 0.87], [-0.55, 0.23]);
    let at = site.at(u, 0.16);
    lathe(
        s,
        STONE,
        [at.x, at.y],
        &[
            (TOP + 0.87, 0.34),
            (TOP + 1.1, 0.34),
            (TOP + 1.3, 0.27),
            (TOP + 1.42, 0.13),
            (TOP + 1.46, 0.0),
        ],
        12,
        0.0,
    );
}

/// An awning of black cloth between two places, from `high` down to `low`.
pub fn awning(s: &mut Scene, site: &Site, [a, b]: [f32; 2], [low, high]: [f32; 2], out: f32) {
    let cloth = C(0x1c1d21);
    let hem = low + 0.24;
    site.slope(
        s,
        [cloth, C(0x131417)],
        &[[a, hem, -out], [b, hem, -out], [b, high, -0.03], [a, high, -0.03]],
    );
    slab(s, cloth, site.facing(0.0), [a, b], [low, hem], [out - 0.02, out]);
    for (u, d) in [(a, [-0.02, 0.0]), (b, [0.0, 0.02])] {
        prism(
            s,
            cloth,
            site.right(u),
            &[[-0.03, low], [-out, low], [-out, hem], [-0.03, high]],
            d,
        );
    }
}

/// A roof with one ridge that runs in from the street, between two places across it.
pub fn ridged(s: &mut Scene, site: &Site, [a, b]: [f32; 2], [from, to]: [f32; 2], [eaves, ridge]: [f32; 2], ink: Ink) {
    let middle = (a + b) / 2.0;
    for u in [a, b] {
        site.slope(
            s,
            [ink; 2],
            &[
                [u, eaves, from],
                [middle, ridge, from],
                [middle, ridge, to],
                [u, eaves, to],
            ],
        );
    }
}
