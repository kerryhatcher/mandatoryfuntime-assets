//! The north part of Riverside Cemetery, beyond Interstate 75: sections round a circle of drives, with a gate of 1956 on Riverside Drive.
//! It is the same lot as `riverside_cemetery`, but too far from it to be one model.
//!
//! The stones and trees are in `data/riverside-cemetery-north.bin`, as `graves` reads them. None has a name on it. Heights are above
//! the lab's floor. Sources are in `docs/research/riverside-cemetery.md`.

mod lines;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, slab,
    },
};
use crate::{
    batch::contains,
    city::{
        world::{
            graves,
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Riverside Cemetery, north part, Riverside Drive",
    evidence: &[
        Evidence {
            what: "The places, sizes and tones of the stones and the small tomb houses, the lanes, the kerbs and the wall by the highway",
            known: Known::Measured,
            from: "The county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The ground, the trees with their heights, the top of the wall and the heights of the larger stones",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018, flown to February 2020",
        },
        Evidence {
            what: "The ivy and the bronze plate on the west pier of the gate",
            known: Known::Seen,
            from: "Photo by the cemetery, looked at in 2026",
        },
        Evidence {
            what: "The size of both piers, by their shadows, and that the east one has ivy too",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The shapes of the smaller stones, by their outline, and their heights under trees",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The faces of the tomb houses, and the material of the wall by the highway",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-2198.0, -688.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        for stone in all_stones() {
            stone.draw(s);
        }
        gate(s);
        wall(s);
        kerbs(s);
    },
    ground: paint,
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    // The plate of bronze, on the side of the west pier that looks to the street.
    let site = pier(PIERS[0]);
    let y = map::ground(PIERS[0].into());
    for (i, text) in ["Riverside", "Cemetery", "North Gate", "1956"].into_iter().enumerate() {
        m.sign(
            text,
            Mat::Gold,
            site.at(0.0, -0.545),
            y + 1.62 - [0.0, 0.16, 0.35, 0.53][i],
            site.facing(0.0).out.xz(),
            [0.0105, 0.0105, 0.0095, 0.0095][i],
        );
    }
    m
});

/// The corner that the table counts from, and how many stones and trees it has.
const CORNER: Vec2 = Vec2::new(-2335.0, -1010.0);
const STONES: usize = 2080;
const TREE_COUNT: usize = 558;
static BYTES: &[u8; STONES * graves::STONE + TREE_COUNT * graves::TREE] =
    include_bytes!("riverside-cemetery-north.bin");

/// The middles of the two piers of the gate, west and east of the drive.
const PIERS: [[f32; 2]; 2] = [[-2236.7, -690.6], [-2229.3, -688.3]];
const PIER_TOP: f32 = 2.2;
/// The shrub in the eastern bed.
const SHRUB: Vec2 = Vec2::new(-2229.6, -686.4);

/// A pier from its middle: `u` to the right as seen from the street.
fn pier(at: [f32; 2]) -> Site {
    Site::new(at[0], at[1], 20.5)
}

/// The box of a utility beside the old eastern gate, on its slab.
fn cabinet() -> Site {
    Site::new(-2091.6, -628.8, 17.0)
}

fn all_stones() -> impl Iterator<Item = graves::Stone> {
    graves::stones(BYTES, CORNER, STONES)
}

fn inside(p: Vec2) -> bool {
    p.x > -2322.0 && p.x < -2008.0 && p.y > -996.0 && p.y < -604.0 && contains(lines::LOT, p)
}

fn paved(p: Vec2) -> bool {
    let lane = |(line, wide): &(&[[f32; 2]], f32)| {
        line.windows(2).any(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let t = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, t)) < wide / 2.0
        })
    };
    inside(p) && lines::LANES.iter().any(lane) || contains(&lines::PLAZA, p)
}

fn paint(s: &mut Scene, tile: IVec2) {
    for (line, wide) in lines::LANES {
        let line: Vec<Vec2> = line.iter().map(|&p| p.into()).collect();
        s.lay_path(tile, Mat::Concrete, &line, *wide, 3);
    }
    s.lay(tile, Mat::Concrete, &wound(lines::PLAZA.to_vec()), 4);
    for at in [[-2238.7, -689.4], [-2229.4, -686.7]] {
        s.lay(tile, Mat::Mulch, &outdoors::round(at.into(), 1.6, 20), 3);
    }
    s.lay(tile, Mat::Concrete, &cabinet().plan([-1.4, -0.95, 1.4, 0.95]), 3);
    s.lay(
        tile,
        Mat::Concrete,
        &Site::new(-2086.5, -627.8, 17.0).plan([-1.6, -1.2, 1.6, 1.2]),
        3,
    );
}

