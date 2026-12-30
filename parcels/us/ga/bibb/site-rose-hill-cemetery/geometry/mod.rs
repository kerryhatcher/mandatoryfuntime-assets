//! Rose Hill Cemetery, 1071 Riverside Drive: laid out from 1840 by Simri Rose on the hills and ravines above the Ocmulgee, with
//! terraces, walled family lots and winding drives. It has three gates of white brick, and Oak Ridge in its western part, where
//! people who were enslaved were buried.
//!
//! The thousands of stones and trees are in `data/rose-hill-cemetery.bin`, as `graves` reads them: each stands where the county's photo
//! has it, with its size and its tone. The words of those that are known are in `data/inscriptions.txt`. What lies east of x = -750 is
//! too far away for this model, and is in `rose_hill_cemetery_east`. Heights are above the lab's floor. Sources are in
//! `docs/research/rose-hill-cemetery.md`.

mod gates;
mod lines;
mod lodge;

mod tombs;

use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, vec2, vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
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
    address: "Rose Hill Cemetery, 1071 Riverside Drive",
    evidence: &[
        Evidence {
            what: "The places, sizes and tones of the stones, the walls round the lots, the plans of the gates, the lodge, the tomb, the walks and the plaza",
            known: Known::Measured,
            from: "The county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The ground, the trees with their heights, and the heights of the gates, the roofs and the larger stones",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018, flown to February 2020",
        },
        Evidence {
            what: "The faces of the three gates and their lettering, the lodge with its veranda and round porch, and the Dunlap tomb",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, 2014 and 2021, and Street View, 2016 and 2019",
        },
        Evidence {
            what: "The fences of Madison Street, the pavilion there, and the graves, hedge and fence of the musicians' plot",
            known: Known::Seen,
            from: "Street View, 2016, and photos on Wikimedia Commons",
        },
        Evidence {
            what: "The height of the round kiosk, which is newer than the lidar, by its shadow, and what holds its roof",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The heights of the lots' walls, which are of brick and which of stone, and the shapes of the smaller stones",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The faces of the shed, the pyramids on the plaza, and the back of the lodge's lean-to",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-943.0, -496.0), Vec2::new(-810.0, -493.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1120.0, -620.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || masses().into_iter().map(|(plan, _, top)| (plan, top)).collect(),

    contents: |s| {
        MODEL.draw(s);
        gates::draw(s);
        lodge::draw(s);
        tombs::draw(s);
        for stone in all_stones() {
            stone.draw(s);
        }
        for LotWall(a, b, thick, top, inks) in lot_walls() {
            graves::level_wall(s, inks, a, b, thick, top);
        }
        boards(s);
    },
    ground: |s, tile| {
        lodge::paint(s, tile);
        tombs::paint(s, tile);
        // The walk of brick along the street, from the gate to the south-east, and the one of concrete round the lodge.
        s.lay_path(tile, Mat::RedPaver, &BRICK_WALK.map(Vec2::from), 2.0, 5);
        s.lay_path(tile, Mat::Concrete, &LODGE_WALK.map(Vec2::from), 1.7, 5);
    },
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    gates::build(&mut m);
    lodge::build(&mut m);
    tombs::build(&mut m);
    for (site, y, words) in [
        (
            rules(),
            rules_at() + 1.95,
            ["City of Macon", "Parks & Recreation", "Department"],
        ),
        (
            rules_main(),
            rules_main_at() + 1.75,
            ["Rules & Regulations", "for Rose Hill", "Cemetery"],
        ),
    ] {
        for (i, text) in words.into_iter().enumerate() {
            m.sign(
                text,
                Mat::WhitePaint,
                site.at(0.0, -0.036),
                y - 0.12 * i as f32,
                site.facing(0.0).out.xz(),
                0.0085,
            );
        }
    }
    m
});

const BRICK_WALK: [[f32; 2]; 7] = [
    [-933.9, -505.2],
    [-929.0, -498.6],
    [-924.0, -491.4],
    [-919.6, -484.8],
    [-915.0, -480.0],
    [-908.0, -475.6],
    [-900.5, -472.0],
];
const LODGE_WALK: [[f32; 2]; 7] = [
    [-937.6, -497.0],
    [-937.2, -493.0],
    [-937.4, -488.6],
    [-939.0, -484.6],
    [-942.0, -481.6],
    [-947.5, -477.6],
    [-954.0, -473.0],
];

