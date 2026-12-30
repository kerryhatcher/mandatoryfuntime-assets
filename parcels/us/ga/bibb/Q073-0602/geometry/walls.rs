//! White boards between wide flat posts, windows with dark shutters, the bays, and the deep moulding under the eaves.

use super::*;

const DOWN: [f32; 2] = [41.8, 43.9];

/// A sash window of so many panes across, with shutters.
pub fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], shutters: bool) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.09, u + half + 0.09],
        [foot, top + 0.1],
        [0.0, 0.05],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.14, u + half + 0.14],
        [top + 0.1, top + 0.17],
        [0.0, 0.09],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.12, u + half + 0.12],
        [foot - 0.08, foot],
        [0.0, 0.09],
    );
    let middle = (foot + top) / 2.0;
    let across = if half > 0.4 { 3 } else { 2 };
    for v in [[foot + 0.05, middle - 0.02], [middle + 0.02, top]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.03, u + half - 0.03], v, 0.056);
        for i in 1..across {
            let at = u - half + i as f32 * half * 2.0 / across as f32;
            slab(s, WHITE, f, [at - 0.011, at + 0.011], v, [0.05, 0.066]);
        }
        let at = (v[0] + v[1]) / 2.0;
        slab(
            s,
            WHITE,
            f,
            [u - half + 0.03, u + half - 0.03],
            [at - 0.011, at + 0.011],
            [0.05, 0.064],
        );
    }
    if shutters {
        let wide = half * 0.92;
        for way in [-1.0, 1.0] {
            let middle = u + way * (half + 0.11 + wide / 2.0);
            slab(
                s,
                SHUTTER,
                f,
                [middle - wide / 2.0, middle + wide / 2.0],
                [foot, top + 0.04],
                [0.0, 0.06],
            );
            let part = (foot + top) / 2.0;
            for v in [[foot + 0.08, part - 0.04], [part + 0.04, top - 0.04]] {
                slab(
                    s,
                    C(0x192020),
                    f,
                    [middle - wide / 2.0 + 0.05, middle + wide / 2.0 - 0.05],
                    v,
                    [0.06, 0.066],
                );
            }
        }
    }
}

/// A deep moulding with teeth under its top, along a line.
pub fn entablature(s: &mut Scene, line: &[[f32; 2]], [low, high]: [f32; 2], deep: f32) {
    let tall = high - low;
    run(s, WHITE, line, [0.0, 0.1], [low, low + tall * 0.3]);
    run(s, SHADE, line, [0.0, 0.16], [low + tall * 0.3, low + tall * 0.35]);
    run(s, WHITE, line, [0.0, 0.08], [low + tall * 0.35, high - tall * 0.27]);
    run(
        s,
        WHITE,
        line,
        [0.0, deep * 0.72],
        [high - tall * 0.2, high - tall * 0.09],
    );
    run(s, SHADE, line, [0.0, deep], [high - tall * 0.09, high]);
    let tooth = (tall * 0.07).max(0.04);
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        let count = (half / tooth / 1.1) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            slab(
                s,
                WHITE,
                f,
                [u - tooth / 2.0, u + tooth / 2.0],
                [high - tall * 0.27, high - tall * 0.2],
                [0.0, deep * 0.45],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    let line = outline();
    // Beside the front door. The arms have boards of their own.
    for w in [-1.0, 1.0] {
        let (a, b) = ([w * 0.88, -0.9], [w * 1.167, -1.187]);
        let (f, half) = if w > 0.0 { between(a, b) } else { between(b, a) };
        clapboards(s, LINE, f, [-half, half], [40.6, BEAM], 0.17);
    }
    entablature(s, &line, [BEAM, EAVES], 0.46);
    run(s, SHADE, &line, [0.0, 0.05], [40.45, 40.6]);
    for arm in FRONT.iter().chain(&REAR) {
        posts(s, arm);
    }
    front(s);
    FRONT.iter().for_each(|arm| slanted(s, arm));
    REAR.iter().for_each(|arm| square(s, arm));
    sides(s);
    cellar(s);
}

/// The small windows of the basement.
fn cellar(s: &mut Scene) {
    let mut low = |f: Face, u: f32| {
        slab(s, SHADE, f, [u - 0.5, u + 0.5], [38.95, 39.95], [0.0, 0.05]);
        panel(s, M(Mat::Glass), f, [u - 0.42, u + 0.42], [39.03, 39.87], 0.056);
        slab(s, WHITE, f, [u - 0.015, u + 0.015], [39.03, 39.87], [0.05, 0.066]);
    };
    for arm in &FRONT {
        let line = bay(arm);
        low(between(line[1], line[2]).0, 0.0);
    }
    let [left, right] = REAR;
    low(
        between(right.at(5.4, RIGHT_ROOM[1]), right.at(RIGHT_ROOM[2], RIGHT_ROOM[1])).0,
        1.0,
    );
    let glazed = between(left.at(SUNROOM[2], SUNROOM[3]), left.at(SUNROOM[0], SUNROOM[3])).0;
    for u in [-1.4, 0.6] {
        low(glazed, u);
    }
}

/// The wide flat posts at the corners of an arm, from the ground to the moulding.
fn posts(s: &mut Scene, arm: &Arm) {
    let h = arm.half;
    let (end, _) = arm.end();
    let (right, _) = between(arm.at(arm.end, h), arm.at(arm.end - 1.0, h));
    let (left, _) = between(arm.at(arm.end - 1.0, -h), arm.at(arm.end, -h));
    let wide = 0.72;
    for (f, u) in [
        (end, [-h - 0.06, -h + wide]),
        (end, [h - wide, h + 0.06]),
        (right, [-0.5, -0.5 + wide]),
        (left, [0.5 - wide, 0.5]),
    ] {
        slab(s, WHITE, f, u, [40.0, BEAM], [0.0, 0.06]);
        slab(s, SHADE, f, u, [BEAM - 0.22, BEAM - 0.1], [0.06, 0.1]);
        slab(s, SHADE, f, u, [40.6, 40.85], [0.06, 0.09]);
    }
}

/// The walls that look on to the front porch.
fn front(s: &mut Scene) {
    let f = facing(DOOR[1]);
    // The frame of the front door and its narrow lights, and that of the wide low window over it, which opens on the roof of the porch.
    for way in [-1.0, 1.0] {
        let span = |a: f32, b: f32| [(way * a).min(way * b), (way * a).max(way * b)];
        slab(s, WHITE, f, span(0.8, 0.87), [FLOOR, 44.2], [0.0, 0.05]);
        slab(s, WHITE, f, span(0.57, 0.68), [LOW + 0.05, 47.2], [0.0, 0.05]);
    }
    slab(s, WHITE, f, [-0.8, 0.8], [44.02, 44.2], [0.0, 0.05]);
    slab(s, WHITE, f, [-0.57, 0.57], [47.18, 47.3], [0.0, 0.05]);
}

/// The bay at the end of a front arm: a pair of windows in front, and one in each slanting side.
fn slanted(s: &mut Scene, arm: &Arm) {
    let line = bay(arm);
    entablature(s, &line, [LOW - 0.75, LOW], 0.24);
    cap(s, &line);
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        slab(s, WHITE, f, [-half, half], [40.6, 41.55], [0.0, 0.03]);
    }
    parapet(s, &line);
}

