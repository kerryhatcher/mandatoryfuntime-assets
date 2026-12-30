//! The slate roofs round a flat top, the gables, the cone, and the chimneys.

use super::*;

const TOP: f32 = 51.8;
/// The flat top of the roof.
const DECK: [f32; 4] = [-0.6, 5.9, 4.5, 21.4];
const OUT: f32 = 0.4;

fn face(s: &mut Scene, paint: Ink, corners: &[[f32; 3]]) {
    let corners: Vec<Vec3> = corners.iter().map(|&[u, y, v]| p3(u, y, v)).collect();
    sheet3(s, paint, &corners, p3(2.0, 900.0, 12.0));
}

/// A gable that stands in the line of a wall, `half` as wide to the edge of its roof. It has a heavy hood on brackets.
fn gable(s: &mut Scene, f: Face, u: f32, half: f32, [low, peak]: [f32; 2], back: f32) {
    let wall = half - 0.3;
    // How high the roof is over the side walls.
    let under = low + (peak - low) * 0.3 / half;
    slab(s, BRICK, f, [u - wall, u + wall], [EAVES - 0.12, low], [-0.3, 0.0]);
    prism(
        s,
        BRICK,
        f,
        &[[u - wall, low - 0.01], [u + wall, low - 0.01], [u, peak - 0.2]],
        [-0.3, 0.0],
    );
    for way in [-1.0, 1.0] {
        let edge = u + way * half;
        sheet3(
            s,
            SLATE,
            &[
                f.p(edge, low, 0.45),
                f.p(u, peak, 0.45),
                f.p(u, peak, -back),
                f.p(edge, low, -back),
            ],
            p3(2.0, 900.0, 12.0),
        );
        // The sides under it are hung with slate.
        let side = [
            f.p(u + way * wall, EAVES - 0.1, -0.3),
            f.p(u + way * wall, EAVES - 0.1, -back),
            f.p(u + way * wall, under, -back),
            f.p(u + way * wall, under, -0.3),
        ];
        sheet3(s, SLATE, &side, f.p(u + way * 500.0, low, 0.0));
        bar(s, CREAM, f, [edge, low - 0.09], [u, peak - 0.09], 0.2, [0.0, 0.42]);
        bar(
            s,
            PALE,
            f,
            [u + way * (half - 0.35), low - 0.05],
            [u, peak - 0.36],
            0.12,
            [0.0, 0.2],
        );
        slab(
            s,
            CREAM,
            f,
            [u + way * (wall - 0.12) - 0.09, u + way * (wall - 0.12) + 0.09],
            [low - 0.45, low - 0.05],
            [0.0, 0.3],
        );
    }
    // Fretwork in the peak, and a small knob.
    poly(
        s,
        CREAM,
        f,
        &[[u - 0.42, peak - 0.62], [u + 0.42, peak - 0.62], [u, peak - 0.2]],
        0.36,
    );
    ring(s, PALE, f, [u, peak - 0.48], 0.05, 0.1, [0.36, 0.38]);
    let p = f.p(u, 0.0, 0.3);
    drum(s, CREAM, [p.x, p.z], (peak - 0.02, 0.07), (peak + 0.35, 0.02), 6, 0.0);
}

