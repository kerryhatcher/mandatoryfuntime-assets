// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The children's floor, from the owner's photos of December 2026: low shelves with bright ends, the round desk by the
//! lift, the play corner, and the corner for stories beside the glass of the hall under the skylight.

use super::{
    atrium::ring,
    furniture::{armchair, board, chair, computers, table, words},
    rooms::*,
    *,
};

/// The desk's middle, and its inner and outer edge.
const DESK: [f32; 2] = [-930.3, 236.3];
const DESK_RING: [f32; 2] = [1.35, 2.05];
/// The tower of books with the striped hat.
const TOWER: [f32; 2] = [-934.2, 235.9];
/// The puppet theatre by the glass, and the small one in the play corner.
const THEATRE: [f32; 4] = [-940.2, 253.3, -939.6, 255.3];
const OVAL_TABLES: [[f32; 2]; 2] = [[-936.8, 251.3], [-935.4, 254.4]];

fn disc([u, v]: [f32; 2], [long, wide]: [f32; 2]) -> Vec<[f32; 2]> {
    let corners: Vec<[f32; 2]> = (0..16)
        .map(|i| {
            let (sin, cos) = ((i as f32 + 0.5) * std::f32::consts::TAU / 16.0).sin_cos();
            [u + long * cos, v + wide * sin]
        })
        .collect();
    FRAME.outline(&corners)
}

