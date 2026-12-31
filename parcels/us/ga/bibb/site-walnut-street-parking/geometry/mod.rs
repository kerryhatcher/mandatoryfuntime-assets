//! The county's parking lot on Walnut Street between the railway and Seventh Street: rows of bays with islands, a drive with a lane
//! for bicycles through it from Walnut Street to Riverside Drive, a walk along both streets, and two basins for the rain.
//!
//! The lines are read from the county's drawings, which fall on the kerbs and poles of the aerial photo. The street itself is still
//! the old one: its new pavements, trees and median come with the second phase. Sources are in `notes/walnut-street-parking.md` in
//! the research cache.

mod lines;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        block,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{kit::wound, outdoors, parcel::*},
    },
    map,
};
use lines::*;

pub static PARCEL: Parcel = Parcel {
    address: "Walnut Street Parking, Walnut Street at Seventh Street",
    evidence: &[
        Evidence {
            what: "Kerbs, islands, bays, walks, crossings, the lane, the basins with their drains, and the ground",
            known: Known::Measured,
            from: "The county's drawings C301 and C401 of 13 November 2025, laid over its aerial photo of 2025",
        },
        Evidence {
            what: "That the lot stands",
            known: Known::Seen,
            from: "The county's sheet C201 of 24 August 2026, which shows it under existing conditions",
        },
        Evidence {
            what: "The building that stood here is gone",
            known: Known::Seen,
            from: "Google's aerial photo, looked at on 28 December 2026",
        },
        Evidence {
            what: "Grass on islands and banks; no trees or lamps, as no source shows any",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The new ground, in centimetres at every second metre from a corner. Where the old ground stays, it holds `i16::MIN`.
static HEIGHTS: &[u8] = include_bytes!("heights.bin");
const FROM: Vec2 = Vec2::new(670.0, -370.0);
const SIZE: IVec2 = IVec2::new(112, 84);
const STEP: f32 = 2.0;
/// The land that the work took in.
const SITE: [[f32; 2]; 15] = [
    [676.0, -212.5],
    [686.0, -250.0],
    [704.0, -286.0],
    [726.0, -320.0],
    [742.0, -324.0],
    [745.0, -348.0],
    [786.0, -346.5],
    [800.0, -344.5],
    [820.0, -338.5],
    [842.0, -327.0],
    [864.0, -306.0],
    [879.0, -276.0],
    [885.0, -245.0],
    [878.0, -224.0],
    [860.0, -211.5],
];
const WALKS: [[f32; 4]; 3] = [
    [706.16, -215.37, 730.2, -212.92],
    [715.0, -280.56, 753.0, -279.05],
    [766.5, -280.56, 865.6, -279.05],
];
/// Crossings with bars, along x: from, to, and between which z.
const CROSSINGS: [[f32; 4]; 2] = [[732.4, -215.2, 740.5, -213.1], [757.2, -280.8, 766.4, -278.8]];
/// The striped ground between the bays for disabled people, and the bays themselves.
const HATCHED: [[f32; 4]; 6] = [
    [836.9, -286.0, 839.8, -281.0],
    [846.1, -286.0, 848.9, -281.0],
    [855.2, -286.0, 858.1, -281.0],
    [839.4, -278.6, 842.1, -273.6],
    [848.5, -278.6, 851.2, -273.6],
    [857.6, -278.6, 860.4, -273.6],
];
const RESERVED: [[f32; 2]; 11] = [
    [835.5, -284.6],
    [841.2, -284.6],
    [844.7, -284.6],
    [850.3, -284.6],
    [853.8, -284.6],
    [859.4, -284.6],
    [838.0, -275.0],
    [843.6, -275.0],
    [847.0, -275.0],
    [852.7, -275.0],
    [856.1, -275.0],
];
/// Inlets at the kerbs: x runs along those that are `true`.
const INLETS: [([f32; 2], bool); 14] = [
    ([726.5, -300.0], true),
    ([717.3, -278.2], false),
    ([710.4, -259.0], false),
    ([704.6, -239.8], false),
    ([704.9, -219.9], true),
    ([840.0, -320.2], true),
    ([839.9, -301.2], false),
    ([860.8, -281.3], true),
    ([862.7, -278.3], true),
    ([864.9, -259.0], false),
    ([806.7, -259.0], false),
    ([794.8, -239.0], false),
    ([858.6, -238.8], false),
    ([847.3, -219.5], true),
];
/// Ends of pipes in the banks of the basins, and the way that each looks.
const PIPES: [([f32; 2], [f32; 2]); 4] = [
    ([742.9, -309.4], [0.6, -0.8]),
    ([782.0, -335.6], [-1.0, 0.0]),
    ([801.7, -330.1], [1.0, 0.3]),
    ([831.5, -325.2], [-1.0, -0.2]),
];
/// The box where the larger basin runs over.
const OVERFLOW: Vec2 = Vec2::new(752.8, -341.6);

const PALE: Ink = C(0xb9b5ab);

/// The ground of the drawings over the surveyed one.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let q = (p - FROM) / STEP;
    let corner = q.floor().as_ivec2();
    if corner.min_element() < 0 || corner.x + 1 >= SIZE.x || corner.y + 1 >= SIZE.y {
        return natural;
    }
    let part = q - q.floor();
    let height = |i: i32, j: i32| {
        let k = 2 * ((corner.y + j) * SIZE.x + corner.x + i) as usize;
        let cm = i16::from_le_bytes([HEIGHTS[k], HEIGHTS[k + 1]]);
        if cm == i16::MIN { natural } else { cm as f32 / 100.0 }
    };
    let row = |j: i32| height(0, j) * (1.0 - part.x) + height(1, j) * part.x;
    row(0) * (1.0 - part.y) + row(1) * part.y
}

fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, map::ground(p) + y, p.y)
}
fn points(line: &[[f32; 2]]) -> Vec<Vec2> {
    line.iter().map(|&p| p.into()).collect()
}

