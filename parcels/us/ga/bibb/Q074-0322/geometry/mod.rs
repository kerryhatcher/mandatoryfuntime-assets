//! 923 Washington Avenue: a red brick house of two storeys with its steep gable to the street, a red metal roof and a
//! cream porch, used as an office. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-923.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, leaf, window},
            kit::Model,
            outdoors::{self, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0322"],
    address: "923 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its cross gable, chimneys, porch, the low part behind and the gallery at the east",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick, windows with their stones, louvre, porch with posts and rail, double doors, steps, walk, beds with iron fences on brick, lamp, and the hedges to the west, which stand on the lot of 939",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Place of the walk between the beds",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Windows of the sides and the back, and how the gallery at the east is made",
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
    at: Vec2::new(-553.0, 332.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(MAIN), TOP),
            (SITE.plan(REAR), 30.4),
            (SITE.plan(GALLERY), 30.2),
            (SITE.plan(PORCH), 30.9),
        ]
    },

    contents: draw,
    ground: lay,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-555.2, 340.0, -19.0));

const BRICK: Ink = M(Mat::RedBrick);
const CREAM: Ink = C(0xd9cba4);
const STONE: Ink = C(0xd8ccb2);
const ROOF: Ink = C(0x8c2f2f);
const IRON: Ink = C(0x1f2022);
const PAINT: Paint = Paint {
    trim: CREAM,
    shade: C(0xb8aa84),
    shutter: C(0xe9e8e2),
};
const PANES: Sash = Sash {
    panes: [2, 3],
    shutters: false,
    cornice: false,
};

const MAIN: [f32; 4] = [0.35, 1.0, 8.75, 17.3];
/// The gable across the house, a little out from both its sides.
const ACROSS: [f32; 4] = [0.22, 6.5, 8.88, 11.5];
const REAR: [f32; 4] = [0.35, 17.3, 8.75, 20.5];
/// The open gallery along the eastern side.
const GALLERY: [f32; 4] = [8.75, 8.6, 10.3, 20.0];
const PORCH: [f32; 4] = [0.5, -1.4, 8.5, 1.0];
/// Below the lowest ground, which falls nearly 4 m to the back.
const FOOT: f32 = 21.8;
const FLOOR: f32 = 27.4;
const EAVES: f32 = 33.4;
const TOP: f32 = 37.8;
const RIDGE: f32 = 4.55;
const DOOR: f32 = 2.3;
const POSTS: [f32; 5] = [0.7, 1.15, 3.6, 6.1, 8.3];
/// The walk from the pavement to the steps.
const WALK: [f32; 4] = [1.6, -6.6, 2.95, -2.5];
/// The iron fences on brick kerbs round the two beds, open toward the house.
const FENCES: [[[f32; 2]; 4]; 2] = [
    [[-1.15, -3.6], [-1.15, -6.75], [1.4, -6.6], [1.4, -3.6]],
    [[3.15, -3.6], [3.15, -6.55], [5.9, -6.35], [5.9, -3.6]],
];
const LAMP: [f32; 2] = [3.45, -4.3];
/// Rounded bushes in the beds, with their size.
const BUSHES: [([f32; 2], f32); 7] = [
    ([-0.4, -4.6], 0.6),
    ([0.6, -5.2], 0.6),
    ([-0.5, -2.2], 0.7),
    ([4.3, -5.4], 0.6),
    ([5.1, -4.4], 0.6),
    ([4.9, -2.4], 0.6),
    ([7.0, -2.3], 0.6),
];
/// Clipped hedges to the west: the ends of their middles, their width and height.
const HEDGES: [([[f32; 2]; 2], f32, f32); 2] = [
    ([[-12.2, -3.8], [-1.9, -3.85]], 1.4, 1.25),
    ([[-11.6, -8.0], [-2.9, -7.4]], 0.5, 0.32),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let brick = Mat::RedBrick;
    m.solid(brick, SITE.plan(MAIN), FOOT, EAVES - 0.05);
    m.solid(brick, SITE.plan(ACROSS), FOOT, EAVES - 0.06);
    m.solid(
        brick,
        SITE.plan([REAR[0] + 0.02, REAR[1], REAR[2] - 0.02, REAR[3]]),
        FOOT,
        30.15,
    );
    m.floor(SITE.plan(PORCH), FLOOR, 0.16, Mat::Slate, Mat::Pine);
    m.solid(
        brick,
        SITE.plan([PORCH[0] + 0.12, PORCH[1] + 0.12, PORCH[2] - 0.12, PORCH[3]]),
        24.5,
        FLOOR - 0.15,
    );
    let (foot, head) = (SITE.at(DOOR, PORCH[1] - 1.3), SITE.at(DOOR, PORCH[1]));
    flight(&mut m, foot, head, 1.7, [map::ground(foot), FLOOR], Mat::Concrete);
    // The gallery stands on posts, as high as the main floor.
    let [_, v0, u1, v1] = GALLERY;
    m.show(Mat::Pine, SITE.plan(GALLERY), FLOOR - 0.2, FLOOR);
    for i in 0..5 {
        let p = SITE.at(u1 - 0.1, v0 + 0.1 + i as f32 * (v1 - v0 - 0.2) / 4.0);
        m.solid(Mat::Trim, outdoors::post_plan(p, 0.07), map::ground(p) - 0.3, 29.95);
    }
    m
});

