//! The walls of each part, up to its eaves. A later block takes the place of an earlier one where they share a wall.

use std::{borrow::Cow, sync::LazyLock};

use super::*;

pub const BRICK: Ink = C(0xa98a6c);
pub const SIDING: Ink = C(0xe2ddd0);
pub const WHITE: Ink = C(0xf0eee8);
const FOOT: f32 = 35.4;
/// The round bay of the house: its middle and radius.
pub const BAY: ([f32; 2], f32) = ([94.5, 30.9], 3.1);

pub static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    // The wings have one floor, at 40.0 m, and the house has two, at 37.9 and 41.9.
    let wing = Look::Rows(Rows {
        first: 40.9 - FOOT,
        storey: 9.0,
        wide: 1.8,
        high: 1.4,
        every: 3.7,
        frame: WHITE,
        ledge: None,
    });
    let house = Look::Rows(Rows {
        first: 38.6 - FOOT,
        storey: 4.0,
        wide: 1.0,
        high: 2.0,
        every: 2.4,
        frame: WHITE,
        ledge: None,
    });
    let blank = Look::Blank;
    let bay: Vec<[f32; 2]> = round(BAY.0.into(), BAY.1, 12);
    [
        // Wings, the block at the back, and the low roof between the courtyards.
        (FRAME.rect([5.0, -33.0, 32.5, -18.5]), 43.3, BRICK, wing),
        (FRAME.rect([-2.2, -18.5, 85.0, -4.4]), 42.5, BRICK, wing),
        (FRAME.rect([-5.2, -18.3, -2.2, -4.0]), 41.6, BRICK, blank),
        (FRAME.rect([-2.2, -11.5, 19.6, 27.0]), 43.2, BRICK, wing),
        (FRAME.rect([47.7, -4.4, 61.8, 12.9]), 42.5, BRICK, wing),
        (FRAME.rect([61.8, -4.4, 71.4, 12.9]), 43.2, BRICK, blank),
        (FRAME.rect([71.4, -11.5, 85.0, 12.0]), 42.5, BRICK, wing),
        (FRAME.rect([85.0, -7.8, 88.2, 2.4]), 42.4, BRICK, blank),
        (FRAME.rect([19.6, 12.9, 72.0, 26.1]), 43.4, BRICK, wing),
        (FRAME.rect([72.0, 12.0, 85.6, 18.0]), 44.6, BRICK, wing),
        (FRAME.rect([72.0, 18.0, 76.4, 25.2]), 44.6, BRICK, blank),
        (FRAME.rect([76.4, 18.0, 80.0, 20.2]), 44.6, BRICK, blank),
        // The flat back of the house.
        (FRAME.rect([78.2, 20.2, 86.5, 26.2]), 44.9, SIDING, house),
        (FRAME.rect([79.8, 26.2, 86.5, 32.1]), 44.9, SIDING, house),
        // The house.
        (FRAME.rect([86.5, 24.0, 91.0, 30.9]), 45.4, SIDING, house),
        (FRAME.rect([88.2, 17.4, 93.0, 24.0]), 45.4, SIDING, house),
        (FRAME.rect([91.0, 18.9, 98.5, 30.9]), 45.4, SIDING, house),
        (
            FRAME.outline(&bay),
            45.4,
            SIDING,
            Look::Rows(Rows {
                first: 38.6 - FOOT,
                storey: 4.0,
                wide: 0.9,
                high: 2.0,
                every: 1.5,
                frame: WHITE,
                ledge: None,
            }),
        ),
    ]
    .into_iter()
    .map(|(plan, top, wall, look)| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall,
        look,
    })
    .collect()
});
