//! Streets that the survey of the ground has lost. Under some railway and highway bridges it has the height of what crosses
//! above, right across the street, and at some ditches it has the bottom of the ditch and not the street over it.
//! Here the street runs on, from its height on one side to its height on the other.

use crate::map;
use glam::Vec2;
pub fn beside(p: Vec2) -> bool {
    let reach = |bed: &Roadbed| bed.half + map::CELL * std::f32::consts::SQRT_2;
    ROADBEDS.iter().any(|bed| {
        bed.line.windows(2).any(|pair| {
            map::distance_to_line(p, Vec2::new(pair[0][0], pair[0][1]), Vec2::new(pair[1][0], pair[1][1])) < reach(bed)
        })
    })
}

struct Roadbed {
    /// The middle of the street, with the surveyed height at each point, or between the ends of the patch in line with those.
    line: &'static [[f32; 3]],
    /// How far from the middle the ground is changed.
    half: f32,
}

/// No patch is longer than this.
const LONGEST: f32 = 60.0;

const ROADBEDS: [Roadbed; 13] = [
    // Under the railway bridges east of downtown, one street for each direction. The survey has the tracks' level, -4.1.
    Roadbed {
        line: &[[706.2, -388.0, -12.25], [731.0, -387.1, -12.4]],
        half: 6.5,
    },
    Roadbed {
        line: &[
            [703.5, -370.9, -12.2],
            [708.7, -369.0, -12.3],
            [719.6, -365.4, -12.35],
            [734.2, -360.7, -12.5],
        ],
        half: 6.0,
    },
    // Under the three railway bridges south of there: -2.2.
    Roadbed {
        line: &[[621.6, -204.1, -8.65], [651.0, -203.5, -9.35]],
        half: 4.9,
    },
    // Under a railway bridge, where its bank lies on one lane: -15.8.
    Roadbed {
        line: &[[1388.4, 361.0, -17.2], [1391.5, 374.5, -17.3]],
        half: 4.5,
    },
    // Out of town the grid is coarse, and has the mean of a street and the banks beside it. Under two highway bridges: 1.8.
    Roadbed {
        line: &[[-59.9, 4790.0, -0.75], [-99.3, 4817.4, -0.85]],
        half: 11.0,
    },
    // Under railway bridges: -15.4 and -10.1.
    Roadbed {
        line: &[
            [1991.9, 3293.8, -17.7],
            [1972.1, 3296.8, -17.4],
            [1944.3, 3299.9, -17.0],
        ],
        half: 9.0,
    },
    // No wider than the street: beyond it stands the abutment, which the track's own fine ground has.
    Roadbed {
        line: &[[2190.1, -2578.3, -11.4], [2154.4, -2573.5, -11.25]],
        half: 6.5,
    },
    // A highway's ramp under the end of a street's bridge, where the survey has the bridge's bank: 16.4.
    Roadbed {
        line: &[[-1641.1, -88.0, 9.0], [-1663.2, -121.0, 8.0]],
        half: 7.0,
    },
    // A ramp beside another's bank: up to -4.7.
    Roadbed {
        line: &[[-2023.8, -800.0, -7.1], [-2016.7, -780.0, -7.1]],
        half: 6.0,
    },
    // A ramp over a ditch: -13.5.
    Roadbed {
        line: &[[-1996.0, -1087.0, -8.25], [-1966.0, -1085.8, -8.25]],
        half: 4.0,
    },
    // A street over a ditch: 8.9.
    Roadbed {
        line: &[[-528.0, 3274.2, 12.0], [-544.0, 3285.1, 12.0]],
        half: 6.5,
    },
    // An alley over a ditch: 2.3.
    Roadbed {
        line: &[[459.6, 1864.0, 5.6], [459.7, 1881.0, 4.4]],
        half: 2.6,
    },
    // The end of a street between two walls, whose last metres the survey has on top of the wall: -0.9.
    Roadbed {
        line: &[[637.5, 1259.3, -5.9], [646.0, 1259.3, -5.6]],
        half: 4.6,
    },
];

/// The height of the ground at a point of the ground grid, where a street runs on.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let on = |bed: &Roadbed| {
        let last = bed.line.len() - 2;
        bed.line.windows(2).enumerate().find_map(|(i, pair)| {
            let [a, b] = [pair[0], pair[1]].map(|[x, z, _]| Vec2::new(x, z));
            let t = (p - a).dot(b - a) / (b - a).length_squared();
            let past = i == 0 && t < 0.0 || i == last && t > 1.0;
            let t = t.clamp(0.0, 1.0);
            (!past && p.distance(a.lerp(b, t)) < bed.half).then(|| pair[0][2] + (pair[1][2] - pair[0][2]) * t)
        })
    };
    let near = |bed: &&Roadbed| p.distance_squared(Vec2::new(bed.line[0][0], bed.line[0][1])) < LONGEST * LONGEST;
    ROADBEDS.iter().filter(near).find_map(on).unwrap_or(natural)
}
