//! The levels and banks round the stadium: walls, fences, walks, the gate with its square, the masts, the flags, the yard with the
//! machines, and the trees.

use super::*;

const BRICK: Mat = Mat::RedBrick;
const CAP: Mat = Mat::Stone;

pub static HOME: Home = Home {
    at: [CENTRE.x, CENTRE.y, TURN],
    floor: FIELD,
    yard: Yard {
        lawns: &[
            &[
                [-59.6, -21.0],
                [-59.6, 28.2],
                [-55.3, 33.4],
                [-47.6, 35.1],
                [-50.0, 44.2],
                [-53.6, 46.5],
                [-54.6, 67.6],
                [-42.0, 70.4],
                [-15.0, 69.6],
                [14.8, 69.6],
                [4.0, 80.0],
                [-48.0, 82.0],
                [-63.0, 64.0],
                [-92.0, 16.0],
                [-97.0, -10.0],
                [-97.0, -40.0],
                [-84.0, -56.0],
                [-73.0, -57.0],
                [-58.0, -40.0],
                [-57.0, -33.0],
            ],
            &[
                [-51.0, -44.6],
                [-54.2, -67.6],
                [-43.8, -70.0],
                [-43.2, -74.6],
                [-24.0, -76.8],
                [-14.2, -80.0],
                [-13.0, -101.0],
                [-3.2, -116.0],
                [-44.0, -116.0],
                [-46.0, -101.0],
                [-52.5, -90.0],
                [-63.0, -79.0],
                [-72.0, -69.0],
                [-71.0, -57.0],
                [-55.0, -38.0],
                [-48.0, -36.0],
            ],
            &[
                [13.2, -101.0],
                [14.6, -80.0],
                [24.0, -76.8],
                [43.6, -74.8],
                [43.4, -68.6],
                [55.5, -65.5],
                [69.0, -62.0],
                [69.0, -76.0],
                [60.0, -79.0],
                [48.0, -86.5],
                [38.0, -104.0],
                [36.0, -116.0],
                [3.2, -116.0],
            ],
            &[
                [47.6, -35.3],
                [55.3, -33.8],
                [57.9, -30.8],
                [57.9, 30.3],
                [55.3, 33.4],
                [47.6, 35.1],
                [50.4, 44.2],
                [53.4, 50.5],
                [54.0, 66.5],
                [48.0, 74.0],
                [52.0, 88.0],
                [60.0, 95.0],
                [76.0, 88.0],
                [87.0, 78.0],
                [95.5, 62.0],
                [101.0, 46.6],
                [78.0, 46.6],
                [70.0, 31.0],
                [70.0, -31.4],
                [88.0, -36.0],
                [69.0, -38.0],
                [69.0, -62.0],
                [55.5, -65.5],
                [50.6, -44.6],
            ],
            &[[102.2, -36.0], [107.5, -36.0], [107.5, 34.0], [102.2, 34.0]],
            // Between the low stand and the walk behind it.
            &[[-37.0, 53.3], [-37.0, 61.5], [-16.0, 62.0], [-16.0, 53.5]],
            &[[15.0, 53.5], [15.0, 62.0], [35.5, 61.0], [35.5, 53.3]],
        ],
        beds: &[
            &[[103.0, -30.0], [105.6, -30.0], [105.6, 10.4], [103.0, 10.4]],
            &[[103.0, 15.4], [105.6, 15.4], [105.6, 29.0], [103.0, 29.0]],
            &[[48.4, -36.2], [50.2, -36.2], [54.0, -47.6], [51.4, -47.2]],
            &[[48.4, 36.2], [50.2, 36.2], [54.0, 49.6], [52.6, 50.0], [50.6, 44.2]],
            &[[-72.0, -23.6], [-60.4, -23.6], [-60.4, -28.0], [-66.0, -27.4]],
            &[[-73.0, -18.6], [-63.8, -18.9], [-63.8, -20.4], [-73.0, -20.4]],
        ],
        paved: &[
            // Behind the main stand, down to the square before the gate.
            (
                Mat::Concrete,
                &[
                    [-43.6, -70.2],
                    [-43.2, -74.6],
                    [-24.0, -76.8],
                    [-14.2, -80.0],
                    [-14.2, -86.0],
                    [-12.8, -86.0],
                    [-12.8, -101.0],
                    [13.2, -101.0],
                    [13.2, -86.0],
                    [14.6, -86.0],
                    [14.6, -80.0],
                    [24.0, -76.8],
                    [43.6, -74.8],
                    [43.4, -68.6],
                    [36.0, -68.6],
                    [36.0, -54.0],
                    [-36.0, -54.0],
                    [-36.0, -70.0],
                ],
            ),
            (
                Mat::Concrete,
                &[
                    [36.0, -47.0],
                    [50.6, -44.6],
                    [54.6, -60.5],
                    [55.5, -65.5],
                    [43.4, -68.6],
                    [36.0, -68.6],
                ],
            ),
            // Round the low stand.
            (
                Mat::Concrete,
                &[
                    [-50.4, 44.4],
                    [-53.6, 46.6],
                    [-54.6, 67.5],
                    [-42.0, 70.3],
                    [-37.0, 69.4],
                    [-37.0, 48.0],
                ],
            ),
            (
                Mat::Concrete,
                &[[-37.0, 48.0], [-37.0, 53.3], [-16.0, 53.5], [-16.0, 48.0]],
            ),
            (
                Mat::Concrete,
                &[[-37.0, 61.5], [-37.0, 69.4], [-16.0, 69.4], [-16.0, 62.0]],
            ),
            (
                Mat::Concrete,
                &[[-16.0, 48.0], [-16.0, 69.4], [15.0, 69.4], [15.0, 48.0]],
            ),
            (Mat::Concrete, &[[15.0, 48.0], [15.0, 53.5], [35.5, 53.3], [35.5, 48.0]]),
            (
                Mat::Concrete,
                &[
                    [15.0, 62.0],
                    [15.0, 69.4],
                    [17.5, 67.3],
                    [28.5, 66.5],
                    [35.5, 66.4],
                    [35.5, 61.0],
                ],
            ),
            (
                Mat::Concrete,
                &[
                    [35.5, 48.0],
                    [35.5, 66.4],
                    [41.0, 74.0],
                    [47.6, 74.0],
                    [54.0, 66.5],
                    [53.4, 50.5],
                    [50.4, 44.4],
                ],
            ),
            // The yard with the machines, and the ways in at the field house.
            (
                Mat::Concrete,
                &[
                    [68.0, 31.0],
                    [68.0, 46.4],
                    [94.2, 46.4],
                    [94.2, 35.0],
                    [100.6, 35.0],
                    [100.6, 31.0],
                ],
            ),
            (
                Mat::Concrete,
                &[
                    [70.6, -31.2],
                    [70.6, 31.0],
                    [72.0, 31.0],
                    [72.0, 30.0],
                    [76.0, 15.5],
                    [76.0, -15.5],
                    [72.0, -31.2],
                ],
            ),
            (
                Mat::Concrete,
                &[[101.6, 10.6], [101.6, 15.2], [109.4, 15.2], [109.4, 10.6]],
            ),
            (
                Mat::Concrete,
                &[[91.0, -36.8], [91.0, -31.2], [97.0, -31.2], [97.0, -36.8]],
            ),
            (
                Mat::Concrete,
                &[[-80.0, -27.0], [-75.0, -22.6], [-72.4, -25.4], [-77.6, -30.0]],
            ),
        ],
        paths: &[
            (
                Mat::Concrete,
                &[
                    [70.0, -66.0],
                    [68.0, -58.0],
                    [66.6, -45.0],
                    [66.4, -28.0],
                    [66.4, 33.0],
                    [66.4, 46.0],
                    [63.0, 60.0],
                    [58.0, 77.0],
                    [54.0, 92.0],
                ],
                4.2,
            ),
            (Mat::Concrete, &[[54.6, -62.2], [68.6, -59.4]], 3.0),
            (Mat::Concrete, &[[57.6, -29.2], [65.0, -29.2]], 2.4),
            (Mat::Concrete, &[[57.6, 31.6], [66.0, 38.0]], 5.0),
            (Mat::Concrete, &[[0.2, -100.6], [0.2, -117.0]], 6.0),
            (Mat::RedPaver, &[[-3.8, -101.2], [-3.8, -117.0]], 1.8),
            (Mat::RedPaver, &[[4.2, -101.2], [4.2, -117.0]], 1.8),
            (
                Mat::Concrete,
                &[
                    [-12.6, -93.6],
                    [-22.0, -93.4],
                    [-29.0, -91.4],
                    [-35.0, -87.0],
                    [-39.4, -80.6],
                    [-41.6, -76.0],
                ],
                2.4,
            ),
            (Mat::Concrete, &[[-41.6, -75.0], [-43.4, -79.6], [-54.4, -87.4]], 4.4),
            (Mat::Concrete, &[[44.4, 73.0], [51.6, 88.0]], 5.0),
            (
                Mat::Concrete,
                &[
                    [-59.8, -22.2],
                    [-69.0, -22.0],
                    [-75.0, -25.4],
                    [-80.0, -19.0],
                    [-84.6, -12.0],
                    [-88.0, 0.0],
                    [-95.0, 8.0],
                ],
                1.8,
            ),
            (Mat::Concrete, &[[-82.4, -15.4], [-84.8, -28.0], [-88.4, -43.0]], 2.2),
            (Mat::Asphalt, &[[-75.0, -61.0], [-62.0, -48.6], [-54.4, -36.0]], 4.4),
        ],
        shrubs: &[
            ([104.4, -27.6], 0.9, 1.5, Mat::DarkLeaf),
            ([104.4, -24.6], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, -17.4], 0.9, 1.5, Mat::DarkLeaf),
            ([104.4, -12.6], 0.7, 1.1, Mat::DarkLeaf),
            ([104.4, -9.0], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, -5.6], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, -1.4], 0.7, 1.1, Mat::DarkLeaf),
            ([104.4, 1.2], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, 5.8], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, 8.0], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, 17.6], 0.8, 1.2, Mat::DarkLeaf),
            ([104.4, 23.8], 1.1, 1.6, Mat::DarkLeaf),
            ([104.4, 27.6], 0.9, 1.4, Mat::DarkLeaf),
            ([-68.6, -26.0], 0.9, 1.4, Mat::DarkLeaf),
            ([-65.6, -25.4], 1.0, 1.6, Mat::DarkLeaf),
            ([-62.8, -25.6], 0.9, 1.5, Mat::DarkLeaf),
        ],
        hedges: &[
            (&[[49.4, -37.2], [52.4, -46.6]], 0.9, 0.9),
            (&[[49.6, 37.2], [51.8, 44.0], [53.6, 48.6]], 0.7, 0.8),
            (&[[-72.0, -19.42], [-64.6, -19.5]], 0.9, 1.1),
        ],
        fences: &[
            (&[[-21.4, -78.4], [-30.0, -76.6], [-39.6, -75.2]], 1.5, Fence::Iron),
            (
                &[
                    [23.4, -78.2],
                    [31.0, -76.6],
                    [43.7, -75.0],
                    [43.5, -68.8],
                    [55.6, -65.7],
                    [64.6, -63.4],
                ],
                1.5,
                Fence::Iron,
            ),
            (&[[-41.6, 70.2], [-37.0, 69.4], [14.8, 69.4]], 1.5, Fence::Iron),
            (&[[28.5, 66.4], [36.4, 66.4], [41.2, 74.2]], 1.5, Fence::Iron),
            (&[[53.9, 66.6], [51.9, 71.0]], 1.5, Fence::Iron),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

/// The low wall at the foot of the bank.
pub const BANK: [[f32; 2]; 3] = [[-81.0, -7.0], [-73.0, -18.4], [-64.4, -18.8]];

/// The booths at the gates, each with a gable and a window for tickets.
const BOOTH: Home = Home {
    floor: FIELD + 4.5,
    coat: Coat {
        wall: C(0x8c4a3a),
        boards: None,
        base: C(0xd9cfba),
        trim: C(0xe9e6de),
        shutter: C(0x2a2d30),
        roof: C(0x4e565e),
        door: C(0x3a3f43),
    },
    parts: &[Part::new([-1.6, 0.0, 1.6, 3.0], 3.2, 0.12, Crown::Deep(4.7))],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([2, 1]), &[0.0], 1.1, [0.95, 2.2]),
                hole(Kind::Louvre, &[0.0], 0.22, [3.35, 4.0]),
            ],
        ),
        (On::Back(3.0), &[hole(Kind::Door, &[0.0], 0.45, [0.0, 2.1])]),
    ],
    skins: &[Skin(On::Front(0.0), [-1.6, 1.6], [0.0, 0.25], 0.07, C(0xd9cfba))],
    signs: &[Plate {
        on: On::Front(0.0),
        at: [0.0, 2.72],
        text: "TICKETS",
        dot: 0.045,
        mat: Mat::Trim,
        board: Plank::Flat(1.45, 0.5, C(0x22262a)),
    }],
    ..Home::EMPTY
};
pub static BOOTHS: [Home; 3] = [
    Home {
        at: [-1201.990, 2313.548, TURN],
        ..BOOTH
    },
    Home {
        at: [-1188.502, 2332.792, TURN],
        ..BOOTH
    },
    Home {
        at: [-1033.376, 2270.472, TURN + 180.0],
        ..BOOTH
    },
];

