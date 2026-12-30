//! The grounds: the pecan grove before the houses, the walks and the car parks, the hedges, two summer houses, the court, the lamps,
//! the gate and the sign, and two sheds. Places are on the map unless a house is named.

use super::*;
use crate::city::world::parcel::vec2;
use outdoors::{post_plan, round, shrub};

/// The part of the lot that is laid out anew.
#[rustfmt::skip]
pub const CAMPUS: [[f32; 2]; 24] = [
    [-7160.0, 3812.0], [-7164.0, 3830.0], [-7150.0, 3868.0], [-7128.0, 3905.0], [-7098.0, 3914.0], [-7070.0, 3945.0], [-7045.0, 3966.0], [-7030.0, 3985.0], [-6990.0, 4000.0], [-6905.0, 4010.0], [-6860.0, 3990.0], [-6845.0, 3940.0],
    [-6870.0, 3905.0], [-6905.0, 3905.0], [-6935.0, 3872.0], [-6955.0, 3850.0], [-6960.0, 3800.0], [-6965.0, 3760.0], [-6990.0, 3745.0], [-7050.0, 3752.0], [-7066.0, 3768.0], [-7100.0, 3786.0], [-7130.0, 3799.0], [-7146.0, 3804.0],
];

/// What each house stands on, in its places, with the greatest height of the ground there.
const GROUND: [(usize, [f32; 4], f32); 16] = [
    (0, [-13.3, 6.2, 6.0, 25.0], 19.2),
    (0, [-12.75, 2.3, 5.6, 6.3], 19.0),
    (0, [-11.6, 34.3, -8.3, 36.6], hall::LOW - 0.04),
    (0, [-25.0, 28.7, -22.5, 33.5], hall::WING - 0.15),
    (1, [-9.95, 3.2, 8.65, 14.5], 19.7),
    (1, [-3.45, 14.5, 1.95, 25.1], 19.7),
    (2, [-19.2, 2.0, 22.8, 8.0], 19.15),
    (3, [-12.4, -5.9, 10.2, 3.6], 18.35),
    (3, [-12.5, 3.6, 3.9, 13.2], 18.35),
    (4, [-18.8, 1.6, 13.9, 13.7], 16.85),
    (4, [-24.0, 4.0, 18.7, 11.2], 16.85),
    // The county's model runs evenly under Geico Cottage; the lidar has a level yard behind it.
    (2, [-19.2, 9.0, 12.0, 18.5], cottages::UNDER - 0.06),
    (2, [12.0, 14.4, 16.0, 18.0], 16.9),
    (2, [16.0, 14.4, 22.8, 17.5], 17.5),
    (5, [-16.3, -2.5, 14.8, 10.0], 19.2),
    (5, [-20.9, -0.7, 21.2, 7.8], 19.2),
];

/// The height of a point of the ground grid, which is `natural` away from here: it is kept under the floors.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.x < -7170.0 || p.x > -6840.0 || p.y < 3740.0 || p.y > 4015.0 {
        return natural;
    }
    let under = GROUND.iter().filter(|(k, [u0, v0, u1, v1], _)| {
        contains(&area(&HOUSES[*k].site, [u0 - 0.6, v0 - 0.6, u1 + 0.6, v1 + 0.6]), p)
    });
    under.fold(natural, |y, g| y.min(g.2))
}

/// The car parks that the map's roads do not cover, and the court.
const PARKING: [&[[f32; 2]]; 2] = [
    &[
        [-7068.0, 3884.7],
        [-7060.0, 3878.0],
        [-7053.6, 3875.0],
        [-7032.7, 3895.3],
        [-7019.6, 3919.0],
        [-7020.5, 3926.0],
        [-7012.0, 3929.0],
        [-7011.3, 3934.7],
        [-7022.0, 3937.0],
        [-7035.3, 3943.3],
        [-7041.3, 3940.7],
        [-7038.7, 3927.0],
        [-7039.0, 3922.0],
        [-7054.7, 3903.3],
        [-7066.0, 3891.3],
    ],
    &[
        [-6928.0, 3962.7],
        [-6900.7, 3967.3],
        [-6905.3, 3980.7],
        [-6924.7, 3973.3],
    ],
];
const COURT: [Vec2; 4] = [
    vec2(-6970.0, 3890.0),
    vec2(-6934.0, 3899.0),
    vec2(-6938.5, 3917.0),
    vec2(-6973.0, 3908.0),
];
/// Where one goes through the fence of the court.
const COURT_GATE: Vec2 = Vec2::new(-6956.0, 3912.4);