pub fn draw(s: &mut Scene) {
    let low = EAVES;
    let [u0, v0, u1, v1] = [WEST - OUT, FRONT - OUT, EAST + OUT, BACK + OUT];
    let [a, b, c, d] = DECK;
    face(s, SLATE, &[[u0, low, v0], [u0, low, v1], [a, TOP, d], [a, TOP, b]]);
    face(s, SLATE, &[[u1, low, v0], [u1, low, v1], [c, TOP, d], [c, TOP, b]]);
    face(s, SLATE, &[[u0, low, v0], [u1, low, v0], [c, TOP, b], [a, TOP, b]]);
    face(s, SLATE, &[[u0, low, v1], [u1, low, v1], [c, TOP, d], [a, TOP, d]]);
    face(s, C(0xd2d0c8), &[[a, TOP, b], [c, TOP, b], [c, TOP, d], [a, TOP, d]]);
    cuboid(s, SLATE, [a, c], [TOP - 0.1, 52.55], [b + 0.05, b + 1.2]);
    for (u, v) in [(0.3, 12.1), (3.3, 14.8)] {
        cuboid(s, C(0xb9b6ae), [u - 0.6, u + 0.6], [TOP, 53.1], [v - 0.45, v + 0.45]);
    }
    // The wing at the front, hipped behind its gable.
    let (peak, start) = (51.15, 0.7);
    for u in [SIDE - OUT, EAST + OUT] {
        face(
            s,
            SLATE,
            &[
                [u, low + 0.01, WING - OUT],
                [u, low + 0.01, 5.0],
                [MIDDLE, peak, 5.0],
                [MIDDLE, peak, start],
            ],
        );
    }
    face(
        s,
        SLATE,
        &[
            [SIDE - OUT, low + 0.01, WING - OUT],
            [EAST + OUT, low + 0.01, WING - OUT],
            [MIDDLE, peak, start],
        ],
    );
    let front = facing(WING);
    gable(s, front, MIDDLE, 2.2, [49.05, 51.2], 4.0);
    let half = 0.36;
    let shape = |r: f32, foot: f32| {
        let mut line = vec![[MIDDLE - half * r, foot], [MIDDLE + half * r, foot]];
        line.extend(arch(MIDDLE, half * r, 49.3, half * r, 10).into_iter().rev());
        line
    };
    prism(s, CREAM, front, &shape(1.3, 48.35), [0.0, 0.06]);
    poly(s, M(Mat::Glass), front, &shape(1.0, 48.45), 0.07);
    slab(
        s,
        CREAM,
        front,
        [MIDDLE - half, MIDDLE + half],
        [48.98, 49.04],
        [0.07, 0.08],
    );
    slab(
        s,
        CREAM,
        front,
        [MIDDLE - 0.012, MIDDLE + 0.012],
        [48.45, 49.64],
        [0.07, 0.081],
    );
    gable(s, facing(BAY), DOOR, HALF + 0.35, [49.75, 52.1], 4.6);
    gable(s, left(-6.3), -9.3, 2.5, [EAVES + 0.02, 50.8], 5.0);
    // The gables further back.
    for (f, u, half, peak, back) in [
        (left(WEST), -19.8, 1.6, 51.2, 3.6),
        (right(EAST), 19.6, 1.6, 51.5, 3.8),
        (behind(BACK), -1.6, 1.9, 51.35, 4.0),
    ] {
        gable(s, f, u, half, [49.7, peak], back);
        slab(s, CREAM, f, [u - 0.62, u + 0.62], [48.5, 49.6], [0.0, 0.04]);
        for way in [-0.29, 0.29] {
            panel(
                s,
                M(Mat::Glass),
                f,
                [u + way - 0.24, u + way + 0.24],
                [48.57, 49.53],
                0.05,
            );
        }
    }
    // The low part at the back corner.
    let edge = [[EAST, 20.4], [11.0, 20.4], [11.0, 26.2], [EAST, 26.2]].map(|[u, v]| p3(u, 44.02, v));
    sheet3(s, C(0xb2b0a8), &edge, p3(9.0, 900.0, 23.0));
    cuboid(s, CREAM, [10.8, 11.0], [43.8, 44.01], [20.4, 26.2]);
    cone(s);
    for [u, v, top] in [
        [-4.2, 5.1, 52.1],
        [-6.45, 9.75, 52.6],
        [-5.0, 17.4, 52.1],
        [8.8, 3.4, 52.0],
        [9.0, 14.4, 52.1],
        [-1.7, 25.7, 52.0],
        [6.1, 25.8, 51.8],
    ] {
        chimney(s, [u, v], top);
    }
}

/// The cone of the tower, with its metal spire.
fn cone(s: &mut Scene) {
    let spot = at(TOWER[0], TOWER[1]).to_array();
    let grey = C(0x8f939b);
    let foot = 49.32;
    lathe(
        s,
        grey,
        spot,
        &[(foot, ROUND + 0.38), (foot + 0.5, ROUND + 0.05), (55.3, 0.07)],
        24,
        0.0,
    );
    // Courses of slate.
    for i in 1..14 {
        let y = foot + 0.5 + i as f32 * 0.4;
        let r = 1.5 * (55.3 - y) / 5.48 + 0.07;
        lathe(s, C(0x7f838b), spot, &[(y, r + 0.02), (y + 0.05, r)], 24, 0.0);
    }
    lathe(
        s,
        M(Mat::Charcoal),
        spot,
        &[
            (55.25, 0.1),
            (55.4, 0.12),
            (55.5, 0.04),
            (55.8, 0.1),
            (56.0, 0.03),
            (56.9, 0.012),
        ],
        8,
        0.0,
    );
}

/// A tall chimney with ribs and a head of stepped brick.
fn chimney(s: &mut Scene, [u, v]: [f32; 2], top: f32) {
    cuboid(
        s,
        BRICK,
        [u - 0.38, u + 0.38],
        [EAVES - 0.4, top - 0.5],
        [v - 0.55, v + 0.55],
    );
    for way in [-1.0, 1.0] {
        for at in [-0.33, 0.0, 0.33] {
            cuboid(
                s,
                DEEP,
                [
                    (u + way * 0.38).min(u + way * 0.43),
                    (u + way * 0.38).max(u + way * 0.43),
                ],
                [EAVES + 0.6, top - 0.5],
                [v + at - 0.07, v + at + 0.07],
            );
        }
    }
    for (i, grow) in [0.06, 0.12, 0.06].into_iter().enumerate() {
        let y = top - 0.5 + i as f32 / 6.0;
        cuboid(
            s,
            if i == 1 { DEEP } else { BRICK },
            [u - 0.38 - grow, u + 0.38 + grow],
            [y, y + 1.0 / 6.0],
            [v - 0.55 - grow, v + 0.55 + grow],
        );
    }
}
