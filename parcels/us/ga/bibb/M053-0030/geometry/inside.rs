//! What is in the rooms. The fireplaces of the old house are where the plan of 1936 has them, with the gilt medallions that the
//! nomination of 1971 mentions. The rest is our own.

use super::*;

/// A box: `[u0, v0, u1, v1]`, from and to over the floor, and its colour.
type Box = ([f32; 4], [f32; 2], Ink);
