//! The two stairs from the lobby to the third floor, and that floor's halls.
//!
//! The stairs are as the owner's photos of 28 December 2026 have them: fifteen steps up from the lobby to a landing with
//! wood panels and an eight-sided window over the chamber's roof, and back up to a hall with a railing over the first
//! flight. Where they stand fits the measured walls round them. What is known of the rooms off the hall is in `plan.rs`.

use super::*;

/// The third floor, and its ceiling.
pub const TOP: f32 = 7.02;
pub const TOP_CEILING: f32 = 10.1;

const BACK: f32 = 373.75;
/// The south side of the hall upstairs, where the upper flights arrive.
pub const HALL_EDGE: f32 = 368.95;
pub const HALL_NORTH: f32 = 366.75;

/// A stair: the x of its first flight, of its second, and of the wall between them. The second is on the outer side.
pub struct Stair {
    pub first: [f32; 2],
    pub second: [f32; 2],
    between: f32,
}

/// The middle of each window over a landing, and its height and radius.
pub const WINDOWS_X: [f32; 2] = [-191.5, -180.0];
pub const WINDOW: [f32; 2] = [9.4, 0.55];

/// The doors to procurement, opposite the lift.
pub const GLASS_DOORS: [f32; 2] = [-190.2, -188.7];

/// The plans of the two wells, for the walls round them upstairs.
pub const WELLS: [[f32; 4]; 2] = [[-194.33, HALL_EDGE, -190.35, BACK], [-180.85, HALL_EDGE, -176.87, BACK]];
