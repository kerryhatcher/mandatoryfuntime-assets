//! The parking deck: bands of concrete at every level between columns, open to 1st Street, and mostly closed to the lane. The floors are level at both ends and
//! slope between them.

use super::*;

pub const TOP: f32 = 34.6;

/// The tops of the bands on the side of 1st Street, from the highest: at the south end and at the north end.
const SOUTH: [f32; 7] = [34.53, 31.25, 27.98, 24.7, 21.42, 17.8, 13.76];
const NORTH: [f32; 7] = [33.0, 29.72, 26.45, 23.17, 19.9, 16.4, 12.4];
/// A band is so high, and its top so far above the floor.
const BAND: f32 = 1.25;
const RAIL: f32 = 1.1;
/// Columns on that side, from the south, and where the slope begins and ends.
const COLUMNS: [f32; 8] = [3.3, 7.0, 13.9, 21.3, 28.6, 36.0, 42.8, 49.4];
const SLOPE: [f32; 2] = [13.9, 36.0];

/// The height of a band's top so far from the south end.
fn band(level: usize, along: f32) -> f32 {
    let t = ((along - SLOPE[0]) / (SLOPE[1] - SLOPE[0])).clamp(0.0, 1.0);
    SOUTH[level] + (NORTH[level] - SOUTH[level]) * t
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = DECK;
    // The floors, which one sees through the bays, and the wall down the middle of the slope.
    let mut m = Model::default();
    let (from, to) = (z1 - SLOPE[0], z1 - SLOPE[1]);
    let middle = (x0 + x1) / 2.0;
    for level in 0..7 {
        let (south, north) = (SOUTH[level] - RAIL, NORTH[level] - RAIL);
        m.floor(
            outdoors::rect([x0 + 0.3, from, x1 - 0.3, z1 - 0.3]),
            south,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
        m.ramp(
            vec2(middle, from),
            vec2(middle, to),
            x1 - x0 - 0.6,
            south,
            north,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
        m.floor(
            outdoors::rect([x0 + 0.3, z0 + 0.3, x1 - 0.3, to]),
            north,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
    m.show(
        Mat::Concrete,
        outdoors::rect([middle - 0.15, to, middle + 0.15, from]),
        FOOT,
        NORTH[0] - RAIL,
    );
    m.draw(s);
    street_side(s);
    lane_side(s);
    // The sides to the homes, which show above them and in the courtyard, with a lip round the top level.
    for (f, long, tops) in [
        (face([x0, z0], Vec2::NEG_X), z1 - z0, [NORTH[0], SOUTH[0]]),
        (face([x0, z1], Vec2::Y), x1 - x0, [SOUTH[0]; 2]),
    ] {
        let steps = if tops[0] == tops[1] {
            vec![0.0, long]
        } else {
            vec![0.0, long - SLOPE[1], long - SLOPE[0], long]
        };
        for pair in steps.windows(2) {
            let top = |u: f32| if tops[0] == tops[1] { tops[0] } else { band(0, long - u) };
            shapes_wall(
                s,
                f,
                [pair[0], pair[1]],
                [FOOT, FOOT],
                [top(pair[0]), top(pair[1])],
                CONCRETE,
            );
        }
        for level in 1..6 {
            slab(
                s,
                PALE,
                f,
                [0.0, long],
                [NORTH[level] - BAND, NORTH[level]],
                [0.0, 0.05],
            );
        }
    }
}

/// A piece of wall 0.3 m thick with a foot and a top that may slope. `f` is its outside.
fn shapes_wall(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], low: [f32; 2], high: [f32; 2], paint: Ink) {
    let q = |u: f32, v: f32, d: f32| f.p(u, v, d);
    let slant = (high[1] - high[0]) / (u1 - u0);
    let above = (Vec3::Y - f.right * slant).normalize();
    use crate::city::world::parcels::st_joseph_church::shapes::quad;
    quad(
        s,
        paint,
        [
            q(u0, low[0], 0.0),
            q(u1, low[1], 0.0),
            q(u1, high[1], 0.0),
            q(u0, high[0], 0.0),
        ],
        f.out,
    );
    quad(
        s,
        paint,
        [
            q(u0, low[0], -0.3),
            q(u1, low[1], -0.3),
            q(u1, high[1], -0.3),
            q(u0, high[0], -0.3),
        ],
        -f.out,
    );
    quad(
        s,
        paint,
        [
            q(u0, high[0], 0.0),
            q(u1, high[1], 0.0),
            q(u1, high[1], -0.3),
            q(u0, high[0], -0.3),
        ],
        above,
    );
    quad(
        s,
        paint,
        [
            q(u0, low[0], 0.0),
            q(u1, low[1], 0.0),
            q(u1, low[1], -0.3),
            q(u0, low[0], -0.3),
        ],
        -above,
    );
}

/// The side to 1st Street: a closed stair tower at its south end, and open bays.
fn street_side(s: &mut Scene) {
    let f = face([DECK[2], DECK[3]], Vec2::X);
    slab(s, CONCRETE, f, [0.0, COLUMNS[0]], [FOOT, 36.0], [-3.3, 0.0]);
    let ends = [COLUMNS[0], SLOPE[0], SLOPE[1], 50.0];
    for pair in ends.windows(2) {
        let high = |level: usize| [band(level, pair[0]), band(level, pair[1])];
        for level in 0..7 {
            let top = high(level);
            // The lowest band goes down to the ground.
            let low = if level == 6 { [FOOT; 2] } else { top.map(|y| y - BAND) };
            shapes_wall(
                s,
                f,
                [pair[0], pair[1]],
                low,
                top,
                if level % 2 == 0 { PALE } else { CONCRETE },
            );
        }
    }
    for u in COLUMNS {
        slab(s, PALE, f, [u - 0.3, u + 0.3], [FOOT, band(0, u)], [-0.5, 0.12]);
    }
}

/// The side to the lane. From 1st Street: closed, one open row of bays, closed, and the higher part with the stairs and the lift.
fn lane_side(s: &mut Scene) {
    let f = face([DECK[2], DECK[1]], Vec2::NEG_Y);
    let long = DECK[2] - DECK[0];
    let open = [12.8, 18.2];
    let stairs = 24.6;
    for (from, to, top) in [
        (0.0, open[0], NORTH[0]),
        (open[1], stairs, NORTH[0]),
        (stairs, long, TOP),
    ] {
        slab(s, CONCRETE, f, [from, to], [FOOT, top], [-0.3, 0.0]);
    }
    slab(s, CONCRETE, f, [stairs, long], [NORTH[0] - 1.0, TOP], [-6.8, -0.3]);
    for (level, &top) in NORTH.iter().enumerate() {
        let top = if level == 6 { top.max(12.6) } else { top };
        let low = if level == 6 { FOOT } else { top - BAND };
        slab(s, CONCRETE, f, [open[0], open[1]], [low, top], [-0.3, 0.0]);
        // The panels between the bands are darker, and rough.
        slab(s, PALE, f, [0.0, long], [low.max(top - BAND), top], [0.0, 0.04]);
    }
    for u in [0.35, open[0] - 0.3, open[1] + 0.3, stairs, long - 0.35] {
        slab(
            s,
            PALE,
            f,
            [u - 0.3, u + 0.3],
            [FOOT, if u < stairs { NORTH[0] } else { TOP }],
            [-0.3, 0.08],
        );
    }
    // Low on the wall by the corner: the gas meter with its pipes, and four red caps where the fire engine connects.
    let ground = map::ground(vec2(DECK[2] - 3.0, DECK[1] - 1.0));
    slab(s, GRAY, f, [2.2, 3.1], [ground + 0.45, ground + 0.85], [0.1, 0.4]);
    slab(s, GRAY, f, [2.45, 2.55], [ground, ground + 1.1], [0.15, 0.25]);
    for u in [4.4, 4.9, 5.4, 5.9] {
        slab(
            s,
            C(0xa82a22),
            f,
            [u - 0.09, u + 0.09],
            [ground + 0.75, ground + 0.93],
            [0.0, 0.18],
        );
    }
    slab(
        s,
        C(0xa82a22),
        f,
        [3.9, 4.06],
        [ground + 2.2, ground + 2.36],
        [0.0, 0.14],
    );
}
