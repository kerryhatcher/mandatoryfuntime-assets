//! 1062 Forsyth Street. The campus already contains both buildings and the deck.
//! Sources and measurement axes in notes/forsyth-1062.md in the research cache.
use super::*;
const SIGNS: [[f32; 2]; 2] = [[-616.3, 728.6], [-596.7, 720.6]];
const CABINETS: [[f32; 2]; 4] = [[-546.6, 751.3], [-544.0, 750.8], [-514.4, 796.5], [-511.0, 781.6]];
const DRIVE: [[f32; 2]; 4] = [[-615.0, 728.6], [-598.4, 722.0], [-593.0, 754.3], [-611.0, 759.1]];
const TREES: [[f32; 2]; 3] = [[-604.3, 743.3], [-603.5, 746.5], [-602.7, 749.7]];

pub fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &DRIVE, 2);
    let island = |r: f32| {
        (0..24)
            .map(|k| {
                let (a, b) = (k as f32 * std::f32::consts::TAU / 24.0).sin_cos();
                [-603.5 + r * (2.1 * b + 1.3 * a), 746.5 + r * (5.5 * a - 0.5 * b)]
            })
            .collect::<Vec<_>>()
    };
    s.lay(tile, Mat::Concrete, &island(1.0), 3);
    s.lay(tile, Mat::Mulch, &island(0.91), 4);
}

pub fn draw(s: &mut Scene) {
    for [x, z] in SIGNS {
        let y = map::ground(vec2(x, z));
        cube(
            s,
            M(Mat::RedBrick),
            [x - 1.2, x + 1.2],
            [y - 0.45, y + 1.28],
            [z - 0.27, z + 0.27],
        );
        cube(
            s,
            M(Mat::Cream),
            [x - 1.06, x + 1.06],
            [y + 0.37, y + 1.17],
            [z - 0.31, z - 0.26],
        );
    }
    for [x, z] in CABINETS {
        let y = map::ground(vec2(x, z));
        cube(
            s,
            M(Mat::Concrete),
            [x - 0.83, x + 0.83],
            [y - 0.36, y + 0.13],
            [z - 0.69, z + 0.69],
        );
        cube(
            s,
            C(0x4d6554),
            [x - 0.76, x + 0.76],
            [y + 0.13, y + 1.41],
            [z - 0.62, z + 0.62],
        );
        cube(
            s,
            C(0x374f42),
            [x - 0.79, x + 0.79],
            [y + 1.41, y + 1.49],
            [z - 0.65, z + 0.65],
        );
    }
    for p in TREES {
        outdoors::young_tree(s, p.into(), 3.6, Mat::DarkLeaf);
    }
    for (x, z, y, r) in [
        (-571.4, 742.0, 40.7, 1.5),
        (-570.3, 746.2, 40.7, 1.5),
        (-637.4, 771.8, 41.5, 1.09),
        (-635.0, 771.0, 41.5, 1.09),
        (-632.6, 770.2, 41.5, 1.09),
    ] {
        lathe(
            s,
            M(Mat::Steel),
            [x, z],
            &[(y - 0.1, r), (y + 2.6, r), (y + 2.6, r - 0.16), (y + 2.21, r - 0.22)],
            16,
            0.0,
        );
        drum(
            s,
            M(Mat::Charcoal),
            [x, z],
            (y + 2.19, r - 0.22),
            (y + 2.22, r - 0.22),
            16,
            0.0,
        );
        for k in 0..3 {
            let (a, b) = (k as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
            block(
                s,
                M(Mat::Metal),
                vec3(x, y + 2.32, z),
                vec3(a, 0.0, b),
                vec3(r - 0.28, 0.04, 0.09),
            );
        }
    }
    deck(s);
}

fn deck(s: &mut Scene) {
    let along = vec3(0.949, 0.0, -0.316).normalize();
    let across = vec3(-along.z, 0.0, along.x);
    let origin = vec3(-647.0, 35.995, 801.2);
    for (v, start, n) in [(3.0, 4.0, 11), (15.0, 10.6, 10), (21.0, 10.6, 10), (33.5, 4.0, 14)] {
        for k in 0..n {
            let point = origin + along * (start + 2.8 * k as f32) + across * v;
            block(s, M(Mat::YellowPaint), point, along, vec3(0.05, 0.012, 2.42));
        }
    }
    for [x, z] in [[-595.0, 798.6], [-585.7, 801.4]] {
        block(s, M(Mat::BlueCloth), vec3(x, 36.0, z), along, vec3(0.55, 0.01, 0.55));
    }
    for [x, z] in [[-601.4, 798.2], [-585.0, 788.8]] {
        drum(s, M(Mat::Metal), [x, z], (35.96, 0.095), (42.1, 0.061), 8, 0.0);
        block(s, M(Mat::Steel), vec3(x, 42.1, z), along, vec3(0.67, 0.1, 0.22));
    }
    for [x, z, y] in [[-618.0, 794.0, 39.95], [-523.0, 785.0, 40.2], [-630.0, 835.0, 39.95]] {
        if y < 40.0 {
            block(s, M(Mat::RedBrick), vec3(x, 37.95, z), along, vec3(2.44, 2.0, 2.44));
        }
        drum(s, C(0xa94c38), [x, z], (y, 3.7), (y + 1.62, 0.02), 4, 0.464);
    }
}

#[test]
fn the_island_leaves_a_route_to_each_canopy() {
    use crate::city::world::walking::reach_indoors;
    let route = reach_indoors(vec2(-606.0, 727.0), vec2(-604.0, 740.0), 20.0);
    for p in [vec2(-607.0, 742.0), vec2(-600.0, 745.0)] {
        assert!(route.stood(p, map::ground(p)), "blocked at {p}");
    }
}
