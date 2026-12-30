//! 955 Washington Avenue: a white wooden house of two storeys with a wide gable to the street, trimmed in green and dark red,
//! mostly hidden by trees. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-955.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, leaf, siding, window},
            kit::Model,
            outdoors::{self},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0318"],
    address: "955 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its porch, the wing behind, the deck at the back, and their roofs",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front as far as the trees let it show: boards, green trim with brackets, red window frames, porch with pale posts, door at the east, bench, brick walk",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Places and panes of the windows of the front and the eastern side, diamond louver in the gable, capitals and brackets of the porch, dentils, dark board by the door, worn paint, trees and hedge in front",
            known: Known::Seen,
            from: "The owner's photos IMG_7456 and 7466 of 28 December 2026. Places worked out from corners in the picture, to about 0.3 m; the trees to about 1 m",
        },
        Evidence {
            what: "Vents on the roof",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.8 m",
        },
        Evidence {
            what: "The windows of the western side, which is made like the eastern, and those of the wing and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "That the red-brown level part behind the house is a wooden deck",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-605.5, 355.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(MAIN), TOP),
            (SITE.plan(WING), 33.6),
            (SITE.plan(DECK), DECK_TOP + 1.0),
            (SITE.plan(PORCH), 31.5),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| s.lay(tile, Mat::RedPaver, &SITE.plan(WALK), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-604.8, 366.5, -27.0));

const WHITE: Ink = C(0xe6e7e2);
const GREEN: Ink = C(0x5f8478);
const PALE: Ink = C(0xa9bdb5);
const WINE: Ink = C(0x5b2428);
const ROOF: Ink = C(0x5b544e);
const DECKING: Ink = C(0x84503c);
const WALLS: [Ink; 4] = [WHITE, C(0xcfd1cb), PALE, C(0x8c5a48)];
const PAINT: Paint = Paint {
    trim: WINE,
    shade: C(0x43191d),
    shutter: GREEN,
};
const PANES: Sash = Sash {
    panes: [4, 3],
    shutters: false,
    cornice: true,
};

const MAIN: [f32; 4] = [1.0, 0.3, 7.9, 12.3];
const WING: [f32; 4] = [1.1, 12.3, 7.0, 19.4];
const DECK: [f32; 4] = [0.7, 19.4, 7.1, 26.4];
const DECK_TOP: f32 = 27.75;
const PORCH: [f32; 4] = [1.0, -1.6, 7.9, 0.3];
/// Below the lowest ground, which falls 3 m to the back.
const FOOT: f32 = 23.2;
const FLOOR: f32 = 28.1;
const EAVES: f32 = 34.95;
const TOP: f32 = 37.8;
const RIDGE: f32 = 4.45;
const DOOR: f32 = 6.75;
const POSTS: [f32; 5] = [1.15, 2.97, 5.31, 7.17, 7.75];
/// The windows along both sides.
const BESIDE: [f32; 2] = [2.55, 10.4];

