//! The Macon Pharmacy building, 598 D.T. Walton Way: a brick building of 1914 of two storeys, painted dark red, with a short
//! side cut across the corner where D.T. Walton Way meets Cotton Avenue. It is closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/macon-pharmacy.md`.

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, Sash, brickwork, cloth, glazed, side},
            outdoors::{self, rect, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0652"],
    address: "598 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the heights, the ledge over the ground floor on the south side, and what stands on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The bed, the walk to the side door and the air conditioners on the south side",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025",
        },
        Evidence {
            what: "The corner up to the sign over its window: dark red paint on the brick, the window with pale frames, the sign board and the black awning round the corner",
            known: Known::Seen,
            from: "Photo by Duane and Tracy Marsteller of 20 November 2021 (hmdb.org, marker 186812); sizes to about 0.4 m",
        },
        Evidence {
            what: "Everything else on the walls: the windows upstairs and on the south and east sides, and the doors",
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
    at: Vec2::new(-291.0, 493.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(plan(), TOP)],

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Mulch, &rect(GARDEN), 1);
        s.lay(tile, Mat::Concrete, &rect(WALK), 1);
        s.lay(tile, Mat::Lawn, &rect(LAWN), 1);
    },
};

/// Its corners: where it meets 590, the two ends of the short side, south-east, and north-east.
pub const CORNERS: [Vec2; 5] = [
    Vec2::new(-303.5, 489.2),
    Vec2::new(-306.9, 494.3),
    Vec2::new(-305.7, 496.6),
    Vec2::new(-280.4, 496.6),
    Vec2::new(-280.4, 489.2),
];
pub const FOOT: f32 = 12.0;
const TOP: f32 = 24.2;
const ROOF: f32 = 23.5;
/// The ledge on the south side.
const LEDGE: [f32; 2] = [19.7, 19.9];

/// On the map: the bed along the south side, the walk to the side door, and the grass beyond it.
const GARDEN: [f32; 4] = [-305.0, 496.6, -289.4, 497.75];
const WALK: [f32; 4] = [-286.9, 496.6, -285.0, 499.0];
const LAWN: [f32; 4] = [-284.9, 496.6, -282.1, 497.9];
const BED: [[f32; 2]; 4] = [[-305.0, 496.7], [-305.0, 497.8], [-289.4, 497.8], [-289.4, 496.7]];
const COOLERS: [Vec2; 2] = [Vec2::new(-288.7, 497.25), Vec2::new(-287.65, 497.25)];

fn plan() -> Vec<[f32; 2]> {
    CORNERS.map(|p| p.to_array()).to_vec()
}

const BRICK: Ink = C(0x6f2f2b);
const EDGE: Ink = C(0x7c3833);
const PALE: Ink = C(0xcfc6b4);
const GLASS: Ink = C(0x2c3236);
const BLACK: Ink = C(0x17181b);
const BOARD: Ink = C(0x3b4247);
const COPING: Ink = C(0xc9cbc6);
const DARK: Ink = C(0x202224);

/// A shop window with a bar near its head and a brick sill.
fn shop(s: &mut Scene, f: Face, w: &Gap) {
    let (a, b, bar) = (w.u - w.half, w.u + w.half, w.top() - 1.05);
    slab(s, GLASS, f, [a, b], [w.foot, w.top()], [-0.24, -0.2]);
    for u in [[a, a + 0.12], [b - 0.12, b], [w.u - 0.05, w.u + 0.05]] {
        slab(s, PALE, f, u, [w.foot, w.top()], [-0.2, -0.08]);
    }
    for y in [
        [w.foot, w.foot + 0.1],
        [bar - 0.06, bar + 0.06],
        [w.top() - 0.1, w.top()],
    ] {
        for u in [[a + 0.12, w.u - 0.05], [w.u + 0.05, b - 0.12]] {
            slab(s, PALE, f, u, y, [-0.2, -0.1]);
        }
    }
    slab(
        s,
        EDGE,
        f,
        [a - 0.05, b + 0.05],
        [w.foot - 0.2, w.foot + 0.01],
        [-0.1, 0.08],
    );
}

fn upstairs(s: &mut Scene, f: Face, w: &Gap) {
    glazed(
        s,
        f,
        w,
        0.16,
        Sash {
            frame: PALE,
            glass: GLASS,
            panes: [1, 1],
            blind: Some((C(0xb9b4a6), 0.5)),
        },
    );
    slab(
        s,
        EDGE,
        f,
        [w.u - w.half - 0.08, w.u + w.half + 0.08],
        [w.foot - 0.13, w.foot + 0.01],
        [-0.12, 0.07],
    );
}

fn door(s: &mut Scene, f: Face, w: &Gap) {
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
        [w.u - w.half + 0.06, w.u + w.half - 0.06],
        [w.foot + 0.02, w.foot + 2.1],
        [-0.2, -0.15],
    );
    slab(
        s,
        GLASS,
        f,
        [w.u - w.half + 0.2, w.u + w.half - 0.2],
        [w.foot + 0.9, w.foot + 1.95],
        [-0.15, -0.14],
    );
    slab(
        s,
        GLASS,
        f,
        [w.u - w.half + 0.06, w.u + w.half - 0.06],
        [w.foot + 2.18, w.top() - 0.06],
        [-0.2, -0.17],
    );
}

