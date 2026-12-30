//! 873 Linden Avenue: the playing fields of Mercer University by the interstate, with their goals, stands, lights and
//! fences, the small house with the restrooms, and the wooded stream between them and Roberts Academy.
//!
//! Places are on the map. Sources are in `notes/linden-avenue.md` in the research cache.

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            kit::wound,
            outdoors::{self, rect},
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0316"],
    address: "873 Linden Avenue",
    evidence: &[
        Evidence {
            what: "Where the field, the drive, the goals, the stands and the masts are, the small house with its roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The ground, the trees and the height of the house and the masts",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The walls and doors of the small house, the form of the stands, and the heights of the fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1427.5, 1105.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(rect(HOUSE), map::ground(MIDDLE) + 5.2)],

    contents: draw,
    ground: paint,
};

const HOUSE: [f32; 4] = [-1433.0, 1099.4, -1422.0, 1110.6];
const MIDDLE: Vec2 = Vec2::new(-1427.5, 1105.0);
/// The turf, from the fence at the street to that at the interstate.
const FIELD: [[f32; 2]; 4] = [
    [-1502.0, 1001.0],
    [-1371.5, 985.0],
    [-1371.0, 1082.5],
    [-1502.0, 1084.5],
];
/// Two pitches: the corners that their lines join.
const PITCHES: [[f32; 4]; 2] = [[-1487.0, 1004.0, -1432.0, 1078.0], [-1430.0, 995.0, -1376.0, 1078.0]];
/// A goal and the way that it looks.
const GOALS: [([f32; 2], f32); 4] = [
    ([-1491.0, 1041.0], 1.0),
    ([-1373.5, 1040.0], -1.0),
    ([-1466.0, 1102.0], 1.0),
    ([-1455.0, 1105.0], 1.0),
];
/// Stands of benches: their middle and whether they run along x.
const STANDS: [([f32; 2], bool); 5] = [
    ([-1496.0, 1056.0], false),
    ([-1441.0, 1080.0], true),
    ([-1420.0, 1080.5], true),
    ([-1388.0, 984.5], true),
    ([-1371.0, 1003.0], false),
];
const MASTS: [[f32; 2]; 8] = [
    [-1456.6, 986.0],
    [-1417.0, 983.6],
    [-1370.0, 1007.6],
    [-1369.0, 1054.0],
    [-1502.5, 1019.0],
    [-1501.5, 1063.0],
    [-1454.5, 1097.5],
    [-1414.0, 1096.5],
];
const MAST: f32 = 21.0;

fn drive() -> Vec<Vec2> {
    [
        [-1451.0, 1093.8],
        [-1422.0, 1093.4],
        [-1405.0, 1090.6],
        [-1392.0, 1089.7],
        [-1369.0, 1089.6],
    ]
    .map(Vec2::from)
    .to_vec()
}

fn fences() -> [Vec<Vec2>; 2] {
    let line = |list: &[[f32; 2]]| list.iter().copied().map(Vec2::from).collect::<Vec<_>>();
    [
        line(&[
            [-1371.0, 1085.6],
            [-1370.2, 1058.0],
            [-1370.6, 983.0],
            [-1420.0, 981.4],
            [-1504.5, 999.5],
            [-1504.0, 1086.6],
        ]),
        line(&[[-1500.0, 1087.0], [-1446.0, 1087.2]]),
    ]
}

fn stand_plan(([x, z], along): ([f32; 2], bool)) -> [f32; 4] {
    let [a, b] = if along { [4.5, 1.1] } else { [1.1, 4.5] };
    [x - a, z - b, x + a, z + b]
}

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(FIELD.to_vec()), 1);
    s.lay_path(tile, Mat::Asphalt, &drive(), 6.2, 3);
    s.lay(tile, Mat::Concrete, &wound(rect([-1434.8, 1096.2, -1420.2, 1112.2])), 4);
    for [x0, z0, x1, z1] in PITCHES {
        let line = |list: &[[f32; 2]]| list.iter().copied().map(Vec2::from).collect::<Vec<_>>();
        let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        s.lay_path(
            tile,
            Mat::WhitePaint,
            &line(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]]),
            0.12,
            2,
        );
        s.lay_path(tile, Mat::WhitePaint, &line(&[[x0, zm], [x1, zm]]), 0.12, 2);
        for z in [z0, z1] {
            let deep = if z == z0 { 14.0 } else { -14.0 };
            s.lay_path(
                tile,
                Mat::WhitePaint,
                &line(&[
                    [xm - 16.0, z],
                    [xm - 16.0, z + deep],
                    [xm + 16.0, z + deep],
                    [xm + 16.0, z],
                ]),
                0.12,
                2,
            );
        }
        let ring: Vec<Vec2> = (0..=24)
            .map(|i| Vec2::new(xm, zm) + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0) * 8.0)
            .collect();
        s.lay_path(tile, Mat::WhitePaint, &ring, 0.12, 2);
    }
}