/// The corner that the table counts from, and how many stones and trees it has.
const CORNER: Vec2 = Vec2::new(-1379.75, -945.19);
const STONES: usize = 6520;
const TREE_COUNT: usize = 2708;
static BYTES: &[u8; STONES * graves::STONE + TREE_COUNT * graves::TREE] = include_bytes!("rose-hill-cemetery.bin");

fn all_stones() -> impl Iterator<Item = graves::Stone> {
    graves::stones(BYTES, CORNER, STONES)
}

fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [lodge::masses(), tombs::masses()].concat()
}

/// The walls round the family lots that are drawn: from, to, thickness, top and the inks of face and coping.
struct LotWall(Vec2, Vec2, f32, f32, [Ink; 2]);

/// They are of brick, of light stone or of dark cement, and low enough to step over from above.
fn lot_walls() -> Vec<LotWall> {
    let gate_walls: Vec<_> = gates::all().iter().map(|gate| gate.site.0).collect();
    let houses = masses();
    let one = |&([x0, z0, x1, z1], wide, look): &([f32; 4], u8, u8)| {
        let (a, b) = (vec2(x0, z0), vec2(x1, z1));
        let points = [a, (a + b) / 2.0, b];
        let at_gate = |p: Vec2| {
            gate_walls.iter().any(|gate| {
                (-1.0..22.0).contains(&(p - gate.origin).dot(gate.u)) && (p - gate.origin).dot(gate.v).abs() < 0.9
            })
        };
        let is_low = gates::LOW.iter().any(|&(p, q, ..)| {
            points
                .iter()
                .filter(|&&r| map::distance_to_line(r, p.into(), q.into()) < 0.6)
                .count()
                >= 2
        });
        if is_low
            || points.iter().any(|&p| at_gate(p) || map::on_way(p, -0.3))
            || houses.iter().any(|(plan, ..)| contains(plan, points[1]))
        {
            return None;
        }
        // A third of the dark ones is brick under a coping of cement, as the photos have it.
        let brick = look == 2 || look == 0 && (x0 * 7.0 + z0 * 3.0) as i32 % 3 == 0;
        let inks = match (brick, look) {
            (true, 2) => [C(0x7c4335), C(0x86503f)],
            (true, _) => [C(0x74402f), C(0x7d7a72)],
            (_, 1) => [C(0xaaa89e), C(0xb8b6ac)],
            _ => [C(0x6f6d67), C(0x7a7871)],
        };
        let top = if a.distance(b) > 9.0 && look != 1 { 0.27 } else { 0.2 };
        Some(LotWall(a, b, f32::from(wide) / 100.0 - 0.06, top, inks))
    };
    lines::WALLS.iter().filter_map(one).collect()
}

/// The boards with the rules beside the gate of Madison Street and the main gate.
fn rules() -> Site {
    let p = gates::MADISON.site.at(1.55, -1.6);
    Site::new(p.x, p.y, -5.05)
}
fn rules_at() -> f32 {
    map::ground(rules().at(0.0, 0.0))
}
fn rules_main() -> Site {
    let p = gates::MAIN.site.at(16.4, -0.9);
    Site::new(p.x, p.y, -20.9)
}
fn rules_main_at() -> f32 {
    map::ground(rules_main().at(0.0, 0.0))
}

fn boards(s: &mut Scene) {
    for (site, y, [low, high], half, posts) in [
        (rules(), rules_at(), [0.85, 2.15], 0.8, 0.55),
        (rules_main(), rules_main_at(), [1.05, 1.95], 0.62, 0.0),
    ] {
        site.cuboid(s, C(0x23262b), [-half, half], [y + low, y + high], [-0.03, 0.03]);
        for u in if posts > 0.0 { vec![-posts, posts] } else { vec![0.0] } {
            site.cuboid(
                s,
                C(0x33363a),
                [u - 0.03, u + 0.03],
                [y - 0.3, y + high - 0.05],
                [0.03, 0.09],
            );
        }
        // Lines of small print.
        let rows = ((high - low - 0.5) / 0.075) as usize;
        for i in 0..rows {
            let h = y + low + 0.07 + 0.075 * i as f32;
            slab(
                s,
                C(0x8f9294),
                site.facing(-0.03),
                [-half + 0.08, half - 0.08 - 0.09 * (i % 3) as f32],
                [h, h + 0.022],
                [0.0, 0.004],
            );
        }
    }
}
