// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! What stands and lies round the post office: walks, the flagpole, the marker, hedges, the south lot and the yard.

use super::{FOOT, FRAME, FRONT, LOGGIA, SOUTH_DOORS, inside};
use crate::{
    civic::{Model, steps},
    *,
};

/// The walk from the columns to the street, and the one along the south side.
const WALK: [f32; 4] = [FRONT, 112.8, -990.8, 120.4];
const SOUTH_WALK: [f32; 4] = [-1050.8, 166.3, -1009.0, 169.4];
/// The areaway along the wall west of the west door, some 2.5 m deep, and the landing in front of that door.
const AREAWAY: [f32; 4] = [-1071.4, 166.3, -1056.3, 168.5];
const LANDING: [f32; 4] = [-1056.3, 166.3, -1050.8, 168.8];
const LOT: [f32; 4] = [-1070.0, 169.4, -1019.0, 188.2];
const YARD: [f32; 4] = [-1097.0, 66.0, -1070.7, 190.0];
/// The drive in from College Street, down one side and back up the other.
const DRIVE: &[[f32; 2]] = &[
    [-1019.0, 170.5],
    [-1016.5, 176.0],
    [-1012.0, 176.8],
    [-1006.0, 174.0],
    [-1001.0, 167.0],
    [-998.0, 158.0],
    [-997.0, 148.0],
    [-993.0, 139.0],
    [-991.6, 136.0],
    [-991.6, 150.0],
    [-994.0, 161.0],
    [-998.0, 170.5],
    [-1004.0, 178.0],
    [-1012.0, 181.3],
    [-1017.5, 183.0],
    [-1022.0, 188.2],
];
const MAILBOXES: [[f32; 2]; 2] = [[-916.9, 439.2], [-915.8, 439.5]];
const FLAG: [f32; 2] = [-1000.9, 142.3];

fn surfaces() -> Vec<(Mat, Vec<[f32; 2]>)> {
    vec![
        (Mat::Concrete, FRAME.rect(WALK)),
        (Mat::Concrete, FRAME.rect([-998.7, 66.0, -996.6, 160.0])),
        (Mat::Concrete, FRAME.rect(SOUTH_WALK)),
        (Mat::Concrete, FRAME.rect([-1070.0, 168.8, -1050.8, 169.4])),
        (Mat::Concrete, FRAME.rect(LOT)),
        (Mat::Concrete, FRAME.rect(YARD)),
        (Mat::Concrete, FRAME.outline(DRIVE)),
    ]
}

pub fn paved(p: Vec2) -> bool {
    surfaces().iter().any(|(_, outline)| contains(outline, p))
}

pub(super) fn build(m: &mut Model) {
    let [a, b, c, d] = AREAWAY;
    for wall in [[a, d, c + 0.25, d + 0.25], [c, b, c + 0.25, d]] {
        m.solid(Mat::Concrete, FRAME.rect(wall), FOOT, inside::FLOOR + 0.15);
        m.solid(
            Mat::Metal,
            FRAME.rect([wall[0] + 0.1, wall[1] + 0.1, wall[2] - 0.1, wall[3] - 0.1]),
            inside::FLOOR + 1.0,
            inside::FLOOR + 1.06,
        );
    }
    for i in 0..11 {
        m.show(
            Mat::Metal,
            FRAME.rect([
                a + 0.4 + i as f32 * 1.45,
                d + 0.1,
                a + 0.46 + i as f32 * 1.45,
                d + 0.16,
            ]),
            inside::FLOOR,
            inside::FLOOR + 1.0,
        );
    }
    // Landings level with the floor inside, each with a slope down to the walk.
    // The edge of the landing is low enough to step up, so it is not in the way.
    m.show(
        Mat::Concrete,
        FRAME.rect(LANDING),
        FOOT,
        inside::FLOOR - 0.02,
    );
    m.floor(
        FRAME.rect(LANDING),
        inside::FLOOR,
        0.02,
        Mat::Concrete,
        Mat::Concrete,
    );
    let edge = FRAME.at(LANDING[2], 167.5);
    let foot = edge + FRAME.u * 3.0;
    m.ramp(
        edge,
        foot,
        2.0,
        inside::FLOOR,
        map::ground(foot),
        0.2,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        FRAME.rect([-1018.4, 166.8, -1013.8, 168.6]),
        inside::FLOOR,
        0.4,
        Mat::Concrete,
        Mat::Concrete,
    );

    // Three steps up to the west door from the lot.
    let (foot, head) = (
        FRAME.at(SOUTH_DOORS[0], 169.9),
        FRAME.at(SOUTH_DOORS[0], LANDING[3]),
    );
    steps(
        m,
        foot,
        head,
        2.6,
        [map::ground(foot), inside::FLOOR],
        Mat::Concrete,
    );
    for at in MAILBOXES {
        let p = Vec2::from(at);
        let plan = Model::band(p - FRAME.v * 0.3, p + FRAME.v * 0.3, 0.6);
        m.solid(Mat::Navy, plan, map::ground(p) - 0.1, map::ground(p) + 1.15);
    }

    // The rail along the south walk, which stops short of the doors.
    let (from, to, steps) = (-1047.0, -1019.5, 12);
    {
        let at = |i: usize| FRAME.at(from + (to - from) * i as f32 / steps as f32, 167.9);
        for i in 0..steps {
            let ground = map::ground(at(i));
            m.show(
                Mat::Metal,
                Model::band(at(i), at(i) + FRAME.u * 0.06, 0.06),
                ground - 0.1,
                ground + 1.0,
            );
            m.solid(
                Mat::Metal,
                Model::band(at(i), at(i + 1), 0.05),
                ground + 0.94,
                ground + 1.0,
            );
        }
    }
}