/// A wall of brick with a cap, from the ground below to over the level that it holds up.
fn wall(m: &mut Model, line: &[[f32; 2]], [low, high]: [f32; 2]) {
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]].map(|p| at(p[0], p[1]));
        let long = (b - a).normalize() * 0.14;
        m.solid(BRICK, Model::band(a - long, b + long, 0.28), FIELD + low, FIELD + high);
        m.solid(
            CAP,
            Model::band(a - long * 1.4, b + long * 1.4, 0.4),
            FIELD + high,
            FIELD + high + 0.12,
        );
    }
}
fn slab(m: &mut Model, corners: &[[f32; 2]]) {
    m.floor(plan(corners), FIELD + LEVEL, 0.3, Mat::Concrete, Mat::Concrete);
}

pub fn build(m: &mut Model) {
    field_house::build(m);
    // The levels behind both stands, where walls hold them up.
    slab(
        m,
        &[
            [-50.6, -44.0],
            [-54.2, -67.6],
            [-43.8, -70.0],
            [-36.0, -72.4],
            [-36.0, -46.0],
            [-44.0, -45.0],
        ],
    );
    slab(
        m,
        &[
            [-50.2, 44.0],
            [-53.6, 46.5],
            [-54.6, 67.6],
            [-42.0, 70.4],
            [-40.0, 66.0],
            [-40.0, 45.4],
        ],
    );
    slab(
        m,
        &[[14.6, 69.8], [17.5, 67.4], [28.5, 66.6], [28.5, 62.4], [14.6, 62.4]],
    );
    // Under their free sides nobody gets in.
    for line in [
        &[[-36.0, -72.4], [-36.0, -46.0]][..],
        &[[-40.0, 66.0], [-40.0, 45.4]],
        &[[-42.0, 70.4], [-40.0, 66.0]],
        &[[-43.8, -70.0], [-36.0, -72.4]],
        &[[28.4, 66.6], [28.4, 62.4], [14.7, 62.4], [14.7, 69.8]],
    ] {
        for w in line.windows(2) {
            m.edge(
                at(w[0][0], w[0][1]),
                at(w[1][0], w[1][1]),
                0.16,
                FIELD - 0.5,
                FIELD + LEVEL - 0.25,
            );
        }
    }
    wall(m, &[[-50.4, -44.2], [-54.2, -67.6], [-43.8, -70.0]], [-1.2, 5.45]);
    wall(
        m,
        &[[-50.4, 44.2], [-53.6, 46.5], [-54.6, 67.6], [-42.0, 70.4]],
        [-2.0, 5.45],
    );
    wall(m, &[[14.8, 69.6], [17.5, 67.4], [28.5, 66.6]], [0.0, 5.45]);
    wall(m, &[[50.4, 44.2], [53.4, 50.5], [54.0, 66.5]], [1.6, 5.35]);
    wall(m, &[[50.4, -44.2], [50.9, -45.8]], [0.0, 5.35]);
    // Round the yard behind the field house.
    wall(
        m,
        &[[78.0, 46.6], [94.6, 46.6], [94.6, 35.2], [101.0, 35.2], [101.0, 30.4]],
        [1.6, 8.0],
    );
    wall(m, &[[84.2, 46.4], [84.2, 38.2], [94.4, 38.2]], [1.6, 4.9]);
    // The low wall at the foot of the bank under the board.
    wall(m, &BANK, [-1.4, 1.6]);
    for [a, b] in PIERS {
        let p = at(a, b);
        let y = crate::map::ground(p);
        m.solid(
            BRICK,
            Model::band(p - ALONG * 0.3, p + ALONG * 0.3, 0.6),
            y - 0.4,
            y + 1.85,
        );
        m.solid(
            CAP,
            Model::band(p - ALONG * 0.36, p + ALONG * 0.36, 0.72),
            y + 1.85,
            y + 2.0,
        );
    }
    // The gate: two square houses of brick, and between the booths four piers under a beam.
    let level = FIELD + LEVEL;
    for [a0, a1] in [[-21.2, -15.0], [17.4, 23.4]] {
        m.mass(
            BRICK,
            Mat::TowerWall,
            CAP,
            rect([a0, -81.6, a1, -77.6]),
            level - 0.8,
            level + 4.2,
            level + 4.6,
        );
        m.course(CAP, &rect([a0, -81.6, a1, -77.6]), 0.05, 0.1, level + 2.9, level + 3.15);
    }
    for a in [-7.7, -2.7, 2.9, 7.9] {
        m.solid(
            BRICK,
            rect([a - 0.45, -87.3, a + 0.45, -86.4]),
            level - 0.4,
            level + 4.6,
        );
        m.solid(
            CAP,
            rect([a - 0.52, -87.37, a + 0.52, -86.33]),
            level + 4.6,
            level + 4.8,
        );
        m.solid(
            CAP,
            rect([a - 0.52, -87.37, a + 0.52, -86.33]),
            level - 0.4,
            level + 0.5,
        );
    }
    for a in GATES {
        m.solid(
            CAP,
            rect([a - 2.14, -87.08, a + 2.14, -86.62]),
            level + 3.3,
            level + 4.4,
        );
        m.solid(
            BRICK,
            rect([a - 2.14, -87.02, a + 2.14, -86.68]),
            level + 3.08,
            level + 3.3,
        );
    }
    // The outer gates are shut. The leaves of the middle one stand open.
    for a in [GATES[0], GATES[2]] {
        m.edge(
            at(a - 2.15, -86.85),
            at(a + 2.15, -86.85),
            0.08,
            level - 0.1,
            level + 1.95,
        );
    }
    for a in [-2.2, 2.4] {
        m.edge(at(a, -86.4), at(a, -84.5), 0.08, level - 0.1, level + 1.95);
    }
    for line in [[[-15.0, -80.6], [-13.9, -85.2]], [[17.4, -80.6], [14.9, -85.2]]] {
        wall(m, &line, [3.8, 6.3]);
    }
    for [a, b] in MASTS {
        m.solid(
            Mat::Concrete,
            outdoors::round(at(a, b), 0.45, 12),
            ground(a, b) - 0.6,
            ground(a, b) + 0.35,
        );
        m.solid(
            Mat::Steel,
            outdoors::round(at(a, b), 0.33, 12),
            ground(a, b) + 0.35,
            ground(a, b) + 3.0,
        );
    }
    for ([a, b], ..) in FLAGS {
        m.solid(
            Mat::Trim,
            outdoors::round(at(a, b), 0.1, 8),
            ground(a, b) - 0.3,
            ground(a, b) + 3.0,
        );
    }
    // Machines in the yard: two that cool, on their terrace, and a white cabinet.
    m.solid(Mat::Roof, rect([87.0, 40.6, 91.6, 43.6]), FIELD + 4.3, FIELD + 7.1);
    m.solid(Mat::Trim, rect([90.4, 36.0, 92.2, 37.6]), FIELD + 1.8, FIELD + 4.2);
}

