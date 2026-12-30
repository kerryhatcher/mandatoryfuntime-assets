//! The burial grounds: the stones, the domed tomb, the stage with three sarcophagi, the kerbs, the fence and what lies in the paving.

use super::*;

/// The tomb with a dome, from the left corner of its front.
static TOMB: LazyLock<Site> = LazyLock::new(|| Site::new(-1699.08, -613.45, -23.7));
const TOMB_SIZE: [f32; 2] = [4.2, 5.7];
/// The square stage, from its northern corner: `u` along the side with the way in.
static STAGE: LazyLock<Site> = LazyLock::new(|| Site::new(-1519.8, -836.3, 129.9));
const STAGE_SIZE: [f32; 2] = [6.35, 6.35];
const STAGE_TOP: f32 = 13.62;

const MARBLE: Ink = C(0xdedbd0);
const SHADE: Ink = C(0xb9b5a8);
const BRONZE: Ink = C(0x4e4a34);

/// A hedge of azaleas that flowers red in spring, by the drive to the mausoleum.
const AZALEAS: [[f32; 2]; 4] = [
    [-1673.0, -715.0],
    [-1669.0, -713.8],
    [-1664.5, -712.6],
    [-1660.5, -711.7],
];
/// The low fence of pipes along Riverside Drive.
const FENCE: [[f32; 2]; 5] = [
    [-1350.2, -371.7],
    [-1342.2, -369.8],
    [-1334.2, -369.4],
    [-1326.0, -369.3],
    [-1319.4, -369.6],
];
const BINS: [[f32; 2]; 2] = [[-1703.4, -619.6], [-1353.2, -374.4]];

/// Lids and gratings that lie flat: place, half its size, and whether it is round.
const COVERS: [([f32; 2], [f32; 2], bool); 11] = [
    ([-1374.0, -370.5], [0.38, 0.38], true),
    ([-1361.05, -363.0], [0.3, 0.3], true),
    ([-1319.95, -356.9], [0.3, 0.3], true),
    ([-1304.05, -354.7], [0.38, 0.38], true),
    ([-1309.7, -359.5], [0.3, 0.3], true),
    ([-1320.9, -393.8], [0.55, 0.3], false),
    ([-1319.6, -390.7], [0.25, 0.45], false),
    ([-1318.85, -390.85], [0.2, 0.32], false),
    ([-1309.5, -400.8], [0.25, 0.35], false),
    ([-1414.5, -453.7], [0.35, 0.35], false),
    ([-1388.1, -389.6], [0.25, 0.25], false),
];

pub fn build(m: &mut Model) {
    let site = &*STAGE;
    let [w, d] = STAGE_SIZE;
    m.floor(site.plan([0.0, 0.0, w, d]), STAGE_TOP, 0.9, Mat::Trim, Mat::Trim);
    m.solid(
        Mat::Trim,
        site.plan([-0.02, d - 0.35, w + 0.02, d + 0.02]),
        STAGE_TOP - 1.2,
        STAGE_TOP + 0.45,
    );
    // Corners that stand up beside the way in.
    for (a, b) in [
        ([0.0, 0.0, 0.28, 1.25], [0.26, 0.0, 1.0, 0.28]),
        ([w - 0.28, 0.0, w, 1.25], [w - 1.0, 0.0, w - 0.26, 0.28]),
    ] {
        m.solid(Mat::Trim, site.plan(a), STAGE_TOP - 0.1, STAGE_TOP + 0.62);
        m.solid(Mat::Trim, site.plan(b), STAGE_TOP - 0.1, STAGE_TOP + 0.6);
    }
    for u in SARCOPHAGI {
        m.solid(
            Mat::Trim,
            site.plan([u - 0.62, 2.75, u + 0.62, 5.35]),
            STAGE_TOP - 0.05,
            STAGE_TOP + 0.16,
        );
        m.solid(
            Mat::Trim,
            site.plan([u - 0.48, 2.9, u + 0.48, 5.2]),
            STAGE_TOP + 0.16,
            STAGE_TOP + 1.12,
        );
        m.solid(
            Mat::Trim,
            site.plan([u - 0.58, 2.8, u + 0.58, 5.3]),
            STAGE_TOP + 1.12,
            STAGE_TOP + 1.28,
        );
    }
}
const SARCOPHAGI: [f32; 3] = [1.2, 3.18, 5.16];

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    vec![(TOMB.plan([0.0, 0.0, TOMB_SIZE[0], TOMB_SIZE[1]]), 27.0, 31.6)]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The turning place in the drive with its ring, the bed by the ginkgo and the bed below the gate house.
    s.lay(tile, Mat::Concrete, &outdoors::round(vec2(-1418.0, -458.0), 4.2, 24), 5);
    s.lay(tile, Mat::Mulch, &outdoors::round(vec2(-1355.6, -381.0), 4.2, 20), 3);
    s.lay(
        tile,
        Mat::Trim,
        &wound(vec![
            [-1315.5, -372.1],
            [-1308.5, -372.5],
            [-1308.5, -371.9],
            [-1315.5, -371.5],
        ]),
        8,
    );
    for &(at, [a, b], round) in &COVERS {
        let at = Vec2::from(at);
        if round {
            s.lay(
                tile,
                Mat::Concrete,
                &wound(
                    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                        .map(|[x, z]| [at.x + x * a * 1.9, at.y + z * a * 1.9])
                        .to_vec(),
                ),
                8,
            );
            s.lay(tile, Mat::Steel, &outdoors::round(at, a, 16), 9);
        } else {
            s.lay(
                tile,
                Mat::Metal,
                &wound(vec![
                    [at.x - a, at.y - b],
                    [at.x + a, at.y - b],
                    [at.x + a, at.y + b],
                    [at.x - a, at.y + b],
                ]),
                9,
            );
        }
    }
}