fn draw(s: &mut Scene) {
    let window = |u: f32, half: f32| Gap::new(u, half, [15.65, 18.85], 0.0);
    let above = |u: f32| Gap::new(u, 0.5, [20.55, 22.5], 0.15);
    let way = side(CORNERS[0], CORNERS[1]);
    let corner = side(CORNERS[1], CORNERS[2]);
    let avenue = side(CORNERS[2], CORNERS[3]);
    let back = side(CORNERS[3], CORNERS[4]);
    let party = side(CORNERS[4], CORNERS[0]);
    let walls: [((Face, f32), Vec<Gap>, Vec<Gap>, Vec<Gap>); 5] = [
        (
            way,
            vec![window(4.0, 1.4)],
            [1.6, 4.4].map(above).to_vec(),
            vec![Gap::new(1.5, 0.55, [14.95, 18.0], 0.0)],
        ),
        (corner, vec![window(1.4, 0.85)], vec![above(1.3)], vec![]),
        (
            avenue,
            vec![window(2.6, 1.3), window(6.2, 1.3)],
            (0..8).map(|i| above(1.9 + 3.05 * i as f32)).collect(),
            vec![Gap::new(19.75, 0.55, [13.25, 16.0], 0.0)],
        ),
        (
            back,
            vec![],
            [1.8, 5.4].map(above).to_vec(),
            vec![Gap::new(3.6, 0.55, [12.72, 15.4], 0.0)],
        ),
        (party, vec![], vec![], vec![]),
    ];
    for ((f, long), shops, upper, doors) in walls {
        let holes: Vec<_> = shops.iter().chain(&upper).chain(&doors).copied().collect();
        brickwork(s, BRICK, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
        shops.iter().for_each(|w| shop(s, f, w));
        upper.iter().for_each(|w| upstairs(s, f, w));
        doors.iter().for_each(|w| door(s, f, w));
        slab(s, COPING, f, [-0.02, long + 0.02], [TOP, TOP + 0.08], [-0.33, 0.05]);
        panel(
            s,
            BRICK,
            Face {
                out: -f.out,
                right: -f.right,
                at: f.p(0.0, 0.0, -0.3),
            },
            [0.3 - long, -0.3],
            [ROOF, TOP],
            0.0,
        );
    }
    // Rows of brick stepped out under the top, on the sides to the streets.
    for (f, long) in [way, corner, avenue] {
        for (y, out) in [([23.1, 23.25], 0.06), ([23.55, 23.75], 0.08), ([23.75, 23.95], 0.13)] {
            slab(s, EDGE, f, [0.0, long], y, [0.0, out]);
        }
    }
    // The sign board, without the words of whoever is there, and the awning round the corner.
    let (f, _) = corner;
    slab(s, BLACK, f, [0.3, 2.35], [19.1, 20.1], [0.0, 0.05]);
    slab(s, BOARD, f, [0.36, 2.29], [19.16, 20.04], [0.05, 0.07]);
    cloth(s, BLACK, way.0, [0.5, way.1 - 0.1], [18.95, 17.75, 17.35], 1.2);
    slab(s, EDGE, avenue.0, [0.6, avenue.1 - 0.4], LEDGE, [0.0, 0.5]);
    // The roof, and what stands on it.
    let corners = plan();
    let up: Vec<Vec3> = corners.iter().map(|&[x, z]| Vec3::new(x, ROOF, z)).collect();
    sheet3(s, C(0xb4b6b2), &up, up[0] + Vec3::Y * 50.0);
    cube(s, C(0x9a9d9b), [-304.4, -300.6], [ROOF, ROOF + 0.12], [493.9, 495.5]);
    for ([x, z], half, tall) in [([-292.9, 490.3], 0.35, 0.6), ([-286.0, 492.8], 0.45, 0.5)] {
        cube(
            s,
            C(0x8b8e8e),
            [x - half, x + half],
            [ROOF, ROOF + tall],
            [z - half, z + half],
        );
    }
    // On the south side: the brick edge of the bed, its shrubs, and two air conditioners.
    for w in BED.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        for (a, b) in outdoors::pieces(&[a, b], 1.5) {
            let (along, middle) = ((b - a).normalize(), (a + b) / 2.0);
            let y = (map::ground(a) + map::ground(b)) / 2.0;
            block(
                s,
                EDGE,
                Vec3::new(middle.x, y, middle.y),
                Vec3::new(along.x, 0.0, along.y),
                Vec3::new(a.distance(b) + 0.14, 0.4, 0.15),
            );
        }
    }
    for i in 0..5 {
        shrub(s, Vec2::new(-303.2 + 2.6 * i as f32, 497.2), 0.45, Mat::DarkLeaf);
    }
    for i in 0..3 {
        shrub(s, Vec2::new(-291.6 + 0.75 * i as f32, 497.25), 0.33, Mat::FreshLeaf);
    }
    for p in COOLERS {
        let y = map::ground(p);
        cube(
            s,
            C(0xa9aca8),
            [p.x - 0.42, p.x + 0.42],
            [y - 0.3, y + 0.85],
            [p.y - 0.42, p.y + 0.42],
        );
        drum(s, DARK, p.into(), (y + 0.85, 0.34), (y + 0.88, 0.34), 14, 0.0);
    }
}