fn walk() -> Vec<[f32; 2]> {
    wound(WALK[0].iter().chain(WALK[1]).copied().collect())
}

static DETAIL: Detail = Detail {
    at: Vec2::new(720.0, -250.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground: paint,
};

fn draw(s: &mut Scene) {
    let mut kerb_idx = 0usize;
    for kerb in KERBS {
        for w in points(kerb).windows(2) {
            // In short pieces, so that it follows the ground.
            let count = (w[0].distance(w[1]) / 3.0).ceil().max(1.0);
            for i in 0..count as usize {
                let (a, b) = (
                    w[0].lerp(w[1], i as f32 / count),
                    w[0].lerp(w[1], (i + 1) as f32 / count),
                );
                let dz = (kerb_idx % 2) as f32 * 0.0006;
                kerb_idx += 1;
                beam(s, PALE, lift(a, 0.03), lift(b, 0.03), 0.24 + dz, 0.16 + dz);
            }
        }
    }
    for (p, along) in INLETS {
        let p = Vec2::from(p);
        let way = if along { Vec3::X } else { Vec3::Z };
        block(s, PALE, lift(p, 0.02), way, Vec3::new(1.3, 0.12, 0.8));
        block(s, C(0x2b2d2f), lift(p, 0.03), way, Vec3::new(1.0, 0.12, 0.5));
    }
    for (p, way) in PIPES {
        let (p, way) = (Vec2::from(p), Vec2::from(way).normalize());
        let (side, out) = (Vec3::new(-way.y, 0.0, way.x), Vec3::new(way.x, 0.0, way.y));
        block(s, PALE, lift(p, 0.35), side, Vec3::new(2.2, 1.5, 0.25));
        block(
            s,
            C(0x1d1f21),
            lift(p, 0.35) + out * 0.13,
            side,
            Vec3::new(0.5, 0.5, 0.03),
        );
    }
    block(s, PALE, lift(OVERFLOW, 0.35), Vec3::X, Vec3::new(1.2, 1.3, 1.2));
    block(s, C(0x3a3d40), lift(OVERFLOW, 1.02), Vec3::X, Vec3::new(1.0, 0.06, 1.0));
}

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(SITE.to_vec()), 2);
    s.lay(tile, Mat::Asphalt, &wound(PAVED.to_vec()), 3);
    // To the old edge of Walnut Street and of Riverside Drive.
    s.lay(tile, Mat::Asphalt, &outdoors::rect([727.0, -210.6, 746.2, -208.2]), 3);
    for island in ISLANDS {
        s.lay(tile, Mat::Lawn, &wound(island.to_vec()), 4);
    }
    s.lay_path(tile, Mat::Asphalt, &points(LANE), 1.4, 5);
    let walk = walk();
    s.lay(tile, Mat::Concrete, &walk, 5);
    for plan in WALKS {
        s.lay(tile, Mat::Concrete, &outdoors::rect(plan), 5);
    }
    let line = |s: &mut Scene, a: [f32; 2], b: [f32; 2], wide: f32| {
        s.lay_path(tile, Mat::WhitePaint, &[a.into(), b.into()], wide, 6)
    };
    for &[x, z0, z1] in BAYS {
        line(s, [x, z0], [x, z1], 0.1);
    }
    for &[x0, z, x1] in MIDDLES {
        line(s, [x0, z], [x1, z], 0.1);
    }
    for [x0, z0, x1, z1] in CROSSINGS {
        let bars = ((x1 - x0) / 1.3).round() as usize;
        for i in 0..=bars {
            let x = x0 + i as f32 * (x1 - x0) / bars as f32;
            line(s, [x, z0], [x, z1], 0.45);
        }
    }
    // The crossing at the east goes over the drive at a slant.
    let (a, b) = (Vec2::new(866.6, -280.1), Vec2::new(872.2, -282.3));
    let across = (b - a).normalize().perp() * 1.15;
    for i in 0..5 {
        let p = a.lerp(b, i as f32 / 4.0);
        line(s, (p - across).into(), (p + across).into(), 0.45);
    }
    for [x0, z0, x1, z1] in HATCHED {
        for i in 0..7 {
            let z = z0 + 0.35 + i as f32 * (z1 - z0 - 0.7) / 6.0;
            line(s, [x0 + 0.15, z], [x1 - 0.15, z], 0.12);
        }
    }
    for [x, z] in RESERVED {
        s.lay(
            tile,
            Mat::BlueCloth,
            &outdoors::rect([x - 0.6, z - 0.6, x + 0.6, z + 0.6]),
            6,
        );
        // A wheel and somebody in it, as simple as can be.
        s.lay_path(
            tile,
            Mat::WhitePaint,
            &points(&[
                [x - 0.1, z - 0.4],
                [x - 0.1, z + 0.05],
                [x + 0.25, z + 0.05],
                [x + 0.35, z + 0.4],
            ]),
            0.09,
            7,
        );
        s.lay_path(
            tile,
            Mat::WhitePaint,
            &points(&[
                [x - 0.15, z - 0.05],
                [x - 0.35, z + 0.15],
                [x - 0.2, z + 0.42],
                [x + 0.1, z + 0.4],
            ]),
            0.08,
            7,
        );
    }
}