const WALKS: [(&[Vec2], f32); 6] = [
    (
        &[vec2(-7115.6, 3849.5), vec2(-7112.4, 3845.4), vec2(-7068.6, 3885.3)],
        1.9,
    ),
    (&[vec2(-7086.6, 3869.0), vec2(-7096.8, 3880.0)], 1.8),
    (&[vec2(-7045.9, 3918.0), vec2(-7041.6, 3914.0)], 2.2),
    (&[vec2(-7014.4, 3936.4), vec2(-7004.9, 3950.6)], 1.6),
    (&[vec2(-7001.6, 3930.4), vec2(-6990.4, 3925.0)], 2.4),
    (&[vec2(-6879.5, 3924.4), vec2(-6902.0, 3967.6)], 1.7),
];
/// The bed where the car park meets the drive.
const BED: Vec2 = Vec2::new(-7017.0, 3922.4);

const LAMPS: [Vec2; 5] = [
    vec2(-7019.6, 3845.2),
    vec2(-7013.7, 3895.7),
    vec2(-7093.6, 3853.7),
    vec2(-6977.0, 3916.7),
    vec2(-7038.4, 3810.8),
];
/// The lights at the court, and its hoops with the way that they look.
const COURT_LAMPS: [Vec2; 4] = [
    vec2(-6970.4, 3888.8),
    vec2(-6933.0, 3898.0),
    vec2(-6974.4, 3908.8),
    vec2(-6937.6, 3918.2),
];
const HOOPS: [(Vec2, f32); 4] = [
    (vec2(-6961.6, 3893.2), 1.0),
    (vec2(-6943.8, 3897.8), 1.0),
    (vec2(-6965.8, 3908.6), -1.0),
    (vec2(-6948.6, 3913.0), -1.0),
];
const GATE: [Vec2; 3] = [vec2(-7062.6, 3767.4), vec2(-7057.5, 3767.0), vec2(-7070.6, 3772.0)];
const SIGN: Vec2 = Vec2::new(-7056.5, 3762.0);
const FLAG: Vec2 = Vec2::new(-7055.6, 3868.4);
const MILLSTONE: Vec2 = Vec2::new(-7048.4, 3866.2);
/// Tables with benches: place and the way along.
const PICNIC: [(Vec2, f32); 4] = [
    (vec2(-7080.7, 3867.8), 0.7),
    (vec2(-7087.4, 3856.8), 2.0),
    (vec2(-7061.5, 3866.6), 0.4),
    (vec2(-7052.0, 3857.0), 1.2),
];
const STONES: [Vec2; 2] = [vec2(-6997.3, 3881.3), vec2(-7060.0, 3949.3)];

/// The summer house by the gate and the one by the court, the shed for the boiler, and the store behind.
static SUMMER: LazyLock<[Site; 4]> = LazyLock::new(|| {
    [
        Site::new(-7070.5, 3791.5, 200.0),
        Site::new(-6962.7, 3920.0, 9.0),
        Site::new(-7095.5, 3924.0, 224.7),
        Site::new(-7064.0, 3980.3, 44.1),
    ]
});
const SMALL: f32 = 3.9;
const LONG: [f32; 2] = [7.7, 4.8];
const BOILER: [f32; 2] = [4.6, 4.4];
const STORE: [f32; 2] = [9.05, 4.8];

fn floor_of(k: usize) -> f32 {
    let site = &SUMMER[k];
    let [w, d] = [[SMALL, SMALL], LONG, BOILER, STORE][k];
    let y = [[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]].map(|[u, v]| map::ground(site.at(u, v)));
    y.into_iter().fold(f32::MIN, f32::max) + 0.05
}

/// Hedges: whose, from and to along `u`, the middle in `v`, and how high.
const HEDGES: [(usize, [f32; 2], f32, f32); 9] = [
    (2, [-18.8, -7.2], 1.6, 0.85),
    (2, [-6.2, -3.9], 1.1, 0.8),
    (2, [7.8, 11.0], 1.1, 0.8),
    (2, [11.9, 22.3], 1.6, 0.85),
    (4, [-18.4, -5.8], 0.85, 0.8),
    (4, [0.3, 13.5], 0.85, 0.8),
    (5, [-15.9, 8.3], -3.25, 0.65),
    (5, [13.5, 14.6], -3.25, 0.65),
    (0, [2.0, 5.2], 1.6, 0.6),
];
/// The clipped row along the car park.
const ROW: [[Vec2; 2]; 2] = [
    [vec2(-7051.2, 3874.0), vec2(-7031.3, 3893.6)],
    [vec2(-7030.6, 3894.6), vec2(-7018.0, 3916.4)],
];

