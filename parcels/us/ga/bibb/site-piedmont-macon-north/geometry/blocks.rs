//! Each part of the hospital. A later block takes the place of an earlier one where they share a wall.

use std::{borrow::Cow, sync::LazyLock};

use super::*;

pub const BRICK: Ink = C(0xa37d55);
pub const LEDGE: Ink = C(0xd3c4a4);
const FOOT: f32 = 48.0;

pub static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    // Sills at 56.7, 60.9, 65.1 and 69.3 m, in long rows.
    let long = Look::Rows(Rows {
        first: 56.7 - FOOT,
        storey: 4.2,
        wide: 9.0,
        high: 1.9,
        every: 9.0,
        frame: C(0x2b2723),
        ledge: Some(LEDGE),
    });
    let few = Look::Rows(Rows {
        first: 58.2 - FOOT,
        storey: 4.2,
        wide: 2.0,
        high: 1.3,
        every: 6.5,
        frame: C(0x2b2723),
        ledge: None,
    });
    let blank = Look::Blank;
    [
        // Medical Office Building 2, its way in, and the hall to the next.
        ([-14.3, -109.5, -4.2, -106.5], FOOT, 70.2, blank),
        ([-20.2, -106.5, 5.5, -62.9], FOOT, 70.2, long),
        ([-10.4, -62.9, 2.0, -53.5], FOOT, 70.2, long),
        ([2.0, -62.9, 14.6, -53.5], FOOT, 61.5, few),
        // Medical Office Building 1.
        ([-11.2, -53.5, 13.3, -18.2], FOOT, 74.1, long),
        ([3.1, -18.2, 13.3, -12.0], FOOT, 74.1, blank),
        // The low parts at the back, with the emergency room.
        ([-57.6, -31.0, -27.0, 11.0], FOOT, 61.8, few),
        ([-41.0, 11.0, -27.0, 17.5], FOOT, 61.8, blank),
        // The porch over the drive to the emergency room, and the one of the Outpatient Center.
        ([-55.6, 11.0, -41.0, 17.5], 60.0, 61.8, blank),
        ([-27.0, -34.0, -11.2, -13.6], FOOT, 60.4, blank),
        ([-38.0, -13.6, -13.6, 24.8], FOOT, 61.8, few),
        // The hall behind the entrance.
        ([3.1, -12.0, 8.3, -4.5], FOOT, 65.2, blank),
        ([3.1, -4.5, 9.0, 24.8], FOOT, 61.0, blank),
        // The hospital, in the shape of a cross.
        ([-13.6, -2.2, 3.1, 24.8], FOOT, 70.1, long),
        ([-39.5, 24.8, 29.0, 44.0], FOOT, 70.1, long),
        ([-43.5, 30.0, -39.5, 43.0], FOOT, 70.1, blank),
        ([-39.85, 24.8, -39.5, 30.0], FOOT, 59.4, blank),
        ([-39.5, 24.45, -38.0, 24.8], FOOT, 59.4, blank),
        ([29.0, 28.4, 32.2, 37.6], FOOT, 70.1, blank),
        ([-48.4, 31.0, -43.5, 39.5], 59.9, 61.3, blank),
        ([-30.0, 44.0, -13.8, 52.4], FOOT, 61.4, blank),
        ([-13.8, 44.0, -2.2, 52.4], FOOT, 70.1, long),
        ([-30.0, 52.4, -2.2, 67.6], FOOT, 70.1, long),
        ([-32.0, 57.6, -30.0, 73.6], FOOT, 70.1, blank),
        ([-30.0, 67.6, -12.7, 79.2], FOOT, 70.1, long),
        ([-9.4, 53.3, 1.6, 61.8], FOOT, 74.2, blank),
        ([-12.7, 67.6, 2.0, 85.0], FOOT, 61.4, few),
        ([-30.0, 79.2, -12.7, 82.0], FOOT, 61.4, blank),
        ([-56.6, 73.2, -32.0, 91.8], FOOT, 57.1, few),
        ([-32.0, 82.0, -12.7, 91.8], FOOT, 57.1, few),
        // The tall tower, with its fin.
        ([-10.0, -18.4, 3.1, -2.0], FOOT, 78.4, blank),
        ([3.1, -5.4, 7.9, -2.0], FOOT, 78.4, blank),
    ]
    .into_iter()
    .map(|(plan, foot, top, look)| Block {
        plan: Cow::Owned(FRAME.rect(plan)),
        foot,
        top,
        wall: BRICK,
        look,
    })
    .collect()
});
