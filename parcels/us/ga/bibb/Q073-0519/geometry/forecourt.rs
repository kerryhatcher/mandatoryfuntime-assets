//! The canopy and its pumps, the paving, the price sign, and what stands round the store.

use super::*;

pub const CANOPY: [f32; 4] = [-6.8, -27.2, 3.0, -11.9];
/// Its underside and its top.
pub const CANOPY_HIGH: [f32; 2] = [35.85, 36.75];
/// The two islands, across the canopy, each with a pump between two columns.
const ISLANDS: [[f32; 4]; 2] = [[-4.9, -23.3, 1.1, -22.1], [-4.9, -17.0, 1.1, -15.8]];
/// The pen for the bins, east of the store.
const PEN: [f32; 4] = [19.8, -3.4, 23.2, 0.4];
const BIN: [f32; 4] = [PEN[0] + 0.7, PEN[1] + 1.3, PEN[2] - 0.7, PEN[3] - 0.5];
/// The price sign, at the corner of the forecourt by Forsyth Street.
const SIGN: [f32; 2] = [9.5, -26.2];

const WHITE: Ink = C(0xbdebd9);
const NAVY: Ink = C(0x1f3855);
const DARK: Ink = C(0x2d2f33);

fn columns() -> impl Iterator<Item = [f32; 2]> {
    ISLANDS
        .into_iter()
        .flat_map(|[u0, v0, u1, v1]| [u0 + 0.7, u1 - 0.7].map(|u| [u, (v0 + v1) / 2.0]))
}