/// Shrubs that stand alone: whose, where, size and leaves.
const SHRUBS: [(usize, [f32; 2], f32, Mat); 24] = [
    (0, [6.9, 1.1], 1.2, Mat::DarkLeaf),
    (0, [-13.9, 1.6], 0.95, Mat::DarkLeaf),
    (0, [-11.6, 1.6], 0.45, Mat::FreshLeaf),
    (0, [-10.3, 1.6], 0.45, Mat::FreshLeaf),
    (1, [-8.6, 2.0], 0.8, Mat::DarkLeaf),
    (1, [-6.0, 2.0], 0.7, Mat::DarkLeaf),
    (1, [4.4, 2.0], 0.7, Mat::DarkLeaf),
    (1, [6.6, 2.0], 0.8, Mat::DarkLeaf),
    (1, [9.9, 5.0], 0.75, Mat::DarkLeaf),
    (1, [9.9, 9.5], 0.7, Mat::DarkLeaf),
    (1, [3.4, 24.0], 0.9, Mat::DarkLeaf),
    (1, [-11.3, 11.0], 0.9, Mat::DarkLeaf),
    (3, [-4.3, -8.2], 0.7, Mat::DarkLeaf),
    (3, [0.5, -8.2], 0.7, Mat::DarkLeaf),
    (3, [4.6, -7.0], 0.6, Mat::DarkLeaf),
    (3, [-13.7, 7.0], 0.7, Mat::DarkLeaf),
    (3, [-13.7, 9.6], 0.7, Mat::DarkLeaf),
    (3, [-13.7, 12.2], 0.7, Mat::DarkLeaf),
    (4, [16.3, 3.0], 0.7, Mat::DarkLeaf),
    (4, [-21.4, 3.0], 0.7, Mat::DarkLeaf),
    (4, [-14.5, 14.7], 0.7, Mat::FreshLeaf),
    (2, [24.2, 4.0], 0.6, Mat::DarkLeaf),
    (2, [-20.4, 5.2], 0.7, Mat::DarkLeaf),
    (5, [-18.6, -1.9], 0.55, Mat::DarkLeaf),
];
/// Bushes at the summer house, on the map.
const BUSHES: [(Vec2, f32); 5] = [
    (vec2(-7069.4, 3786.0), 0.9),
    (vec2(-7067.6, 3789.2), 0.8),
    (vec2(-7074.4, 3793.6), 0.9),
    (vec2(-7071.8, 3795.4), 0.8),
    (vec2(-7076.6, 3789.0), 1.1),
];

fn hedge_lines() -> Vec<(Vec2, Vec2, f32, f32)> {
    let mut all: Vec<_> = HEDGES
        .iter()
        .map(|&(k, [a, b], v, high)| (HOUSES[k].site.at(a, v), HOUSES[k].site.at(b, v), 0.85, high))
        .collect();
    all.extend(ROW.map(|[a, b]| (a, b, 0.9, 0.9)));
    all
}

fn picnic([at, along]: [Vec2; 2], long: f32, [from, to]: [f32; 2]) -> Vec<[f32; 2]> {
    let mid = at + along.perp() * (from + to) / 2.0;
    Model::band(mid - along * long, mid + along * long, to - from)
}

fn sign_way() -> Vec2 {
    vec2(0.81, -0.585)
}

/// The rails of the two summer houses, each with a way in, as `[u, v]`.
fn rails(k: usize) -> Vec<[[f32; 2]; 2]> {
    let ([w, d], gap) = if k == 0 {
        ([SMALL, SMALL], [1.35, 2.55])
    } else {
        (LONG, [3.1, 4.6])
    };
    let e = 0.1;
    vec![
        [[e, e], [gap[0], e]],
        [[gap[1], e], [w - e, e]],
        [[w - e, e], [w - e, d - e]],
        [[e, d - e], [w - e, d - e]],
        [[e, e], [e, d - e]],
    ]
}

