//! 791, 793 and 797 Poplar Street: a low clinic of red brick with a pale band under its flat roof, green shutters, and an
//! entrance under a gable.
//!
//! Its own axes have `u` to the east along Poplar Street, from the western corner of the front, and `v` in from the street to
//! the north. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-791.md`.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{facade::*, house::Site, kit::Model, outdoors, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0368"],
    address: "791 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, both parts of the roof, the places to park with their lines",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the assessor's sketch and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick, windows with shutters, entrance under its gable, porch with its steps, hedges",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 3 December 2019, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Door on the eastern side with steps and a green awning",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The other sides, which no photo shows. The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-308.5, 290.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, -OUT, WIDE, WEST_REAR]), TOP + 0.1),
            (SITE.plan([SPLIT, WEST_REAR, WIDE, REAR]), TOP + 0.1),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground,
};

const WIDE: f32 = 24.0;
/// The western part is less deep than the rest.
const SPLIT: f32 = 8.1;
const WEST_REAR: f32 = 19.4;
const REAR: f32 = 24.1;
/// Under the ground, which falls to the back.
const FOOT: f32 = 10.0;
const TOP: f32 = 18.8;
const FLOOR: f32 = 15.55;
const GABLE: [f32; 2] = [4.85, 11.85];
const GABLE_MIDDLE: f32 = (GABLE[0] + GABLE[1]) / 2.0;
const OUT: f32 = 0.9;
const PORCH: [f32; 2] = [17.9, 19.5];
const PORCH_DEEP: f32 = 1.1;
const HEDGES: [[f32; 2]; 4] = [[0.4, 4.3], [12.3, 14.9], [15.0, 17.3], [20.2, 23.9]];
/// The door in the eastern wall.
const SIDE: f32 = 21.0;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-320.5, 301.4, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let c = (PORCH[0] + PORCH[1]) / 2.0;
    m.floor(
        SITE.plan([PORCH[0], 0.0, PORCH[1], PORCH_DEEP]),
        FLOOR,
        1.5,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([PORCH[0] - 0.12, -0.8, PORCH[1] + 0.12, 0.0]),
        FLOOR,
        1.5,
        Mat::Concrete,
        Mat::Concrete,
    );
    outdoors::steps(
        &mut m,
        SITE.at(c, -1.75),
        SITE.at(c, -0.79),
        1.5,
        [15.05, FLOOR],
        Mat::Concrete,
    );
    for u in [PORCH[0] - 0.1, PORCH[1] + 0.1] {
        outdoors::handrail(
            &mut m,
            SITE.at(u, -1.7),
            SITE.at(u, -0.8),
            [15.15, FLOOR],
            Mat::Charcoal,
        );
    }
    // The steps at the side go down to the south along the wall, until they meet the ground, which rises that way.
    let ground = |v: f32| map::ground(SITE.at(WIDE + 0.68, v));
    let (foot, low) = side_steps();
    m.floor(
        SITE.plan([WIDE, SIDE - 0.7, WIDE + 1.3, SIDE + 0.8]),
        FLOOR,
        FLOOR - ground(SIDE).min(ground(SIDE + 0.8)) + 0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    outdoors::steps(
        &mut m,
        SITE.at(WIDE + 0.68, foot),
        SITE.at(WIDE + 0.68, SIDE - 0.69),
        1.24,
        [low, FLOOR],
        Mat::Concrete,
    );
    outdoors::handrail(
        &mut m,
        SITE.at(WIDE + 1.27, foot + 0.1),
        SITE.at(WIDE + 1.27, SIDE - 0.7),
        [low + 0.1, FLOOR],
        Mat::Charcoal,
    );
    m.wall(
        Mat::Charcoal,
        SITE.at(WIDE + 1.27, SIDE - 0.7),
        SITE.at(WIDE + 1.27, SIDE + 0.8),
        0.05,
        FLOOR,
        FLOOR + 0.92,
        &[],
    );
    m.wall(
        Mat::Charcoal,
        SITE.at(WIDE, SIDE + 0.78),
        SITE.at(WIDE + 1.27, SIDE + 0.78),
        0.05,
        FLOOR,
        FLOOR + 0.92,
        &[],
    );
    m
});

/// Where the steps at the side meet the ground, and its height there.
fn side_steps() -> (f32, f32) {
    let ground = |v: f32| map::ground(SITE.at(WIDE + 0.68, v));
    let foot = SIDE
        - 0.7
        - (4..60)
            .map(|i| 0.25 * i as f32)
            .find(|l| ground(SIDE - 0.7 - l) >= FLOOR - 0.6 * l)
            .unwrap_or(2.2);
    (foot, ground(foot))
}