/// A round grey litter bin with a lid.
pub fn bin(s: &mut Scene, p: Vec2) {
    let y = map::ground(p);
    lathe(
        s,
        C(0x83868a),
        [p.x, p.y],
        &[
            (y - 0.05, 0.25),
            (y + 0.8, 0.29),
            (y + 0.82, 0.31),
            (y + 0.9, 0.31),
            (y + 1.02, 0.16),
            (y + 1.04, 0.0),
        ],
        14,
        0.0,
    );
    lathe(
        s,
        C(0x2b2d2f),
        [p.x, p.y],
        &[(y + 0.79, 0.3), (y + 0.815, 0.315)],
        14,
        0.0,
    );
}

pub fn draw(s: &mut Scene) {
    for stone in all_stones() {
        stone.draw(s);
    }
    tomb(s);
    for u in SARCOPHAGI {
        // A plain panel on each side of a tomb, without its words.
        for (f, a) in [
            (STAGE.left(u - 0.48), [-5.0, -3.1]),
            (STAGE.right(u + 0.48), [3.1, 5.0]),
        ] {
            slab(s, SHADE, f, a, [STAGE_TOP + 0.36, STAGE_TOP + 0.94], [-0.01, 0.018]);
        }
    }
    for p in BINS {
        bin(s, p.into());
    }
    for (a, b) in outdoors::pieces(&AZALEAS.map(Vec2::from), 1.2) {
        graves::bush(s, (a + b) / 2.0, [1.0, 0.85], Mat::RedLeaf);
    }
    fence(s);
    kerbs(s);
}

fn fence(s: &mut Scene) {
    for (a, b) in outdoors::pieces(&FENCE.map(Vec2::from), 2.0) {
        let [p, q] = [a, b].map(|p| outdoors::up(p, 0.0));
        for y in [0.5, 0.95] {
            beam(s, C(0x8f9497), p + Vec3::Y * y, q + Vec3::Y * y, [0.05, 0.05]);
        }
        drum(
            s,
            C(0x8f9497),
            [a.x, a.y],
            (p.y - 0.2, 0.035),
            (p.y + 1.0, 0.035),
            8,
            0.0,
        );
    }
    let end = outdoors::up(FENCE[4].into(), 0.0);
    drum(
        s,
        C(0x8f9497),
        [end.x, end.z],
        (end.y - 0.2, 0.035),
        (end.y + 1.0, 0.035),
        8,
        0.0,
    );
}

/// The kerbs of granite round the lots of the gardens, and those along the drives.
fn kerbs(s: &mut Scene) {
    let mut kerb = |ink: Ink, a: Vec2, b: Vec2, wide: f32, high: f32| {
        let [p, q] = [a, b].map(|p| outdoors::up(p, high / 2.0 - 0.06));
        beam(s, ink, p, q, [wide, high + 0.12]);
    };
    for line in lines::KERBS {
        let line: Vec<Vec2> = line.iter().map(|&p| p.into()).collect();
        for (a, b) in outdoors::pieces(&line, 2.0) {
            if !map::on_way((a + b) / 2.0, 0.1) {
                kerb(C(0xa7a59d), a, b, 0.15, 0.13);
            }
        }
    }
    for (a, b) in drives() {
        kerb(C(0x9a978e), a, b, 0.16, 0.1);
    }
}

/// The edges of the drives inside the cemetery, in short pieces, where no other way begins.
fn drives() -> Vec<(Vec2, Vec2)> {
    let mut all = Vec::new();
    for x in -8..=-6 {
        for z in -4..=-2 {
            for road in map::MAP
                .tile(IVec2::new(x, z))
                .roads
                .iter()
                .filter(|road| road.width < 5.5)
            {
                for w in road.points.windows(2) {
                    let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
                    if a.distance(b) < 0.05 {
                        continue;
                    }
                    let out = (b - a).normalize().perp() * (road.width / 2.0 + 0.09);
                    for side in [out, -out] {
                        all.extend(
                            outdoors::pieces(&[a + side, b + side], 2.5)
                                .into_iter()
                                .filter(|(a, b)| {
                                    let middle = (*a + *b) / 2.0;
                                    inside(middle)
                                        && [*a, middle, *b].iter().all(|&p| !map::on_way(p, 0.0))
                                        && !gate::paved(middle)
                                        && middle.distance(vec2(-1418.0, -458.0)) > 4.4
                                }),
                        );
                    }
                }
            }
        }
    }
    all
}

