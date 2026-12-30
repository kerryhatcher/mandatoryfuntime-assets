//! 981 Georgia Avenue: Coleman Hill Park. A sloping lawn over the town with old trees, two long slides of concrete that are
//! let into the hill, the memorials of the 151st Machine Gun Battalion and of Carl Vinson, a stone for General
//! LaFayette's visit, and the tablet of the memorial magnolias. See `notes/georgia-avenue.md` in the research cache.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            house::Site,
            kit::Model,
            outdoors::{self, up},
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "981 Georgia Avenue",
    numbers: &["Q074-0042"],
    detail: Some(&DETAIL),
    evidence: &[
        Evidence {
            what: "Plans of the slides, steps, slabs, walks and memorials",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Memorials, stone and tablet, with their words",
            known: Known::Seen,
            from: "Photos and transcriptions of the Historical Marker Database, looked at",
        },
        Evidence {
            what: "Trees, and the heights of both memorials and of the rings",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The rims of the slides, what the two slabs were for, the lamps' heads, and what the three rings on the lawn are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The place of LaFayette's stone, to about 5 m, from the database's coordinates",
            known: Known::Guess,
            from: "",
        },
    ],
    ..Parcel::EMPTY
};

/// In a frame that is square to the map: `u` is x and `v` is -z.
static GROUNDS: Home = Home {
    at: [0.0, 0.0, 0.0],
    floor: 25.0,
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[[-641.5, 80.0], [-635.9, 78.2], [-638.4, 70.1], [-644.3, 72.2]],
            ),
            (
                Mat::Concrete,
                &[[-636.4, 76.9], [-627.5, 73.6], [-629.6, 68.5], [-637.8, 71.6]],
            ),
            (
                Mat::Concrete,
                &[[-627.3, 74.6], [-621.2, 72.4], [-624.4, 64.8], [-630.0, 66.9]],
            ),
            (
                Mat::Concrete,
                &[[-630.9, 47.4], [-619.8, 46.6], [-620.7, 33.2], [-632.0, 33.4]],
            ),
            (
                Mat::RedPaver,
                &[
                    [-600.2, 21.0],
                    [-597.9, 21.0],
                    [-597.6, 18.4],
                    [-597.9, 15.4],
                    [-600.2, 15.4],
                ],
            ),
        ],
        paths: &[
            (
                Mat::Concrete,
                &[
                    [-722.0, 100.6],
                    [-708.0, 95.0],
                    [-695.0, 89.6],
                    [-672.0, 82.4],
                    [-645.0, 71.0],
                    [-622.0, 62.2],
                ],
                2.4,
            ),
            (
                Mat::Concrete,
                &[
                    [-697.0, 88.0],
                    [-688.0, 79.6],
                    [-678.0, 69.4],
                    [-674.0, 60.0],
                    [-671.4, 50.0],
                    [-664.0, 38.0],
                    [-660.0, 26.0],
                    [-655.0, 11.0],
                    [-650.0, 3.0],
                ],
                1.8,
            ),
            (
                Mat::Concrete,
                &[[-668.6, 94.0], [-645.0, 93.2], [-630.0, 98.2], [-618.0, 100.6]],
                1.5,
            ),
            (Mat::Concrete, &[[-600.0, 97.4], [-592.0, 92.2], [-584.0, 91.4]], 1.5),
            (
                Mat::Concrete,
                &[[-575.6, 105.6], [-583.0, 93.0], [-592.0, 78.0], [-603.0, 67.0]],
                1.6,
            ),
            (
                Mat::Concrete,
                &[
                    [-606.0, 58.2],
                    [-592.0, 55.4],
                    [-582.0, 50.4],
                    [-570.0, 44.0],
                    [-549.4, 33.4],
                ],
                2.0,
            ),
            (
                Mat::Concrete,
                &[
                    [-582.0, 50.4],
                    [-586.0, 45.4],
                    [-590.0, 40.2],
                    [-596.0, 35.0],
                    [-599.2, 29.0],
                    [-598.9, 21.4],
                ],
                2.0,
            ),
            (Mat::Concrete, &[[-598.9, 15.2], [-598.8, 11.6], [-601.0, 8.6]], 2.0),
            (
                Mat::RedPaver,
                &[
                    [-641.5, 80.0],
                    [-635.9, 78.2],
                    [-638.4, 70.1],
                    [-644.3, 72.2],
                    [-641.5, 80.0],
                ],
                0.4,
            ),
            (
                Mat::RedPaver,
                &[
                    [-636.4, 76.9],
                    [-627.5, 73.6],
                    [-629.6, 68.5],
                    [-637.8, 71.6],
                    [-636.4, 76.9],
                ],
                0.4,
            ),
            (
                Mat::RedPaver,
                &[
                    [-627.3, 74.6],
                    [-621.2, 72.4],
                    [-624.4, 64.8],
                    [-630.0, 66.9],
                    [-627.3, 74.6],
                ],
                0.4,
            ),
        ],
        beds: &[],
        trees: &[
            [-681.0, -115.5, 6.0, 22.5],
            [-684.5, -143.5, 6.0, 21.6],
            [-684.5, -132.5, 6.0, 20.5],
            [-679.5, -121.5, 6.0, 19.4],
            [-681.0, -106.5, 3.5, 17.7],
            [-676.0, -129.5, 6.0, 17.2],
            [-673.0, -107.5, 4.5, 17.1],
            [-536.0, -88.0, 6.0, 16.8],
            [-548.5, -61.5, 6.0, 16.3],
            [-642.0, -6.5, 4.0, 15.8],
            [-539.0, -96.5, 5.0, 15.5],
            [-535.0, -95.0, 5.0, 15.4],
            [-586.5, -4.5, 6.0, 15.0],
            [-631.5, -26.0, 6.0, 14.6],
            [-715.5, -149.0, 6.0, 14.5],
            [-610.5, -56.5, 6.0, 14.3],
            [-544.5, -89.0, 6.0, 14.0],
            [-601.0, -1.0, 6.0, 13.8],
            [-618.0, -13.0, 5.0, 13.6],
            [-588.0, -74.0, 6.0, 13.4],
            [-669.5, -115.0, 2.5, 13.2],
            [-703.5, -121.5, 1.5, 13.2],
            [-650.0, -23.0, 6.0, 12.4],
            [-704.0, -146.5, 6.0, 12.3],
            [-676.5, -93.0, 4.0, 12.1],
            [-584.5, -69.0, 6.0, 12.1],
            [-699.5, -135.0, 6.0, 11.8],
            [-707.0, -122.5, 1.5, 11.7],
            [-655.5, -21.5, 6.0, 11.3],
            [-710.5, -142.0, 6.0, 10.8],
            [-563.0, -43.0, 1.5, 9.5],
            [-617.5, -2.0, 3.0, 9.4],
            [-616.5, -22.5, 2.5, 8.7],
            [-679.5, -43.5, 4.5, 8.7],
            [-680.5, -55.0, 4.5, 8.6],
            [-590.5, -64.0, 6.0, 8.6],
            [-576.0, -84.0, 4.0, 8.6],
            [-686.5, -55.5, 6.0, 8.2],
            [-652.0, 3.0, 6.0, 7.8],
            [-623.0, 0.0, 3.5, 7.8],
            [-704.0, -110.0, 5.5, 7.7],
            [-553.0, -43.0, 5.0, 7.4],
            [-660.5, -37.5, 2.5, 7.4],
            [-593.0, -25.5, 5.0, 7.3],
            [-609.0, -91.0, 3.5, 6.9],
            [-626.5, 7.0, 6.0, 6.9],
            [-553.0, -89.5, 3.0, 6.8],
            [-621.5, 10.5, 4.5, 6.6],
            [-560.0, -34.5, 4.5, 6.4],
            [-616.5, -29.0, 3.5, 6.1],
            [-612.5, 3.5, 3.0, 5.9],
            [-651.0, 14.5, 5.5, 5.6],
            [-668.0, -49.5, 2.5, 5.6],
            [-665.0, -15.0, 2.5, 5.5],
            [-551.0, -81.0, 3.0, 5.4],
            [-595.5, -52.5, 3.0, 5.4],
            [-662.5, -44.0, 2.5, 5.3],
            [-620.0, -89.0, 3.5, 5.2],
            [-694.5, -75.5, 1.5, 4.9],
            [-688.0, -69.0, 1.5, 4.9],
            [-612.5, -9.5, 4.5, 4.6],
            [-575.5, -62.5, 3.0, 4.6],
            [-573.0, -6.5, 3.0, 4.6],
            [-642.0, -15.0, 2.0, 4.6],
            [-571.5, -9.5, 2.5, 4.4],
            [-563.0, -53.5, 2.0, 4.3],
            [-686.5, -81.0, 2.5, 3.9],
            [-562.0, -100.0, 2.5, 3.9],
            [-605.5, -66.5, 3.0, 3.7],
            [-584.5, -21.0, 1.5, 3.5],
            [-671.5, -64.5, 2.5, 3.4],
            [-634.0, -109.0, 2.5, 3.0],
            [-663.0, -120.0, 2.0, 2.8],
            [-568.5, -102.0, 2.0, 2.7],
            [-680.6, -74.2, 1.1, 3.2],
            [-679.2, -71.0, 1.1, 3.2],
            [-676.4, -69.8, 1.1, 3.2],
        ],
        lot: &[
            [-708.9, -155.1],
            [-723.5, -101.9],
            [-709.2, -90.3],
            [-649.1, 25.3],
            [-572.5, -1.1],
            [-559.0, -11.6],
            [-549.4, -25.7],
            [-539.5, -58.6],
            [-534.1, -101.5],
            [-609.9, -107.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

/// The middle line of the two slides, from the top, and that of the steps that go up beside them.
const SLIDES: [[f32; 2]; 7] = [
    [-691.7, -91.2],
    [-690.2, -95.0],
    [-688.4, -99.0],
    [-687.2, -100.9],
    [-685.4, -102.2],
    [-683.2, -102.8],
    [-680.2, -102.2],
];
const CLIMB: [[f32; 2]; 6] = [
    [-676.0, -101.2],
    [-673.6, -98.6],
    [-672.2, -95.6],
    [-671.2, -92.0],
    [-670.3, -89.0],
    [-669.6, -85.6],
];
/// Boulders at the foot of the slides: place and size.
const BOULDERS: [[f32; 3]; 8] = [
    [-679.0, -103.4, 0.5],
    [-676.7, -104.6, 0.45],
    [-676.2, -102.8, 0.5],
    [-680.0, -100.2, 0.55],
    [-678.3, -99.2, 0.5],
    [-677.0, -99.5, 0.45],
    [-686.2, -100.0, 0.35],
    [-689.6, -91.0, 0.5],
];
const GRANITE: Ink = C(0xc4c4c0);
const BRONZE: Ink = C(0x4c5a4e);
const COPPER: Ink = C(0x8a5a3c);

/// Carl Vinson's terrace, and the memorial of the 151st: `u` is along the front, `v` goes in from there.
static VINSON: LazyLock<Site> = LazyLock::new(|| Site::new(-592.4, -41.5, -59.7));
static RAINBOW: LazyLock<Site> = LazyLock::new(|| Site::new(-601.0, -14.0, -90.0));

/// Height of the terrace: the lawn at its back.
fn terrace() -> f32 {
    [0.3, 4.0, 7.7]
        .map(|u| map::ground(VINSON.at(u, 5.4)))
        .into_iter()
        .fold(f32::MIN, f32::max)
        + 0.05
}
fn court() -> f32 {
    map::ground(RAINBOW.at(4.3, -0.4)) + 0.64
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let (s, y) = (*VINSON, terrace());
    let low = [[0.0, 0.0], [7.9, 0.0], [7.9, 5.5], [0.0, 5.5]]
        .map(|p| map::ground(s.at(p[0], p[1])))
        .into_iter()
        .fold(f32::MAX, f32::min)
        - 0.4;
    m.solid(Mat::Stone, s.plan([0.0, 0.0, 7.9, 5.5]), low, y - 0.12);
    m.floor(s.plan([0.0, 0.0, 7.9, 5.5]), y, 0.12, Mat::Concrete, Mat::Stone);
    for r in [
        [0.0, 0.0, 3.1, 0.4],
        [4.8, 0.0, 7.9, 0.4],
        [0.0, 0.4, 0.4, 5.1],
        [7.5, 0.4, 7.9, 5.1],
        [0.0, 5.1, 7.9, 5.5],
    ] {
        m.show(Mat::Stone, s.plan(r), y - 0.02, y + 0.22);
    }
    // The upright stone with a plate at each side, and two benches.
    for (r, high) in [
        ([3.35, 3.75, 4.55, 4.45], 0.3),
        ([3.45, 3.85, 4.45, 4.35], 3.2),
        ([1.5, 3.95, 3.05, 4.35], 0.95),
        ([4.85, 3.95, 6.4, 4.35], 0.95),
        ([1.0, 1.1, 2.6, 1.55], 0.45),
        ([5.3, 1.1, 6.9, 1.55], 0.45),
    ] {
        m.solid(Mat::Stone, s.plan(r), y - 0.02, y + high);
    }
    let out = |site: &Site, u: f32, long: f32| site.at(u, -long);
    let long = (0..6).fold(1.0_f32, |long, _| {
        ((y - map::ground(out(&s, 3.95, long))) * 1.9).max(0.3)
    });
    outdoors::steps(
        &mut m,
        out(&s, 3.95, long),
        s.at(3.95, 0.0),
        1.6,
        [map::ground(out(&s, 3.95, long)), y],
        Mat::Stone,
    );

    let (s, y) = (*RAINBOW, court());
    let low = [[0.0, 0.0], [8.6, 0.0], [8.6, 3.9], [0.0, 3.9]]
        .map(|p| map::ground(s.at(p[0], p[1])))
        .into_iter()
        .fold(f32::MAX, f32::min)
        - 0.5;
    m.solid(Mat::Stone, s.plan([0.0, 1.1, 8.6, 3.9]), low, y - 0.12);
    m.floor(s.plan([0.0, 1.1, 8.6, 3.9]), y, 0.12, Mat::RedPaver, Mat::Stone);
    // The walls at the back and the sides, the seats before them and the stone with the names.
    for (r, high) in [
        ([0.0, 3.5, 8.6, 3.9], 1.25),
        ([0.0, 0.5, 0.45, 3.5], 1.45),
        ([8.15, 0.5, 8.6, 3.5], 1.45),
        ([0.45, 3.0, 3.0, 3.5], 0.46),
        ([5.6, 3.0, 8.15, 3.5], 0.46),
        ([0.45, 1.3, 0.9, 3.0], 0.46),
        ([7.7, 1.3, 8.15, 3.0], 0.46),
        ([3.1, 2.3, 5.5, 3.6], 0.4),
        ([3.3, 2.5, 5.3, 3.6], 3.2),
        ([3.05, 2.3, 5.55, 3.8], 3.45),
    ] {
        let foot = if high > 3.3 {
            y + 3.2
        } else if high > 1.4 && high < 2.0 {
            low
        } else {
            y - 0.02
        };
        m.solid(Mat::Stone, s.plan(r), foot, y + high);
    }
    for u in [1.75, 6.85] {
        let foot = map::ground(s.at(u, -0.45));
        outdoors::steps(&mut m, s.at(u, -0.35), s.at(u, 1.1), 2.4, [foot, y], Mat::Stone);
    }
    m
});

static DETAIL: Detail = Detail {
    at: Vec2::new(-612.0, -60.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        GROUNDS.draw(s, &Model::default());
        slides(s);
        climb(s);
        plates(s);
        stones(s);
        lamps(s);
    },
    ground: |s, tile| GROUNDS.ground(s, tile),
};

/// Tall lamps with two heads, a lower one with one, the bins, and three pale rings that stand on the lawn.
const LAMPS: [[f32; 3]; 5] = [
    [-670.0, -77.3, 7.6],
    [-635.5, -64.5, 7.6],
    [-591.5, -85.0, 7.6],
    [-564.0, -43.2, 7.6],
    [-648.7, -79.0, 4.5],
];
const BINS: [[f32; 2]; 2] = [[-645.0, -72.3], [-690.2, -89.3]];
const RINGS: [[f32; 3]; 3] = [[-553.2, -72.3, 0.98], [-573.6, -59.0, 0.68], [-573.0, -52.7, 1.15]];

fn lamps(s: &mut Scene) {
    for [x, z, tall] in LAMPS {
        let y = map::ground(Vec2::new(x, z));
        drum(s, C(0x24272a), [x, z], (y - 0.2, 0.09), (y + tall, 0.05), 8, 0.0);
        let sides: &[f32] = if tall > 6.0 { &[-1.0, 1.0] } else { &[1.0] };
        for side in sides {
            let along = Vec3::new(0.91, 0.0, 0.42).normalize();
            let at = Vec3::new(x, y + tall, z);
            block(
                s,
                C(0x24272a),
                at + along * side * 0.35,
                along,
                Vec3::new(0.7, 0.05, 0.05),
            );
            block(
                s,
                C(0xd8dadb),
                at + along * side * 0.85,
                along,
                Vec3::new(0.5, 0.12, 0.24),
            );
        }
    }
    for p in BINS {
        let y = map::ground(p.into());
        drum(s, C(0x2c3130), p, (y - 0.1, 0.28), (y + 0.95, 0.31), 12, 0.0);
    }
    // Each ring leans a little, with its foot in the grass.
    let along = Vec3::new(0.88, 0.0, -0.47).normalize();
    for [x, z, r] in RINGS {
        let middle = up(Vec2::new(x, z), r - 0.08);
        let lean = (Vec3::Y + along.cross(Vec3::Y) * 0.25).normalize();
        let on = |i: usize| {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            along * a.cos() + lean * a.sin()
        };
        let out = along.cross(lean).normalize() * 0.09;
        for i in 0..24 {
            let (a, b) = (on(i), on(i + 1));
            for (q, toward) in [
                (
                    [a * r + out, b * r + out, b * (r - 0.17) + out, a * (r - 0.17) + out],
                    out,
                ),
                (
                    [a * r - out, b * r - out, b * (r - 0.17) - out, a * (r - 0.17) - out],
                    -out,
                ),
                ([a * r + out, b * r + out, b * r - out, a * r - out], a),
                (
                    [
                        a * (r - 0.17) + out,
                        b * (r - 0.17) + out,
                        b * (r - 0.17) - out,
                        a * (r - 0.17) - out,
                    ],
                    -a,
                ),
            ] {
                sheet3(s, C(0xe2ded2), &q.map(|p| middle + p), middle + toward * 900.0);
            }
        }
    }
}

const LAFAYETTE: [f32; 2] = [-664.8, -60.8];
const TABLET: [f32; 2] = [-677.7, -73.0];

/// A strip that follows the ground: its line, how far to the side it is, half its width and its height over the ground.
fn strip(s: &mut Scene, ink: Ink, line: &[Vec2], aside: f32, half: f32, high: f32) {
    let turned = |i: usize| {
        (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)])
            .normalize()
            .perp()
    };
    let edge = |i: usize, off: f32, up: f32| {
        let p = line[i] + turned(i) * off;
        Vec3::new(p.x, map::ground(line[i]) + up, p.y)
    };
    for i in 0..line.len() - 1 {
        let (a, b) = (aside - half, aside + half);
        sheet3(
            s,
            ink,
            &[
                edge(i, a, high),
                edge(i, b, high),
                edge(i + 1, b, high),
                edge(i + 1, a, high),
            ],
            Vec3::Y * 900.0,
        );
        for (off, way) in [(a, -1.0), (b, 1.0)] {
            let side = turned(i) * way;
            sheet3(
                s,
                ink,
                &[
                    edge(i, off, -0.4),
                    edge(i + 1, off, -0.4),
                    edge(i + 1, off, high),
                    edge(i, off, high),
                ],
                edge(i, off, 0.0) + Vec3::new(side.x, 0.0, side.y) * 900.0,
            );
        }
    }
}

