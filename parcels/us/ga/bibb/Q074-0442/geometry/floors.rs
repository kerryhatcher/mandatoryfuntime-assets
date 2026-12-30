//! The two upper floors with their partitions, the second stair, and the ceiling.

use super::*;

const TALL: f32 = THIRD - DEEP;
const HEAD: f32 = 2.15;
/// The opening for the stair from the street, from its head to where the landing passes under.
const WELL_UP: [f32; 2] = [8.3, 12.0];
/// The second stair: along `v` from its foot to a landing, then along `u` to the third floor.
const FOOT_V: f32 = 20.75;
const LANDING: [f32; 4] = [5.03, 16.1, 6.6, 17.67];
const LAST: f32 = 9.6;
const HALFWAY: f32 = (SECOND + THIRD) / 2.0;

pub fn build(m: &mut Model) {
    let (w, r, e) = (WIDE - 0.1, REAR - 0.1, 0.1);
    let mut floor = |corners: &[[f32; 2]], y: f32| m.floor(SITE.outline(corners), y, DEEP, Mat::OakFloor, Mat::Trim);
    let [v0, v1] = [HALL[0] + 0.06, HALL[1] - 0.06];
    let at = |v: f32| (v - WELL[0][1]) * WELL[1][0] / (WELL[1][1] - WELL[0][1]);
    floor(
        &[[e, e], [w, e], [w, v0], [at(v0) - 0.1, v0], [e, WELL[0][1] + 0.1]],
        SECOND,
    );
    floor(&[[WELL_UP[1], v0], [w, v0], [w, v1], [WELL_UP[1], v1]], SECOND);
    floor(
        &[
            [at(v0) - 0.1, v0],
            [WELL_UP[0], v0],
            [WELL_UP[0], v1],
            [2.9, v1],
            [2.9, WELL[1][1]],
        ],
        SECOND,
    );
    floor(
        &[
            [2.9, v1],
            [w, v1],
            [w, r],
            [e, r],
            [e, WELL[3][1] - 0.1],
            [2.9, WELL[2][1]],
        ],
        SECOND,
    );
    let [u0, a, u1, b] = LANDING;
    let c = 18.6;
    floor(&[[e, e], [w, e], [w, a], [e, a]], THIRD);
    floor(&[[e, a], [u0 - 0.06, a], [u0 - 0.06, c], [e, c]], THIRD);
    floor(&[[LAST, a], [w, a], [w, c], [LAST, c]], THIRD);
    floor(
        &[[u1 + 0.04, b - 0.03], [LAST, b - 0.03], [LAST, c], [u1 + 0.04, c]],
        THIRD,
    );
    floor(
        &[
            [e, c],
            [w, c],
            [w, r],
            [e, r],
            [e, WELL[3][1] - 0.1],
            [2.9, WELL[2][1]],
            [2.9, WELL[1][1]],
            [e, WELL[0][1] + 0.1],
        ],
        THIRD,
    );
    // The ceiling of the third floor.
    let t = THICK - 0.02;
    for part in [
        &[
            [t, t],
            [WIDE - t, t],
            [WIDE - t, WELL[1][1]],
            [3.2, WELL[1][1]],
            [t, 19.6],
        ][..],
        &[
            [3.2, WELL[1][1]],
            [WIDE - t, WELL[1][1]],
            [WIDE - t, WELL[2][1]],
            [3.2, WELL[2][1]],
        ],
        &[
            [3.2, WELL[2][1]],
            [WIDE - t, WELL[2][1]],
            [WIDE - t, REAR - t],
            [t, REAR - t],
            [t, 26.1],
        ],
    ] {
        m.show(Mat::Trim, SITE.outline(part), CEILING, CEILING + 0.06);
    }
    second(m);
    third(m);
    stair(m);
    for (u, v) in [
        (8.2, 3.0),
        (13.0, 4.0),
        (13.0, 10.7),
        (3.4, 5.0),
        (3.4, 13.0),
        (8.2, 13.5),
        (9.6, 24.0),
        (12.8, 28.4),
        (3.0, 28.4),
        (14.0, 20.6),
    ] {
        m.light(SITE.at(u, v), TALL - 0.5, 28_000.0, 9.0);
    }
    for (u, v) in [
        (11.8, 4.0),
        (4.6, 4.0),
        (11.8, 11.0),
        (4.6, 11.0),
        (12.8, 17.0),
        (11.6, 23.0),
        (11.6, 28.4),
        (2.6, 28.4),
        (3.0, 17.2),
    ] {
        m.light(SITE.at(u, v), CEILING - 0.5, 28_000.0, 9.0);
    }
}