fn posts(k: usize) -> Vec<[f32; 2]> {
    let ([w, d], gap) = if k == 0 {
        ([SMALL, SMALL], [1.35, 2.55])
    } else {
        (LONG, [3.1, 4.6])
    };
    let e = 0.1;
    let mut all = vec![[e, e], [w - e, e], [w - e, d - e], [e, d - e], [gap[0], e], [gap[1], e]];
    if k == 1 {
        all.extend([[w / 3.0, d - e], [w * 2.0 / 3.0, d - e]]);
    }
    all
}

fn court_fence() -> Vec<[Vec2; 2]> {
    let line: Vec<_> = COURT.iter().copied().chain([COURT[0]]).collect();
    outdoors::with_gates(&line, &[COURT_GATE], 0.8)
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let of = |k: usize, [w, d]: [f32; 2], up: f32| (area(&SUMMER[k], [0.0, 0.0, w, d]), floor_of(k) + up);
    vec![
        of(0, [SMALL, SMALL], 3.2),
        of(1, LONG, 3.0),
        of(2, BOILER, 3.2),
        of(3, STORE, 4.0),
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(CAMPUS.to_vec()), 1);
    // Bare earth under the trees of the grove, and where the grass has worn away.
    for t in TREES.iter().filter(|t| t[3] > 9.0) {
        s.lay(tile, Mat::Mulch, &round(vec2(t[0], t[1]), 1.1, 12), 2);
    }
    for (at, r) in [
        (vec2(-6928.0, 3910.0), 5.0),
        (vec2(-6924.0, 3921.0), 4.0),
        (vec2(-6962.0, 3957.6), 4.5),
        (vec2(-6909.0, 3984.6), 3.0),
    ] {
        s.lay(tile, Mat::Dirt, &round(at, r, 16), 2);
    }
    for (p, r) in [
        (SUMMER[0].at(SMALL / 2.0, SMALL / 2.0), 4.0),
        (MILLSTONE + vec2(1.0, 0.8), 2.4),
        (BED, 3.0),
    ] {
        s.lay(tile, Mat::Mulch, &round(p, r, 18), 3);
    }
    for part in PARKING {
        s.lay(tile, Mat::Asphalt, part, 4);
    }
    s.lay(tile, Mat::Asphalt, &wound(COURT.map(|p| p.to_array()).to_vec()), 4);
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 5);
    }
    let entrance = [HOUSES[5].site.at(10.9, -4.9), HOUSES[5].site.at(10.9, -2.55)];
    s.lay_path(tile, Mat::Concrete, &entrance, 3.6, 5);
    s.lay(
        tile,
        Mat::Concrete,
        &area(&HOUSES[2].site, [-6.0, 14.44, 10.0, 16.9]),
        5,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &area(&HOUSES[0].site, [-24.8, 33.5, -22.6, 36.2]),
        5,
    );
    s.lay(tile, Mat::Concrete, &area(&HOUSES[3].site, [6.62, -6.3, 10.5, -2.2]), 5);
    // The lines between the places for cars, and those of the court.
    let mut row = |a: Vec2, b: Vec2, count: usize, out: Vec2| {
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            s.lay(tile, Mat::WhitePaint, &Model::band(p, p + out, 0.1), 6);
        }
    };
    row(vec2(-7052.0, 3876.8), vec2(-7034.2, 3894.2), 9, vec2(-3.5, 3.4));
    row(vec2(-7031.6, 3897.6), vec2(-7021.0, 3917.2), 8, vec2(-4.3, 2.4));
    row(vec2(-7061.6, 3895.6), vec2(-7046.6, 3912.0), 8, vec2(3.5, -3.3));
    row(vec2(-6922.6, 3973.8), vec2(-6909.4, 3978.8), 5, vec2(1.7, -4.4));
    let [a, b, c, d] = COURT.map(|p| p.lerp(vec2(-6953.9, 3903.5), 0.05));
    for (p, q) in [(a, b), (b, c), (c, d), (d, a), (a.lerp(b, 0.5), d.lerp(c, 0.5))] {
        s.lay(tile, Mat::WhitePaint, &Model::band(p, q, 0.07), 6);
    }
}