/// A line cut in so many pieces.
fn halves(a: [f32; 2], b: [f32; 2], count: usize) -> impl Iterator<Item = ([f32; 2], [f32; 2])> {
    let at = move |i: usize| Vec2::from(a).lerp(b.into(), i as f32 / count as f32).to_array();
    (0..count).map(move |i| (at(i), at(i + 1)))
}

/// A window under a flat arch of pale stone, with a raised stone at its middle and both its ends.
fn opening(s: &mut Scene, f: Face, u: f32, half: f32, y: [f32; 2]) {
    window(s, &PAINT, f, [u, half], y, PANES);
    let top = y[1] + 0.12;
    prism(
        s,
        STONE,
        f,
        &[
            [u - half - 0.12, top],
            [u + half + 0.12, top],
            [u + half + 0.12, top + 0.12],
            [u, top + 0.2],
            [u - half - 0.12, top + 0.12],
        ],
        [0.0, 0.07],
    );
    for at in [-half - 0.1, 0.0, half + 0.1] {
        slab(
            s,
            STONE,
            f,
            [u + at - 0.08, u + at + 0.08],
            [top - 0.04, top + 0.3],
            [0.0, 0.1],
        );
    }
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    gallery(s);
    grounds(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    for u in [2.35, 5.4, 7.15] {
        opening(s, f, u, 0.45, [31.35, 33.1]);
    }
    for u in [5.4, 7.15] {
        opening(s, f, u, 0.42, [FLOOR + 0.35, 29.75]);
    }
    // The louvre in the gable, under a round head.
    let (u, half) = (RIDGE, 0.42);
    let outline = |more: f32| {
        let mut line = arch(u, half + more, 35.3, half + more, 8);
        line.extend([[u + half + more, 34.35 - more], [u - half - more, 34.35 - more]]);
        line
    };
    prism(s, STONE, f, &outline(0.12), [0.0, 0.05]);
    poly(s, C(0x6f6446), f, &outline(0.0), 0.056);
    for i in 0..9 {
        let y = 34.4 + i as f32 * 0.14;
        let wide = if y > 35.3 {
            (half * half - (y - 35.3).powi(2)).max(0.0).sqrt()
        } else {
            half
        } - 0.03;
        if wide > 0.05 {
            slab(s, C(0xb7a878), f, [u - wide, u + wide], [y, y + 0.07], [0.056, 0.085]);
        }
    }
    // Dark double doors under a row of glass.
    slab(
        s,
        CREAM,
        f,
        [DOOR - 0.88, DOOR + 0.88],
        [FLOOR, FLOOR + 2.75],
        [0.0, 0.05],
    );
    for way in [-1.0, 1.0] {
        leaf(
            s,
            f,
            [DOOR + way * 0.37, 0.355],
            [FLOOR, FLOOR + 2.15],
            [C(0x1f262b), C(0x151a1e)],
        );
    }
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.72, DOOR + 0.72],
        [FLOOR + 2.25, FLOOR + 2.65],
        0.056,
    );
    s.letters(
        Mat::Charcoal,
        "923",
        SITE.facing(PORCH[1] + 0.05).p(DOOR, 30.2, 0.006),
        f.right,
        f.out,
        0.016,
    );
}

