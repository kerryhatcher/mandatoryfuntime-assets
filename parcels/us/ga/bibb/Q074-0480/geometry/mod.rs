//! 756 Poplar Street: a low office of brown brick, with tinted glass between square posts under a wide band of pale panels.
//!
//! Its own axes have `u` to the west along Poplar Street, from the eastern corner of the front, and `v` in from the street to
//! the south. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-756.md`.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{house::Site, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0480"],
    address: "756 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, canopies, frame on the western side, the places to park with their lines",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the assessor's sketch and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front and eastern side: brick, glass, posts, band with its sign, lamps on a string, hedges, flag",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 13 May 2026",
        },
        Evidence {
            what: "The back and the western side, which no photo shows. The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-259.0, 357.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), TOP)],

    contents: draw,
    ground,
};

const WIDE: f32 = 20.9;
const REAR: f32 = 13.4;
const FOOT: f32 = 12.0;
const FLOOR: f32 = 13.1;
const BAND: f32 = 15.95;
const TOP: f32 = 17.8;
/// The glass stands behind the posts, and ends before the brick at the west; on the eastern side it goes round the corner.
const SET: f32 = 0.55;
const GLASS_END: f32 = 14.6;
const CORNER: f32 = 3.0;
const OUT: f32 = 0.95;
/// The lane passes close to the eastern side.
const EAST: f32 = 0.05;
const POSTS: [f32; 5] = [0.2, 5.0, 9.3, 12.4, 14.4];
const HEDGES: [[f32; 4]; 2] = [[0.4, -1.9, 12.3, -1.05], [16.3, -1.9, 20.95, -1.05]];
const FRAME_POSTS: [f32; 3] = [1.5, 7.0, 12.6];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-248.4, 350.75, 180.0));

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &SITE.plan([-3.4, -12.5, 31.4, 21.5]), 1);
    s.lay(tile, Mat::Mulch, &SITE.plan([-0.7, -2.0, 12.4, 0.0]), 2);
    s.lay(tile, Mat::Mulch, &SITE.plan([16.2, -2.0, 21.4, 0.0]), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([12.4, -2.0, 16.2, SET]), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([-0.2, REAR, WIDE + 0.6, REAR + 1.1]), 2);
    // The slanting lines of the places to park, along the street and behind.
    for (from, count, v) in [(4.6, 6, [-12.3, -8.4]), (0.6, 7, [REAR + 1.4, REAR + 5.4])] {
        for i in 0..count {
            let u = from + 3.05 * i as f32;
            let way = if v[0] < 0.0 { 2.3 } else { 2.2 };
            let line = [[u, v[0]], [u + 0.11, v[0]], [u + way + 0.11, v[1]], [u + way, v[1]]]
                .map(|[u, v]| SITE.at(u, v).into());
            s.lay(tile, Mat::YellowPaint, &line, 2);
        }
    }
}

const BRICK: Ink = C(0xa06a45);
const JOINT: Ink = C(0x84583a);
const PALE: Ink = C(0xb1ac98);
const LINE: Ink = C(0x8b8775);
const POST: Ink = C(0x8f8b7a);
const DARK: Ink = C(0x4a4640);
const TINT: Ink = C(0x5b4545);
const BAR: Ink = C(0x3b3532);

fn bricks(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, BRICK, f, u, [FOOT, TOP - 0.15], [-0.3, 0.0]);
    let mut y = FOOT + 0.6;
    while y < TOP - 0.2 {
        panel(s, JOINT, f, u, [y - 0.006, y + 0.006], 0.004);
        y += 0.15;
    }
}

fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let east = SITE.left(0.0);
    bricks(s, f, [GLASS_END, WIDE]);
    bricks(s, east, [-REAR, -CORNER]);
    bricks(s, SITE.right(WIDE), [0.0, REAR]);
    bricks(s, SITE.behind(REAR), [-WIDE, 0.0]);
    bricks(s, SITE.left(GLASS_END), [-SET, 0.0]);
    // The glass on a low wall, with bars between the panes.
    let glass = SITE.facing(SET);
    let door = [12.75, 14.15];
    for (own, span) in [
        (glass, [0.0, door[0]]),
        (glass, [door[1], GLASS_END]),
        (east, [-CORNER, -SET]),
    ] {
        slab(s, POST, own, span, [FOOT, 13.65], [-0.2, 0.0]);
        slab(s, TINT, own, span, [13.65, BAND], [-0.2, -0.04]);
        for y in [13.68, BAND - 0.03] {
            slab(s, BAR, own, span, [y - 0.03, y + 0.03], [-0.04, 0.0]);
        }
        let count = ((span[1] - span[0]) / 1.35).round().max(1.0) as usize;
        for i in 0..=count {
            let u = (span[0] + (span[1] - span[0]) * i as f32 / count as f32).clamp(span[0] + 0.025, span[1] - 0.025);
            slab(s, BAR, own, [u - 0.025, u + 0.025], [13.65, BAND], [-0.04, 0.005]);
        }
    }
    // The doors.
    slab(s, TINT, glass, door, [FOOT, BAND], [-0.2, -0.05]);
    for u in [door[0] + 0.04, (door[0] + door[1]) / 2.0, door[1] - 0.04] {
        slab(s, BAR, glass, [u - 0.04, u + 0.04], [FOOT, BAND], [-0.05, 0.01]);
    }
    for y in [FLOOR + 0.12, FLOOR + 2.1, BAND - 0.05] {
        slab(s, BAR, glass, door, [y - 0.05, y + 0.05], [-0.05, 0.006]);
    }
    for u in [13.33, 13.57] {
        slab(
            s,
            C(0xb8b8b2),
            glass,
            [u - 0.015, u + 0.015],
            [FLOOR + 0.8, FLOOR + 1.3],
            [0.0, 0.05],
        );
    }
    for u in POSTS {
        SITE.cuboid(s, POST, [u - 0.2, u + 0.2], [FOOT, BAND], [0.0, 0.4]);
    }
    // The band of pale panels, and the thin canopy under it.
    slab(s, PALE, f, [0.0, GLASS_END], [BAND, TOP - 0.12], [-0.3, 0.02]);
    slab(s, PALE, east, [-CORNER, 0.0], [BAND, TOP - 0.12], [-0.3, 0.02]);
    for i in 1..14 {
        let u = GLASS_END * i as f32 / 14.0;
        panel(s, LINE, f, [u - 0.012, u + 0.012], [BAND + 0.2, TOP - 0.12], 0.024);
    }
    for v in [1.0, 2.0] {
        panel(s, LINE, east, [-v - 0.012, -v + 0.012], [BAND + 0.2, TOP - 0.12], 0.024);
    }
    SITE.level(
        s,
        PALE,
        &[[0.0, 0.0], [GLASS_END, 0.0], [GLASS_END, SET], [0.0, SET]],
        BAND,
        false,
    );
    SITE.cuboid(s, POST, [-EAST, GLASS_END], [BAND, BAND + 0.18], [-OUT, -0.02]);
    SITE.cuboid(s, POST, [-EAST, -0.02], [BAND, BAND + 0.18], [-0.02, CORNER]);
    // Small lamps on a string along its edge.
    let edge = SITE.facing(-OUT);
    for i in 0..25 {
        let u = -EAST + 0.1 + 0.6 * i as f32;
        let sag = 0.06 * (i % 4) as f32 * (4 - i % 4) as f32 / 4.0;
        slab(
            s,
            C(0x2a2a28),
            edge,
            [u - 0.008, u + 0.008],
            [BAND - 0.1 - sag, BAND],
            [0.0, 0.015],
        );
        slab(
            s,
            Ink::M(Mat::SignGlow),
            edge,
            [u - 0.025, u + 0.025],
            [BAND - 0.17 - sag, BAND - 0.1 - sag],
            [-0.02, 0.03],
        );
    }
    // The sign.
    slab(s, C(0xc2beab), f, [6.6, 9.1], [16.35, 17.6], [0.02, 0.1]);
    s.letters(Mat::BlueCloth, "SDB", f.p(8.1, 17.15, 0.105), f.right, f.out, 0.055);
    s.letters(
        Mat::BlueCloth,
        "INSURANCE",
        f.p(7.85, 16.6, 0.105),
        f.right,
        f.out,
        0.026,
    );
    for k in 0..5 {
        let a = (k as f32 - 2.0) * 0.45;
        bar(
            s,
            C(0x4f86c6),
            f,
            [6.95, 16.95],
            [6.95 + 0.33 * a.sin(), 16.95 + 0.4 * a.cos()],
            0.07,
            [0.1, 0.106],
        );
    }
    s.letters(
        Mat::BlueCloth,
        "SDB",
        east.p(-8.3, 16.6, 0.01),
        east.right,
        east.out,
        0.04,
    );
    // Coping and roof.
    for (u, v) in [
        ([-0.05, WIDE + 0.05], [-0.05, 0.3]),
        ([-0.05, WIDE + 0.05], [REAR - 0.3, REAR + 0.05]),
        ([-0.05, 0.3], [0.3, REAR - 0.3]),
        ([WIDE - 0.3, WIDE + 0.05], [0.3, REAR - 0.3]),
    ] {
        SITE.cuboid(s, DARK, u, [TOP - 0.15, TOP], v);
    }
    SITE.level(
        s,
        C(0xd9d5c9),
        &[
            [0.3, 0.3],
            [WIDE - 0.3, 0.3],
            [WIDE - 0.3, REAR - 0.3],
            [0.3, REAR - 0.3],
        ],
        TOP - 0.2,
        true,
    );
    SITE.cuboid(s, C(0x9a9c98), [16.0, 17.2], [TOP - 0.2, TOP + 0.6], [7.2, 8.4]);
    SITE.cuboid(s, C(0x7c4038), [19.8, 20.6], [TOP - 0.2, TOP + 0.3], [7.9, 9.0]);
    rest(s);
}