pub fn build(m: &mut Model) {
    for k in 0..2 {
        let [w, d] = if k == 0 { [SMALL, SMALL] } else { LONG };
        m.floor(
            area(&SUMMER[k], [0.0, 0.0, w, d]),
            floor_of(k),
            0.4,
            if k == 0 { Mat::PaintGrey } else { Mat::Concrete },
            Mat::Concrete,
        );
        m.light(SUMMER[k].at(w / 2.0, d / 2.0), floor_of(k) + 2.2, 7_000.0, 6.0);
    }
    for p in LAMPS {
        m.light(p, map::ground(p) + 3.9, 45_000.0, 14.0);
    }
    for p in COURT_LAMPS {
        m.light(
            p.lerp(vec2(-6953.9, 3903.5), 0.05),
            map::ground(p) + 6.4,
            60_000.0,
            17.0,
        );
    }
    let out = -sign_way().perp();
    let y = map::ground(SIGN);
    for (text, up, pixel) in [("Georgia", 1.25, 0.022), ("Industrial Home", 0.95, 0.022)] {
        for side in [1.0, -1.0] {
            m.sign(text, Mat::Charcoal, SIGN + out * side * 0.19, y + up, out * side, pixel);
        }
    }
    m.light(SIGN + out * 1.6, y + 1.0, 9_000.0, 5.0);
}

fn mass_of(s: &mut Scene, paint: Ink, plan: &[[f32; 2]], [low, high]: [f32; 2]) {
    ink(s, paint, |b| mass(b, &wound(plan.to_vec()), low, high));
}

pub fn draw(s: &mut Scene) {
    for (k, [u, v], size, leaf) in SHRUBS {
        shrub(s, HOUSES[k].site.at(u, v), size, leaf);
    }
    for (p, size) in BUSHES {
        shrub(s, p, size, Mat::DarkLeaf);
    }
    for (i, d) in [vec2(-1.2, 0.0), vec2(0.6, -0.8), vec2(0.2, 1.3), vec2(1.4, 0.5)]
        .into_iter()
        .enumerate()
    {
        shrub(s, BED + d, 0.4 + 0.05 * i as f32, Mat::FreshLeaf);
    }
    for (a, b, wide, high) in hedge_lines() {
        let count = (a.distance(b) / 0.8).ceil() as usize;
        for i in 0..count {
            let (p, q) = (
                a.lerp(b, i as f32 / count as f32),
                a.lerp(b, (i + 1) as f32 / count as f32),
            );
            let y = map::ground((p + q) / 2.0);
            let more = 0.05 * (i % 3) as f32;
            mass_of(
                s,
                M(Mat::DarkLeaf),
                &Model::band(p, q, wide - 0.1 + more),
                [y - 0.3, y + high - 0.06 + more],
            );
        }
    }
    for p in LAMPS {
        let y = map::ground(p);
        drum(s, BLACK, p.to_array(), (y - 0.2, 0.13), (y + 0.4, 0.08), 10, 0.0);
        drum(s, BLACK, p.to_array(), (y + 0.4, 0.055), (y + 3.7, 0.045), 10, 0.0);
        drum(
            s,
            M(Mat::LampWarm),
            p.to_array(),
            (y + 3.7, 0.11),
            (y + 4.05, 0.18),
            6,
            0.0,
        );
        drum(s, BLACK, p.to_array(), (y + 4.05, 0.22), (y + 4.3, 0.04), 6, 0.0);
    }
    court(s);
    gate(s);
    summer_houses(s);
    sheds(s);
    // The flagpole, and the millstone that leans on the great cedar.
    let y = map::ground(FLAG);
    drum(
        s,
        C(0xc9cccb),
        FLAG.to_array(),
        (y - 0.2, 0.05),
        (y + 9.0, 0.03),
        10,
        0.0,
    );
    lathe(
        s,
        C(0xb09a4a),
        FLAG.to_array(),
        &[(y + 9.0, 0.03), (y + 9.08, 0.08), (y + 9.16, 0.01)],
        10,
        0.0,
    );
    let y = map::ground(MILLSTONE);
    let f = Face::new(Vec3::new(MILLSTONE.x, y, MILLSTONE.y), Vec3::new(-0.8, 0.0, -0.6));
    ring(s, C(0x9f9a8c), f, [0.0, 0.52], 0.1, 0.55, [-0.12, 0.12]);
    // Tables with benches.
    let wood = C(0xa9713a);
    for (at, a) in PICNIC {
        let (y, along) = (map::ground(at), Vec2::from_angle(a));
        mass_of(s, wood, &picnic([at, along], 0.9, [-0.38, 0.38]), [y + 0.7, y + 0.75]);
        for side in [[-0.78, -0.5], [0.5, 0.78]] {
            mass_of(s, wood, &picnic([at, along], 0.9, side), [y + 0.41, y + 0.45]);
        }
        for end in [-0.6, 0.6] {
            let c = at + along * end;
            let q = |out: f32, up: f32| {
                let p = c + along.perp() * out;
                Vec3::new(p.x, y + up, p.y)
            };
            beam(s, wood, q(-0.68, 0.36), q(0.68, 0.36), [0.05, 0.09]);
            for side in [-1.0, 1.0] {
                beam(s, wood, q(0.62 * side, -0.1), q(0.25 * side, 0.7), [0.05, 0.09]);
            }
        }
    }
    for p in STONES {
        for i in 0..7 {
            let q = p + Vec2::from_angle(i as f32 * 0.9) * if i == 0 { 0.0 } else { 0.8 };
            outdoors::boulder(s, q, map::ground(q), 0.3 + 0.04 * (i % 3) as f32);
        }
    }
}

