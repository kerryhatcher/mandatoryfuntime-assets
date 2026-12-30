//! The ground of the course and its trees, from the lidar survey of 2018 to 2020 and the county's photo of 2025.
//!
//! `data/bowden-ground.bin` has them as whole numbers of 16 bits, the lower byte first. First the height of the ground at every
//! 5 metres from `CORNER`, row by row along x, in centimetres, with `AWAY` where the course is not. Then the heights at every metre
//! round each green, tee and bunker, as `PATCHES` says. Last the trees: place from `CORNER`, radius of the crown and height,
//! in decimetres.

use glam::{IVec2, Vec2};

use crate::map::Patch;

const CORNER: Vec2 = Vec2::new(2700.0, -5960.0);
const WIDE: usize = 255;
const DEEP: usize = 327;
const AWAY: i16 = i16::MIN;
const BYTES_LONG: usize = 372606;

const BYTES: &[u8; BYTES_LONG] = include_bytes!("bowden-ground.bin");

const fn number(at: usize) -> i16 {
    i16::from_le_bytes([BYTES[at * 2], BYTES[at * 2 + 1]])
}

const fn read<const N: usize>(from: usize) -> [i16; N] {
    let mut all = [0; N];
    let mut i = 0;
    while i < N {
        all[i] = number(from + i);
        i += 1;
    }
    all
}

static LEVELS: [i16; WIDE * DEEP] = read(0);

/// The surveyed height of the corner of the grid that is nearest, if that is on the course.
fn surveyed(p: Vec2) -> Option<f32> {
    let at = ((p - CORNER) / 5.0).round();
    if at.x < 0.0 || at.y < 0.0 || at.x >= WIDE as f32 || at.y >= DEEP as f32 {
        return None;
    }
    let height = LEVELS[at.y as usize * WIDE + at.x as usize];
    (height != AWAY).then(|| height as f32 / 100.0)
}

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    surveyed(p).unwrap_or(natural)
}

macro_rules! part {
    ($x:literal, $z:literal, $wide:literal, $count:literal, $from:literal) => {{
        static HEIGHTS: [i16; $count] = read($from);
        Patch {
            first: IVec2::new($x, $z),
            wide: $wide,
            heights: &HEIGHTS,
        }
    }};
}

/// The ground at every metre round the greens, the tees, the bunkers and the targets.
#[rustfmt::skip]
pub static PATCHES: [Patch; 41] = [
    part!(2770, -5030, 46, 2116, 83385),
    part!(3030, -4720, 46, 2116, 85501),
    part!(3115, -4510, 51, 2856, 87617),
    part!(3210, -4540, 51, 2856, 90473),
    part!(3220, -5070, 46, 2346, 93329),
    part!(3010, -4845, 51, 2856, 95675),
    part!(3010, -5345, 66, 3036, 98531),
    part!(3275, -5325, 46, 2116, 101567),
    part!(2960, -5445, 46, 2346, 103683),
    part!(2930, -5915, 46, 2116, 106029),
    part!(3525, -5825, 46, 2116, 108145),
    part!(3300, -5460, 111, 11766, 110261),
    part!(3650, -5275, 46, 1886, 122027),
    part!(3770, -5465, 51, 1836, 123913),
    part!(3565, -5685, 61, 3416, 125749),
    part!(3655, -5665, 46, 1886, 129165),
    part!(3870, -5775, 41, 1886, 131051),
    part!(2970, -5525, 51, 2091, 132937),
    part!(2995, -5925, 31, 961, 135028),
    part!(3465, -5740, 56, 2016, 135989),
    part!(3635, -5620, 26, 676, 138005),
    part!(3740, -5750, 26, 676, 138681),
    part!(3715, -5585, 36, 1296, 139357),
    part!(3805, -5530, 26, 806, 140653),
    part!(2900, -5480, 21, 546, 141459),
    part!(2860, -5455, 66, 4686, 142005),
    part!(2945, -5775, 26, 676, 146691),
    part!(2910, -5665, 31, 806, 147367),
    part!(3500, -5500, 26, 676, 148173),
    part!(3900, -5725, 26, 806, 148849),
    part!(3690, -5325, 21, 546, 149655),
    part!(2770, -4985, 36, 936, 150201),
    part!(2955, -4730, 36, 1296, 151137),
    part!(3155, -5125, 46, 2806, 152433),
    part!(2970, -4890, 31, 1116, 155239),
    part!(2875, -5335, 31, 961, 156355),
    part!(2915, -4805, 26, 806, 157316),
    part!(2930, -5395, 26, 676, 158122),
    part!(2925, -5230, 36, 1296, 158798),
    part!(2940, -5165, 36, 1296, 160094),
    part!(2920, -5130, 31, 961, 161390),
];