/// The clipped hedge west of them.
const HEDGE: [[f32; 2]; 2] = [[-4.6, -3.6], [-2.4, -3.6]];
/// The brick walk from the pavement to the steps.
const WALK: [f32; 4] = [6.0, -5.2, 7.5, -2.1];
const BENCH: [f32; 2] = [2.5, -0.15];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, SITE.plan(MAIN), FOOT, EAVES - 0.05);
    m.solid(Mat::Trim, SITE.plan(WING), FOOT, 30.7);
    m.solid(
        Mat::Bark,
        SITE.plan([DECK[0] + 0.15, DECK[1], DECK[2] - 0.15, DECK[3] - 0.15]),
        FOOT,
        DECK_TOP - 0.2,
    );
    m.floor(SITE.plan(PORCH), FLOOR, 0.15, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::RedBrick,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.1, PORCH[3]]),
        25.5,
        FLOOR - 0.14,
    );
    let (foot, head) = (SITE.at(DOOR, PORCH[1] - 0.6), SITE.at(DOOR, PORCH[1]));
    flight(&mut m, foot, head, 1.6, [map::ground(foot), FLOOR], Mat::RedBrick);
    // Nobody steps off the porch where it is open.
    let [u0, v0, u1, v1] = PORCH;
    for (a, b) in [
        ([u0, v1], [u0, v0]),
        ([u0, v0], [DOOR - 0.8, v0]),
        ([DOOR + 0.8, v0], [u1, v0]),
        ([u1, v0], [u1, v1]),
    ] {
        m.edge(SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), 0.06, 25.5, FLOOR + 0.6);
    }
    m
});

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    deck(s);
    let [a, b] = HEDGE;
    for i in 0..6 {
        let t = i as f32 / 5.0;
        outdoors::shrub(
            s,
            SITE.at(a[0] + 0.3 + (b[0] - a[0] - 0.6) * t, a[1]),
            0.5,
            Mat::DarkLeaf,
        );
    }
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    siding(s, WALLS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, EAVES - 0.1]);
    for u in [1.87, 4.3, 6.8] {
        window(s, &PAINT, f, [u, 0.42], [32.3, 34.1], PANES);
    }
    for u in [2.06, 4.06] {
        window(s, &PAINT, f, [u, 0.42], [28.45, 30.5], PANES);
    }
    // A dark board hangs beside the door.
    slab(s, C(0x23211f), f, [4.93, 5.27], [28.6, 29.9], [0.0, 0.04]);
    slab(
        s,
        PALE,
        f,
        [DOOR - 0.62, DOOR + 0.62],
        [FLOOR, FLOOR + 2.6],
        [0.0, 0.05],
    );
    leaf(s, f, [DOOR, 0.46], [FLOOR, FLOOR + 2.05], [WINE, C(0x43191d)]);
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.46, DOOR + 0.46],
        [FLOOR + 2.15, FLOOR + 2.5],
        0.056,
    );
    // The boards in the gable.
    let half = (MAIN[2] - MAIN[0]) / 2.0;
    let fall = (TOP - EAVES) / (half + 0.55);
    for i in 0..22 {
        let y = EAVES + i as f32 * 0.13;
        let wide = ((TOP - 0.1 - y) / fall).min(half);
        if wide > 0.1 {
            slab(
                s,
                C(0xcfd1cb),
                f,
                [RIDGE - wide, RIDGE + wide],
                [y - 0.012, y],
                [0.004, 0.02],
            );
        }
    }
    louver(s, f);
}

/// The diamond of slats in the gable.
fn louver(s: &mut Scene, f: Face) {
    let ([u, y], half) = ([4.2, 36.2], 0.62);
    let diamond = |half: f32| [[u - half, y], [u, y - half], [u + half, y], [u, y + half]];
    poly(s, C(0xc9c3ae), f, &diamond(half), 0.045);
    poly(s, C(0x6f7678), f, &diamond(half - 0.14), 0.05);
    for i in -4..=4 {
        let up = i as f32 * 0.1;
        let wide = half - 0.15 - up.abs();
        slab(
            s,
            C(0xb9bdbb),
            f,
            [u - wide, u + wide],
            [y + up - 0.025, y + up + 0.025],
            [0.05, 0.07],
        );
    }
}

