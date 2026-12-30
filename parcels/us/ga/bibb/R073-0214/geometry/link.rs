//! The concrete work of about 1980 between the courthouse and the Grand Opera House, the bridge to the car park behind,
//! and the planting round the building.

use super::*;

/// The front of the link: its two piers stand at `FACE`, and the glass curves back between them to `GLASS_BACK`.
const FACE: f32 = -59.6;
pub const GLASS_BACK: f32 = -62.6;
pub const TOP: f32 = 23.9;
const ENDS: [f32; 2] = [-45.4, -31.6];
/// The bands of glass: foot and head.
const BANDS: [[f32; 2]; 3] = [[4.6, 7.6], [9.4, 14.2], [17.0, 20.2]];
/// The roof over the way in, and its height.
const PORCH: [f32; 4] = [-44.4, FACE, -33.4, -56.2];
const PORCH_Y: [f32; 2] = [1.6, 2.7];

const BEDS: [[f32; 4]; 3] = [
    [-0.6, -73.4, 7.2, -57.5],
    [4.0, -115.0, 8.6, -96.5],
    [-29.6, -59.6, -22.8, -56.2],
];

pub fn build(m: &mut Model) {
    // The piers each side of the glass, and the walls by the door.
    for x in [[ENDS[0], ENDS[0] + 1.1], [ENDS[1] - 1.3, ENDS[1]]] {
        m.solid(Mat::Concrete, rect([x[0], GLASS_BACK, x[1], FACE]), FOOT, TOP);
    }
    m.solid(Mat::Concrete, rect(PORCH), PORCH_Y[0], PORCH_Y[1]);
    for x in [PORCH[0], PORCH[2] - 0.5] {
        m.solid(
            Mat::Concrete,
            rect([x, PORCH[3] - 0.5, x + 0.5, PORCH[3]]),
            FOOT,
            PORCH_Y[0],
        );
    }
    m.solid(
        Mat::Glass,
        rect([ENDS[0] + 1.1, GLASS_BACK, ENDS[1] - 1.3, GLASS_BACK + 0.12]),
        FOOT,
        PORCH_Y[0],
    );
    // The closed bridge to the car park.
    m.solid(Mat::Concrete, rect([-19.0, -127.6, -16.4, -120.5]), 2.6, 5.9);
    for x in [-19.02, -16.4] {
        m.show(Mat::Glass, rect([x, -127.4, x + 0.02, -120.7]), 4.1, 5.1);
    }
    // Kerbs of the beds, and the hedges in them.
    for [x0, z0, x1, z1] in BEDS {
        let low = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|p| map::ground(p.into()));
        let foot = low.into_iter().fold(f32::MAX, f32::min);
        let head = low.into_iter().fold(f32::MIN, f32::max);
        for r in [
            [x0, z0, x1, z0 + 0.15],
            [x0, z1 - 0.15, x1, z1],
            [x1 - 0.15, z0, x1, z1],
            [x0, z0, x0 + 0.15, z1],
        ] {
            m.show(Mat::Stone, rect(r), foot - 0.3, head + 0.12);
        }
    }
    m.solid(Mat::DarkLeaf, rect([-29.2, -58.8, -23.2, -56.6]), -2.0, -0.2);
}

