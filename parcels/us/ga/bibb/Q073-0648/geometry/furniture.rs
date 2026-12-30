// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! What stands between Magnolia Street and the footbridge: the tall rough stone, the bench of rubble, two litter bins and a rack for bicycles. And the electricity meter at the
//! top of the park.

use super::*;
use crate::outdoors::post_plan;

const STONE: Vec2 = vec2(-856.35, 385.25);
/// The back of the bench from end to end, and the way that it faces.
const BENCH: [Vec2; 2] = [vec2(-853.2, 379.75), vec2(-850.45, 378.95)];
const FACING: Vec2 = vec2(0.28, 0.96);
/// Bins: one of black slats, and one of green plastic.
const BINS: [(Vec2, Mat); 2] = [
    (vec2(-860.1, 382.2), Mat::Metal),
    (vec2(-859.5, 379.7), Mat::Ivy),
];
/// The rack for bicycles, which stands along the street.
const BIKES: Vec2 = vec2(-846.4, 378.4);
const BIKES_ALONG: Vec2 = vec2(0.96, -0.28);

/// The electricity meter by College Street: a white pipe for the wires, with the meter and its switch on it.
const METER: Vec2 = vec2(-893.8, 401.5);
/// The way that the meter faces.
const METER_FACES: Vec2 = vec2(-0.34, 0.94);

pub fn build(m: &mut Model) {
    let low = map::ground(METER);
    m.solid(Mat::Trim, post_plan(METER, 0.045), low - 0.2, low + 4.6);
    let ground = map::ground(STONE);
    m.felt
        .push((post_plan(STONE, 0.34), ground - 0.2, ground + 1.8));
    m.group("stone-bench");
    let ([a, b], along) = (BENCH, (BENCH[1] - BENCH[0]).normalize());
    let low = map::ground(a.lerp(b, 0.5));
    m.solid(
        Mat::RealRubble,
        Model::band(a, b, 0.32),
        low - 0.3,
        low + 0.98,
    );
    m.solid(
        Mat::RealRubble,
        Model::band(a + FACING * 0.45, b + FACING * 0.45, 0.6),
        low - 0.3,
        low + 0.42,
    );
    for end in [a + along * 0.17, b - along * 0.17] {
        m.solid(
            Mat::RealRubble,
            Model::band(end, end + FACING * 0.85, 0.34),
            low - 0.3,
            low + 0.7,
        );
    }
    for (at, mat) in BINS {
        m.group(if mat == Mat::Ivy {
            "green-bin"
        } else {
            "slatted-bin"
        });
        let ground = map::ground(at);
        m.solid(Mat::Charcoal, post_plan(at, 0.24), ground, ground + 0.85);
        if mat == Mat::Ivy {
            m.show(mat, post_plan(at, 0.29), ground + 0.02, ground + 0.95);
        }
    }
    let ground = map::ground(BIKES);
    m.felt.push((
        outdoors::bike_rack_plan(BIKES, BIKES_ALONG),
        ground,
        ground + 0.95,
    ));
}

pub fn draw(s: &mut Scene) {
    let seed = seed(s);
    s.real(Mat::RealRock, stonework::STONES[1], Vec2::X, |batch| {
        rough::stone(batch, up(STONE, 0.75), Vec3::new(0.36, 1.12, 0.28), seed)
    });
    s.group("stone-bench");
    // Round stones along the top of the bench's back.
    for (a, b) in outdoors::pieces(&BENCH, 0.3) {
        let p = (a + b) / 2.0;
        let low = map::ground(BENCH[0].lerp(BENCH[1], 0.5));
        stonework::boulder(s, Vec3::new(p.x, low + 0.98, p.y), 0.15);
    }
    s.group("slatted-bin");
    // The slats of the black bin, which bend out at the top.
    let bin = BINS[0].0;
    for i in 0..24 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0);
        s.mat(Mat::Metal).block(
            up(bin + way * 0.3, 0.46),
            Vec3::new(way.x, 0.0, way.y),
            Vec3::new(0.012, 0.92, 0.035),
        );
        s.mat(Mat::Metal).block(
            up(bin + way * 0.34, 0.94),
            Vec3::new(way.x, 0.0, way.y),
            Vec3::new(0.09, 0.015, 0.035),
        );
    }
    s.group("bike-rack");
    outdoors::bike_rack(s, BIKES, BIKES_ALONG);
    s.group("meter");
    let (out, face) = (
        Vec3::new(METER_FACES.x, 0.0, METER_FACES.y),
        METER_FACES * 0.1,
    );
    let across = out.cross(Vec3::Y);
    s.mat(Mat::Trim)
        .block(up(METER + face, 1.62), across, Vec3::new(0.32, 0.42, 0.13));
    s.mat(Mat::Trim)
        .block(up(METER + face, 1.2), across, Vec3::new(0.26, 0.36, 0.13));
    s.mat(Mat::Charcoal).block(
        up(METER + face * 1.9, 1.64),
        across,
        Vec3::new(0.17, 0.17, 0.09),
    );
}