/// The domed tomb: a front with a gable and a round medallion over two columns and doors of bronze.
fn tomb(s: &mut Scene) {
    let site = &*TOMB;
    let [w, d] = TOMB_SIZE;
    let (y, top) = (27.7, 31.55);
    site.cuboid(s, SHADE, [-0.12, w + 0.12], [y - 0.9, y + 0.35], [-0.12, d + 0.12]);
    site.cuboid(s, MARBLE, [0.0, w], [y + 0.3, top], [0.0, d]);
    for (y, out) in [([top - 0.5, top - 0.36], 0.08), ([top - 0.18, top + 0.02], 0.22)] {
        site.cuboid(s, MARBLE, [-out, w + out], y, [-out, d + out]);
    }
    for (u, v) in [(0.0, 0.0), (w, 0.0), (0.0, d), (w, d)] {
        site.cuboid(s, MARBLE, [u - 0.3, u + 0.3], [y + 0.32, top + 0.5], [v - 0.3, v + 0.3]);
        site.cuboid(
            s,
            MARBLE,
            [u - 0.36, u + 0.36],
            [top + 0.5, top + 0.62],
            [v - 0.36, v + 0.36],
        );
    }
    // The dome in eight parts on its drum.
    let c = site.at(w / 2.0, d / 2.0 + 0.25);
    let turn = site.0.u.to_angle() + PI / 8.0;
    drum(s, MARBLE, [c.x, c.y], (top, 1.9), (top + 0.45, 1.9), 8, turn);
    lathe(
        s,
        MARBLE,
        [c.x, c.y],
        &[
            (top + 0.45, 2.02),
            (top + 0.55, 2.02),
            (top + 0.95, 1.82),
            (top + 1.45, 1.4),
            (top + 1.85, 0.85),
            (top + 2.08, 0.3),
            (top + 2.12, 0.14),
            (top + 2.4, 0.1),
            (top + 2.45, 0.0),
        ],
        8,
        turn,
    );
    // The front.
    let f = site.facing(0.0);
    let middle = w / 2.0;
    prism(
        s,
        MARBLE,
        f,
        &[[middle - 1.75, top], [middle + 1.75, top], [middle, top + 1.05]],
        [-0.35, 0.32],
    );
    prism(
        s,
        SHADE,
        f,
        &[
            [middle - 1.35, top + 0.1],
            [middle + 1.35, top + 0.1],
            [middle, top + 0.9],
        ],
        [0.3, 0.335],
    );
    disc(s, MARBLE, f, [middle, top + 0.4], 0.27, 0.36);
    disc(s, SHADE, f, [middle, top + 0.4], 0.19, 0.375);
    slab(
        s,
        SHADE,
        f,
        [middle - 0.72, middle + 0.72],
        [y + 0.35, y + 2.5],
        [-0.02, 0.03],
    );
    prism(s, SHADE, f, &circle(middle, y + 2.5, 0.72, 0.0, PI, 14), [-0.02, 0.03]);
    for side in [-1.0, 1.0] {
        let leaf = [middle + side * 0.28 - 0.26, middle + side * 0.28 + 0.26];
        slab(s, BRONZE, f, leaf, [y + 0.37, y + 2.4], [0.0, 0.06]);
        for k in 0..3 {
            slab(
                s,
                C(0x656043),
                f,
                [leaf[0] + 0.07, leaf[1] - 0.07],
                [y + 0.48 + 0.64 * k as f32, y + 1.02 + 0.64 * k as f32],
                [0.0, 0.075],
            );
        }
        let p = site.at(middle + side * 1.05, -0.24);
        let shaft = top - 0.5;
        lathe(
            s,
            MARBLE,
            [p.x, p.y],
            &[
                (y + 0.3, 0.24),
                (y + 0.4, 0.24),
                (y + 0.48, 0.17),
                (shaft - 0.3, 0.14),
                (shaft - 0.2, 0.2),
                (shaft - 0.05, 0.24),
                (shaft, 0.24),
            ],
            14,
            0.0,
        );
        site.cuboid(
            s,
            MARBLE,
            [middle + side * 1.05 - 0.28, middle + side * 1.05 + 0.28],
            [shaft, top],
            [-0.5, 0.02],
        );
        site.cuboid(
            s,
            SHADE,
            [middle + side * 1.05 - 0.28, middle + side * 1.05 + 0.28],
            [y - 0.8, y + 0.3],
            [-0.5, 0.02],
        );
    }
    site.cuboid(
        s,
        MARBLE,
        [middle - 0.75, middle + 0.75],
        [y - 0.8, y + 0.17],
        [-0.6, 0.0],
    );
    graves::bush(s, site.at(-0.75, 0.75), [0.7, 0.6], Mat::FreshLeaf);
}