pub fn draw(s: &mut Scene) {
    let (a, b) = (ENDS[0] + 1.1, ENDS[1] - 1.3);
    let middle = (a + b) / 2.0;
    let half = (b - a) / 2.0;
    // How far back the glass is at each place: most in the middle.
    let depth = |x: f32| {
        let t = (x - middle) / half;
        FACE - 0.5 - 2.0 * (1.0 - t * t)
    };
    let steps = 14;
    let at = |i: usize, y: f32| {
        let x = a + (b - a) * i as f32 / steps as f32;
        Vec3::new(x, y, depth(x))
    };
    let front = Vec3::new(middle, 10.0, 400.0);
    // Concrete between the bands is flush with the piers. Its top and underside show the curve.
    let mut low = PORCH_Y[1];
    for (i, band) in BANDS.iter().map(Some).chain([None]).enumerate() {
        let high = band.map_or(TOP, |b| b[0]);
        cube(s, CONCRETE, [a, b], [low, high], [GLASS_BACK, FACE]);
        cube(s, DUSK, [a, b], [high - 0.06, high - 0.02], [FACE, FACE + 0.02]);
        let Some(&[foot, head]) = band else { break };
        for k in 0..steps {
            let glass = if s.random() < 0.3 {
                M(Mat::LitWindow)
            } else {
                C(0x20262c)
            };
            sheet3(
                s,
                glass,
                &[at(k, foot), at(k + 1, foot), at(k + 1, head), at(k, head)],
                front,
            );
            let p = at(k, 0.0);
            cube(
                s,
                C(0x15181a),
                [p.x - 0.04, p.x + 0.04],
                [foot, head],
                [p.z - 0.05, p.z + 0.08],
            );
            let rows = if i == 1 { 3 } else { 2 };
            for r in 1..rows {
                let y = foot + (head - foot) * r as f32 / rows as f32;
                let (p, q) = (at(k, y), at(k + 1, y));
                block(
                    s,
                    C(0x15181a),
                    (p + q) / 2.0 + Vec3::Z * 0.03,
                    (q - p).normalize(),
                    Vec3::new(p.distance(q), 0.06, 0.06),
                );
            }
        }
        low = head;
    }
    // Joints in the piers, as the concrete was poured.
    for y in [4.5, 9.3, 14.3, 16.9, 20.3] {
        for x in [[ENDS[0], a], [b, ENDS[1]]] {
            cube(s, DUSK, x, [y, y + 0.05], [FACE, FACE + 0.012]);
        }
    }
    s.letters(
        Mat::Charcoal,
        "BIBB COUNTY COURTHOUSE COMPLEX",
        Vec3::new((PORCH[0] + PORCH[2]) / 2.0, 2.15, PORCH[3] + 0.03),
        Vec3::X,
        Vec3::Z,
        0.052,
    );
    // The glass doors.
    let doors = Face::new(Vec3::new(middle, 0.0, GLASS_BACK + 0.12), Vec3::Z);
    let ground = map::ground(Vec2::new(middle, FACE));
    for i in 0..9 {
        let u = -half + (i as f32 + 0.5) * half * 2.0 / 9.0;
        slab(
            s,
            C(0x15181a),
            doors,
            [u - half / 9.0 - 0.04, u - half / 9.0 + 0.04],
            [ground, PORCH_Y[0]],
            [0.0, 0.08],
        );
        slab(
            s,
            M(Mat::LitWindow),
            doors,
            [u - half / 9.0 + 0.08, u + half / 9.0 - 0.08],
            [ground + 0.1, ground + 2.3],
            [0.0, 0.03],
        );
    }

    // The low west block: long windows between its floors.
    let west = Face::new(Vec3::new(-39.5, 0.0, -120.0), Vec3::NEG_Z);
    for y in [-1.2, 3.1, 7.4, 11.0] {
        slab(s, C(0x20262c), west, [-3.4, 6.8], [y, y + 1.7], [0.0, 0.03]);
        for i in 0..8 {
            let u = -3.4 + i as f32 * 1.457;
            slab(s, CONCRETE, west, [u - 0.05, u + 0.05], [y, y + 1.7], [0.0, 0.08]);
        }
    }

    // Three flagpoles by the hedge: the country's, the state's and the county's.
    for (i, x) in [-28.2, -26.3, -24.4].into_iter().enumerate() {
        let ground = map::ground(Vec2::new(x, -55.6));
        lathe(
            s,
            C(0xd8dadb),
            [x, -55.6],
            &[
                (ground, 0.07),
                (ground + 9.5, 0.035),
                (ground + 9.6, 0.09),
                (ground + 9.7, 0.02),
            ],
            8,
            0.0,
        );
        let f = Face::new(Vec3::new(x, 0.0, -55.6), Vec3::Z);
        let top = ground + 9.3;
        match i {
            0 => {
                for k in 0..7 {
                    slab(
                        s,
                        if k % 2 == 0 { M(Mat::RedCloth) } else { MARBLE },
                        f,
                        [0.05, 1.75],
                        [top - (k + 1) as f32 * 0.14, top - k as f32 * 0.14],
                        [-0.01, 0.01],
                    );
                }
                slab(s, M(Mat::Navy), f, [0.05, 0.75], [top - 0.55, top], [-0.015, 0.015]);
            }
            1 => {
                for (k, paint) in [M(Mat::RedCloth), MARBLE, M(Mat::RedCloth)].into_iter().enumerate() {
                    slab(
                        s,
                        paint,
                        f,
                        [0.05, 1.75],
                        [top - (k + 1) as f32 * 0.33, top - k as f32 * 0.33],
                        [-0.01, 0.01],
                    );
                }
                slab(s, M(Mat::Navy), f, [0.05, 0.7], [top - 0.66, top], [-0.015, 0.015]);
            }
            _ => slab(s, MARBLE, f, [0.05, 1.75], [top - 1.0, top], [-0.01, 0.01]),
        }
    }
    // The beds: mulch, grass, and rounded shrubs, red ones at the corner.
    for (i, [x0, z0, x1, z1]) in BEDS.into_iter().enumerate() {
        let [nx, nz] = [((x1 - x0) / 1.5).ceil() as usize, ((z1 - z0) / 1.5).ceil() as usize];
        for (j, k) in (0..nx).flat_map(|j| (0..nz).map(move |k| (j, k))) {
            let corner = |j: usize, k: usize| {
                let (x, z) = (
                    x0 + (x1 - x0) * j as f32 / nx as f32,
                    z0 + (z1 - z0) * k as f32 / nz as f32,
                );
                Vec3::new(x, map::ground(Vec2::new(x, z)) + 0.05, z)
            };
            let grass = i < 2 && j * 2 >= nx;
            sheet3(
                s,
                M(if grass { Mat::Lawn } else { Mat::Mulch }),
                &[corner(j, k), corner(j + 1, k), corner(j + 1, k + 1), corner(j, k + 1)],
                Vec3::new(x0, 90.0, z0),
            );
        }
    }
    let shrubs = [
        (1.0, -58.9, 0.8, Mat::DarkLeaf),
        (2.8, -59.0, 0.7, Mat::RedLeaf),
        (4.6, -59.2, 0.85, Mat::RedLeaf),
        (6.0, -60.4, 0.8, Mat::RedLeaf),
        (3.4, -61.2, 0.9, Mat::DarkLeaf),
        (5.2, -62.4, 0.8, Mat::RedLeaf),
        (0.9, -63.6, 0.75, Mat::DarkLeaf),
        (0.9, -66.2, 0.75, Mat::DarkLeaf),
        (0.9, -68.8, 0.75, Mat::DarkLeaf),
        (0.9, -71.4, 0.75, Mat::DarkLeaf),
        (5.4, -113.2, 1.5, Mat::DarkLeaf),
        (5.2, -109.0, 1.4, Mat::DarkLeaf),
        (5.0, -105.0, 1.2, Mat::Olive),
        (5.2, -101.4, 1.3, Mat::DarkLeaf),
        (5.4, -98.2, 1.1, Mat::DarkLeaf),
    ];
    for (x, z, r, mat) in shrubs {
        let y = map::ground(Vec2::new(x, z));
        for (dx, dz, k) in [
            (0.0, 0.0, 1.0),
            (0.4, 0.25, 0.75),
            (-0.35, 0.3, 0.7),
            (0.05, -0.4, 0.72),
        ] {
            s.mat(mat).tuft(
                Vec3::new(x + dx * r, y + r * 0.65, z + dz * r),
                Vec3::new(r * k, r * 0.8 * k, r * k),
            );
        }
    }
}