fn sides(s: &mut Scene) {
    let y = [FOOT, 27.6, EAVES - 0.1];
    let (west, east) = (SITE.left(MAIN[0]), SITE.right(MAIN[2]));
    siding(s, WALLS, west, [-MAIN[3], -MAIN[1]], y);
    siding(s, WALLS, east, [MAIN[1], MAIN[3]], y);
    siding(
        s,
        WALLS,
        SITE.behind(MAIN[3]),
        [-MAIN[2], -MAIN[0]],
        [30.5, 30.6, EAVES - 0.1],
    );
    for v in BESIDE {
        for y in [[32.4, 34.1], [28.8, 30.7]] {
            window(s, &PAINT, west, [-v, 0.42], y, PANES);
            window(s, &PAINT, east, [v, 0.42], y, PANES);
        }
    }
    let y = [FOOT, 27.3, 30.7];
    let (west, east, back) = (SITE.left(WING[0]), SITE.right(WING[2]), SITE.behind(WING[3]));
    siding(s, WALLS, west, [-WING[3], -WING[1]], y);
    siding(s, WALLS, east, [WING[1], WING[3]], y);
    siding(s, WALLS, back, [-WING[2], -WING[0]], y);
    for v in [14.2, 17.4] {
        window(s, &PAINT, west, [-v, 0.42], [28.5, 30.0], PANES);
        window(s, &PAINT, east, [v, 0.42], [28.5, 30.0], PANES);
    }
    // A door to the deck, and a window beside it.
    slab(s, PALE, back, [-3.1, -1.9], [DECK_TOP, DECK_TOP + 2.2], [0.0, 0.05]);
    leaf(s, back, [-2.5, 0.46], [DECK_TOP, DECK_TOP + 2.05], [WINE, C(0x43191d)]);
    window(s, &PAINT, back, [-5.3, 0.42], [28.6, 30.0], PANES);
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = PORCH;
    let edge = v0 + 0.13;
    let f = SITE.facing(edge);
    for u in POSTS {
        SITE.cuboid(
            s,
            PALE,
            [u - 0.08, u + 0.08],
            [FLOOR, 30.75],
            [edge - 0.08, edge + 0.08],
        );
        for y in [FLOOR, 30.5] {
            SITE.cuboid(s, PALE, [u - 0.11, u + 0.11], [y, y + 0.14], [edge - 0.11, edge + 0.11]);
        }
        for way in [-1.0, 1.0] {
            let end = u + way * 0.36;
            // The two posts beside the door stand too close for brackets between them.
            let crowded = POSTS.iter().any(|&other| other != u && (other - end).abs() < 0.3);
            if end > u0 && end < u1 && !crowded {
                bar(
                    s,
                    GREEN,
                    f,
                    [u + way * 0.07, 30.38],
                    [end, 30.72],
                    0.07,
                    [-0.025, 0.025],
                );
            }
        }
    }
    SITE.cuboid(s, PALE, [u0, u1], [30.75, 31.02], [v0 + 0.03, v0 + 0.23]);
    // The row of small blocks under the eaves.
    let front = SITE.facing(v0 + 0.03);
    for i in 0..((u1 - u0) / 0.2) as usize {
        let u = u0 + 0.1 + i as f32 * 0.2;
        slab(s, GREEN, front, [u - 0.045, u + 0.045], [30.9, 31.01], [0.0, 0.1]);
    }
    for u in [u0 + 0.1, u1 - 0.1] {
        SITE.cuboid(s, PALE, [u - 0.1, u + 0.1], [30.75, 31.02], [v0 + 0.23, v1]);
    }
    SITE.cuboid(s, GREEN, [u0 - 0.22, u1 + 0.22], [31.02, 31.13], [v0 - 0.22, v1]);
    SITE.slope(
        s,
        [ROOF, GREEN],
        &[
            [u0 - 0.25, 31.19, v0 - 0.25],
            [u1 + 0.25, 31.19, v0 - 0.25],
            [u1 + 0.25, 31.5, v1],
            [u0 - 0.25, 31.5, v1],
        ],
    );
    // A dark bench of slats against the wall.
    let ([u, v], wood) = (BENCH, C(0x3a2c25));
    for i in 0..4 {
        let near = v - 0.24 + i as f32 * 0.12;
        SITE.cuboid(
            s,
            wood,
            [u - 0.75, u + 0.75],
            [FLOOR + 0.42, FLOOR + 0.45],
            [near, near + 0.09],
        );
    }
    for i in 0..3 {
        let y = FLOOR + 0.55 + i as f32 * 0.13;
        SITE.cuboid(s, wood, [u - 0.75, u + 0.75], [y, y + 0.09], [v + 0.22, v + 0.25]);
    }
    for end in [u - 0.68, u + 0.68] {
        SITE.cuboid(
            s,
            wood,
            [end - 0.03, end + 0.03],
            [FLOOR, FLOOR + 0.42],
            [v - 0.22, v + 0.2],
        );
        SITE.cuboid(
            s,
            wood,
            [end - 0.03, end + 0.03],
            [FLOOR + 0.42, FLOOR + 0.9],
            [v + 0.25, v + 0.29],
        );
    }
}