/// Offices on both sides of a corridor, as they were in 2017.
fn second(m: &mut Model) {
    let far = WIDE - THICK;
    let y = [SECOND, TALL];
    let mut along = |u: f32, v: [f32; 2], ways: &[[f32; 2]]| partition(m, Line::Along(u), v, y, HEAD, ways);
    along(
        9.68,
        [THICK, HALL[0]],
        &[[4.73, 6.5], [10.6, 11.57], [14.25, 15.35], [18.9, 19.8]],
    );
    along(6.68, [THICK, 15.13], &[[4.67, 6.5]]);
    along(13.44, [16.4, 18.75], &[]);
    along(12.06, [18.75, 25.13], &[[19.1, 20.0], [23.28, 24.25]]);
    along(4.97, [15.13, 21.75], &[[16.35, 17.35]]);
    along(6.26, [21.75, 23.95], &[[22.4, 23.4]]);
    along(3.9, [25.13, REAR - THICK], &[[30.05, 31.0]]);
    along(2.68, [26.4, 29.77], &[]);
    along(1.4, [28.1, 29.77], &[]);
    let mut at = |v: f32, u: [f32; 2], ways: &[[f32; 2]]| partition(m, Line::At(v), u, y, HEAD, ways);
    at(7.67, [9.68, far], &[]);
    at(13.7, [9.68, far], &[]);
    at(16.4, [9.68, 13.44], &[]);
    at(18.75, [9.68, far], &[[12.24, 13.2]]);
    at(HALL[0], [9.68, 12.06], &[]);
    at(25.13, [3.9, far], &[[12.8, 13.76], [6.48, 7.46]]);
    at(15.13, [THICK, 6.68], &[[5.36, 6.32]]);
    at(10.8, [THICK, 6.68], &[]);
    at(17.45, [THICK, 4.97], &[]);
    at(21.75, [2.9, 6.26], &[[3.58, 4.55]]);
    // Keep the partition face clear of the window trim at the light well.
    at(23.93, [3.1, 6.26], &[]);
    at(29.77, [THICK, 2.68], &[[1.5, 2.5]]);
    at(28.1, [1.4, 2.68], &[]);
    // Rails round the opening of the stair.
    for v in [HALL[0], HALL[1]] {
        let to = if v < 21.0 { 9.62 } else { WELL_UP[1] };
        rail(m, [WELL_UP[0], v], [to, v], SECOND);
    }
    // Chimney breasts, one with its mantel and mirror.
    for [a, b] in [[3.8, 5.4], [11.2, 12.8], [16.75, 18.05], [22.0, 23.45]] {
        m.solid(
            Mat::Trim,
            SITE.plan([far - 0.15, a, far, b]),
            SECOND - 0.02,
            TALL + 0.02,
        );
    }
    m.solid(
        Mat::Pine,
        SITE.plan([THICK + 0.02, 4.7, 0.62, 6.3]),
        SECOND - 0.02,
        SECOND + 1.25,
    );
    m.solid(
        Mat::Pine,
        SITE.plan([THICK + 0.02, 4.6, 0.7, 6.4]),
        SECOND + 1.25,
        SECOND + 1.32,
    );
    m.show(
        Mat::Charcoal,
        SITE.plan([0.61, 5.05, 0.635, 5.95]),
        SECOND,
        SECOND + 0.85,
    );
    m.show(
        Mat::Pine,
        SITE.plan([THICK + 0.02, 4.8, 0.42, 6.2]),
        SECOND + 1.32,
        SECOND + 2.9,
    );
    m.show(
        Mat::Steel,
        SITE.plan([0.42, 4.95, 0.435, 6.05]),
        SECOND + 1.45,
        SECOND + 2.75,
    );
    // Two toilets, back to back.
    for v in [[28.18, 28.85], [27.35, 28.02]] {
        m.solid(
            Mat::Trim,
            SITE.plan([1.75, v[0], 2.15, v[1]]),
            SECOND - 0.02,
            SECOND + 0.42,
        );
        let tank = if v[0] > 28.1 {
            [v[0], v[0] + 0.2]
        } else {
            [v[1] - 0.2, v[1]]
        };
        m.solid(
            Mat::Trim,
            SITE.plan([1.72, tank[0], 2.18, tank[1]]),
            SECOND + 0.42,
            SECOND + 0.8,
        );
    }
}

