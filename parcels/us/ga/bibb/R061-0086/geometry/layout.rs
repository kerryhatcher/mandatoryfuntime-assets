//! Where everything at the church is, and how large: the data that the other files draw.

use crate::city::*;

/// The front of the portico, in block coordinates, and the direction from there to the back.
pub(super) const FRONT: Vec2 = Vec2::new(-1544.6, -2498.0);
pub const BACK: Vec2 = Vec2::new(0.2921, 0.9564);

/// The way that a ridge runs.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Ridge {
    /// Front to back, with the gables at the ends of `a`.
    Back,
    /// From side to side, with the gables at the ends of `b`.
    Across,
}

/// A box with a pitched roof. The church is made of these, run into each other.
pub(super) struct Mass {
    pub(super) a: (f32, f32),
    pub(super) b: (f32, f32),
    pub(super) eaves: f32,
    pub(super) top: f32,
    pub(super) ridge: Ridge,
    pub(super) roof: Mat,
    /// How far the wall towards the back is set in under the roof.
    pub(super) porch: f32,
}

pub(super) const fn mass(a: (f32, f32), b: (f32, f32), eaves: f32, top: f32, ridge: Ridge) -> Mass {
    Mass {
        a,
        b,
        eaves,
        top,
        ridge,
        roof: Mat::Shingle,
        porch: 0.0,
    }
}

/// How far west of the zero line the middle of the sanctuary is.
pub(super) const AXIS: f32 = -0.25;
/// The sanctuary by the lidar survey: its roof is 17.2 m wide from edge to edge, and narrower over the choir.
pub(super) const NAVE: Mass = mass((4.4, 35.2), (AXIS - 8.2, AXIS + 8.2), 8.2, 12.2, Ridge::Back);
pub(super) const CHOIR: Mass = mass((35.2, 48.5), (AXIS - 6.75, AXIS + 6.75), 8.1, 11.4, Ridge::Back);
/// The tall windows on each side: the first, how far apart they are, and how many, from the county's aerial photo.
pub(super) const WINDOWS: (f32, f32, usize) = (7.0, 5.1, 6);
/// The low building behind the sanctuary, with a corridor of glass along the courtyard.
pub(super) const LINK: Mass = Mass {
    porch: 0.2,
    ..mass((41.8, 52.1), (-17.0, 16.0), 3.0, 5.7, Ridge::Across)
};
pub(super) const EAST_WING: Mass = mass((40.5, 81.3), (-29.4, -15.4), 3.6, 7.0, Ridge::Back);
pub(super) const EAST_ARM: Mass = mass((75.6, 87.0), (-34.8, -13.1), 3.5, 5.9, Ridge::Across);
pub(super) const WEST_WING: Mass = mass((41.8, 78.8), (14.5, 29.2), 3.3, 6.5, Ridge::Back);
pub(super) const WEST_PORCH: Mass = mass((41.8, 55.7), (21.0, 29.8), 3.3, 6.0, Ridge::Across);
/// The family life building of 1983.
pub(super) const FAMILY: Mass = Mass {
    roof: Mat::BrownShingle,
    ..mass((78.0, 108.5), (14.9, 32.3), 4.1, 8.0, Ridge::Back)
};
pub(super) const FAMILY_ARM: Mass = Mass {
    roof: Mat::BrownShingle,
    ..mass((75.7, 86.4), (12.5, 32.5), 3.9, 6.4, Ridge::Across)
};

/// Its low south end: this part has a roof of its own, and the rest of it a flat one.
pub(super) const FAMILY_END: Mass = Mass {
    roof: Mat::BrownShingle,
    ..mass((108.4, 111.8), (23.3, 32.3), 3.5, 5.4, Ridge::Back)
};

pub(super) const MASSES: [&Mass; 10] = [
    &NAVE,
    &CHOIR,
    &LINK,
    &EAST_WING,
    &EAST_ARM,
    &WEST_WING,
    &WEST_PORCH,
    &FAMILY,
    &FAMILY_ARM,
    &FAMILY_END,
];

/// The parts that `rooms` draws the walls of from near, by their place in `MASSES`: all but the sanctuary, whose walls `sanctuary`
/// draws, and the arm of the east wing and the south end, which stay shut.
pub(super) const SHUT: [usize; 2] = [4, 9];

/// Low parts with flat roofs: from and to along `a` and `b`, and the height.
pub(super) const FLATS: [([f32; 4], f32); 3] = [
    ([35.2, 42.0, AXIS + 6.75, AXIS + 9.15], 3.6),
    ([35.2, 42.0, AXIS - 9.15, AXIS - 6.75], 3.6),
    ([108.5, 111.6, 14.9, 23.3], 3.1),
];
/// Flat roofs on posts, where cars stop at the side doors.
pub(super) const CANOPIES: [([f32; 4], f32); 2] = [([47.0, 53.4, -34.4, -29.4], 2.7), ([47.7, 55.7, 29.8, 34.4], 0.4)];

