//! The rooms of the clubhouse: the restaurant with its counter in the half by the cart shed, and the golf shop, the lobby and two offices
//! in the half by the greens. The restaurant is as photos show it; where the other rooms are is a guess.

use super::{
    club::{EAST, EAST_RIDGE, WEST, WEST_RIDGE, east_top, west_top},
    *,
};

const PLASTER: Ink = C(0xe2d8bd);

/// The walls between the rooms: that before the lobby, that beside the offices, that before the store, and that behind the counter.
const SHOP: f32 = 6.0;
const OFFICES: f32 = 5.25;
const STORE: f32 = 15.5;
const COUNTER: f32 = 26.4;
/// Between the two offices, and along the passage to the back door and beyond the men's room.
const BETWEEN: f32 = 10.55;
const LADIES: f32 = 8.4;
const MEN: f32 = 10.1;
const KITCHEN: f32 = 12.4;

pub fn runs() -> Vec<Run> {
    let [e0, e1, e2, e3] = [EAST[0] + 0.25, EAST[1] + 0.25, EAST[2] - 0.25, EAST[3] - 0.25];
    let [_, w1, w2, w3] = [WEST[0] + 0.25, WEST[1] + 0.25, WEST[2] - 0.25, WEST[3] - 0.25];
    let _ = e1;
    let low = |_: [f32; 2]| FLOOR + 2.5;
    let walls = vec![
        Wall2::inner([e0, SHOP], [e2, SHOP], east_top, Some(EAST_RIDGE), [BRICK, PLASTER]).open(9.6, 1.9),
        Wall2::inner([OFFICES, e3], [OFFICES, SHOP + 0.14], east_top, None, [PLASTER; 2])
            .door(13.2, "bowden_meeting", "Meeting room", Mat::OakFloor)
            .door(8.3, "bowden_office", "Office", Mat::OakFloor),
        Wall2::inner([e0, BETWEEN], [OFFICES - 0.14, BETWEEN], east_top, None, [PLASTER; 2]),
        Wall2::inner(
            [OFFICES + 0.14, STORE],
            [e2, STORE],
            east_top,
            Some(EAST_RIDGE),
            [PLASTER; 2],
        )
        .door(9.8, "bowden_store", "Storage", Mat::OakFloor),
        Wall2::inner(
            [COUNTER, w1],
            [COUNTER, w3],
            west_top,
            Some(WEST_RIDGE),
            [BLOCKS, PLASTER],
        )
        .door(6.9, "bowden_ladies", "Ladies", Mat::PaintGrey)
        .open(9.25, 1.15)
        .door(11.35, "bowden_men", "Men", Mat::PaintGrey)
        .open(13.5, 1.05)
        .hole(15.7, 1.7, [1.08, 2.1], Fill::Open),
        Wall2::inner([COUNTER + 0.14, LADIES], [w2, LADIES], low, None, [PLASTER; 2]),
        Wall2::inner([COUNTER + 0.14, MEN], [w2, MEN], low, None, [PLASTER; 2]),
        Wall2::inner([COUNTER + 0.14, KITCHEN], [w2, KITCHEN], low, None, [PLASTER; 2]),
    ];
    walls.into_iter().map(Wall2::run).collect()
}