pub(super) fn build(m: &mut Model) {
    let rect = |plan: [f32; 4]| FRAME.rect(plan);
    // The desk, closed by a low shelf at its back.
    ring(
        m,
        Mat::OakFloor,
        DESK,
        DESK_RING,
        [-60.0, 240.0],
        [THIRD, THIRD + 0.95],
        true,
    );
    ring(
        m,
        Mat::PaintGrey,
        DESK,
        [DESK_RING[0] - 0.03, DESK_RING[1] + 0.05],
        [-60.0, 240.0],
        [THIRD + 0.95, THIRD + 1.0],
        false,
    );
    ring(
        m,
        Mat::Pine,
        DESK,
        [DESK_RING[1] - 0.35, DESK_RING[1]],
        [240.0, 300.0],
        [THIRD, THIRD + 0.95],
        true,
    );
    chair(m, DESK, [0.0, 1.0], THIRD, 0.46, Mat::Charcoal);
    m.solid(Mat::Pine, disc(TOWER, [0.45, 0.45]), THIRD, THIRD + 0.12);
    m.solid(
        Mat::Metal,
        disc(TOWER, [0.3, 0.3]),
        THIRD + 0.12,
        THIRD + 1.5,
    );

    // Along the core: a bench under the blue wall, the fountain, two computers, and shelves past the restrooms.
    let core = RISERS[2];
    m.solid(
        Mat::PaleBlue,
        rect([core, 239.8, core + 0.5, 241.6]),
        THIRD,
        THIRD + 0.45,
    );
    m.solid(
        Mat::Steel,
        rect([core, 242.55, core + 0.4, 243.05]),
        THIRD + 0.55,
        THIRD + 0.9,
    );
    m.solid(
        Mat::Steel,
        rect([core, 242.7, core + 0.2, 242.9]),
        THIRD,
        THIRD + 0.55,
    );
    computers(
        m,
        false,
        core + 0.03,
        [246.0, 247.7],
        1.0,
        2,
        THIRD,
        0.36,
        Mat::Coral,
    );

    // The corner for stories: padded steps, the puppet theatre, and two oval tables.
    for (i, mat) in [Mat::Coral, Mat::Lemon, Mat::BlueCloth]
        .into_iter()
        .enumerate()
    {
        let i = i as f32;
        m.solid(
            mat,
            rect([
                core - 0.65 * (3.0 - i),
                STORY_WALL - 0.075 - 1.6,
                core - 0.65 * (2.0 - i),
                STORY_WALL - 0.075,
            ]),
            THIRD,
            THIRD + 0.4 + 0.22 * i,
        );
    }
    let [a, b, c, d] = THEATRE;
    for plan in [[a, b, c, b + 0.08], [a, d - 0.08, c, d]] {
        m.solid(Mat::BlueCloth, rect(plan), THIRD, THIRD + 1.9);
    }
    m.solid(
        Mat::Yellow,
        rect([c - 0.06, b + 0.08, c, d - 0.08]),
        THIRD,
        THIRD + 0.95,
    );
    m.show(
        Mat::Yellow,
        rect([c - 0.06, b + 0.08, c, d - 0.08]),
        THIRD + 1.6,
        THIRD + 1.9,
    );
    m.show(
        Mat::BlueCloth,
        rect([a, b, c + 0.04, d]),
        THIRD + 1.9,
        THIRD + 1.98,
    );
    for v in [b + 0.08, d - 0.43] {
        m.show(
            Mat::RedCloth,
            rect([c - 0.05, v, c - 0.02, v + 0.35]),
            THIRD + 0.95,
            THIRD + 1.6,
        );
    }
    for (i, [u, v]) in OVAL_TABLES.into_iter().enumerate() {
        m.solid(
            Mat::Pine,
            disc([u, v], [0.9, 0.5]),
            THIRD + 0.53,
            THIRD + 0.57,
        );
        m.solid(Mat::Steel, disc([u, v], [0.08, 0.08]), THIRD, THIRD + 0.53);
        for (k, side) in [(0.4, -1.0), (-0.4, 1.0), (-0.4, -1.0), (0.4, 1.0)] {
            chair(
                m,
                [u + k, v + side * 0.68],
                [0.0, side],
                THIRD,
                0.32,
                if (k * side > 0.0) == (i == 0) {
                    Mat::RedCloth
                } else {
                    Mat::BlueCloth
                },
            );
        }
    }

    // The play corner: a round table, a low shelf of computers with stools like mushrooms, and a small theatre.
    m.solid(
        Mat::Pine,
        disc([-933.8, 230.6], [0.6, 0.6]),
        THIRD + 0.51,
        THIRD + 0.55,
    );
    m.solid(
        Mat::Steel,
        disc([-933.8, 230.6], [0.07, 0.07]),
        THIRD,
        THIRD + 0.51,
    );
    for (aside, back) in [
        ([-0.8, 0.0], [-1.0, 0.0]),
        ([0.8, 0.0], [1.0, 0.0]),
        ([0.0, 0.8], [0.0, 1.0]),
    ] {
        chair(
            m,
            [-933.8 + aside[0], 230.6 + aside[1]],
            back,
            THIRD,
            0.32,
            Mat::Sage,
        );
    }
    m.solid(
        Mat::Pine,
        rect([-930.3, 227.45, -927.9, 227.95]),
        THIRD,
        THIRD + 0.55,
    );
    for (i, u) in [-929.8, -928.4].into_iter().enumerate() {
        m.show(
            Mat::BlackCar,
            rect([u - 0.24, 227.6, u + 0.24, 227.64]),
            THIRD + 0.6,
            THIRD + 0.95,
        );
        m.show(
            Mat::BlackCar,
            rect([u - 0.07, 227.55, u + 0.07, 227.69]),
            THIRD + 0.55,
            THIRD + 0.62,
        );
        m.show(
            Mat::BlueCar,
            rect([u - 0.22, 227.64, u + 0.22, 227.65]),
            THIRD + 0.62,
            THIRD + 0.93,
        );
        m.solid(
            Mat::Trim,
            disc([u, 228.5], [0.09, 0.09]),
            THIRD,
            THIRD + 0.25,
        );
        m.solid(
            [Mat::Yellow, Mat::RedCloth][i],
            disc([u, 228.5], [0.2, 0.2]),
            THIRD + 0.25,
            THIRD + 0.36,
        );
    }
    for v in [230.4, 231.7] {
        m.solid(
            Mat::Pine,
            rect([-925.3, v - 0.04, -924.6, v + 0.04]),
            THIRD,
            THIRD + 1.5,
        );
    }
    m.solid(
        Mat::Pine,
        rect([-925.3, 230.44, -925.24, 231.66]),
        THIRD,
        THIRD + 0.7,
    );
    m.show(
        Mat::Pine,
        rect([-925.32, 230.36, -924.6, 231.74]),
        THIRD + 1.5,
        THIRD + 1.56,
    );
    for v in [230.44, 231.36] {
        m.show(
            Mat::Yellow,
            rect([-925.29, v, -925.26, v + 0.3]),
            THIRD + 0.7,
            THIRD + 1.5,
        );
    }

    // Benches between the shelves, and tables at the south end.
    for v in [242.7, 247.5, 252.3] {
        m.solid(
            Mat::PaleBlue,
            rect([-930.4, v - 0.22, -927.4, v + 0.22]),
            THIRD,
            THIRD + 0.42,
        );
    }
    for v in [258.9, 262.4] {
        table(
            m,
            [-926.9, v - 0.6, -925.7, v + 0.6],
            THIRD,
            0.56,
            Mat::Pine,
        );
        for (u, back) in [(-927.3, -1.0), (-925.3, 1.0)] {
            chair(m, [u, v], [back, 0.0], THIRD, 0.32, Mat::Sage);
        }
    }
    armchair(m, [-932.4, 265.9], [0.0, 1.0], THIRD, Mat::Charcoal);
    // Long lamps that hang over the shelves.
    for u in [-931.0, -927.0] {
        for v in [242.0, 247.5, 253.0, 258.5, 264.0] {
            m.show(
                Mat::Trim,
                rect([u - 0.06, v - 1.8, u + 0.06, v + 1.8]),
                CEILINGS[2] - 0.62,
                CEILINGS[2] - 0.55,
            );
            m.show(
                Mat::SignGlow,
                rect([u - 0.05, v - 1.78, u + 0.05, v + 1.78]),
                CEILINGS[2] - 0.635,
                CEILINGS[2] - 0.62,
            );
            for end in [-1.6, 1.6] {
                m.show(
                    Mat::Steel,
                    rect([u - 0.006, v + end - 0.006, u + 0.006, v + end + 0.006]),
                    CEILINGS[2] - 0.55,
                    CEILINGS[2],
                );
            }
        }
    }
}

