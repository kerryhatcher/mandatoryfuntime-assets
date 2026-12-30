//! 590 and 594 D.T. Walton Way: two low brick shops under one roof, against the north side of the Macon Pharmacy building.
//! The Macon Black Pages has its office at 590. They are closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/black-pages.md`. The tests are with those of 598.

use glam::{Vec2, Vec3};

use super::{
    dt_walton_way_598::{CORNERS as NEXT, FOOT},
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{
    city::{
        world::{
            facade::{Bay, Coat, Gap, Levels, brickwork, shopfront, side},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0463", "Q074-0651"],
    address: "590 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the heights, the roof that falls to the east, and what stands on it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Bare red brick on the side to the car park",
            known: Known::Seen,
            from: "The top of that wall in the county aerial photo of 2025",
        },
        Evidence {
            what: "Both shop fronts, and the windows and doors on the other sides: no photo of them was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modelled, as no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-289.0, 485.0),

    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(plan(), TOP)],

    contents: draw,
    ground: |_, _| {},
};

/// Its corners: north-west, south-west and south-east, where it meets 598, and north-east.
const CORNERS: [Vec2; 4] = [Vec2::new(-297.7, 480.6), NEXT[0], NEXT[4], Vec2::new(-280.4, 480.6)];
const TOP: f32 = 21.4;
/// The roof at the street and at the back.
const ROOF: [f32; 2] = [21.1, 20.4];
const COOLER: Vec2 = Vec2::new(-288.9, 479.95);

fn plan() -> Vec<[f32; 2]> {
    CORNERS.map(|p| p.to_array()).to_vec()
}

const BRICK: Ink = C(0x8a4636);
const EDGE: Ink = C(0x7a3c2f);
const COPING: Ink = C(0xd9dad5);
const PALE: Ink = C(0xd6d2c6);
const DARK: Ink = C(0x202224);

fn draw(s: &mut Scene) {
    // The two shop fronts, each with a door in its middle.
    let (f, long) = side(CORNERS[0], CORNERS[1]);
    let shops = [2.75, 7.7].map(|u| Gap::new(u, 2.1, [14.9, 18.3], 0.0));
    brickwork(s, BRICK, f, [0.0, long], [FOOT, TOP], 0.3, &shops);
    for (w, frame) in shops.iter().zip([C(0x2f4a3c), C(0x3a3f45)]) {
        slab(
            s,
            DARK,
            f,
            [w.u - w.half, w.u + w.half],
            [w.foot, w.top()],
            [-0.29, -0.26],
        );
        let coat = Coat {
            post: frame,
            frame,
            field: PALE,
            line: frame,
            rim: frame,
            glass: C(0x2f3a40),
        };
        shopfront(
            s,
            f,
            [w.u - w.half, -0.18],
            Levels {
                foot: w.foot,
                sill: 15.55,
                bar: 17.35,
                head: w.top(),
            },
            coat,
            &[
                (Bay::Glass, 1.6, -0.18),
                (Bay::Door, 1.0, -0.18),
                (Bay::Glass, 1.6, -0.18),
            ],
        );
        slab(s, PALE, f, [w.u - w.half, w.u + w.half], [18.55, 19.25], [0.0, 0.06]);
    }
    for (y, out) in [([20.2, 20.35], 0.05), ([20.75, 20.95], 0.08)] {
        slab(s, EDGE, f, [0.0, long], y, [0.0, out]);
    }
    // The back and the side to the car park.
    for (i, holes) in [
        (
            2,
            vec![
                Gap::new(2.2, 0.55, [12.75, 15.1], 0.0),
                Gap::new(6.0, 0.5, [16.3, 17.8], 0.0),
            ],
        ),
        (
            3,
            vec![
                Gap::new(4.0, 0.5, [16.8, 18.2], 0.0),
                Gap::new(9.5, 0.5, [16.8, 18.2], 0.0),
            ],
        ),
    ] {
        let (f, long) = side(CORNERS[i], CORNERS[(i + 1) % 4]);
        brickwork(s, BRICK, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
        for w in &holes {
            slab(
                s,
                DARK,
                f,
                [w.u - w.half, w.u + w.half],
                [w.foot, w.top()],
                [-0.24, -0.2],
            );
            slab(
                s,
                PALE,
                f,
                [w.u - w.half + 0.07, w.u + w.half - 0.07],
                [w.foot + 0.03, w.top() - 0.07],
                [-0.2, -0.16],
            );
            if w.foot > 14.0 {
                slab(
                    s,
                    C(0x2f3a40),
                    f,
                    [w.u - w.half + 0.14, w.u + w.half - 0.14],
                    [w.foot + 0.1, w.top() - 0.14],
                    [-0.16, -0.15],
                );
            }
        }
    }
    for i in [0, 2, 3] {
        let (f, long) = side(CORNERS[i], CORNERS[(i + 1) % 4]);
        slab(s, COPING, f, [0.0, long], [TOP, TOP + 0.07], [-0.33, 0.04]);
        panel(
            s,
            BRICK,
            Face {
                out: -f.out,
                right: -f.right,
                at: f.p(0.0, 0.0, -0.3),
            },
            [0.3 - long, -0.3],
            [ROOF[1], TOP],
            0.0,
        );
    }
    let high = |x: f32| ROOF[1] + (ROOF[0] - ROOF[1]) * ((-280.4 - x) / 23.1).clamp(0.0, 1.0);
    let up: Vec<Vec3> = CORNERS.iter().map(|p| Vec3::new(p.x, high(p.x), p.y)).collect();
    sheet3(s, C(0xe2dfd6), &up, up[0] + Vec3::Y * 50.0);
    // Two hatches and three vents.
    for ([x, z], half) in [([-286.5, 483.3], 0.5), ([-294.2, 485.6], 0.35)] {
        cube(
            s,
            C(0xcfcdc5),
            [x - half, x + half],
            [high(x) - 0.1, high(x) + 0.25],
            [z - half, z + half],
        );
    }
    for [x, z] in [[-283.9, 483.9], [-283.8, 486.5], [-284.5, 487.8]] {
        drum(
            s,
            C(0x9ea19f),
            [x, z],
            (high(x) - 0.1, 0.28),
            (high(x) + 0.5, 0.28),
            12,
            0.0,
        );
        drum(s, DARK, [x, z], (high(x) + 0.5, 0.36), (high(x) + 0.65, 0.2), 12, 0.0);
    }
    let y = map::ground(COOLER);
    cube(
        s,
        C(0xa9aca8),
        [COOLER.x - 0.42, COOLER.x + 0.42],
        [y - 0.3, y + 0.85],
        [COOLER.y - 0.42, COOLER.y + 0.42],
    );
}