fn roofs(s: &mut Scene) {
    let over = 0.55;
    let [u0, v0, u1, v1] = MAIN;
    SITE.gable(
        s,
        [ROOF, GREEN, WHITE],
        [u0 - over, v0 - over, u1 + over, v1 + 0.4],
        true,
        [EAVES, TOP],
        over,
    );
    let half = (u1 - u0) / 2.0 + over;
    let fall = (TOP - EAVES) / half;
    // The green edge of the gable, with a row of small brackets under it.
    let f = SITE.facing(v0);
    for way in [-1.0, 1.0] {
        bar(
            s,
            GREEN,
            f,
            [RIDGE + way * half, EAVES - 0.14],
            [RIDGE, TOP - 0.13],
            0.26,
            [over - 0.05, over],
        );
        bar(
            s,
            PALE,
            f,
            [RIDGE + way * (half - 0.1), EAVES - 0.3],
            [RIDGE, TOP - 0.42],
            0.24,
            [0.02, 0.07],
        );
        for i in 0..13 {
            let off = 0.2 + i as f32 * 0.29;
            let y = TOP - off * fall - 0.2;
            slab(
                s,
                GREEN,
                f,
                [RIDGE + way * off - 0.045, RIDGE + way * off + 0.045],
                [y - 0.22, y],
                [0.07, over - 0.07],
            );
        }
    }
    let [u0, v0, u1, v1] = WING;
    SITE.gable(
        s,
        [ROOF, GREEN, WHITE],
        [u0 - 0.35, v0 - 0.3, u1 + 0.35, v1 + 0.35],
        true,
        [30.75, 33.5],
        0.35,
    );
    for [x, z] in [[-606.4, 353.0], [-605.3, 355.1], [-604.4, 357.1], [-603.2, 359.4]] {
        let u = (Vec2::new(x, z) - SITE.0.origin).dot(SITE.0.u);
        let y = TOP - (u - RIDGE).abs() * fall;
        lathe(
            s,
            C(0x44403c),
            [x, z],
            &[(y - 0.1, 0.06), (y + 0.3, 0.06), (y + 0.31, 0.1), (y + 0.38, 0.02)],
            8,
            0.0,
        );
    }
}

fn deck(s: &mut Scene) {
    let [u0, v0, u1, v1] = DECK;
    SITE.cuboid(s, DECKING, [u0, u1], [DECK_TOP - 0.2, DECK_TOP], [v0 + 0.01, v1]);
    let boards = ((v1 - v0) / 0.3) as usize;
    for i in 1..boards {
        let v = v0 + i as f32 * 0.3;
        SITE.cuboid(
            s,
            C(0x6c3f2f),
            [u0 + 0.02, u1 - 0.02],
            [DECK_TOP, DECK_TOP + 0.004],
            [v - 0.02, v + 0.02],
        );
    }
    balusters(
        s,
        DECKING,
        &SITE,
        &[
            [u0 + 0.08, v0 + 0.05],
            [u0 + 0.08, v1 - 0.08],
            [u1 - 0.08, v1 - 0.08],
            [u1 - 0.08, v0 + 0.05],
        ],
        DECK_TOP,
    );
}

#[test]
fn a_visitor_can_walk_to_the_door_and_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [DOOR, -5.6],
        [-1.0, -5.0, 9.4, 28.0],
        &[
            ("the door", [DOOR, -0.5], FLOOR),
            ("the porch", [4.4, -0.8], FLOOR),
            ("the back", [4.0, 27.2], map::ground(SITE.at(4.0, 27.2))),
        ],
    );
}