fn ground(s: &mut Scene, tile: IVec2) {
    // The yard before the front goes on along the eastern side.
    s.lay(tile, Mat::Asphalt, &SITE.plan([-3.5, -15.9, 45.0, -2.9]), 1);
    s.lay(tile, Mat::Asphalt, &SITE.plan([28.5, -2.95, 49.0, 26.0]), 1);
    s.lay(tile, Mat::Concrete, &SITE.plan([-0.5, -2.75, WIDE + 0.6, -1.45]), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([GABLE[0], -1.5, GABLE[1], -OUT]), 2);
    for i in 0..15 {
        let u = 3.2 + 2.74 * i as f32;
        s.lay(tile, Mat::WhitePaint, &SITE.plan([u - 0.05, -15.3, u + 0.05, -10.4]), 2);
    }
    for i in 0..5 {
        let u = 33.6 + 2.74 * i as f32;
        s.lay(tile, Mat::WhitePaint, &SITE.plan([u - 0.05, -3.9, u + 0.05, -0.2]), 2);
    }
    for i in 0..4 {
        let v = 12.6 + 2.7 * i as f32;
        s.lay(tile, Mat::WhitePaint, &SITE.plan([28.6, v - 0.05, 33.4, v + 0.05]), 2);
    }
}

const BRICK: Ink = C(0x9c4532);
const CREAM: Ink = C(0xd9d3b4);
const SHADE: Ink = C(0xbdb693);
const SHUTTER: Ink = C(0x2b5650);
const FRAME: Ink = C(0xf0efe6);
const GLASS: Ink = C(0x55636c);
const ROOF: Ink = C(0xa5a29a);

/// The pale band along the top of a wall, in three steps.
fn band_of(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    slab(s, CREAM, f, [a, b], [17.75, 18.3], [-0.3, 0.05]);
    cornice(
        s,
        f,
        [a, b],
        &Cornice {
            y: [18.3, TOP],
            out: 0.32,
            board: CREAM,
            shelf: CREAM,
            brackets: None,
            teeth: None,
        },
    );
    slab(s, SHADE, f, [a, b], [18.02, 18.07], [0.05, 0.07]);
}

fn window(s: &mut Scene, f: Face, g: &Gap) {
    glazed(
        s,
        f,
        g,
        0.12,
        Sash {
            frame: FRAME,
            glass: GLASS,
            panes: [3, 4],
            blind: None,
        },
    );
    sill(s, CREAM, f, g);
    let (a, b, top) = (g.u - g.half, g.u + g.half, g.top());
    prism(
        s,
        CREAM,
        f,
        &[
            [a - 0.05, top],
            [b + 0.05, top],
            [b + 0.14, top + 0.24],
            [a - 0.14, top + 0.24],
        ],
        [0.0, 0.03],
    );
    prism(
        s,
        CREAM,
        f,
        &[
            [g.u - 0.08, top],
            [g.u + 0.08, top],
            [g.u + 0.13, top + 0.3],
            [g.u - 0.13, top + 0.3],
        ],
        [0.0, 0.05],
    );
    for u in [a - 0.24, b + 0.24] {
        slab(s, SHUTTER, f, [u - 0.2, u + 0.2], [g.foot, top], [0.0, 0.05]);
        for i in 0..14 {
            let y = g.foot + 0.1 + (top - g.foot - 0.2) * i as f32 / 13.0;
            slab(
                s,
                C(0x1f443f),
                f,
                [u - 0.15, u + 0.15],
                [y - 0.02, y + 0.02],
                [0.0, 0.056],
            );
        }
    }
}

fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let row = [16.0, 17.4];
    let gap = |u: f32| Gap::new(u, 0.42, row, 0.0);
    for (span, at) in [
        ([0.0, GABLE[0]], vec![1.3, 3.5]),
        ([GABLE[1], PORCH[0]], vec![13.4, 15.6]),
        ([PORCH[1], WIDE], vec![20.7, 22.7]),
    ] {
        let gaps: Vec<_> = at.into_iter().map(gap).collect();
        brickwork(s, BRICK, f, span, [FOOT, 17.75], 0.3, &gaps);
        gaps.iter().for_each(|g| window(s, f, g));
    }
    band_of(s, f, [0.0, GABLE[0]]);
    band_of(s, f, [GABLE[1], WIDE]);
    porch(s, f);
    entrance(s);
    // The other walls.
    let sides = [
        (SITE.left(0.0), [-WEST_REAR, 0.0], vec![-3.0, -7.0, -11.0, -15.5]),
        (SITE.behind(WEST_REAR), [-SPLIT, 0.0], vec![-2.4, -5.6]),
        (SITE.left(SPLIT), [-REAR, -WEST_REAR], vec![]),
        (SITE.behind(REAR), [-WIDE, -SPLIT], vec![-21.0, -16.0, -11.5]),
        (SITE.right(WIDE), [0.0, REAR], vec![3.0, 7.2, 11.4, 15.6]),
    ];
    for (own, span, at) in sides {
        let gaps: Vec<_> = at.into_iter().map(gap).collect();
        brickwork(s, BRICK, own, span, [FOOT, 17.75], 0.3, &gaps);
        gaps.iter().for_each(|g| window(s, own, g));
        band_of(s, own, span);
    }
    // The door at the side, under an awning of green metal.
    let own = SITE.right(WIDE);
    slab(
        s,
        FRAME,
        own,
        [SIDE - 0.55, SIDE + 0.55],
        [FLOOR, FLOOR + 2.12],
        [0.0, 0.03],
    );
    slab(
        s,
        CREAM,
        own,
        [SIDE - 0.46, SIDE + 0.46],
        [FLOOR + 0.01, FLOOR + 2.04],
        [0.0, 0.045],
    );
    let green = [C(0x4f7f6f), C(0x3b6357)];
    SITE.slope(
        s,
        green,
        &[
            [WIDE + 0.01, 18.0, SIDE - 1.2],
            [WIDE + 0.01, 18.0, SIDE + 1.2],
            [WIDE + 1.45, 17.75, SIDE + 1.2],
            [WIDE + 1.45, 17.75, SIDE - 1.2],
        ],
    );
    SITE.cuboid(
        s,
        C(0x33403c),
        [WIDE + 1.2, WIDE + 1.26],
        [FLOOR, 17.72],
        [SIDE + 0.69, SIDE + 0.75],
    );
    // The roofs: the western one is a little lower.
    for (plan, y) in [
        ([0.25, 0.25, SPLIT, WEST_REAR - 0.25], 18.55),
        ([SPLIT, 0.25, WIDE - 0.25, REAR - 0.25], 18.7),
    ] {
        let [a, b, c, d] = plan;
        SITE.level(s, ROOF, &[[a, b], [c, b], [c, d], [a, d]], y, true);
    }
    SITE.cuboid(
        s,
        C(0x8d8f8c),
        [SPLIT - 0.12, SPLIT + 0.12],
        [18.4, TOP + 0.05],
        [0.3, REAR - 0.3],
    );
    for [u, v] in [[4.6, 17.9], [7.2, 17.8], [18.4, 22.8], [19.8, 22.8]] {
        SITE.cuboid(s, C(0x8f938f), [u - 0.45, u + 0.45], [18.5, 19.3], [v - 0.45, v + 0.45]);
    }
    for [a, b] in HEDGES {
        let count = ((b - a) / 0.55) as usize;
        for i in 0..=count {
            let p = SITE.at(a + 0.25 + (b - a - 0.5) * i as f32 / count as f32, -0.9);
            let y = map::ground(p);
            s.mat(Mat::DarkLeaf)
                .tuft(Vec3::new(p.x, y + 0.45, p.y), Vec3::new(0.4, 0.62, 0.42));
        }
    }
}

/// The small porch, which is set back between two posts.
fn porch(s: &mut Scene, f: Face) {
    let [a, b] = PORCH;
    let y = [FLOOR + 0.004, 17.75];
    slab(s, CREAM, SITE.facing(PORCH_DEEP), [a, b], y, [-0.1, 0.0]);
    slab(s, CREAM, SITE.right(a), [0.004, PORCH_DEEP], y, [-0.1, 0.004]);
    slab(s, CREAM, SITE.left(b), [-PORCH_DEEP, -0.004], y, [-0.1, 0.004]);
    SITE.level(
        s,
        CREAM,
        &[[a, 0.0], [b, 0.0], [b, PORCH_DEEP], [a, PORCH_DEEP]],
        17.75,
        false,
    );
    for u in [a - 0.14, b + 0.14] {
        slab(s, CREAM, f, [u - 0.14, u + 0.14], y, [0.0, 0.06]);
        slab(s, CREAM, f, [u - 0.18, u + 0.18], [17.6, 17.75], [0.0, 0.1]);
    }
    let (own, u) = (SITE.facing(PORCH_DEEP), (a + b) / 2.0);
    slab(
        s,
        FRAME,
        own,
        [u - 0.55, u + 0.55],
        [FLOOR + 0.005, FLOOR + 2.14],
        [0.0, 0.03],
    );
    slab(
        s,
        C(0xcfc9ab),
        own,
        [u - 0.46, u + 0.46],
        [FLOOR + 0.01, FLOOR + 2.05],
        [0.0, 0.045],
    );
    slab(
        s,
        GLASS,
        own,
        [u - 0.3, u + 0.3],
        [FLOOR + 1.1, FLOOR + 1.9],
        [0.0, 0.05],
    );
    // The sign beside it.
    let u = a - 0.72;
    slab(s, C(0x23282b), f, [u - 0.27, u + 0.27], [16.0, 17.2], [0.0, 0.05]);
    ring(s, C(0xc9c9c0), f, [u, 16.95], 0.07, 0.1, [0.05, 0.055]);
    s.letters(Mat::Trim, "791", f.p(u, 16.5, 0.056), f.right, f.out, 0.016);
    s.letters(Mat::Trim, "POPLAR", f.p(u, 16.33, 0.056), f.right, f.out, 0.009);
}