pub(super) fn draw(s: &mut Scene) {
    // Pale dots in the dark carpet.
    let zones = [
        [-932.9, 227.6, -924.7, 266.6],
        [-940.7, 249.6, -933.0, 256.4],
        [-943.5, 233.6, -933.0, 238.8],
        [-936.8, 227.6, -933.0, 233.6],
    ];
    for [u0, v0, u1, v1] in zones {
        let (across, down) = (((u1 - u0) / 0.5) as usize, ((v1 - v0) / 0.5) as usize);
        for i in 0..across {
            for k in 0..down {
                let (u, v) = (
                    u0 + (i as f32 + 0.25 + 0.5 * (k % 2) as f32) * 0.5,
                    v0 + (k as f32 + 0.5) * 0.5,
                );
                s.mat(Mat::PaintGrey).sheet(
                    &crate::kit::wound(FRAME.rect([u - 0.03, v - 0.03, u + 0.03, v + 0.03])),
                    THIRD + 0.004,
                    true,
                );
            }
        }
    }
    // Books that lean round the tower, and the tall striped hat on it.
    let p = FRAME.at(TOWER[0], TOWER[1]);
    for i in 0..18 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 6.0 + (i / 6) as f32 * 0.4);
        let mat = [
            Mat::Coral,
            Mat::Yellow,
            Mat::BlueCloth,
            Mat::Green,
            Mat::Trim,
        ][i % 5];
        s.mat(mat).block(
            Vec3::new(
                p.x + way.x * 0.34,
                THIRD + 0.42 + (i / 6) as f32 * 0.42,
                p.y + way.y * 0.34,
            ),
            Vec3::new(-way.y, 0.0, way.x),
            Vec3::new(0.2, 0.28, 0.03),
        );
    }
    s.shaft(Mat::Trim, p, (THIRD + 1.5, THIRD + 1.53), (0.34, 0.34));
    for i in 0..5 {
        let y = THIRD + 1.53 + i as f32 * 0.1;
        s.shaft(
            [Mat::RedCloth, Mat::Trim][i % 2],
            p,
            (y, y + 0.1),
            (0.18 + i as f32 * 0.008, 0.188 + i as f32 * 0.008),
        );
    }
    let core = Front::at_u(&FRAME, RISERS[2], true);
    // The blue wall over the bench, framed pictures, and the name over the restrooms' hall.
    s.on_front(
        Mat::BlueCloth,
        core,
        240.7,
        (THIRD + 0.6, THIRD + 2.6),
        2.4,
        0.0,
        0.02,
    );
    s.on_front(
        Mat::PaleBlue,
        core,
        240.7,
        (THIRD + 0.7, THIRD + 1.5),
        2.2,
        0.02,
        0.005,
    );
    for (i, v) in [246.4, 247.3, 248.3].into_iter().enumerate() {
        s.on_front(
            Mat::OakFloor,
            core,
            v,
            (THIRD + 1.5, THIRD + 2.1),
            0.5,
            0.0,
            0.03,
        );
        s.on_front(
            [Mat::Sage, Mat::Butter, Mat::Rose][i],
            core,
            v,
            (THIRD + 1.56, THIRD + 2.04),
            0.38,
            0.03,
            0.005,
        );
    }
    let story = Front::at_v(&FRAME, STORY_WALL - 0.075, false);
    words(
        s,
        story,
        -937.2,
        THIRD + 2.6,
        "STORY HOUR",
        Mat::Coral,
        0.045,
    );
    s.on_front(
        Mat::Pine,
        story,
        -939.0,
        (THIRD, THIRD + 2.1),
        0.95,
        0.0,
        0.04,
    );
    s.on_front(
        Mat::Steel,
        story,
        -938.65,
        (THIRD + 0.95, THIRD + 1.05),
        0.12,
        0.04,
        0.05,
    );
    board(
        s,
        Front::at_u(&FRAME, ATRIUM[2] + 0.16, true),
        251.3,
        THIRD + 2.45,
        "STAFF ONLY",
        Mat::Navy,
        0.014,
    );
    // The window of an office in the west wall.
    let west = Front::at_u(&FRAME, RISERS[2] + 0.075, true);
    s.on_front(
        Mat::Metal,
        west,
        260.6,
        (THIRD + 1.0, THIRD + 2.2),
        1.8,
        0.0,
        0.04,
    );
    s.on_front(
        Mat::Glass,
        west,
        260.6,
        (THIRD + 1.07, THIRD + 2.13),
        1.66,
        0.04,
        0.01,
    );
    // The name on the front of the desk, towards the lift.
    let desk = Front::at_u(&FRAME, DESK[0] - DESK_RING[1] - 0.02, false);
    words(s, desk, DESK[1], THIRD + 0.6, "CHILDREN", Mat::Coral, 0.018);
}