fn ground(a: f32, b: f32) -> f32 {
    crate::map::ground(at(a, b))
}

/// The middles of the three ways through the gate.
const GATES: [f32; 3] = [-5.2, 0.1, 5.4];

/// Piers of brick in the fences.
const PIERS: [[f32; 2]; 13] = [
    [-30.0, -76.6],
    [-39.3, -75.2],
    [-43.2, -74.4],
    [31.0, -76.6],
    [43.7, -75.0],
    [43.5, -68.8],
    [55.6, -65.7],
    [64.9, -63.3],
    [-37.0, 69.4],
    [-19.0, 69.4],
    [-2.0, 69.4],
    [36.4, 66.4],
    [41.4, 74.4],
];
/// The four masts of the field, 34.5 m high.
const MASTS: [[f32; 2]; 4] = [[-33.7, 71.4], [33.1, 71.7], [30.7, -73.0], [-29.8, -73.0]];
/// The flagpoles: height of each, and whether it has the flag of the country.
const FLAGS: [([f32; 2], f32, bool); 2] = [([-23.3, 62.4], 15.2, true), ([27.8, 61.8], 11.0, false)];

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The square before the gate: a border of red bricks, bands, and a removable football mosaic.
    for r in [
        [-6.6, -97.0, 6.8, -96.2],
        [-6.6, -90.6, 6.8, -89.8],
        [-6.6, -96.2, -5.8, -90.6],
        [6.0, -96.2, 6.8, -90.6],
        [-5.8, -93.8, -3.0, -93.0],
        [3.2, -93.8, 6.0, -93.0],
    ] {
        s.lay(tile, Mat::RedPaver, &rect(r), 5);
    }

    s.artwork(|s| mosaic(s, tile));
}