fn pen() -> [[f32; 4]; 3] {
    let [u0, v0, u1, v1] = PEN;
    [
        [u0, v1 - 0.15, u1, v1],
        [u0, v0, u0 + 0.15, v1],
        [u1 - 0.15, v0, u1, v1],
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(
        tile,
        Mat::Asphalt,
        &FRAME.outline(&[
            [-26.0, -11.0],
            [-20.5, -26.6],
            [16.5, -27.6],
            [19.6, -4.0],
            [19.6, -2.6],
            [-9.0, -2.6],
            [-9.0, 8.0],
            [-19.0, 8.0],
        ]),
        1,
    );
    // Concrete under the canopy, over the tanks and along the front of the store.
    s.lay(
        tile,
        Mat::Concrete,
        &FRAME.outline(&[
            [-7.4, -27.2],
            [13.4, -26.0],
            [15.4, -11.0],
            [19.4, -7.0],
            [19.4, -2.6],
            [-7.4, -2.6],
        ]),
        2,
    );
    for (u, v) in [(4.6, -23.6), (7.2, -21.4), (4.2, -19.0), (5.2, -18.9), (4.3, -16.6)] {
        s.lay(tile, Mat::Asphalt, &round(FRAME.at(u, v), 0.45, 12), 3);
    }
    for [u, v] in [[7.8, -23.8], [8.6, -21.8], [7.4, -19.4], [7.2, -17.0]] {
        s.lay(
            tile,
            Mat::Steel,
            &FRAME.rect([u - 0.25, v - 0.25, u + 0.25, v + 0.25]),
            3,
        );
    }
    // Spaces slant to the front of the store.
    for i in 0..7 {
        let u = -6.0 + i as f32 * 3.1;
        s.lay_path(
            tile,
            Mat::YellowPaint,
            &[FRAME.at(u, -4.9), FRAME.at(u + 2.2, -9.6)],
            0.1,
            4,
        );
    }
    // The space with a wheelchair, at the west end.
    s.lay(tile, Mat::Navy, &FRAME.rect([-11.9, -6.6, -10.7, -5.4]), 4);
    for line in [
        [[-9.4, -4.0], [-13.0, -8.0]],
        [[-10.6, -2.6], [-15.4, -7.2]],
        [[-15.4, -7.2], [-15.0, -1.8]],
    ] {
        s.lay_path(tile, Mat::YellowPaint, &line.map(|[u, v]| FRAME.at(u, v)), 0.1, 4);
    }
}

pub fn draw(s: &mut Scene) {
    let [low, high] = CANOPY_HIGH;
    let [u0, v0, u1, v1] = CANOPY;
    // The canopy: a white soffit with lamps, a fascia in red and white, and a ribbed deck below its rim.
    boxed(
        s,
        WHITE,
        [u0 + 0.05, v0 + 0.05, u1 - 0.05, v1 - 0.05],
        [low, high - 0.25],
    );
    for plan in [
        [u0, v0, u1, v0 + 0.12],
        [u0, v1 - 0.12, u1, v1],
        [u0, v0, u0 + 0.12, v1],
        [u1 - 0.12, v0, u1, v1],
    ] {
        boxed(s, WHITE, plan, [low - 0.02, high - 0.3]);
        let wide = [plan[0] - 0.02, plan[1] - 0.02, plan[2] + 0.02, plan[3] + 0.02];
        boxed(s, NAVY, wide, [high - 0.42, high]);
    }
    for i in 0..18 {
        let v = v0 + 0.6 + i as f32 * 0.82;
        boxed(
            s,
            C(0xd2cfba),
            [u0 + 0.15, v, u1 - 0.15, v + 0.3],
            [high - 0.26, high - 0.19],
        );
    }
    for (u, v) in [-4.6, -1.9, 0.8]
        .into_iter()
        .flat_map(|u| [-25.2, -19.6, -14.0].map(|v| (u, v)))
    {
        boxed(
            s,
            M(Mat::SignGlow),
            [u - 0.3, v - 0.3, u + 0.3, v + 0.3],
            [low - 0.05, low + 0.02],
        );
    }
    for (place, out) in [
        (at((u0 + u1) / 2.0, 0.0, v0 - 0.03), way(0.0, -1.0)),
        (at(u0 - 0.03, 0.0, (v0 + v1) / 2.0), way(-1.0, 0.0)),
        (at(u1 + 0.03, 0.0, (v0 + v1) / 2.0), way(1.0, 0.0)),
    ] {
        let f = Face::new(place, out);

        s.letters(
            Mat::Navy,
            "FIREFLY FILL-UP",
            f.p(0.0, (low + high - 0.42) / 2.0, 0.02),
            f.right,
            f.out,
            0.045,
        );
    }
    for [u, v] in columns() {
        let y = map::ground(FRAME.at(u, v));
        boxed(
            s,
            WHITE,
            [u - 0.18, v - 0.18, u + 0.18, v + 0.18],
            [y - 0.2, low + 0.02],
        );
        boxed(s, NAVY, [u - 0.2, v - 0.2, u + 0.2, v + 0.2], [y - 0.2, y + 1.0]);
    }
    for [a, b, c, d] in ISLANDS {
        let (u, v) = ((a + c) / 2.0, (b + d) / 2.0);
        let y = map::ground(FRAME.at(u, v));
        boxed(s, M(Mat::Concrete), [a, b, c, d], [y - 0.3, y + 0.16]);
        let y = y + 0.16;
        boxed(s, WHITE, [u - 0.55, v - 0.3, u + 0.55, v + 0.3], [y, y + 1.75]);
        boxed(s, NAVY, [u - 0.57, v - 0.32, u + 0.57, v + 0.32], [y + 1.75, y + 2.05]);
        for side in [-1.0, 1.0] {
            let f = Face::new(at(u, y, v + side * 0.3), way(0.0, side));
            slab(s, DARK, f, [-0.45, 0.45], [0.95, 1.6], [0.0, 0.02]);
            panel(s, M(Mat::LitGlass), f, [-0.3, 0.3], [1.25, 1.52], 0.03);
            for (i, paint) in [C(0x2f7d46), WHITE, C(0x3a4f8c)].into_iter().enumerate() {
                let x = -0.26 + i as f32 * 0.26;
                slab(s, paint, f, [x - 0.08, x + 0.08], [1.0, 1.14], [0.02, 0.04]);
            }
            // Its hose hangs from the top, and the nozzle beside the pump.
            slab(s, DARK, f, [0.6, 0.66], [0.3, 1.75], [-0.3, -0.24]);
            slab(s, DARK, f, [0.56, 0.7], [0.85, 1.15], [-0.32, -0.16]);
        }
        // A bin beside each pump.
        boxed(s, DARK, [u + 1.05, v - 0.22, u + 1.45, v + 0.22], [y, y + 0.95]);
    }
    // The pen of boards for the bins.
    for plan in pen() {
        let y = map::ground(FRAME.at((plan[0] + plan[2]) / 2.0, (plan[1] + plan[3]) / 2.0));
        boxed(s, C(0x7a5a40), plan, [y - 0.6, y + 1.9]);
    }
    let y = map::ground(FRAME.at(BIN[0], BIN[1]));
    boxed(s, C(0x35604a), BIN, [y, y + 1.3]);
    // The price sign: its numbers are made up.
    let [u, v] = SIGN;
    let y = map::ground(FRAME.at(u, v));
    boxed(s, C(0x9a5f48), [u - 1.1, v - 0.2, u + 1.1, v + 0.2], [y - 0.3, y + 0.8]);
    boxed(s, WHITE, [u - 1.0, v - 0.13, u + 1.0, v + 0.13], [y + 0.8, y + 3.0]);
    for side in [-1.0, 1.0] {
        let f = Face::new(at(u, y, v + side * 0.13), way(0.0, side));

        slab(s, NAVY, f, [-0.95, 0.95], [2.2, 2.95], [0.0, 0.02]);
        s.letters(
            Mat::LitSign,
            "FIREFLY FILL-UP",
            f.p(0.0, 2.58, 0.03),
            f.right,
            f.out,
            0.019,
        );
        slab(s, DARK, f, [-0.95, 0.95], [0.9, 2.1], [0.0, 0.02]);
        s.letters(Mat::LitSign, "REG 2.89", f.p(0.0, 1.78, 0.03), f.right, f.out, 0.035);
        s.letters(Mat::LitSign, "DSL 3.49", f.p(0.0, 1.24, 0.03), f.right, f.out, 0.035);
    }
}