/// The middle of the steeple.
pub(super) const STEEPLE: (f32, f32) = (5.9, AXIS);
/// The front of its lowest stage.
pub(super) const TOWER_FACE: f32 = 3.65;
pub(super) const COLUMNS: [f32; 4] = [AXIS - 5.05, AXIS - 1.85, AXIS + 1.85, AXIS + 5.05];

/// Brick and concrete on the ground: the middle line, the width, and what it is made of.
pub(super) const PAVING: [(Mat, f32, &[[f32; 2]]); 23] = [
    // In front of the portico, with three pale panels, and across the drive.
    (Mat::RedPaver, 19.6, &[[-7.6, 0.3], [3.7, 0.3]]),
    (Mat::Concrete, 3.5, &[[-6.3, 5.5], [-1.8, 5.5]]),
    (Mat::Concrete, 4.8, &[[-6.3, 0.0], [-2.4, 0.0]]),
    (Mat::Concrete, 3.6, &[[-6.3, -5.7], [-1.6, -5.7]]),
    (Mat::RedPaver, 16.8, &[[-23.0, -0.1], [-15.8, -0.1]]),
    (Mat::Concrete, 3.6, &[[-21.6, 5.0], [-17.6, 5.0]]),
    (Mat::Concrete, 5.0, &[[-21.6, -0.4], [-17.6, -0.4]]),
    (Mat::Concrete, 3.6, &[[-21.6, -5.8], [-17.6, -5.8]]),
    // West of the sanctuary.
    (
        Mat::RedPaver,
        2.0,
        &[[1.6, 10.0], [2.2, 20.0], [5.8, 28.0], [5.8, 35.5]],
    ),
    (
        Mat::RedPaver,
        2.0,
        &[[1.8, 11.4], [12.0, 11.6], [21.0, 15.0], [27.0, 17.2], [36.5, 17.2]],
    ),
    (Mat::RedPaver, 1.9, &[[37.2, 9.2], [37.2, 31.0]]),
    // East of it.
    (Mat::RedPaver, 2.3, &[[2.2, -9.4], [2.2, -41.0]]),
    (Mat::RedPaver, 2.0, &[[3.0, -12.2], [37.0, -12.2]]),
    (Mat::RedPaver, 2.6, &[[36.6, -9.2], [36.6, -29.6]]),
    (Mat::RedPaver, 3.4, &[[56.5, -31.2], [75.5, -31.2]]),
    // Round the courtyard's lawn.
    (Mat::RedPaver, 3.0, &[[51.3, 14.5], [51.3, -15.4]]),
    (Mat::RedPaver, 7.7, &[[52.6, 10.6], [70.8, 10.6]]),
    (Mat::RedPaver, 7.6, &[[52.6, -11.6], [70.8, -11.6]]),
    (Mat::RedPaver, 1.6, &[[70.8, 10.6], [87.0, 10.6]]),
    (Mat::RedPaver, 2.0, &[[81.0, 12.5], [81.0, 5.6]]),
    (Mat::RedPaver, 1.8, &[[70.8, -12.0], [90.0, -12.0]]),
    (Mat::RedPaver, 2.4, &[[89.0, -11.2], [89.0, -24.0]]),
    (Mat::Mulch, 3.2, &[[71.4, 8.2], [90.0, 8.2]]),
];
/// Clipped hedges: from and to along `a` and `b`.
pub(super) const HEDGES: [[f32; 4]; 5] = [
    [71.0, 79.4, 5.6, 6.7],
    [82.6, 89.6, 5.6, 6.7],
    [71.0, 89.0, -7.2, -6.0],
    [70.6, 71.7, 6.7, 9.4],
    [70.6, 71.7, -10.6, -7.2],
];
/// Round shrubs: where, and how wide and tall.
pub(super) const SHRUBS: [([f32; 2], f32, f32); 14] = [
    ([-3.5, 14.0], 3.4, 2.6),
    ([-3.2, -15.0], 3.6, 2.6),
    ([4.4, 13.8], 1.8, 3.2),
    ([4.6, -14.6], 2.3, 3.4),
    ([14.0, 18.0], 2.4, 3.0),
    ([15.0, -16.0], 3.2, 3.4),
    ([-18.0, 11.6], 1.3, 1.5),
    ([-16.8, 14.4], 1.3, 1.5),
    ([-16.4, -11.0], 1.2, 1.4),
    ([-17.4, -13.8], 1.2, 1.4),
    ([78.0, -37.4], 2.2, 2.4),
    ([84.6, -36.8], 1.9, 2.4),
    ([38.6, 11.0], 1.0, 1.4),
    ([38.4, -11.4], 1.1, 1.5),
];
