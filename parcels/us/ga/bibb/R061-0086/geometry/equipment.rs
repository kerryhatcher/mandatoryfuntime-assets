//! What stands round the church, by the county's aerial photo of 2025: air conditioners behind a brick wall, garden lamps, a mast
//! with lamps for the western car park, benches and round tables. The same places are in
//! `data/infrastructure/highland-hills-baptist-church.txt`.

use super::*;
use crate::city::world::{
    outdoors::{self, round, up},
    yard,
};

/// The wall that hides the machines, and its height, which is a guess.
const SCREEN: [Vec2; 2] = [Vec2::new(-1512.1, -2433.9), Vec2::new(-1511.1, -2430.1)];
const MACHINES: [Vec2; 2] = [Vec2::new(-1510.5, -2432.8), Vec2::new(-1510.0, -2431.1)];
const MAST: Vec2 = Vec2::new(-1569.5, -2459.5);
const LAMPS: [Vec2; 4] = [
    Vec2::new(-1510.8, -2503.3),
    Vec2::new(-1501.0, -2494.7),
    Vec2::new(-1509.9, -2472.5),
    Vec2::new(-1486.2, -2442.8),
];
/// Where the benches stand, and which way they look, which is a guess.
const BENCHES: [(Vec2, Vec2); 2] = [
    (Vec2::new(-1529.7, -2420.1), Vec2::new(0.29, 0.96)),
    (Vec2::new(-1519.4, -2406.8), Vec2::new(-0.96, 0.29)),
];
const TABLES: [Vec2; 2] = [Vec2::new(-1537.3, -2445.4), Vec2::new(-1517.9, -2449.3)];

fn chairs(table: Vec2) -> impl Iterator<Item = (Vec2, Vec2)> {
    (0..4)
        .map(move |i| Vec2::from_angle(0.4 + i as f32 * std::f32::consts::FRAC_PI_2))
        .map(move |way| (table + way * 0.85, way))
}

pub fn draw(s: &mut Scene) {
    yard::low_wall(s, &SCREEN, 0.25, [0.4, 1.5], Mat::OrangeBrick);
    for p in MACHINES {
        s.tinted(0xb9bab4, |batch| {
            batch.block(up(p, 0.5), Vec3::X, Vec3::new(0.86, 0.9, 0.86))
        });
        s.mat(Mat::Concrete)
            .block(up(p, 0.0), Vec3::X, Vec3::new(1.0, 0.12, 1.0));
        s.mat(Mat::Charcoal)
            .block(up(p, 0.96), Vec3::X, Vec3::new(0.62, 0.03, 0.62));
        for i in 0..6 {
            for turn in [Vec3::X, Vec3::Z] {
                s.mat(Mat::Charcoal)
                    .block(up(p, 0.2 + 0.12 * i as f32), turn, Vec3::new(0.88, 0.03, 0.72));
            }
        }
    }
    s.mat(Mat::Concrete)
        .block(up(MAST, 0.2), Vec3::X, Vec3::new(0.45, 0.9, 0.45));
    s.mat(Mat::Metal)
        .block(up(MAST, 4.8), Vec3::X, Vec3::new(0.13, 8.6, 0.13));
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        s.mat(Mat::Metal)
            .block(up(MAST, 9.05) + way * 0.35, way, Vec3::new(0.7, 0.07, 0.07));
        s.mat(Mat::Metal)
            .block(up(MAST, 9.08) + way * 0.85, way, Vec3::new(0.5, 0.14, 0.34));
        s.mat(Mat::LampPale)
            .block(up(MAST, 9.0) + way * 0.85, way, Vec3::new(0.36, 0.03, 0.24));
    }
    for p in LAMPS {
        outdoors::lantern(s, p);
    }
    for (p, out) in BENCHES {
        outdoors::bench(s, p, out, Mat::Pine);
    }
    for p in TABLES {
        let y = map::ground(p);
        s.mat(Mat::Metal)
            .block(up(p, 0.36), Vec3::X, Vec3::new(0.08, 0.72, 0.08));
        let top = round(p, 0.55, 12);
        s.mat(Mat::Metal).walls(&top, y + 0.71, y + 0.75);
        s.mat(Mat::Metal).sheet(&top, y + 0.75, true);
        s.mat(Mat::Metal).sheet(&top, y + 0.71, false);
        for (seat, way) in chairs(p) {
            let along = Vec3::new(way.x, 0.0, way.y);
            s.mat(Mat::Metal)
                .block(Vec3::new(seat.x, y + 0.43, seat.y), along, Vec3::new(0.42, 0.04, 0.42));
            s.mat(Mat::Metal).block(
                Vec3::new(seat.x, y + 0.66, seat.y) + along * 0.2,
                along,
                Vec3::new(0.03, 0.46, 0.42),
            );
            for (a, b) in [(-0.18, -0.18), (-0.18, 0.18), (0.18, -0.18), (0.18, 0.18)] {
                let side = Vec3::new(-way.y, 0.0, way.x);
                s.mat(Mat::Metal).block(
                    Vec3::new(seat.x, y + 0.2, seat.y) + along * a + side * b,
                    along,
                    Vec3::new(0.03, 0.44, 0.03),
                );
            }
        }
    }
}