pub(super) fn draw(s: &mut Scene) {
    for (i, v) in [80.4, 88.6, 121.4].into_iter().enumerate() {
        s.instance(format!("dock-truck-{:02}", i + 1), |s| {
            shared::transport::postal::dock(s, &FRAME, -1080.0, v)
        });
    }
    for i in 0..110 {
        let p = FRAME.at(-1046.9 + i as f32 * 0.25, 167.9);
        let ground = map::ground(p);
        s.mat(Mat::Metal).block(
            Vec3::new(p.x, ground + 0.54, p.y),
            Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
            Vec3::new(0.02, 0.8, 0.02),
        );
    }
    // The rounded tops of the mailboxes.
    for at in MAILBOXES {
        let p = Vec2::from(at);
        s.mat(Mat::Navy).block(
            Vec3::new(p.x, map::ground(p) + 1.22, p.y),
            Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
            Vec3::new(0.42, 0.14, 0.58),
        );
    }
    let at = |[u, v]: [f32; 2]| FRAME.at(u, v);
    let up = |p: Vec2, y: f32| Vec3::new(p.x, map::ground(p) + y, p.y);
    let along = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);

    let flag = at(FLAG);
    let ground = map::ground(flag);
    s.shaft(
        Mat::Concrete,
        flag,
        (ground - 0.2, ground + 0.15),
        (1.0, 1.0),
    );
    s.shaft(Mat::Steel, flag, (ground, ground + 12.0), (0.09, 0.05));
    for i in 0..7 {
        let mat = if i % 2 == 0 {
            Mat::RedCloth
        } else {
            Mat::WhitePaint
        };
        s.mat(mat).block(
            up(flag, 10.4 + i as f32 * 0.2) + along * 1.35,
            along,
            Vec3::new(2.6, 0.2, 0.02),
        );
    }
    s.mat(Mat::Navy).block(
        up(flag, 11.3) + along * 0.6,
        along,
        Vec3::new(1.1, 0.8, 0.04),
    );

    // The historical marker on its white post.
    let marker = at([-1000.4, 131.0]);
    s.mat(Mat::Trim)
        .block(up(marker, 0.9), along, Vec3::new(0.12, 1.8, 0.12));
    s.mat(Mat::Olive)
        .block(up(marker, 2.2), along, Vec3::new(1.05, 0.95, 0.06));
    s.mat(Mat::Trim)
        .block(up(marker, 2.75), along, Vec3::new(0.35, 0.3, 0.07));

    // Hedges along the foot of the front, seen from above.
    for v in [
        71.0,
        73.0,
        75.0,
        77.4,
        79.4,
        85.0,
        87.5,
        90.0,
        93.0,
        96.0,
        LOGGIA[1] + 2.0,
        143.0,
        146.0,
        155.0,
        157.5,
        160.0,
        162.5,
        165.0,
    ] {
        let wide = 0.9 + s.random() * 0.3;
        s.mat(Mat::DarkLeaf)
            .tuft(up(at([-1003.2, v]), 0.6), Vec3::new(wide, 0.9, wide));
    }
    for u in [-1011.8, -1010.3] {
        s.mat(Mat::DarkLeaf)
            .tuft(up(at([u, 168.2]), 0.6), Vec3::new(1.0, 0.9, 0.9));
    }
}

pub(super) fn paint(s: &mut Scene, tile: IVec2) {
    for (mat, outline) in surfaces() {
        s.lay(tile, mat, &outline, 1);
    }
    let line = |s: &mut Scene, a: [f32; 2], b: [f32; 2], wide: f32| {
        s.lay(
            tile,
            Mat::YellowPaint,
            &Model::band(FRAME.at(a[0], a[1]), FRAME.at(b[0], b[1]), wide),
            3,
        )
    };
    // The stalls slant one way by the building and the other by the avenue.
    for i in 0..16 {
        let u = -1066.0 + i as f32 * 2.9;
        if u < -1023.0 {
            line(s, [u, 169.8], [u + 3.2, 175.6], 0.1);
            line(s, [u, 188.0], [u + 3.2, 182.4], 0.1);
        }
    }
    line(s, [-1069.5, 169.6], [-1019.0, 169.6], 0.15);
    line(s, [-1069.5, 188.1], [-1022.0, 188.1], 0.15);
    // Yellow-painted Washington Ave curb edge, striped pedestrian driveway crossings, and
    // bright orange ADA truncated-dome tactile warning pads flanking both drives (IMG_6816-6825).
    line(s, [-1074.0, 189.4], [-1016.0, 189.4], 0.24);
    for crossing_u in [-1067.5_f32, -1026.5] {
        // Two flanking yellow longitudinal border bars + diagonal/transverse crosswalk stripes.
        line(s, [crossing_u - 4.2, 188.2], [crossing_u + 4.2, 188.2], 0.16);
        line(s, [crossing_u - 4.2, 189.6], [crossing_u + 4.2, 189.6], 0.16);
        for k in 0..8 {
            let u = crossing_u - 3.6 + k as f32 * 1.03;
            line(s, [u, 188.3], [u, 189.5], 0.28);
        }
        // Bright orange ADA tactile pads at each ramp edge.
        for side in [-4.8_f32, 4.8] {
            s.lay(
                tile,
                Mat::OrangeLeaf,
                &FRAME.rect([crossing_u + side - 0.55, 188.3, crossing_u + side + 0.55, 189.4]),
                4,
            );
        }
    }
    for v in 0..12 {
        let v = 72.0 + v as f32 * 8.2;
        line(s, [-1096.0, v], [-1083.0, v], 0.1);
    }
}