fn square(s: &mut Scene, arm: &Arm) {
    let line = box_bay(arm);
    entablature(s, &line, [LOW - 0.75, LOW], 0.24);
    cap(s, &line);
    let (f, _) = between(line[1], line[2]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            SHUTTER,
            f,
            [way * 1.13 - 0.2, way * 1.13 + 0.2],
            [DOWN[0], DOWN[1]],
            [0.0, 0.06],
        );
    }
    parapet(s, &line);
}

/// The flat top of a bay.
fn cap(s: &mut Scene, line: &[[f32; 2]]) {
    let corners: Vec<_> = offset(line, 0.2).iter().map(|&[u, v]| p3(u, LOW + 0.005, v)).collect();
    sheet3(s, C(0xdad8d2), &corners, corners[0] + Vec3::Y * 900.0);
}

/// A low pierced railing on top of a bay.
fn parapet(s: &mut Scene, line: &[[f32; 2]]) {
    let line = offset(line, -0.04);
    run(s, WHITE, &line, [0.0, 0.06], [LOW + 0.005, LOW + 0.08]);
    run(s, WHITE, &line, [-0.02, 0.08], [LOW + 0.34, LOW + 0.42]);
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        let count = ((half * 2.0) / 0.16).round() as usize;
        for i in 0..=count {
            let u = -half + 0.04 + (half * 2.0 - 0.08) * i as f32 / count as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.03, u + 0.03],
                [LOW + 0.08, LOW + 0.34],
                [0.01, 0.05],
            );
        }
    }
}

/// The rooms in the corners at both sides, and the walls between the back arms.
fn sides(s: &mut Scene) {
    let (left, right) = (REAR[0], REAR[1]);
    let [_, r0, r1, r2] = RIGHT_ROOM;
    let (r_side, r_end) = (
        between(right.at(5.4, r0), right.at(r1, r0)),
        between(right.at(r1, r0), right.at(r1, r2)),
    );
    let [_, _, l1, l2] = LEFT_ROOM;
    let l_end = between(left.at(l1, LEFT_ROOM[1]), left.at(l1, l2));
    for (f, half, top) in [
        (r_side.0, r_side.1, 47.7),
        (r_end.0, r_end.1, 47.7),
        (l_end.0, l_end.1, 47.0),
    ] {
        slab(s, WHITE, f, [-half, half], [top, top + 0.3], [0.0, 0.12]);
    }
    window(s, l_end.0, 0.0, 0.3, [45.2, 46.6], false);
    // The glazed room, with a railing on its roof.
    let [s0, _, s1, s3] = SUNROOM;
    let line = [left.at(s1, SUNROOM[1]), left.at(s1, s3), left.at(s0, s3)];
    entablature(s, &line, [LOW - 0.7, LOW], 0.24);
    let roof: Vec<_> = [
        left.at(s1 + 0.2, SUNROOM[1]),
        left.at(s1 + 0.2, s3 + 0.2),
        left.at(s0, s3 + 0.2),
        left.at(s0, SUNROOM[1]),
    ]
    .iter()
    .map(|&[u, v]| p3(u, LOW + 0.005, v))
    .collect();
    sheet3(s, C(0xdad8d2), &roof, roof[0] + Vec3::Y * 900.0);
    parapet(s, &line);
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        slab(s, WHITE, f, [-half, half], [40.6, 40.75], [0.0, 0.05]);
    }
    let f = behind(BACK[1]);
    for way in [-1.35, 1.35] {
        window(s, f, way, 0.4, [45.7, 47.2], false);
    }
    clapboards(s, LINE, f, [-BACK[0], -0.66], [40.6, 45.5], 0.17);
    clapboards(s, LINE, f, [0.66, BACK[0]], [40.6, 45.5], 0.17);
}