fn sides(s: &mut Scene) {
    let (west, east) = (SITE.left(MAIN[0]), SITE.right(MAIN[2]));
    for v in [3.6, 14.4] {
        opening(s, west, -v, 0.42, [31.35, 33.0]);
        opening(s, west, -v, 0.42, [FLOOR + 0.5, 29.75]);
        opening(s, east, v, 0.42, [31.35, 33.0]);
    }
    opening(s, east, 3.6, 0.42, [FLOOR + 0.5, 29.75]);
    let (west, east) = (SITE.left(ACROSS[0]), SITE.right(ACROSS[2]));
    let middle = (ACROSS[1] + ACROSS[3]) / 2.0;
    for off in [-1.1, 1.1] {
        opening(s, west, -middle + off, 0.42, [31.35, 33.0]);
        opening(s, west, -middle + off, 0.42, [FLOOR + 0.5, 29.75]);
        opening(s, east, middle + off, 0.42, [31.35, 33.0]);
    }
    let back = SITE.behind(REAR[3]);
    for u in [-7.0, -2.2] {
        opening(s, back, u, 0.42, [FLOOR + 0.5, 29.3]);
    }
    opening(s, SITE.behind(MAIN[3]), -RIDGE, 0.42, [31.35, 33.0]);
    let ground = map::ground(SITE.at(4.6, REAR[3] + 0.4));
    slab(
        s,
        CREAM,
        back,
        [-5.15, -4.05],
        [ground - 0.1, ground + 2.15],
        [0.0, 0.055],
    );
    leaf(
        s,
        back,
        [-4.6, 0.45],
        [ground, ground + 2.05],
        [C(0x1f262b), C(0x151a1e)],
    );
}

fn porch(s: &mut Scene) {
    let edge = PORCH[1] + 0.15;
    let [u0, v0, u1, v1] = PORCH;
    let f = SITE.facing(edge);
    for u in POSTS {
        SITE.cuboid(
            s,
            CREAM,
            [u - 0.09, u + 0.09],
            [FLOOR, 30.05],
            [edge - 0.09, edge + 0.09],
        );
        for y in [FLOOR + 0.05, FLOOR + 0.95, 29.5] {
            SITE.cuboid(
                s,
                C(0xb8aa84),
                [u - 0.115, u + 0.115],
                [y, y + 0.08],
                [edge - 0.115, edge + 0.115],
            );
        }
        for way in [-1.0, 1.0] {
            let end = u + way * 0.42;
            if end > POSTS[0] && end < POSTS[4] && !(u < 1.0 && way > 0.0) && !((u - POSTS[1]).abs() < 0.1 && way < 0.0)
            {
                bar(s, CREAM, f, [u + way * 0.08, 29.62], [end, 30.02], 0.09, [-0.03, 0.03]);
            }
        }
    }
    SITE.cuboid(s, CREAM, [u0, u1], [30.05, 30.35], [v0 + 0.05, v0 + 0.25]);
    for u in [u0 + 0.1, u1 - 0.1] {
        SITE.cuboid(s, CREAM, [u - 0.1, u + 0.1], [30.05, 30.35], [v0 + 0.25, v1]);
    }
    SITE.cuboid(s, CREAM, [u0 - 0.25, u1 + 0.25], [30.35, 30.47], [v0 - 0.25, v1]);
    // Its red roof is nearly flat and falls to the street.
    SITE.slope(
        s,
        [ROOF, CREAM],
        &[
            [u0 - 0.28, 30.53, v0 - 0.28],
            [u1 + 0.28, 30.53, v0 - 0.28],
            [u1 + 0.28, 30.95, v1],
            [u0 - 0.28, 30.95, v1],
        ],
    );
    balusters(
        s,
        CREAM,
        &SITE,
        &[[POSTS[2] + 0.09, edge], [POSTS[4] - 0.09, edge]],
        FLOOR,
    );
    for u in [POSTS[0], POSTS[4]] {
        balusters(s, CREAM, &SITE, &[[u, edge + 0.09], [u, v1]], FLOOR);
    }
}