fn slides(s: &mut Scene) {
    let line: Vec<Vec2> = SLIDES
        .map(Vec2::from)
        .windows(2)
        .flat_map(|w| (0..4).map(move |k| w[0].lerp(w[1], k as f32 / 4.0)))
        .chain([SLIDES[SLIDES.len() - 1].into()])
        .collect();
    for aside in [-0.55, 0.55] {
        strip(s, C(0xd6d1c2), &line, aside, 0.45, 0.08);
    }
    for aside in [-1.1, 0.0, 1.1] {
        strip(s, C(0xc2bcab), &line, aside, 0.1, 0.32);
    }
}

/// Long flat stones across the way up.
fn climb(s: &mut Scene) {
    let line = CLIMB.map(Vec2::from);
    for w in line.windows(2) {
        let count = (w[0].distance(w[1]) / 0.62).round() as usize;
        let across = (w[1] - w[0]).normalize().perp();
        for k in 0..count {
            let p = w[0].lerp(w[1], (k as f32 + 0.5) / count as f32);
            block(
                s,
                C(0x9a958a),
                up(p, 0.0),
                Vec3::new(across.x, 0.0, across.y),
                Vec3::new(2.0, 0.24, 0.46),
            );
        }
    }
}

fn plates(s: &mut Scene) {
    let (site, y) = (*VINSON, terrace());
    let f = site.facing(3.95);
    for u in [2.27, 5.62] {
        slab(s, COPPER, f, [u - 0.62, u + 0.62], [y + 0.24, y + 0.8], [-0.01, 0.03]);
    }
    let f = site.facing(3.85);
    slab(s, C(0xb2b2ae), f, [3.55, 4.35], [y + 2.55, y + 2.9], [-0.01, 0.025]);
    let (site, y) = (*RAINBOW, court());
    let f = site.facing(2.5);
    slab(s, GRANITE, f, [3.6, 5.0], [y + 0.7, y + 2.95], [-0.01, 0.04]);
    slab(s, BRONZE, f, [3.72, 4.88], [y + 0.82, y + 2.83], [-0.01, 0.07]);
    // The bed in the middle of the steps, and an urn at each side.
    let c = site.at(4.3, 0.5);
    let g = map::ground(site.at(4.3, -0.4));
    drum(s, M(Mat::Stone), [c.x, c.y], (g - 0.4, 1.1), (g + 0.55, 1.1), 20, 0.0);
    drum(
        s,
        M(Mat::Mulch),
        [c.x, c.y],
        (g + 0.55, 0.95),
        (g + 0.57, 0.95),
        20,
        0.0,
    );
    for (u, v) in [(3.9, 0.4), (4.7, 0.5)] {
        let p = site.at(u, v);
        s.mat(Mat::FreshLeaf)
            .tuft(Vec3::new(p.x, g + 0.7, p.y), Vec3::new(0.35, 0.25, 0.35));
    }
    for u in [2.75, 5.85] {
        let p = site.at(u, 3.2);
        lathe(
            s,
            M(Mat::Stone),
            [p.x, p.y],
            &[
                (y + 0.44, 0.2),
                (y + 0.6, 0.12),
                (y + 1.1, 0.3),
                (y + 1.35, 0.4),
                (y + 1.4, 0.4),
            ],
            12,
            0.0,
        );
    }
}