/// Two halls in front, a landing with the stair, and rooms at the back.
fn third(m: &mut Model) {
    let far = WIDE - THICK;
    let y = [THIRD, CEILING];
    partition(m, Line::At(15.36), [THICK, far], y, HEAD, &[[2.45, 3.45], [14.1, 15.2]]);
    partition(m, Line::At(18.66), [2.73, far], y, HEAD, &[[3.6, 4.6], [13.55, 14.55]]);
    partition(m, Line::Along(4.9), [15.36, 18.66], y, HEAD, &[]);
    partition(m, Line::Along(4.8), [23.5, REAR - THICK], y, HEAD, &[[29.1, 30.4]]);
    partition(m, Line::At(23.5), [3.1, 4.8], y, HEAD, &[[3.4, 4.38]]);
    let (a, b) = (SITE.at(2.73, 18.66), SITE.at(1.3, 20.3));
    m.wall(Mat::Trim, a, b, 0.12, THIRD - 0.02, CEILING + 0.02, &[]);
    m.solid(
        Mat::Trim,
        SITE.plan([far - 0.15, 4.0, far, 5.6]),
        THIRD - 0.02,
        CEILING + 0.02,
    );
    m.solid(
        Mat::Trim,
        SITE.plan([7.3, REAR - THICK - 0.2, 8.9, REAR - THICK]),
        THIRD - 0.02,
        CEILING + 0.02,
    );
}

fn stair(m: &mut Model) {
    let [u0, v0, u1, v1] = LANDING;
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    flight(m, [u, FOOT_V], [u, v1], u1 - u0 - 0.02, [SECOND, HALFWAY]);
    m.floor(SITE.plan(LANDING), HALFWAY, 0.16, Mat::Pine, Mat::Pine);
    flight(m, [u1, v], [LAST, v], v1 - v0 - 0.12, [HALFWAY, THIRD]);
    // Boards shut off the low place under the first flight.
    let parts = 12;
    for i in 1..parts {
        let at = |i: usize| FOOT_V + (v1 - FOOT_V) * i as f32 / parts as f32;
        let top = SECOND + (HALFWAY - SECOND) * i as f32 / parts as f32 - 0.2;
        if top > SECOND + 0.05 {
            m.solid(
                Mat::Trim,
                SITE.plan([u0 + 0.02, at(i + 1), u1 - 0.03, at(i)]),
                SECOND - 0.02,
                top,
            );
        }
    }
    let p = |[u, v]: [f32; 2]| SITE.at(u, v);
    outdoors::handrail(m, p([u1, FOOT_V]), p([u1, v1]), [SECOND, HALFWAY], Mat::Bark);
    for v in [v0 + 0.03, v1 - 0.03] {
        outdoors::handrail(m, p([u1, v]), p([LAST, v]), [HALFWAY, THIRD], Mat::Bark);
    }
    rail(m, [u0, v0 + 0.03], [u1, v0 + 0.03], HALFWAY);
    // Round the opening in the third floor.
    rail(m, [u0, v0 - 0.05], [LAST, v0 - 0.05], THIRD);
    rail(m, [u1 + 0.08, v1 + 0.05], [LAST, v1 + 0.05], THIRD);
    rail(m, [u1 + 0.08, v1 + 0.05], [u1 + 0.08, 18.6], THIRD);
}

/// A wooden rail on square balusters, along one of the axes.
pub fn rail(m: &mut Model, a: [f32; 2], b: [f32; 2], floor: f32) {
    let (from, to) = (SITE.at(a[0], a[1]), SITE.at(b[0], b[1]));
    m.solid(Mat::Bark, Model::band(from, to, 0.07), floor + 0.94, floor + 1.0);
    let count = (from.distance(to) / 0.14).ceil() as usize;
    let along = (to - from).normalize() * 0.015;
    for i in 0..=count {
        let p = from.lerp(to, i as f32 / count as f32);
        m.solid(
            Mat::Bark,
            Model::band(p - along, p + along, 0.03),
            floor - 0.02,
            floor + 0.94,
        );
    }
}
