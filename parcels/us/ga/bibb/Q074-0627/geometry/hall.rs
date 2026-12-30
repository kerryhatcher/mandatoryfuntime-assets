//! The hall: its columns, windows, paintings and beams.

use super::*;

/// The windows: half their width, both rows, and their middles, in the north from the middle of the hall, and at the sides.
pub const HALF: f32 = 0.78;
pub const ROWS: [[f32; 2]; 2] = [[14.55, 16.25], [17.85, 19.55]];
pub const NORTHS: [f32; 5] = [-9.3, -4.6, 0.0, 4.6, 9.3];
pub const SIDES: [f32; 3] = [20.5, 26.05, 31.6];
