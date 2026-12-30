//! The roofs and sides of the two houses, their wings behind, and the broad steps up to a deck between the wings.

use super::*;

pub const DECK: [f32; 4] = [6.3, 11.3, 10.6, 14.2];
const BOARD: f32 = 28.05;
/// Where the steps begin, behind the wings.
const FOOT_OF_STEPS: f32 = 18.2;

pub fn build(m: &mut Model) {
    let [u0, v0, u1, v1] = DECK;
    m.floor(
        SITE.plan([u0 + 0.01, v0, u1 - 0.01, v1]),
        BOARD,
        0.2,
        Mat::Charcoal,
        Mat::Charcoal,
    );
    let middle = (u0 + u1) / 2.0;
    let foot = SITE.at(middle, FOOT_OF_STEPS);
    let y = [map::ground(foot), BOARD];
    steps(m, foot, SITE.at(middle, v1), u1 - u0 - 0.1, y, Mat::Charcoal);
}

fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        BLACK,
        f,
        [u - half - 0.1, u + half + 0.1],
        [low - 0.1, high + 0.1],
        [0.0, 0.04],
    );
    let middle = (low + high) / 2.0;
    slab(
        s,
        C(0x8b979d),
        f,
        [u - half, u + half],
        [low, middle - 0.02],
        [0.0, 0.047],
    );
    slab(
        s,
        C(0x8b979d),
        f,
        [u - half, u + half],
        [middle + 0.02, high],
        [0.0, 0.047],
    );
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let y = [FOOT, EAVES];
    for (i, [u0, v0, u1, v1]) in HOUSES.into_iter().enumerate() {
        for (f, u) in [(site.left(u0), [-v1, -v0]), (site.right(u1), [v0, v1])] {
            slab(s, GREY, f, u, y, [-0.2, 0.0]);
            boards(s, f, u, [FLOOR - 0.3, EAVES - 0.1]);
        }
        // At the back the wing is in front, and in number 971 its rooms run on through this wall.
        let back = site.behind(v1);
        slab(s, GREY, back, [-u1, -u0], [rooms::CEILING, EAVES], [-0.2, 0.0]);
        boards(s, back, [-u1, -u0], [WING_EAVES, EAVES - 0.1]);
        let [w0, _, w1, _] = WINGS[i];
        for u in [[u0, w0], [w1, u1]] {
            if u[1] - u[0] > 0.01 {
                slab(s, GREY, back, [-u[1], -u[0]], [FOOT, rooms::CEILING], [-0.2, 0.0]);
            }
        }
        let (middle, high, near, far) = [(2.75, 38.8, 3.5, 7.6), (14.05, 39.0, 3.7, 7.1)][i];
        let eaves = [u0 - 0.28, -0.3, u1 + 0.28, v1 + 0.28];
        site.hip(
            s,
            SHINGLES[i],
            eaves,
            [middle - 0.02, near, middle + 0.02, far],
            [EAVES + 0.03, high],
        );
        for u in [[eaves[0], eaves[0] + 0.06], [eaves[2] - 0.06, eaves[2]]] {
            site.cuboid(s, BLACK, u, [EAVES - 0.14, EAVES - 0.03], [0.01, eaves[3]]);
        }
        site.cuboid(
            s,
            BLACK,
            [eaves[0], eaves[2]],
            [EAVES - 0.14, EAVES - 0.03],
            [eaves[3] - 0.06, eaves[3]],
        );
    }
    let [west, east] = [site.left(HOUSES[0][0]), site.right(HOUSES[1][2])];
    // The western side has two windows upstairs, between shutters, and none below.
    for v in [1.66, 9.05] {
        window(s, west, -v, 0.39, [32.55, 34.15]);
        for way in [-1.0, 1.0] {
            let u = -v + way * 0.7;
            slab(s, C(0x34363d), west, [u - 0.18, u + 0.18], [32.45, 34.3], [0.0, 0.05]);
            for i in 0..22 {
                let y = 32.55 + 0.077 * i as f32;
                slab(s, BLACK, west, [u - 0.14, u + 0.14], [y, y + 0.02], [0.05, 0.056]);
            }
        }
    }
    slab(s, C(0x6c7076), west, [-8.0, -7.95], [28.6, 31.2], [0.0, 0.06]);
    slab(s, C(0x6c7076), west, [-8.12, -7.82], [27.75, 28.6], [0.0, 0.16]);
    for low in [FLOOR + 0.8, 32.2] {
        for v in [2.6, 6.0, 9.2] {
            window(s, east, v, 0.45, [low, low + 1.6]);
        }
    }
    plank_fence(s);
    for (i, [u0, v0, u1, v1]) in WINGS.into_iter().enumerate() {
        let back = site.behind(v1);
        for (f, u) in [
            (site.left(u0), [-v1, -v0]),
            (site.right(u1), [v0, v1]),
            (back, [-u1, -u0]),
        ] {
            slab(s, GREY, f, u, [FOOT, WING_EAVES], [-0.2, 0.0]);
            boards(s, f, u, [FLOOR - 0.4, WING_EAVES - 0.1]);
            slab(s, BLACK, f, u, [FLOOR - 0.45, FLOOR - 0.38], [0.0, 0.02]);
        }
        let middle = (u0 + u1) / 2.0;
        site.gable(
            s,
            [SHINGLES[i], BLACK, GREY],
            [u0 - 0.25, v0 - 0.25, u1 + 0.25, v1 + 0.25],
            true,
            [WING_EAVES - 0.02, 33.5],
            0.25,
        );
        for way in [-1.0, 1.0] {
            let u = middle + way * ((u1 - u0) / 2.0 + 0.25);
            bar(
                s,
                BLACK,
                back,
                [-middle, 33.36],
                [-u, WING_EAVES - 0.16],
                0.18,
                [0.2, 0.25],
            );
        }
        window(s, back, -middle - [0.3, -0.3][i], 0.42, [FLOOR + 0.75, FLOOR + 2.0]);
        // The door to the lower floor.
        let u = -middle - [-1.6, 0.6][i];
        slab(s, BLACK, back, [u - 0.55, u + 0.55], [FOOT, FOOT + 2.6], [0.0, 0.03]);
        slab(
            s,
            C(0x2b2c31),
            back,
            [u - 0.45, u + 0.45],
            [FOOT, FOOT + 2.5],
            [0.0, 0.04],
        );
    }
    // The back of the front between the houses, and the rail of the deck.
    let screen = site.behind(0.25);
    slab(s, GREY, screen, [-10.15, -6.6], y, [-0.05, 0.0]);
    boards(s, screen, [-10.15, -6.6], [FLOOR - 0.3, EAVES]);
    let [u0, v0, u1, _] = DECK;
    site.cuboid(s, BLACK, [u0, u1], [BOARD + 0.94, BOARD + 1.0], [v0 + 0.02, v0 + 0.08]);
    let count = 30;
    for i in 1..count {
        let u = u0 + (u1 - u0) * i as f32 / count as f32;
        site.cuboid(
            s,
            BLACK,
            [u - 0.012, u + 0.012],
            [BOARD, BOARD + 0.94],
            [v0 + 0.038, v0 + 0.062],
        );
    }
    // Vents on the roofs, which the aerial photo shows.
    for [u, v] in [[2.75, 8.6], [13.95, 8.4]] {
        let p = site.at(u, v);
        lathe(
            s,
            C(0xd8d8d2),
            [p.x, p.y],
            &[(37.2, 0.09), (38.5, 0.09), (38.55, 0.15), (38.65, 0.0)],
            10,
            0.0,
        );
    }
    // A pipe up the eastern wing, and the box of the meter.
    let back = site.behind(WINGS[1][3]);
    slab(s, C(0x9ba1a4), back, [-17.4, -17.28], [26.6, 32.6], [0.0, 0.12]);
    slab(s, C(0x5b636c), back, [-16.2, -15.7], [26.3, 27.2], [0.0, 0.15]);
}

/// Grey boards side by side, as high as a person can reach.
fn plank_fence(s: &mut Scene) {
    let [a, b] = *FENCE;
    let along = (b - a).normalize();
    let count = (a.distance(b) / 0.15).round() as usize;
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        let y = map::ground(p);
        let paint = if i % 3 == 0 { C(0x4a4744) } else { C(0x524f4b) };
        let at = glam::Vec3::new(p.x, y + FENCE_TALL / 2.0 - 0.1, p.y);
        block(
            s,
            paint,
            at,
            glam::Vec3::new(along.x, 0.0, along.y),
            glam::Vec3::new(0.144, FENCE_TALL + 0.2, 0.024),
        );
    }
}