fn roofs(s: &mut Scene) {
    let over = 0.4;
    let ink = [ROOF, CREAM, BRICK];
    let [u0, v0, u1, v1] = MAIN;
    SITE.gable(
        s,
        ink,
        [u0 - over, v0 - over, u1 + over, v1 + over],
        true,
        [EAVES - 0.02, TOP],
        over,
    );
    let [u0, v0, u1, v1] = ACROSS;
    SITE.gable(
        s,
        ink,
        [u0 - over, v0 - over, u1 + over, v1 + over],
        false,
        [EAVES, 36.45],
        over,
    );
    // Boards along the edges of the front gable.
    let f = SITE.facing(MAIN[1]);
    let half = (MAIN[2] - MAIN[0]) / 2.0 + over;
    for way in [-1.0, 1.0] {
        bar(
            s,
            CREAM,
            f,
            [RIDGE + way * half, EAVES - 0.14],
            [RIDGE, TOP - 0.12],
            0.24,
            [over - 0.05, over],
        );
    }
    // Two chimneys, each with a corbelled head and a cap of metal.
    for [u, v, top] in [[7.6, 4.6, 37.9], [5.6, 11.6, 39.0]] {
        SITE.chimney(s, BRICK, [u, v], [0.32, 0.42], [EAVES, top]);
        SITE.cuboid(
            s,
            C(0x7c8286),
            [u - 0.4, u + 0.4],
            [top + 0.18, top + 0.22],
            [v - 0.5, v + 0.5],
        );
        for (a, b) in [(-0.34, -0.44), (0.34, -0.44), (-0.34, 0.44), (0.34, 0.44)] {
            SITE.cuboid(
                s,
                C(0x7c8286),
                [u + a - 0.02, u + a + 0.02],
                [top - 0.02, top + 0.18],
                [v + b - 0.02, v + b + 0.02],
            );
        }
    }
    let [u0, v0, u1, v1] = REAR;
    SITE.slope(
        s,
        [ROOF, CREAM],
        &[
            [u0 - 0.2, 30.6, v0],
            [u1 + 0.02, 30.6, v0],
            [u1 + 0.02, 30.18, v1 + 0.3],
            [u0 - 0.2, 30.18, v1 + 0.3],
        ],
    );
}

fn gallery(s: &mut Scene) {
    let [u0, v0, u1, v1] = GALLERY;
    SITE.slope(
        s,
        [ROOF, CREAM],
        &[
            [u0, 30.3, v0],
            [u1 + 0.2, 30.02, v0],
            [u1 + 0.2, 30.02, v1 + 0.2],
            [u0, 30.3, v1 + 0.2],
        ],
    );
    SITE.cuboid(s, CREAM, [u1 - 0.17, u1 - 0.03], [29.75, 29.95], [v0, v1]);
    balusters(s, CREAM, &SITE, &[[u1 - 0.1, v0], [u1 - 0.1, v1]], FLOOR);
}