fn stones(s: &mut Scene) {
    for [x, z, r] in BOULDERS {
        s.mat(Mat::Stone)
            .tuft(up(Vec2::new(x, z), r * 0.5), Vec3::new(r, r * 0.8, r));
    }
    let p = Vec2::from(LAFAYETTE);
    let along = Vec3::new(0.62, 0.0, 0.78).normalize();
    block(s, M(Mat::Stone), up(p, 0.05), along, Vec3::new(1.25, 0.3, 0.75));
    block(s, GRANITE, up(p, 0.9), along, Vec3::new(1.05, 1.42, 0.5));
    block(s, C(0xd2d2ce), up(p, 0.92), along, Vec3::new(0.76, 1.0, 0.56));
    // The tablet leans back: a wedge with its plate on the slope, toward the lawn.
    let p = Vec2::from(TABLET);
    let y = map::ground(p);
    let (side, out) = (Vec2::new(0.6, 0.8), Vec2::new(0.8, -0.6));
    let at = |u: f32, d: f32, up: f32| {
        let q = p + side * u + out * d;
        Vec3::new(q.x, y + up, q.y)
    };
    let far = |d: Vec2, up: f32| Vec3::new(p.x + d.x * 900.0, y + up * 900.0, p.y + d.y * 900.0);
    let (a, b) = (-0.88, 0.88);
    sheet3(
        s,
        GRANITE,
        &[
            at(a, 0.55, -0.2),
            at(b, 0.55, -0.2),
            at(b, -0.05, 1.2),
            at(a, -0.05, 1.2),
        ],
        far(out, 0.4),
    );
    sheet3(
        s,
        GRANITE,
        &[
            at(a, -0.5, -0.2),
            at(b, -0.5, -0.2),
            at(b, -0.35, 1.2),
            at(a, -0.35, 1.2),
        ],
        far(-out, 0.1),
    );
    sheet3(
        s,
        GRANITE,
        &[
            at(a, -0.05, 1.2),
            at(b, -0.05, 1.2),
            at(b, -0.35, 1.2),
            at(a, -0.35, 1.2),
        ],
        far(Vec2::ZERO, 1.0),
    );
    for (u, way) in [(a, -side), (b, side)] {
        sheet3(
            s,
            GRANITE,
            &[
                at(u, 0.55, -0.2),
                at(u, -0.05, 1.2),
                at(u, -0.35, 1.2),
                at(u, -0.5, -0.2),
            ],
            far(way, 0.0),
        );
    }
    let on = |u: f32, t: f32| at(u, 0.55 - 0.6 * t + 0.02, -0.2 + 1.4 * t + 0.01);
    sheet3(
        s,
        BRONZE,
        &[on(-0.7, 0.24), on(0.7, 0.24), on(0.7, 0.66), on(-0.7, 0.66)],
        far(out, 0.4),
    );
}