/// The court with its wire fence, its hoops and its lights.
fn court(s: &mut Scene) {
    for line in court_fence() {
        outdoors::fence(s, &line, 2.4, (0.16, 0.012), Mat::Steel);
    }
    for p in COURT_LAMPS {
        let y = map::ground(p);
        drum(s, C(0x8f9391), p.to_array(), (y - 0.3, 0.08), (y + 6.6, 0.06), 8, 0.0);
        let to = (vec2(-6953.9, 3903.5) - p).normalize() * 0.7 + p;
        beam(
            s,
            C(0x8f9391),
            Vec3::new(p.x, y + 6.5, p.y),
            Vec3::new(to.x, y + 6.55, to.y),
            [0.06, 0.06],
        );
        mass_of(s, M(Mat::LampWarm), &post_plan(to, 0.16), [y + 6.42, y + 6.52]);
    }
    let along = (COURT[1] - COURT[0]).normalize();
    for (p, side) in HOOPS {
        let y = map::ground(p);
        let out = along.perp() * side;
        let q = |a: f32, up: f32| {
            let r = p + out * a;
            Vec3::new(r.x, y + up, r.y)
        };
        drum(s, C(0x8f9391), p.to_array(), (y - 0.3, 0.07), (y + 2.9, 0.07), 8, 0.0);
        beam(s, C(0x8f9391), q(0.0, 2.85), q(0.8, 3.2), [0.08, 0.08]);
        let f = Face::new(q(0.8, 0.0), Vec3::new(out.x, 0.0, out.y));
        slab(s, WHITE, f, [-0.7, 0.7], [2.9, 3.85], [0.0, 0.04]);
        for (u, v) in [
            ([-0.3, 0.3], [3.05, 3.09]),
            ([-0.3, 0.3], [3.46, 3.5]),
            ([-0.3, -0.26], [3.09, 3.46]),
            ([0.26, 0.3], [3.09, 3.46]),
        ] {
            slab(s, C(0xa33227), f, u, v, [0.04, 0.05]);
        }
        let c = q(1.14, 3.05);
        for i in 0..12 {
            let t = |i: usize| {
                let a = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6) * 0.23;
                c + Vec3::new(a.x, 0.0, a.y)
            };
            beam(s, C(0xc4502a), t(i), t(i + 1), [0.025, 0.025]);
        }
    }
}

/// The brick posts of the gate with their caps, and the sign.
fn gate(s: &mut Scene) {
    for p in GATE {
        let y = map::ground(p);
        mass_of(s, BRICK, &post_plan(p, 0.33), [y - 0.4, y + 1.7]);
        mass_of(s, STONE, &post_plan(p, 0.4), [y + 1.7, y + 1.8]);
        drum(s, WHITE, p.to_array(), (y + 1.8, 0.1), (y + 1.95, 0.16), 10, 0.0);
        drum(
            s,
            M(Mat::LitGlass),
            p.to_array(),
            (y + 1.95, 0.16),
            (y + 2.2, 0.1),
            10,
            0.0,
        );
    }
    let y = map::ground(SIGN);
    let along = sign_way();
    mass_of(
        s,
        BRICK,
        &Model::band(SIGN - along * 1.5, SIGN + along * 1.5, 0.42),
        [y - 0.4, y + 0.6],
    );
    mass_of(
        s,
        C(0xe3ddca),
        &Model::band(SIGN - along * 1.3, SIGN + along * 1.3, 0.34),
        [y + 0.6, y + 1.55],
    );
    mass_of(
        s,
        BRICK,
        &Model::band(SIGN - along * 1.5, SIGN + along * 1.5, 0.42),
        [y + 1.55, y + 1.72],
    );
    for end in [-1.4, 1.4] {
        mass_of(
            s,
            BRICK,
            &Model::band(SIGN + along * (end - 0.1), SIGN + along * (end + 0.1), 0.42),
            [y + 0.6, y + 1.55],
        );
    }
}

