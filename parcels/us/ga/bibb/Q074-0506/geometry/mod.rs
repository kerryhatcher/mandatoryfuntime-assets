//! 1020 Washington Avenue: a narrow white wooden house high over the street, with a long flight of dark green steps
//! straight up to its porch. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from the avenue, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1020.md`.

use std::sync::LazyLock;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::{
        house::{climb, front_gable, world},
        vents,
    },
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, leaf, siding, window},
            kit::Model,
            lot,
            outdoors::{handrail, shrub, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0506"],
    address: "1020 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its porch, the small front gable, the roofs, and the slope of the steps",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m. Trees hid the western slope",
        },
        Evidence {
            what: "Front: boards, louvred gable, windows with dark frames, door, porch with its posts and rail, steps with their rails, brick walls at the pavement, ivy",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Red shingles, a vent, and a white landing at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Both sides, the back with its door, and the shape of the landing there",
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
    at: Vec2::new(-674.0, 432.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan(MAIN), TOP), (SITE.plan(REAR), TOP), (SITE.plan(PORCH), 37.8)],

    contents: draw,
    ground: |_, _| {},
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-673.88, 423.08, 157.0));

const WHITE: Ink = C(0xe3e3dd);
const TRIM: Ink = C(0xefeeea);
const DARK: Ink = C(0x26302e);
const GREEN: Ink = C(0x2d4a40);
const ROOF: Ink = C(0x8b4238);
const PORCH_ROOF: Ink = C(0x5c3a30);
const WALL_INKS: [Ink; 4] = [WHITE, C(0xc9cac4), TRIM, C(0xb9b6ab)];
const UPPER: Paint = Paint {
    trim: TRIM,
    shade: C(0xbdbdb6),
    shutter: WHITE,
};
const LOWER: Paint = Paint {
    trim: DARK,
    shade: C(0x161c1b),
    shutter: WHITE,
};
const PANES: Sash = Sash {
    panes: [2, 2],
    shutters: false,
    cornice: false,
};

const MAIN: [f32; 4] = [0.0, 2.1, 7.8, 14.2];
const REAR: [f32; 4] = [1.0, 14.2, 6.9, 17.8];
const PORCH: [f32; 4] = [-0.1, -0.8, 7.9, 2.1];
/// Below the lowest ground at the house.
const FOOT: f32 = 31.2;
const FLOOR: f32 = 33.35;
const EAVES: f32 = 40.3;
const TOP: f32 = 43.5;
const DOOR: f32 = 1.0;
const POSTS: [f32; 4] = [0.02, 2.15, 5.0, 7.78];
/// The steps from the pavement: their middle and width, and place and height of the foot, of the landing and of the porch.
const STAIR: (f32, f32) = (0.95, 1.5);
const CLIMB: [[f32; 2]; 3] = [[-6.6, 29.8], [-3.9, 31.5], [-0.8, FLOOR]];
/// The low brick walls at the pavement.
const WALLS: [&[[f32; 2]]; 2] = [&[[-1.5, -6.15], [-0.05, -6.45]], &[[1.95, -6.45], [9.6, -6.3]]];
/// Shrubs before the porch, with their size.
const SHRUBS: [([f32; 2], f32); 5] = [
    ([3.0, -1.7], 0.55),
    ([4.3, -1.7], 0.6),
    ([5.7, -1.75], 0.6),
    ([7.1, -1.7], 0.55),
    ([2.7, -3.6], 0.45),
];
/// The landing at the back door.
const LANDING: [f32; 4] = [2.0, 17.8, 3.6, 19.4];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, SITE.plan(MAIN), FOOT, EAVES - 0.05);
    m.solid(Mat::Trim, SITE.plan(REAR), FOOT, 40.75);
    m.floor(SITE.plan(PORCH), FLOOR, 0.15, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::Concrete,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.1, PORCH[3]]),
        30.5,
        FLOOR - 0.14,
    );
    let (u, wide) = STAIR;
    climb(&mut m, &SITE, u, wide, [CLIMB[0], CLIMB[1]], Mat::Slate);
    steps(
        &mut m,
        SITE.at(u, CLIMB[1][0]),
        SITE.at(u, CLIMB[2][0]),
        wide,
        [CLIMB[1][1], CLIMB[2][1]],
        Mat::Slate,
    );
    for u in [u - 0.66, u + 0.66] {
        handrail(
            &mut m,
            SITE.at(u, CLIMB[0][0]),
            SITE.at(u, CLIMB[1][0]),
            [CLIMB[0][1], CLIMB[1][1]],
            Mat::Metal,
        );
    }
    m.floor(SITE.plan(LANDING), landing(), 0.12, Mat::Trim, Mat::Pine);
    m
});