fn draw(s: &mut Scene) {
    house(s);
    for ([x, z], way) in GOALS {
        goal(s, Vec2::new(x, z), way);
    }
    for stand in STANDS {
        let r = stand_plan(stand);
        let y = map::ground(stand.0.into());
        for k in 0..4 {
            let (t, h) = (k as f32 / 4.0, y + 0.35 + 0.33 * k as f32);
            let [x, z] = if stand.1 {
                [[r[0], r[2]], [r[1] + (r[3] - r[1]) * t, r[1] + (r[3] - r[1]) * t + 0.3]]
            } else {
                [[r[0] + (r[2] - r[0]) * t, r[0] + (r[2] - r[0]) * t + 0.3], [r[1], r[3]]]
            };
            cube(s, C(0xaeb2b4), x, [h, h + 0.05], z);
        }
        for t in [0.02, 0.35, 0.65, 0.98] {
            let p = if stand.1 {
                [r[0] + (r[2] - r[0]) * t, (r[1] + r[3]) / 2.0]
            } else {
                [(r[0] + r[2]) / 2.0, r[1] + (r[3] - r[1]) * t]
            };
            let size = if stand.1 {
                Vec3::new(0.06, 1.3, 2.1)
            } else {
                Vec3::new(2.1, 1.3, 0.06)
            };
            block(
                s,
                C(0x8f9496),
                Vec3::new(p[0], y + 0.55, p[1]),
                Vec3::X,
                size - Vec3::Y * 0.3,
            );
        }
    }
    for p in MASTS {
        let y = map::ground(p.into());
        drum(s, C(0x8f9598), p, (y - 0.2, 0.2), (y + MAST, 0.1), 10, 0.0);
        let inward = (Vec2::new(-1437.0, 1035.0) - Vec2::from(p)).normalize();
        let along = Vec3::new(-inward.y, 0.0, inward.x);
        for h in [MAST - 0.4, MAST - 1.4] {
            block(
                s,
                C(0x6d7376),
                Vec3::new(p[0], y + h, p[1]),
                along,
                Vec3::new(3.0, 0.1, 0.1),
            );
            for k in 0..4 {
                let at = Vec3::new(p[0], y + h, p[1])
                    + along * (k as f32 * 0.85 - 1.27)
                    + Vec3::new(inward.x, 0.0, inward.y) * 0.22;
                block(s, C(0xc9cdcf), at, along, Vec3::new(0.55, 0.5, 0.3));
            }
        }
    }
    for line in &fences() {
        outdoors::fence(s, line, 1.8, (0.18, 0.012), Mat::Charcoal);
    }
}

/// The restrooms: brick under a dark hipped roof, with a door on either side of the front to the drive.
fn house(s: &mut Scene) {
    let [x0, z0, x1, z1] = HOUSE;
    let y = map::ground(MIDDLE);
    cube(s, C(0x8a4f3d), [x0, x1], [y - 0.8, y + 3.0], [z0, z1]);
    cube(
        s,
        C(0xd8d4c8),
        [x0 - 0.62, x1 + 0.62],
        [y + 2.86, y + 3.02],
        [z0 - 0.62, z1 + 0.62],
    );
    hip(
        s,
        C(0x3d3f42),
        [x0 - 0.7, x1 + 0.7, z0 - 0.7, z1 + 0.7],
        (y + 3.02, y + 5.2),
        [5.6, 5.6],
    );
    let front = Face::new(Vec3::new((x0 + x1) / 2.0, y, z0), -Vec3::Z);
    for u in [-3.4, 3.4] {
        slab(s, C(0xd8d4c8), front, [u - 0.62, u + 0.62], [0.0, 2.22], [-0.01, 0.03]);
        slab(s, C(0x33383c), front, [u - 0.5, u + 0.5], [0.02, 2.1], [0.03, 0.05]);
    }
    slab(s, C(0x9b9fa1), front, [-0.5, 0.5], [0.75, 1.05], [-0.01, 0.35]);
}

fn goal(s: &mut Scene, at: Vec2, way: f32) {
    let y = map::ground(at);
    let white: Ink = M(Mat::WhitePaint);
    let back = at.x - way * 1.6;
    for side in [-3.66, 3.66] {
        block(
            s,
            white,
            Vec3::new(at.x, y + 1.22, at.y + side),
            Vec3::X,
            Vec3::new(0.1, 2.44, 0.1),
        );
        block(
            s,
            white,
            Vec3::new((at.x + back) / 2.0, y + 0.06, at.y + side),
            Vec3::X,
            Vec3::new(1.6, 0.06, 0.06),
        );
    }
    block(
        s,
        white,
        Vec3::new(at.x, y + 2.44, at.y),
        Vec3::Z,
        Vec3::new(7.42, 0.1, 0.1),
    );
    block(
        s,
        white,
        Vec3::new(back, y + 0.06, at.y),
        Vec3::Z,
        Vec3::new(7.32, 0.06, 0.06),
    );
    // The net as thin cords from the bar down to the back.
    for i in 0..=24 {
        let z = at.y - 3.6 + 0.3 * i as f32;
        let (a, b) = (Vec3::new(at.x, y + 2.4, z), Vec3::new(back, y + 0.08, z));
        let along = (b - a).normalize();
        ink(s, white, |g| {
            g.tilted_block(
                (a + b) / 2.0,
                along,
                along.cross(Vec3::Z).normalize(),
                Vec3::new(a.distance(b), 0.012, 0.012),
            )
        });
    }
    for k in 1..8 {
        let t = k as f32 / 8.0;
        block(
            s,
            white,
            Vec3::new(at.x + (back - at.x) * t, y + 2.4 - 2.32 * t, at.y),
            Vec3::Z,
            Vec3::new(7.3, 0.012, 0.012),
        );
    }
}