/// Two doors under a gable, in a part that stands forward.
fn entrance(s: &mut Scene) {
    let [a, b] = GABLE;
    let f = SITE.facing(-OUT);
    slab(s, CREAM, f, [a, b], [FOOT, 18.3], [-0.3, 0.0]);
    for (own, span) in [(SITE.left(a), [0.0, OUT]), (SITE.right(b), [-OUT, 0.0])] {
        slab(s, CREAM, own, span, [FOOT, 18.3], [-0.3, 0.0]);
    }
    for u in [a + 0.2, GABLE_MIDDLE - 0.75, GABLE_MIDDLE + 0.75, b - 0.2] {
        slab(s, CREAM, f, [u - 0.18, u + 0.18], [15.3, 18.0], [0.0, 0.07]);
        slab(s, SHADE, f, [u - 0.12, u + 0.12], [15.6, 17.8], [0.0, 0.076]);
    }
    for u in [GABLE_MIDDLE - 1.85, GABLE_MIDDLE + 1.85] {
        slab(s, FRAME, f, [u - 0.6, u + 0.6], [15.3, 17.9], [0.0, 0.04]);
        slab(s, C(0xe2ddc3), f, [u - 0.5, u + 0.5], [15.52, 17.4], [0.0, 0.055]);
        slab(s, GLASS, f, [u - 0.5, u + 0.5], [17.5, 17.8], [0.0, 0.055]);
        for (x, y) in [
            (-0.23, [15.7, 16.4]),
            (0.23, [15.7, 16.4]),
            (-0.23, [16.5, 17.3]),
            (0.23, [16.5, 17.3]),
        ] {
            slab(s, C(0xcfc9ab), f, [u + x - 0.17, u + x + 0.17], y, [0.0, 0.061]);
        }
    }
    for (text, u) in [("797", GABLE_MIDDLE - 3.1), ("793", GABLE_MIDDLE + 3.1)] {
        s.letters(Mat::Charcoal, text, f.p(u, 17.2, 0.082), f.right, f.out, 0.013);
    }
    slab(
        s,
        C(0x23282b),
        f,
        [GABLE_MIDDLE - 0.3, GABLE_MIDDLE + 0.3],
        [16.3, 17.4],
        [0.0, 0.05],
    );
    s.letters(Mat::Trim, "793", f.p(GABLE_MIDDLE, 17.0, 0.056), f.right, f.out, 0.016);
    // The band and the gable over it, whose roof runs back to the wall.
    let (c, d, low, high) = (a - 0.3, b + 0.3, 18.55, 19.9);
    SITE.cuboid(s, CREAM, [c, d], [18.3, low], [-OUT - 0.3, 0.05]);
    prism(
        s,
        C(0xe2ddc3),
        f,
        &[[a, low], [b, low], [GABLE_MIDDLE, high - 0.15]],
        [-0.2, 0.0],
    );
    for u in [c, d] {
        SITE.slope(
            s,
            [C(0xc5c8c6), CREAM],
            &[
                [GABLE_MIDDLE, high, -OUT - 0.32],
                [GABLE_MIDDLE, high, 2.2],
                [u, low + 0.02, 2.2],
                [u, low + 0.02, -OUT - 0.32],
            ],
        );
        bar(
            s,
            CREAM,
            f,
            [GABLE_MIDDLE, high - 0.11],
            [u, low - 0.05],
            0.2,
            [0.2, 0.315],
        );
    }
    prism(
        s,
        C(0xe2ddc3),
        SITE.behind(2.15),
        &[[-d + 0.3, low], [-c - 0.3, low], [-GABLE_MIDDLE, high - 0.08]],
        [-0.05, 0.0],
    );
}