fn summer_houses(s: &mut Scene) {
    for k in 0..2 {
        let (p, y) = (&SUMMER[k], floor_of(k));
        for [a, b] in rails(k) {
            rail(s, p, WHITE, [[a[0], y, a[1]], [b[0], y, b[1]]], 0.85, 0.15);
        }
        for [u, v] in posts(k) {
            cube_on(
                s,
                p,
                WHITE,
                [u - 0.06, v - 0.06, u + 0.06, v + 0.06],
                [y - 0.5, y + 2.35],
            );
        }
        let [w, d] = if k == 0 { [SMALL, SMALL] } else { LONG };
        for r in [
            [0.03, 0.03, w - 0.03, 0.17],
            [0.03, d - 0.17, w - 0.03, d - 0.03],
            [0.03, 0.17, 0.17, d - 0.17],
            [w - 0.17, 0.17, w - 0.03, d - 0.17],
        ] {
            cube_on(s, p, WHITE, r, [y + 2.2, y + 2.4]);
        }
        let shingle = C(0x655d55);
        if k == 0 {
            let m = w / 2.0;
            p.hip(
                s,
                shingle,
                [-0.55, -0.55, w + 0.55, d + 0.55],
                [m - 0.02, m - 0.02, m + 0.02, m + 0.02],
                [y + 2.42, y + 4.5],
            );
            p.level(
                s,
                WHITE,
                &[[-0.5, -0.5], [w + 0.5, -0.5], [w + 0.5, d + 0.5], [-0.5, d + 0.5]],
                y + 2.405,
                false,
            );
        } else {
            p.gable(
                s,
                [shingle, WHITE, WHITE],
                [0.1, 0.05, w - 0.1, d - 0.05],
                false,
                [y + 2.4, y + 3.9],
                0.4,
            );
        }
    }
}

/// The brick shed for the boiler of about 1924, and the store with its metal walls. Both are shut.
fn sheds(s: &mut Scene) {
    let (p, y) = (&SUMMER[2], floor_of(2));
    let [w, d] = BOILER;
    cube_on(s, p, BROWN, [0.0, 0.0, w, d], [y - 1.4, y + 2.6]);
    p.gable(
        s,
        [C(0x4f4a44), WOOD, BROWN],
        [0.0, 0.0, w, d],
        false,
        [y + 2.6, y + 3.7],
        0.3,
    );
    let f = p.facing(0.0);
    slab(s, WOOD, f, [1.8, 2.8], [y, y + 2.05], [0.0, 0.05]);
    for f in [
        p.left(0.0).moved(-d / 2.0, 0.0, 0.0),
        p.right(w).moved(d / 2.0, 0.0, 0.0),
    ] {
        slab(s, WHITE, f, [-0.5, 0.5], [y + 0.95, y + 1.95], [0.0, 0.03]);
        slab(s, C(0x2a3034), f, [-0.42, 0.42], [y + 1.03, y + 1.87], [0.03, 0.04]);
    }
    let (p, y) = (&SUMMER[3], floor_of(3));
    let [w, d] = STORE;
    cube_on(s, p, C(0xc5c6bf), [0.0, 0.0, w, d], [y - 1.0, y + 3.3]);
    p.gable(
        s,
        [C(0x9ea3a3), C(0x9ea3a3), C(0xc5c6bf)],
        [0.0, 0.0, w, d],
        false,
        [y + 3.3, y + 4.4],
        0.2,
    );
    let f = p.facing(0.0);
    for i in 0..30 {
        let u = 0.1 + 0.3 * i as f32;
        slab(s, C(0xb4b6af), f, [u, u + 0.05], [y - 0.3, y + 3.3], [0.0, 0.02]);
    }
    slab(s, WHITE, f, [1.2, 4.0], [y, y + 2.6], [0.0, 0.04]);
    for i in 1..6 {
        slab(
            s,
            GREY,
            f,
            [1.2, 4.0],
            [y + 0.43 * i as f32, y + 0.43 * i as f32 + 0.03],
            [0.04, 0.046],
        );
    }
    slab(s, WHITE, f, [6.0, 6.95], [y, y + 2.05], [0.0, 0.04]);
}