fn rest(s: &mut Scene) {
    // The back: a door under a green awning, and windows.
    let back = SITE.behind(REAR);
    slab(s, BAR, back, [-7.05, -5.95], [FOOT, FLOOR + 2.15], [0.0, 0.03]);
    slab(s, TINT, back, [-6.97, -6.03], [FLOOR + 0.05, FLOOR + 2.07], [0.0, 0.04]);
    for u in [2.4, 11.0, 15.0, 19.0] {
        slab(s, BAR, back, [-u - 0.6, -u + 0.6], [14.1, 15.5], [0.0, 0.03]);
        slab(s, TINT, back, [-u - 0.54, -u + 0.54], [14.16, 15.44], [0.0, 0.04]);
    }
    let green = [C(0x2f5d4a), C(0x264c3d)];
    SITE.slope(
        s,
        green,
        &[
            [4.7, 16.1, REAR + 0.01],
            [8.3, 16.1, REAR + 0.01],
            [8.3, 15.55, REAR + 1.5],
            [4.7, 15.55, REAR + 1.5],
        ],
    );
    slab(
        s,
        green[0],
        SITE.behind(REAR + 1.5),
        [-8.3, -4.7],
        [15.3, 15.55],
        [-0.02, 0.0],
    );
    for u in [4.8, 8.2] {
        SITE.cuboid(s, BAR, [u - 0.03, u + 0.03], [FOOT, 15.5], [REAR + 1.41, REAR + 1.47]);
    }
    // The open frame along the western wall.
    for v in FRAME_POSTS {
        SITE.cuboid(
            s,
            C(0x6a5a48),
            [WIDE + 1.95, WIDE + 2.07],
            [FOOT, 15.45],
            [v - 0.06, v + 0.06],
        );
        SITE.cuboid(s, C(0x6a5a48), [WIDE, WIDE + 2.07], [15.45, 15.6], [v - 0.05, v + 0.05]);
    }
    SITE.cuboid(s, C(0x6a5a48), [WIDE + 1.95, WIDE + 2.07], [15.6, 15.72], [1.3, 12.8]);
    // The flag on its pole.
    SITE.cuboid(s, C(0xc9cbca), [15.88, 15.94], [FOOT, 21.0], [-1.02, -0.96]);
    let f = SITE.facing(-0.99);
    for i in 0..13 {
        let y = 20.8 - 0.075 * i as f32;
        let from = if i < 7 { 0.72 } else { 0.0 };
        slab(
            s,
            C(if i % 2 == 0 { 0xa3262e } else { 0xe9e7e2 }),
            f,
            [15.95 + from, 17.75],
            [y - 0.075, y],
            [-0.005, 0.005],
        );
    }
    slab(s, C(0x27325e), f, [15.95, 16.67], [20.8 - 0.525, 20.8], [-0.006, 0.006]);
    for i in 0..15 {
        let (u, y) = (16.02 + 0.14 * (i % 5) as f32, 20.7 - 0.16 * (i / 5) as f32);
        for own in [f, SITE.behind(-0.99)] {
            let u = if own.out == f.out { u } else { -u };
            panel(s, C(0xf0efe9), own, [u - 0.02, u + 0.02], [y - 0.02, y + 0.02], 0.009);
        }
    }
    for [u0, v0, u1, v1] in HEDGES {
        let count = ((u1 - u0) / 0.6) as usize;
        for i in 0..=count {
            let p = SITE.at(u0 + 0.3 + (u1 - u0 - 0.6) * i as f32 / count as f32, (v0 + v1) / 2.0);
            let y = map::ground(p);
            s.mat(Mat::FreshLeaf)
                .tuft(Vec3::new(p.x, y + 0.5, p.y), Vec3::new(0.42, 0.55, 0.42));
        }
    }
}