fn mosaic(s: &mut Scene, tile: IVec2) {
    // A football in dark tile, with a white rim and five cross stitches.
    for (mat, scale, layer) in [(Mat::WhitePaint, 1.0, 5), (Mat::Charcoal, 0.91, 6)] {
        let ball = [
            [-2.5, 0.0],
            [-1.8, 0.8],
            [-1.0, 1.25],
            [0.0, 1.4],
            [1.0, 1.25],
            [1.8, 0.8],
            [2.5, 0.0],
            [1.8, -0.8],
            [1.0, -1.25],
            [0.0, -1.4],
            [-1.0, -1.25],
            [-1.8, -0.8],
        ];
        s.lay(
            tile,
            mat,
            &plan(&ball.map(|[a, b]| [0.1 + scale * a, -93.4 + scale * b])),
            layer,
        );
    }
    s.lay(tile, Mat::WhitePaint, &rect([-1.0, -93.48, 1.2, -93.32]), 7);
    for a in [-0.7, -0.3, 0.1, 0.5, 0.9] {
        s.lay(
            tile,
            Mat::WhitePaint,
            &rect([a - 0.075, -93.8, a + 0.075, -93.0]),
            8,
        );
    }
}

pub fn draw(s: &mut Scene) {
    field_house::draw(s);
    let steel = C(0x9aa1a5);
    for [a, b] in MASTS {
        let (y, p) = (ground(a, b), at(a, b));
        drum(s, steel, p.into(), (y + 3.0, 0.33), (y + 32.0, 0.15), 10, 0.0);
        let inward = -b.signum();
        for row in 0..3 {
            let high = y - FIELD + 31.4 + row as f32 * 1.35;
            beam(s, steel, p3(a - 3.1, high, b), p3(a + 3.1, high, b), 0.12, 0.12);
            for i in 0..7 {
                let u = a - 2.9 + i as f32 * 0.967;
                beam(
                    s,
                    C(0xc9cfd2),
                    p3(u, high + 0.3, b + inward * 0.1),
                    p3(u, high + 0.12, b + inward * 0.5),
                    0.52,
                    0.52,
                );
                beam(
                    s,
                    C(0xf6f3e6),
                    p3(u, high + 0.12, b + inward * 0.5),
                    p3(u, high + 0.11, b + inward * 0.52),
                    0.46,
                    0.46,
                );
            }
        }
        beam(
            s,
            steel,
            p3(a - 1.6, y - FIELD + 31.2, b),
            p3(a - 1.6, y - FIELD + 34.4, b),
            0.1,
            0.1,
        );
        beam(
            s,
            steel,
            p3(a + 1.6, y - FIELD + 31.2, b),
            p3(a + 1.6, y - FIELD + 34.4, b),
            0.1,
            0.1,
        );
        beam(
            s,
            steel,
            p3(a, y - FIELD + 31.9, b),
            p3(a, y - FIELD + 34.4, b),
            0.2,
            0.2,
        );
    }
    for ([a, b], tall, country) in FLAGS {
        let (y, p) = (ground(a, b), at(a, b));
        drum(s, M(Mat::Trim), p.into(), (y + 3.0, 0.09), (y + tall, 0.05), 8, 0.0);
        drum(
            s,
            C(0xd7b14a),
            p.into(),
            (y + tall, 0.1),
            (y + tall + 0.18, 0.06),
            8,
            0.0,
        );
        let top = y - FIELD + tall - 0.4;
        if country {
            let (long, high) = (4.0, 2.1);
            for i in 0..13 {
                let paint = if i % 2 == 0 { C(0xb22c38) } else { C(0xf2f0ea) };
                let from = if i < 7 { a + long * 0.4 } else { a + 0.06 };
                cuboid(
                    s,
                    paint,
                    [from, a + long],
                    [top - high * (i + 1) as f32 / 13.0, top - high * i as f32 / 13.0],
                    [b - 0.012, b + 0.012],
                );
            }
            cuboid(
                s,
                C(0x2c3a66),
                [a + 0.06, a + long * 0.4],
                [top - high * 7.0 / 13.0, top],
                [b - 0.012, b + 0.012],
            );
        } else {
            cuboid(
                s,
                C(0xf5f5ef),
                [a + 0.06, a + 2.4],
                [top - 1.4, top],
                [b - 0.012, b + 0.012],
            );
            cuboid(
                s,
                C(0xf2f0ea),
                [a + 0.8, a + 1.7],
                [top - 1.05, top - 0.35],
                [b - 0.02, b + 0.02],
            );
        }
    }
    // What the gate says, and its leaves of iron.

    for (a, word) in GATES.into_iter().zip(["PANDA", "BOWL", "FIELD"]) {
        stands::words(
            s,
            C(0x2b2723),
            word,
            p3(a, LEVEL + 3.85, -87.1),
            way(ALONG),
            Vec3::Y,
            0.07,
        );
    }
    let iron = C(0x17191b);
    let leaf = |s: &mut Scene, from: [f32; 2], to: [f32; 2]| {
        let place = |t: f32, y: f32| {
            p3(
                from[0] + (to[0] - from[0]) * t,
                LEVEL + y,
                from[1] + (to[1] - from[1]) * t,
            )
        };
        for y in [0.12, 1.5, 1.8] {
            beam(s, iron, place(0.0, y), place(1.0, y), 0.05, 0.03);
        }
        for i in 0..=14 {
            let t = i as f32 / 14.0;
            let thick = if i % 14 == 0 { 0.06 } else { 0.022 };
            beam(s, iron, place(t, 0.08), place(t, 1.95), thick, thick);
        }
    };
    for a in [GATES[0], GATES[2]] {
        leaf(s, [a - 2.13, -86.85], [a - 0.04, -86.85]);
        leaf(s, [a + 0.04, -86.85], [a + 2.13, -86.85]);
    }
    leaf(s, [-2.2, -86.38], [-2.2, -84.5]);
    leaf(s, [2.4, -86.38], [2.4, -84.5]);
    // Eight fans on the machine that cools.
    for i in 0..8 {
        let p = at(87.8 + (i % 4) as f32 * 1.0, if i < 4 { 41.4 } else { 42.8 });
        drum(
            s,
            C(0x2b2f32),
            p.into(),
            (FIELD + 7.1, 0.42),
            (FIELD + 7.32, 0.42),
            12,
            0.0,
        );
    }
}

#[test]
fn removing_the_football_keeps_the_brick_border() {
    let mut scene = Scene {
        appearance: Some(Box::default()),
        fine: true,
        ..Scene::default()
    };
    paint(&mut scene, crate::map::tile_of(at(0.1, -93.4)));
    let art = scene.appearance.unwrap().artwork;
    for material in [Mat::WhitePaint, Mat::Charcoal] {
        assert!(art.iter().any(|((_, mat), batch)| {
            *mat == material && batch.faces().next().is_some()
        }));
    }
    assert!(!scene.batches.is_empty());
    assert!(scene.batches.keys().all(|(_, mat)| matches!(mat, Mat::RedPaver)));
}