/// The pecans, cedars and magnolias, from the aerial photo and the lidar: on the map, with the radius of the crown and the height.
#[rustfmt::skip]
pub const TREES: [[f32; 4]; 62] = [
    [-7090.4, 3785.7, 3.0, 10.8], [-7102.7, 3795.7, 6.0, 21.4], [-7080.9, 3795.3, 6.3, 22.6], [-7058.7, 3797.3, 2.7, 9.6], [-7118.0, 3805.1, 6.2, 22.0], [-7094.0, 3805.3, 6.1, 21.9], [-7070.3, 3806.0, 7.5, 24.3],
    [-7127.6, 3814.5, 7.0, 22.1], [-7105.7, 3816.0, 4.7, 16.7], [-7081.6, 3816.7, 4.0, 13.6], [-7059.1, 3817.3, 6.0, 19.0], [-7115.3, 3825.6, 4.3, 15.2], [-7093.7, 3826.7, 4.7, 16.8], [-7070.7, 3826.9, 3.8, 13.5],
    [-7044.3, 3825.3, 3.0, 10.6], [-7104.4, 3836.0, 7.5, 19.6], [-7083.3, 3837.3, 5.3, 19.1], [-7101.7, 3848.3, 4.1, 14.6], [-7071.7, 3848.4, 4.1, 14.8], [-7048.4, 3847.1, 1.7, 6.0], [-7036.0, 3838.7, 4.1, 14.6],
    [-7028.7, 3854.0, 5.0, 13.8], [-7082.7, 3856.3, 2.0, 6.3], [-7065.3, 3858.0, 7.5, 18.8], [-7049.3, 3778.7, 7.5, 23.8], [-7035.7, 3807.6, 7.0, 18.5], [-7070.7, 3778.0, 7.5, 20.2], [-6987.3, 3769.3, 7.5, 23.2],
    [-6998.9, 3777.3, 7.5, 24.4], [-6980.9, 3781.3, 7.0, 21.6], [-6974.7, 3794.0, 6.7, 23.9], [-6985.3, 3804.4, 7.5, 24.7], [-6997.3, 3815.1, 7.5, 19.7], [-6978.4, 3817.6, 6.9, 24.7], [-6972.0, 3830.7, 4.1, 14.7],
    [-7001.3, 3838.3, 5.9, 20.9], [-6988.0, 3866.0, 7.5, 21.2], [-7022.7, 3871.3, 3.2, 11.5], [-7046.7, 3868.0, 6.0, 18.3], [-7149.3, 3834.9, 7.0, 13.4], [-7140.0, 3810.7, 4.0, 5.8], [-7103.6, 3864.0, 3.0, 6.9],
    [-7084.0, 3885.3, 4.0, 8.7], [-7025.6, 3903.6, 6.0, 12.4], [-7142.7, 3894.0, 7.5, 17.6], [-6983.3, 3928.7, 5.0, 11.8], [-6967.3, 3953.3, 7.5, 17.2], [-6977.3, 3974.0, 7.5, 16.8], [-7007.3, 3974.7, 7.5, 18.8],
    [-6898.7, 3920.0, 4.0, 12.0], [-6897.6, 3936.7, 7.5, 13.8], [-6855.7, 3924.9, 7.0, 12.4], [-6874.7, 3974.9, 7.5, 15.6], [-6868.7, 3960.7, 6.0, 17.5], [-6913.3, 3956.7, 4.3, 15.4], [-6930.9, 3969.1, 5.0, 10.4],
    [-6949.3, 3984.7, 7.5, 15.5], [-6958.0, 3992.7, 7.5, 16.7], [-6966.3, 4010.0, 7.0, 17.5], [-6951.3, 4010.0, 7.0, 15.2], [-6924.0, 4009.3, 2.3, 8.3], [-6914.7, 4021.3, 7.5, 9.7],
];