/// The landing's height: a step over the ground there.
fn landing() -> f32 {
    map::ground(SITE.at(2.8, 19.6)) + 0.18
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    for line in WALLS {
        lot::retaining(s, Mat::RedBrick, &world(&SITE, line), 0.3, 0.12);
    }
    // Ivy on the bank west of the steps, and shrubs before the porch.
    for i in 0..15 {
        let (u, v) = (2.7 + (i % 5) as f32 * 1.35, -4.6 + (i / 5) as f32 * 0.5);
        let p = SITE.at(u + (i / 5) as f32 * 0.4, v);
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, map::ground(p) + 0.04, p.y), Vec3::new(0.85, 0.2, 0.6));
    }
    for ([u, v], size) in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::FreshLeaf);
    }
    vents(s, &[[-671.8, 432.4]], 41.0);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    siding(s, WALL_INKS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, EAVES - 0.35]);
    for u in [1.7, 4.0, 6.3] {
        window(s, &UPPER, f, [u, 0.42], [37.95, 39.6], PANES);
    }
    for u in [3.3, 5.7] {
        window(s, &LOWER, f, [u, 0.42], [FLOOR + 0.3, FLOOR + 2.3], PANES);
    }
    slab(s, DARK, f, [DOOR - 0.6, DOOR + 0.6], [FLOOR, FLOOR + 2.7], [0.0, 0.05]);
    leaf(s, f, [DOOR, 0.46], [FLOOR, FLOOR + 2.05], [C(0x1c2524), C(0x101615)]);
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.28, DOOR + 0.28],
        [FLOOR + 1.15, FLOOR + 1.85],
        0.082,
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.46, DOOR + 0.46],
        [FLOOR + 2.15, FLOOR + 2.55],
        0.056,
    );
}

