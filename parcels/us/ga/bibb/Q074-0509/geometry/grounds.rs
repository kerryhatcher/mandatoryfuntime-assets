//! What lies round the two buildings: the car park with its islands, the planted square, the terrace and the pavement.

use super::*;
use crate::city::world::{
    house::iron_rail,
    lot::{Edge, Lot},
};

/// The terrace at the side: its corners, from the wall round to the way in at the south.
const DECK: [[f32; 2]; 5] = [
    [-767.4, 441.3],
    [-770.0, 441.8],
    [-771.3, 443.0],
    [-770.0, 448.5],
    [-765.9, 447.7],
];
const LAMPS: [[f32; 2]; 2] = [[-744.8, 433.3], [-709.8, 425.0]];
/// The benches on the terrace and the tubs with flowers.
const BENCHES: [[f32; 2]; 2] = [[-769.4, 444.0], [-769.0, 446.0]];
const TUBS: [[f32; 2]; 4] = [[-768.2, 442.6], [-767.3, 445.3], [-767.0, 446.6], [-769.8, 447.6]];
/// The brick box under the window at the counter, along `v`.
const BRICKS: [f32; 2] = [9.0, 11.6];

pub static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Concrete,
            &[[-751.4, 434.8], [-744.6, 433.6], [-742.9, 441.0], [-749.9, 442.4]],
            true,
        ),
        (
            Mat::Concrete,
            &[
                [-767.6, 438.0],
                [-772.4, 440.0],
                [-774.0, 442.0],
                [-771.6, 454.6],
                [-764.3, 454.4],
            ],
            true,
        ),
        (
            Mat::Asphalt,
            &[
                [-744.4, 433.5],
                [-736.0, 431.0],
                [-730.9, 429.9],
                [-718.8, 427.1],
                [-710.2, 425.5],
                [-703.6, 424.9],
                [-703.6, 432.0],
                [-703.0, 440.4],
                [-718.2, 443.6],
                [-719.8, 435.6],
                [-728.2, 437.2],
                [-728.0, 438.2],
                [-742.8, 441.1],
            ],
            true,
        ),
        (
            Mat::Mulch,
            &[[-749.4, 436.7], [-746.2, 436.0], [-745.4, 440.0], [-748.6, 440.7]],
            false,
        ),
        (
            Mat::Concrete,
            &[[-736.0, 429.6], [-730.9, 428.8], [-730.9, 429.9], [-735.8, 430.9]],
            true,
        ),
        (
            Mat::Concrete,
            &[[-718.8, 427.1], [-718.0, 425.8], [-710.3, 424.4], [-710.2, 425.5]],
            true,
        ),
    ],
    lines: &[
        [[-742.0, 434.4], [-743.5, 437.4]],
        [[-742.0, 434.4], [-741.2, 439.3]],
        [[-742.6, 435.6], [-741.9, 435.4]],
        [[-743.2, 436.8], [-741.7, 436.4]],
        [[-743.3, 438.6], [-741.4, 438.1]],
        [[-739.4, 433.8], [-738.6, 438.4]],
        [[-739.4, 433.8], [-734.0, 437.8]],
        [[-739.2, 435.6], [-737.2, 435.4]],
        [[-738.9, 437.0], [-735.3, 436.8]],
        [[-734.0, 434.2], [-729.8, 437.2]],
        [[-730.6, 433.4], [-726.2, 436.6]],
        [[-726.8, 432.6], [-722.8, 435.4]],
        [[-722.6, 431.9], [-718.0, 435.1]],
        [[-716.4, 426.9], [-716.0, 429.4]],
        [[-716.0, 429.4], [-709.4, 428.0]],
        [[-709.4, 428.0], [-709.9, 425.6]],
        [[-713.4, 436.4], [-712.5, 441.1]],
        [[-708.0, 435.4], [-707.0, 440.1]],
        [[-705.3, 434.9], [-704.4, 439.7]],
        [[-705.3, 434.9], [-703.4, 438.4]],
    ],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[[-736.0, 429.6], [-735.8, 430.9], [-730.9, 429.9], [-730.9, 428.8]],
            thick: 0.14,
            high: 0.14,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-718.0, 425.8], [-718.8, 427.1], [-710.2, 425.5], [-710.3, 424.4]],
            thick: 0.14,
            high: 0.14,
        },
    ],
    hedges: &[(
        &[
            [-749.2, 436.9],
            [-746.4, 436.3],
            [-745.7, 439.8],
            [-748.4, 440.4],
            [-749.2, 436.9],
        ],
        0.55,
        0.6,
    )],
    shrubs: &[([-702.6, 440.0], 0.6, Mat::FreshLeaf)],
};

fn deck() -> Vec<Vec2> {
    DECK.iter().map(|&p| p.into()).collect()
}

/// The rail along the hill behind the row.
fn behind() -> [Vec2; 2] {
    [Vec2::new(-716.6, 464.9), Vec2::new(-696.0, 456.6)]
}

pub fn draw(s: &mut Scene) {
    LOT.draw(s);
    let site = &*SITE;
    let line = deck();
    yard::low_wall(s, &line[..4], 0.22, [0.6, 0.18], Mat::PaintGrey);
    let local = |p: Vec2| [(p - site.0.origin).dot(site.0.u), (p - site.0.origin).dot(site.0.v)];
    let rail: Vec<[f32; 3]> = line[..4]
        .windows(2)
        .flat_map(|w| [w[0], (w[0] + w[1]) / 2.0])
        .chain([line[3]])
        .map(|p| {
            let [u, v] = local(p);
            [u, map::ground(p) + 0.18, v]
        })
        .collect();
    iron_rail(s, site, &rail);
    outdoors::fence(s, &behind(), 1.0, (0.14, 0.02), Mat::Charcoal);
    for p in LAMPS {
        yard::acorn(s, p.into());
    }
    for p in BENCHES {
        outdoors::bench(s, p.into(), SITE.0.u, Mat::Pine);
    }
    for (i, p) in TUBS.into_iter().enumerate() {
        let at = Vec2::from(p);
        drum(
            s,
            C(0x7a5a3a),
            [at.x, at.y],
            (map::ground(at) - 0.05, 0.24),
            (map::ground(at) + 0.38, 0.3),
            12,
            0.0,
        );
        s.mat(Mat::FreshLeaf)
            .tuft(outdoors::up(at, 0.5), Vec3::new(0.32, 0.2, 0.32));
        s.mat(if i % 2 == 0 { Mat::Rose } else { Mat::RedCloth })
            .tuft(outdoors::up(at, 0.62), Vec3::new(0.26, 0.12, 0.26));
    }
    let [a, b] = BRICKS;
    site.cuboid(s, C(0xa0604a), [WIDE - 0.02, WIDE + 0.75], [FOOT, 33.35], [a, b]);
    site.cuboid(
        s,
        C(0x8d523f),
        [WIDE - 0.02, WIDE + 0.78],
        [33.35, 33.42],
        [a - 0.03, b + 0.03],
    );
}