fn grounds(s: &mut Scene) {
    let ground = |[u, v]: [f32; 2]| map::ground(SITE.at(u, v));
    for line in FENCES {
        for w in line.windows(2) {
            for (a, b) in halves(w[0], w[1], 2) {
                let (f, half) = SITE.between(a, b);
                let y = ground(a).max(ground(b));
                slab(s, C(0x9b4a34), f, [-half, half], [y - 0.6, y + 0.26], [-0.12, 0.12]);
                // Iron hoops between two rails.
                for h in [0.36, 0.74] {
                    slab(s, IRON, f, [-half, half], [y + h, y + h + 0.025], [-0.012, 0.012]);
                }
                let count = (half * 2.0 / 0.16).round().max(1.0) as usize;
                for i in 0..=count {
                    let u = -half + 2.0 * half * i as f32 / count as f32;
                    slab(
                        s,
                        IRON,
                        f,
                        [u - 0.008, u + 0.008],
                        [y + 0.26, y + 0.86],
                        [-0.008, 0.008],
                    );
                    if i % 2 == 0 && i < count {
                        slab(
                            s,
                            IRON,
                            f,
                            [u, u + 2.0 * half / count as f32],
                            [y + 0.85, y + 0.87],
                            [-0.008, 0.008],
                        );
                    }
                }
            }
        }
    }
    for (i, ([u, v], size)) in BUSHES.into_iter().enumerate() {
        shrub(
            s,
            SITE.at(u, v),
            size,
            if i % 3 == 2 { Mat::DarkLeaf } else { Mat::FreshLeaf },
        );
    }
    for ([a, b], wide, tall) in HEDGES {
        for (p, q) in halves(a, b, 5) {
            let (f, half) = SITE.between(p, q);
            let y = ground(p);
            slab(
                s,
                M(Mat::DarkLeaf),
                f,
                [-half - 0.01, half + 0.01],
                [y - 0.5, y + tall],
                [-wide / 2.0, wide / 2.0],
            );
        }
    }
    // A black lamp on a post, with a small round blue sign.
    let (p, y) = (SITE.at(LAMP[0], LAMP[1]), ground(LAMP));
    lathe(
        s,
        IRON,
        [p.x, p.y],
        &[
            (y - 0.1, 0.09),
            (y + 0.3, 0.08),
            (y + 0.35, 0.04),
            (y + 1.9, 0.035),
            (y + 1.95, 0.09),
        ],
        8,
        0.0,
    );
    lathe(
        s,
        M(Mat::LitGlass),
        [p.x, p.y],
        &[(y + 1.95, 0.08), (y + 2.2, 0.12)],
        6,
        0.0,
    );
    lathe(
        s,
        IRON,
        [p.x, p.y],
        &[(y + 2.2, 0.15), (y + 2.36, 0.03), (y + 2.42, 0.01)],
        6,
        0.0,
    );
    let f = SITE.facing(LAMP[1] - 0.06);
    disc(s, C(0x2b6cab), f, [LAMP[0], y + 1.35], 0.17, 0.0);
    slab(
        s,
        IRON,
        f,
        [LAMP[0] - 0.02, LAMP[0] + 0.02],
        [y + 1.2, y + 1.56],
        [-0.03, -0.005],
    );
}

fn lay(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Mulch, &SITE.plan([-1.1, -6.6, 1.5, -1.4]), 1);
    s.lay(tile, Mat::Mulch, &SITE.plan([3.05, -6.4, 8.4, -1.4]), 1);
    s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 2);
}

#[test]
fn a_visitor_can_walk_to_the_door_and_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [DOOR, -7.6],
        [-3.0, -7.0, 11.0, 22.0],
        &[
            ("the door", [DOOR, 0.3], FLOOR),
            ("the porch", [6.5, 0.0], FLOOR),
            ("the back", [4.6, 21.4], map::ground(SITE.at(4.6, 21.4))),
        ],
    );
}