/// The two piers under their ivy, with the bronze plate, and the shrub in the eastern bed.
fn gate(s: &mut Scene) {
    for (i, &at) in PIERS.iter().enumerate() {
        let site = pier(at);
        let y = map::ground(at.into());
        site.cuboid(s, C(0x23351d), [-0.46, 0.46], [y - 0.3, y + PIER_TOP], [-0.46, 0.46]);
        // Leaves that stand off the faces and hang over the top.
        for k in 0..5 {
            let h = y + 0.25 + 0.46 * k as f32;
            for (u, v) in [
                (-0.4, -0.38),
                (0.4, -0.38),
                (-0.4, 0.38),
                (0.4, 0.38),
                (0.0, 0.42),
                (-0.44, 0.0),
                (0.44, 0.0),
            ] {
                let p = site.at(u, v);
                s.mat(Mat::DarkLeaf)
                    .tuft(Vec3::new(p.x, h, p.y), Vec3::new(0.2, 0.28, 0.2));
            }
        }
        let top = site.at(0.0, 0.05);
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(top.x, y + PIER_TOP, top.y), Vec3::new(0.52, 0.22, 0.46));
        if i == 0 {
            let f = site.facing(-0.46);
            slab(s, C(0x8a6d3a), f, [-0.36, 0.36], [y + 0.86, y + 1.86], [0.0, 0.06]);
            slab(s, C(0x2a2422), f, [-0.335, 0.335], [y + 0.885, y + 1.835], [0.0, 0.075]);
        }
    }
    graves::bush(s, SHRUB, [0.55, 0.45], Mat::FreshLeaf);
    let site = cabinet();
    let y = map::ground(site.0.origin);
    site.cuboid(s, C(0xc9cbc8), [-1.1, 0.35], [y - 0.1, y + 1.55], [-0.65, 0.65]);
    site.cuboid(s, C(0xb9bcba), [0.35, 1.1], [y - 0.1, y + 1.2], [-0.45, 0.45]);
}

/// The wall against the highway, in panels between posts, with a lighter cap.
fn wall(s: &mut Scene) {
    const FACE: Ink = C(0x9d998f);
    for (a, b, [low, _], tops) in panels() {
        let [p, q] = [(a, tops[0]), (b, tops[1])].map(|(p, top)| Vec3::new(p.x, (low + top) / 2.0, p.y));
        beam(s, FACE, p, q, [0.2, (tops[0] + tops[1]) / 2.0 - low]);
        beam(
            s,
            C(0xc4c1b7),
            p.with_y(tops[0] + 0.05),
            q.with_y(tops[1] + 0.05),
            [0.3, 0.1],
        );
        let along = (b - a).normalize();
        block(
            s,
            FACE,
            Vec3::new(a.x, (low + tops[0] + 0.02) / 2.0, a.y),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(0.32, tops[0] + 0.02 - low, 0.32),
        );
    }
}

/// The pieces of the wall: both ends, its lowest ground and its highest top, and the tops at the ends.
fn panels() -> Vec<(Vec2, Vec2, [f32; 2], [f32; 2])> {
    let mut all = Vec::new();
    for w in lines::WALL.windows(2) {
        let (a, b) = (Vec2::from(w[0].0), Vec2::from(w[1].0));
        let n = (a.distance(b) / 3.0).ceil() as usize;
        for i in 0..n {
            let [t, u] = [i, i + 1].map(|i| i as f32 / n as f32);
            let ends = [a.lerp(b, t), a.lerp(b, u)];
            let tops = [t, u].map(|t| w[0].1 + (w[1].1 - w[0].1) * t);
            let low = ends.map(map::ground).into_iter().fold(f32::MAX, f32::min) - 0.4;
            all.push((ends[0], ends[1], [low, tops[0].max(tops[1])], tops));
        }
    }
    all
}

/// The kerbs of single lots, and those on both sides of the eastern drive.
fn kerbs(s: &mut Scene) {
    let mut kerb = |ink: Ink, a: Vec2, b: Vec2, wide: f32, high: f32| {
        let [p, q] = [a, b].map(|p| outdoors::up(p, high / 2.0 - 0.06));
        beam(s, ink, p, q, [wide, high + 0.12]);
    };
    for line in lines::KERBS {
        let line: Vec<Vec2> = line.iter().map(|&p| p.into()).collect();
        for (a, b) in outdoors::pieces(&line, 2.0) {
            kerb(C(0xa7a59d), a, b, 0.15, 0.06);
        }
    }
    for (a, b) in eastern_drive() {
        kerb(C(0xa9a69c), a, b, 0.16, 0.1);
    }
}

/// The edges of the drive to the old eastern gate, in short pieces, where nothing else is paved.
fn eastern_drive() -> Vec<(Vec2, Vec2)> {
    let mut all = Vec::new();
    for road in map::MAP
        .tile(IVec2::new(-9, -3))
        .roads
        .iter()
        .filter(|road| road.width < 5.5)
    {
        for w in road.points.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            if a.distance(b) < 0.05 {
                continue;
            }
            let out = (b - a).normalize().perp() * (road.width / 2.0 + 0.09);
            for side in [out, -out] {
                all.extend(
                    outdoors::pieces(&[a + side, b + side], 2.5)
                        .into_iter()
                        .filter(|(a, b)| {
                            let middle = (*a + *b) / 2.0;
                            middle.x > -2064.5
                                && middle.y > -733.0
                                && inside(middle)
                                && [*a, middle, *b].iter().all(|&p| !map::on_way(p, 0.0) && !paved(p))
                        }),
                );
            }
        }
    }
    all
}
