//! The rooms of City Hall that only the full world has: the offices, the old jail and the old fire station (#742, by the owner's word of 29
//! December 2026). Nothing outside this file knows how they lie. `plan` ends the halls in walls and closed doors without it.
//!
//! The rooms are as the county's floor plans have them. What these say of security is left out, and so are the names of people.

use super::{
    annex,
    hall::*,
    inside::*,
    plan::{Room, Way},
    shapes::rectangle,
    *,
};

/// What this adds to a storey.
pub struct More {
    pub rooms: &'static [Room],
    ways: &'static [Way],
    plain: &'static [Way],
}

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let deep = [[WEST, 383.55, -195.2, 395.7], [-195.2, 383.55, -188.45, 395.5]];
    let annex = [
        [WEST, 395.7, -195.2, 396.5],
        [-196.0, 395.5, LINK_EAST, 401.4],
        [annex::BACK_X, annex::NORTH, annex::FRONT_X, annex::SOUTH],
        [-208.0, 403.0, annex::BACK_X, annex::SOUTH],
        [-210.8, 409.7, -208.0, annex::SOUTH],
    ];
    deep.map(|plan| (plan, BASE))
        .into_iter()
        .chain(annex.map(|plan| (plan, ANNEX_FLOOR)))
        .map(|(plan, floor)| (rectangle(plan), base() + floor))
        .collect()
}
