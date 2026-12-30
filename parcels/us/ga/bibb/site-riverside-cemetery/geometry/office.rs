//! The office of the cemetery and the workshop behind it at 1 Madison Street: a long low house of cream brick with metal roofs.
//! Nothing shows its rooms, so it is closed.
//!
//! Places are `[u, v]` from the north-west corner of the roof: `u` along the street to the south, `v` in from it.

use super::*;

static HOUSE: LazyLock<Site> = LazyLock::new(|| Site::new(-1308.6, -422.5, 76.1));

/// The roofs: the office, the workshop and the lean-to at its end, each with its eaves and its ridge.
const OFFICE: [f32; 4] = [0.0, 0.0, 17.1, 14.4];
const SHOP: [f32; 4] = [0.0, 14.4, 21.8, 45.7];
const LEAN_TO: [f32; 4] = [0.0, 45.7, 6.4, 51.1];
const FOOT: f32 = 15.2;
/// How far the eaves stand out.
const OUT: f32 = 0.9;

const BRICK: Ink = C(0xd3c6a2);
const WHITE: Ink = C(0xd9dad6);
const RUST: Ink = C(0x8d7565);
const BROWN: Ink = C(0x5b463a);
const PANE: Ink = C(0x2c3338);

fn walls() -> [([f32; 4], f32); 3] {
    [
        (
            [OFFICE[0] + OUT, OFFICE[1] + OUT, OFFICE[2] - OUT, OFFICE[3] + 0.5],
            22.35,
        ),
        ([SHOP[0] + 0.35, SHOP[1] + 0.4, SHOP[2] - 0.35, SHOP[3] - 0.35], 22.85),
        (
            [
                LEAN_TO[0] + 0.35,
                LEAN_TO[1] - 0.4,
                LEAN_TO[2] - 0.35,
                LEAN_TO[3] - 0.35,
            ],
            21.1,
        ),
    ]
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    walls().map(|(r, top)| (HOUSE.plan(r), FOOT, top)).to_vec()
}

const BIN: [f32; 2] = [10.8, 0.3];
const SHRUBS: [[f32; 2]; 6] = [
    [2.0, 0.35],
    [3.3, 0.35],
    [4.6, 0.35],
    [12.6, 0.35],
    [13.9, 0.35],
    [15.2, 0.35],
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    let site = &*HOUSE;
    s.lay(tile, Mat::Asphalt, &site.plan([0.4, -4.7, 17.6, -0.15]), 3);
    s.lay(tile, Mat::Concrete, &site.plan([17.6, -4.7, 22.4, 14.2]), 3);
    s.lay(tile, Mat::Mulch, &site.plan([0.4, -0.15, 8.0, 0.9]), 3);
    s.lay(tile, Mat::Mulch, &site.plan([11.4, -0.15, 17.6, 0.9]), 3);
    s.lay(tile, Mat::Concrete, &site.plan([8.0, -0.15, 11.4, 0.9]), 3);
    for i in 0..6 {
        let u = 1.6 + 2.75 * i as f32;
        s.lay(tile, Mat::Trim, &site.plan([u - 0.05, -4.4, u + 0.05, -0.4]), 4);
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*HOUSE;
    for (i, (r, top)) in walls().into_iter().enumerate() {
        let [u0, v0, u1, v1] = r;
        site.cuboid(s, if i == 0 { BRICK } else { BROWN }, [u0, u1], [FOOT, top], [v0, v1]);
        if i > 0 {
            // The ribs of the metal walls.
            for u in 0..((u1 - u0) / 0.6) as usize {
                let u = -u1 + 0.3 + 0.6 * u as f32;
                slab(
                    s,
                    C(0x4d3a30),
                    site.behind(v1),
                    [u - 0.03, u + 0.03],
                    [FOOT, top - 0.02],
                    [-0.01, 0.025],
                );
            }
            for v in 0..((v1 - v0) / 0.6) as usize {
                let v = v0 + 0.3 + 0.6 * v as f32;
                slab(
                    s,
                    C(0x4d3a30),
                    site.right(u1),
                    [v - 0.03, v + 0.03],
                    [FOOT, top - 0.02],
                    [-0.01, 0.025],
                );
                slab(
                    s,
                    C(0x4d3a30),
                    site.left(u0),
                    [-v - 0.03, -v + 0.03],
                    [FOOT, top - 0.02],
                    [-0.01, 0.025],
                );
            }
        }
    }
    site.gable(s, [WHITE, C(0xb9b19a), BRICK], OFFICE, true, [22.4, 23.2], OUT);
    site.gable(s, [RUST, C(0x6b5a4e), BROWN], SHOP, true, [22.9, 24.1], 0.35);
    let [u0, v0, u1, v1] = LEAN_TO;
    site.slope(
        s,
        [RUST, C(0x6b5a4e)],
        &[[u0, 21.15, v1], [u1, 21.15, v1], [u1, 21.6, v0], [u0, 21.6, v0]],
    );
    for (roof, eaves, ridge, ink) in [(OFFICE, 22.4, 23.2, C(0xbfc1be)), (SHOP, 22.9, 24.1, C(0x7a6456))] {
        // The seams of the roof run down from the ridge.
        let middle = (roof[0] + roof[2]) / 2.0;
        for i in 0..((roof[3] - roof[1]) / 0.9) as usize {
            let v = roof[1] + 0.45 + 0.9 * i as f32;
            for side in [roof[0], roof[2]] {
                beam(
                    s,
                    ink,
                    site.p3(side, eaves + 0.012, v),
                    site.p3(middle, ridge + 0.012, v),
                    [0.05, 0.05],
                );
            }
        }
    }
    // The front: a glass door and windows, whose places are a guess.
    let y = 19.25;
    let front = site.facing(OUT);
    for u in [2.9, 5.6, 12.8, 15.0] {
        slab(s, BROWN, front, [u - 0.8, u + 0.8], [y + 0.85, y + 2.25], [-0.02, 0.05]);
        for side in [-0.38, 0.38] {
            slab(
                s,
                PANE,
                front,
                [u + side - 0.33, u + side + 0.33],
                [y + 0.93, y + 2.17],
                [0.0, 0.065],
            );
        }
        slab(
            s,
            C(0xb8ab88),
            front,
            [u - 0.9, u + 0.9],
            [y + 0.75, y + 0.85],
            [-0.02, 0.1],
        );
    }
    slab(s, BROWN, front, [8.95, 10.05], [y - 0.2, y + 2.25], [-0.02, 0.05]);
    slab(s, PANE, front, [9.03, 9.97], [y + 0.1, y + 2.17], [0.0, 0.065]);
    slab(
        s,
        M(Mat::Metal),
        front,
        [9.12, 9.17],
        [y + 0.85, y + 1.25],
        [0.06, 0.12],
    );
    // The white roller door in the end of the workshop that shows beside the office.
    let end = site.facing(SHOP[1] + 0.4);
    let low = map::ground(site.at(19.3, 14.0));
    slab(s, WHITE, end, [17.7, 21.0], [low - 0.1, low + 3.0], [-0.02, 0.05]);
    for i in 1..10 {
        slab(
            s,
            C(0xaeb0ad),
            end,
            [17.72, 20.98],
            [low + 0.3 * i as f32 - 0.012, low + 0.3 * i as f32 + 0.012],
            [0.0, 0.056],
        );
    }
    let p = site.at(BIN[0], BIN[1]);
    grounds::bin(s, p);
    for [u, v] in SHRUBS {
        graves::bush(s, site.at(u, v), [0.48, 0.42], Mat::DarkLeaf);
    }
}