fn sides(s: &mut Scene) {
    let y = [FOOT, 33.1, EAVES - 0.35];
    let (east, west, back) = (SITE.left(MAIN[0]), SITE.right(MAIN[2]), SITE.behind(MAIN[3]));
    siding(s, WALL_INKS, east, [-MAIN[3], -MAIN[1]], y);
    siding(s, WALL_INKS, west, [MAIN[1], MAIN[3]], y);
    siding(s, WALL_INKS, back, [-MAIN[2], -MAIN[0]], y);
    for v in [4.6, 8.4, 12.0] {
        for y in [[37.95, 39.6], [34.0, 35.9]] {
            window(s, &UPPER, east, [-v, 0.4], y, PANES);
            window(s, &UPPER, west, [v, 0.4], y, PANES);
        }
    }
    let y = [FOOT, 33.8, 40.7];
    let back = SITE.behind(REAR[3]);
    siding(s, WALL_INKS, SITE.left(REAR[0]), [-REAR[3], -REAR[1]], y);
    siding(s, WALL_INKS, SITE.right(REAR[2]), [REAR[1], REAR[3]], y);
    siding(s, WALL_INKS, back, [-REAR[2], -REAR[0]], y);
    for u in [-5.4, -2.8] {
        window(s, &UPPER, back, [u, 0.4], [37.95, 39.6], PANES);
    }
    window(s, &UPPER, back, [-5.4, 0.4], [34.6, 36.0], PANES);
    let floor = landing();
    slab(s, TRIM, back, [-3.35, -2.25], [floor, floor + 2.15], [0.0, 0.055]);
    leaf(s, back, [-2.8, 0.45], [floor, floor + 2.05], [DARK, C(0x161c1b)]);
    let [u0, v0, u1, v1] = LANDING;
    for u in [u0 + 0.05, u1 - 0.05] {
        balusters(s, TRIM, &SITE, &[[u, v0], [u, v1]], floor);
    }
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = PORCH;
    let edge = v0 + 0.12;
    for u in POSTS {
        let p = SITE.at(u, edge);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR, 0.11),
                (FLOOR + 0.12, 0.11),
                (FLOOR + 0.16, 0.08),
                (36.65, 0.07),
                (36.7, 0.11),
                (36.8, 0.11),
            ],
            10,
            0.0,
        );
    }
    slab(
        s,
        GREEN,
        SITE.facing(v0),
        [u0, u1],
        [FLOOR - 0.22, FLOOR - 0.02],
        [0.0, 0.03],
    );
    SITE.cuboid(s, TRIM, [u0, u1], [36.8, 37.05], [v0 + 0.02, v0 + 0.22]);
    for u in [u0 + 0.1, u1 - 0.1] {
        SITE.cuboid(s, TRIM, [u - 0.1, u + 0.1], [36.8, 37.05], [v0 + 0.22, v1]);
    }
    SITE.cuboid(s, TRIM, [u0 - 0.3, u1 + 0.3], [37.05, 37.15], [v0 - 0.35, v1]);
    SITE.slope(
        s,
        [PORCH_ROOF, TRIM],
        &[
            [u0 - 0.33, 37.21, v0 - 0.38],
            [u1 + 0.33, 37.21, v0 - 0.38],
            [u1 + 0.33, 37.75, v1],
            [u0 - 0.33, 37.75, v1],
        ],
    );
    balusters(
        s,
        TRIM,
        &SITE,
        &[[POSTS[1] + 0.09, edge], [POSTS[2] - 0.09, edge]],
        FLOOR,
    );
    balusters(
        s,
        TRIM,
        &SITE,
        &[[POSTS[2] + 0.09, edge], [POSTS[3] - 0.09, edge]],
        FLOOR,
    );
    for u in [POSTS[0], POSTS[3]] {
        balusters(s, TRIM, &SITE, &[[u, edge + 0.09], [u, v1]], FLOOR);
    }
    // White rails of wood up the higher flight.
    let [_, [from, low], [to, high]] = CLIMB;
    for u in [STAIR.0 - 0.8, STAIR.0 + 0.8] {
        let f = SITE.right(u);
        for over in [0.12, 0.85] {
            bar(s, TRIM, f, [from, low + over], [to, high + over], 0.07, [-0.03, 0.03]);
        }
        for i in 0..=20 {
            let part = i as f32 / 20.0;
            let (v, y) = (from + (to - from) * part, low + (high - low) * part);
            let half = if i % 20 == 0 { 0.045 } else { 0.018 };
            slab(
                s,
                TRIM,
                f,
                [v - half, v + half],
                [y + if i % 20 == 0 { -0.1 } else { 0.12 }, y + 0.88],
                [-half, half],
            );
        }
    }
}

fn roofs(s: &mut Scene) {
    let [u0, v0, u1, v1] = MAIN;
    let middle = (u0 + u1) / 2.0;
    SITE.hip(
        s,
        ROOF,
        [u0 - 0.4, v0 - 0.4, u1 + 0.4, v1 + 0.4],
        [middle - 0.05, 6.1, middle + 0.05, 11.0],
        [EAVES, TOP],
    );
    let [r0, _, r1, r3] = REAR;
    SITE.hip(
        s,
        ROOF,
        [r0 - 0.35, 10.4, r1 + 0.35, r3 + 0.35],
        [middle - 0.05, 10.8, middle + 0.05, 15.2],
        [40.8, TOP - 0.02],
    );
    for (f, across) in [
        (SITE.facing(v0), [u0, u1]),
        (SITE.behind(v1), [-u1, -u0]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
    ] {
        slab(s, TRIM, f, across, [EAVES - 0.35, EAVES - 0.03], [0.05, 0.36]);
    }
    front_gable(
        s,
        &SITE,
        [ROOF, TRIM, WHITE],
        [-0.35, 3.75],
        v0 - 0.4,
        4.6,
        [EAVES + 0.03, 42.4],
    );
    // Dark louvres fill the top of the gable.
    let f = SITE.facing(v0 - 0.2);
    for i in 0..7 {
        let y = 41.0 + i as f32 * 0.12;
        let half = (42.05 - y) * 0.95;
        if half > 0.06 {
            slab(s, C(0x4a4d4b), f, [1.7 - half, 1.7 + half], [y, y + 0.07], [0.0, 0.03]);
        }
    }
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR.0, -7.8],
        [-1.2, -6.0, 9.0, 21.0],
        &[
            ("the door", [DOOR, 1.4], FLOOR),
            ("the porch", [5.0, 0.8], FLOOR),
            ("the back door", [2.8, 18.4], landing()),
        ],
    );
}
