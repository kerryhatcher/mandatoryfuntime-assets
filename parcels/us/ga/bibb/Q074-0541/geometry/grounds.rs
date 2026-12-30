//! What stands on the roofs and round the four shops: machines and vents, the parking behind with its lines, the bed beside
//! number 827, a bench, a wall in the west and a hydrant.

use super::*;
use crate::city::world::{
    outdoors::{self, shrub, up},
    yard,
};

/// Air conditioners on the low roof of 839, and on the ground behind 827, `[u, v]`.
const ROOF_COOLERS: [[f32; 2]; 7] = [
    [8.95, 10.79],
    [8.93, 9.15],
    [8.84, 7.43],
    [12.61, 10.57],
    [12.88, 8.82],
    [12.71, 7.16],
    [10.82, 4.46],
];
const COOLERS: [[f32; 2]; 2] = [[24.5, 11.6], [26.3, 11.6]];
/// Vents: which of the four it is on, and where.
const VENTS: [(usize, [f32; 2]); 12] = [
    (0, [4.44, 12.34]),
    (0, [5.69, 5.72]),
    (0, [2.8, 6.1]),
    (0, [6.26, 8.85]),
    (1, [8.51, 12.16]),
    (2, [17.94, 20.0]),
    (2, [20.18, 17.84]),
    (2, [20.17, 14.13]),
    (2, [17.49, 12.69]),
    (2, [19.68, 7.25]),
    (3, [23.39, 7.74]),
    (2, [21.88, 6.0]),
];
const BIG: [f32; 2] = [19.03, 11.09];
/// The green skip behind.
const SKIP: [f32; 2] = [24.8, 22.7];
const BENCH: [f32; 2] = [-2.8, 5.3];
const HYDRANT: [f32; 2] = [29.8, -1.0];
/// The wall west of the yard of 835, on the map.
const WALL: [Vec2; 2] = [Vec2::new(-413.6, 550.2), Vec2::new(-413.2, 558.4)];
const SHRUBS: [([f32; 2], f32); 5] = [
    ([29.5, 0.9], 0.45),
    ([30.6, 1.4], 0.5),
    ([29.5, 2.5], 0.6),
    ([30.7, 3.2], 0.5),
    ([29.4, 4.0], 0.45),
];

/// The parking behind, its lines on the map, and the bed.
const LOT: [[f32; 2]; 6] = [
    [22.8, 10.4],
    [28.95, 10.4],
    [28.95, 4.9],
    [35.6, 4.6],
    [35.4, 17.6],
    [24.4, 21.6],
];
const LINES: [[Vec2; 2]; 4] = [
    [Vec2::new(-400.0, 548.0), Vec2::new(-396.2, 545.2)],
    [Vec2::new(-398.2, 550.4), Vec2::new(-394.4, 547.6)],
    [Vec2::new(-392.4, 550.6), Vec2::new(-388.8, 554.8)],
    [Vec2::new(-389.8, 548.6), Vec2::new(-386.4, 552.6)],
];
const BED: [[f32; 2]; 4] = [[28.95, 0.2], [31.4, 0.2], [31.4, 4.7], [28.95, 4.7]];
/// Covers of water meters and the like in the pavement, on the map: where, and the size along the street and across.
const COVERS: [([f32; 2], [f32; 2]); 5] = [
    ([-394.2, 570.0], [0.8, 0.45]),
    ([-384.6, 561.6], [0.6, 0.35]),
    ([-378.5, 556.5], [0.6, 0.35]),
    ([-392.3, 568.5], [0.65, 0.5]),
    ([-376.1, 556.4], [0.5, 0.35]),
];

pub fn ground(s: &mut Scene, tile: glam::IVec2) {
    s.lay(tile, Mat::Concrete, &SITE.outline(&LOT), 1);
    s.lay(tile, Mat::Mulch, &SITE.outline(&BED), 2);
    for [a, b] in LINES {
        s.lay(tile, Mat::WhitePaint, &Model::band(a, b, 0.1), 3);
    }
    for (at, [wide, deep]) in COVERS {
        let at = Vec2::from(at);
        let half = SITE.0.u * wide / 2.0;
        s.lay(tile, Mat::Charcoal, &Model::band(at - half, at + half, deep), 4);
    }
    s.lay(
        tile,
        Mat::Charcoal,
        &outdoors::round(Vec2::new(-381.2, 556.8), 0.32, 14),
        4,
    );
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let at = |[u, v]: [f32; 2]| SITE.at(u, v);
    let out = -SITE.0.v;
    for p in ROOF_COOLERS {
        yard::cooler(s, at(p), HOUSES[1].roof + 0.02, out);
    }
    for p in COOLERS {
        yard::cooler(s, at(p), map::ground(at(p)), out);
    }
    for (i, [u, v]) in VENTS {
        let y = HOUSES[i].roof;
        let p = site.at(u, v);
        lathe(
            s,
            C(0xc9c8c2),
            [p.x, p.y],
            &[
                (y - 0.05, 0.13),
                (y + 0.4, 0.13),
                (y + 0.42, 0.24),
                (y + 0.58, 0.2),
                (y + 0.62, 0.0),
            ],
            10,
            0.0,
        );
    }
    let [u, v] = BIG;
    let y = HOUSES[2].roof;
    site.cuboid(
        s,
        C(0xb9b7ae),
        [u - 0.45, u + 0.45],
        [y - 0.05, y + 0.7],
        [v - 0.6, v + 0.6],
    );
    site.cuboid(
        s,
        C(0x3a3b3c),
        [u - 0.3, u + 0.3],
        [y + 0.7, y + 0.72],
        [v - 0.3, v + 0.3],
    );
    let along = site.turned(Vec2::Y);
    s.tinted(0x35584a, |b| {
        b.block(up(at(SKIP), 0.62), along, Vec3::new(1.95, 1.3, 1.45))
    });
    s.mat(Mat::Charcoal)
        .block(up(at(SKIP), 1.31), along, Vec3::new(2.02, 0.08, 1.52));
    outdoors::bench(s, at(BENCH), out, Mat::Pine);
    s.hydrant(map::Hydrant {
        at: at(HYDRANT).into(),
        works: true,
    });
    yard::low_wall(s, &WALL, 0.22, [0.5, 1.3], Mat::Cream);
    for (p, size) in SHRUBS {
        shrub(s, at(p), size, Mat::Olive);
    }
}
