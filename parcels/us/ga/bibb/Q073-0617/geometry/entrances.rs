//! The three ways in for emergencies on Pine Street: the drive under the corner by New Street, the children's canopy, and the ambulances' lane
//! between them. All seen in Google's Street View on 28 December 2026, with places from the county aerial photo of early 2025 and heights from
//! the lidar survey of 2019.

use std::sync::LazyLock;

use super::*;
use crate::city::world::{
    kit::{self, Model},
    park::*,
};

const TEAL: Ink = C(0x2f8a94);
const RED: Ink = C(0xa8283a);
const WHITE: Ink = C(0xe4e4e0);
const DARK: Ink = C(0x2a2d31);
/// The columns under the corner and along the front of the Surgery Center.
const COLUMNS: [[f32; 2]; 13] = [
    [-340.0, 698.2],
    [-330.6, 698.2],
    [-320.6, 698.2],
    [-330.6, 705.0],
    [-320.6, 710.5],
    [-333.8, 693.0],
    [-398.0, 696.4],
    [-390.0, 696.4],
    [-382.0, 696.4],
    [-374.0, 696.4],
    [-366.0, 696.4],
    [-446.6, 689.4],
    [-437.0, 696.4],
];
/// The canopy of the children's emergency room.
const CHILD: [[f32; 2]; 5] = [
    [-449.4, 690.6],
    [-445.2, 687.0],
    [-434.6, 697.3],
    [-434.6, 701.8],
    [-440.5, 701.8],
];

pub static PARK: Park = Park {
    name: "the emergency entrances of Pine Street",
    areas: &[
        Area(
            Mat::Concrete,
            2,
            &[[-341.0, 690.6], [-319.0, 690.6], [-319.0, 712.4], [-341.0, 712.4]],
        ),
        Area(
            Mat::RedPaver,
            3,
            &[[-343.0, 687.6], [-319.0, 687.6], [-319.0, 690.2], [-343.0, 690.2]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[[-339.5, 691.0], [-328.0, 691.0], [-328.0, 693.0], [-339.5, 693.0]],
        ),
        Area(
            Mat::Concrete,
            2,
            &[
                [-457.5, 687.0],
                [-450.0, 686.2],
                [-438.0, 685.6],
                [-431.5, 688.6],
                [-434.6, 695.0],
                [-434.6, 702.0],
                [-462.0, 702.0],
                [-462.0, 697.0],
            ],
        ),
        Area(
            Mat::Lawn,
            3,
            &[[-455.6, 687.4], [-450.4, 686.8], [-446.2, 691.4], [-451.2, 691.6]],
        ),
        Area(
            Mat::Asphalt,
            2,
            &[[-412.0, 688.0], [-405.2, 688.0], [-405.2, 723.8], [-412.0, 723.8]],
        ),
        Area(
            Mat::Concrete,
            2,
            &[[-419.4, 688.0], [-413.6, 688.0], [-413.6, 748.0], [-419.4, 748.0]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[[-404.4, 689.4], [-397.4, 689.4], [-397.4, 692.4], [-404.4, 692.4]],
        ),
        Area(
            Mat::Concrete,
            2,
            &[[-404.4, 692.6], [-341.2, 692.6], [-341.2, 697.2], [-404.4, 697.2]],
        ),
    ],
    lows: &[
        Low(0.3, 0.95, Mat::Concrete, &[[-412.7, 692.6], [-412.7, 723.6]]),
        Low(0.3, 2.9, Mat::Buff, &[[-449.8, 686.4], [-446.6, 690.4]]),
        Low(0.3, 0.9, Mat::Concrete, &[[-434.2, 691.4], [-438.4, 687.6]]),
    ],
    set: &[
        Fix(Set::Post(0.1, 3.7, C(0xe4e4e0)), [-412.9, 691.9, 0.0]),
        Fix(Set::Post(0.1, 3.7, C(0xe4e4e0)), [-405.3, 691.9, 0.0]),
        Fix(Set::Post(0.08, 1.1, C(0xd8b03a)), [-334.4, 703.9, 0.0]),
        Fix(Set::Post(0.08, 1.1, C(0xd8b03a)), [-326.4, 703.9, 0.0]),
        Fix(Set::Post(0.09, 1.0, C(0x3f8fae)), [-453.4, 695.0, 0.0]),
        Fix(Set::Post(0.09, 1.0, C(0x3f8fae)), [-456.6, 695.0, 0.0]),
    ],
    walk: ([-425.0, 684.0], [-385.0, 690.0], 75.0),
    ..Park::EMPTY
};

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = PARK.model();
    // The steps up to the glass doors under the corner.
    outdoors::steps(
        &mut m,
        vec2(-331.0, 705.6),
        vec2(-331.0, 708.0),
        7.0,
        [15.5, 16.4],
        Mat::Concrete,
    );
    m.floor(
        rect([-340.8, 707.9, -321.4, 712.45]),
        16.4,
        1.2,
        Mat::Concrete,
        Mat::Concrete,
    );
    m
});

pub fn draw(s: &mut Scene) {
    PARK.draw(s, &MODEL, &[]);
    for [x, z] in COLUMNS {
        let high = if x < -430.0 {
            23.8
        } else if x < -341.0 {
            21.0
        } else {
            18.9
        };
        lathe(
            s,
            WHITE,
            [x, z],
            &[(map::ground(vec2(x, z)) - 0.3, 0.4), (high, 0.4)],
            14,
            0.0,
        );
    }
    // The front of the Surgery Center: glass behind the columns, a pale band, and more glass.
    let f = Face::new(Vec3::new(-373.0, 0.0, 697.2), Vec3::NEG_Z);
    for [low, high] in [[16.6, 20.6], [21.8, 23.7]] {
        panel(s, DARK, f, [-31.8, 31.8], [low, high], 0.03);
        for i in 0..=21 {
            let u = -31.8 + 63.6 * i as f32 / 21.0;
            slab(s, M(Mat::Steel), f, [u - 0.04, u + 0.04], [low, high], [0.03, 0.09]);
        }
        slab(
            s,
            M(Mat::Steel),
            f,
            [-31.8, 31.8],
            [(low + high) / 2.0 - 0.04, (low + high) / 2.0 + 0.04],
            [0.03, 0.08],
        );
    }
    // Its red roof over the walk, held from above by red rods, and the two red door frames.
    for (a, b, y) in [(-404.0, -361.4, 20.75), (-361.0, -346.0, 19.6)] {
        let f = Face::new(Vec3::new((a + b) / 2.0, 0.0, 697.2), Vec3::NEG_Z);
        let half = (b - a) / 2.0;
        slab(s, RED, f, [-half, half], [y, y + 0.35], [0.1, 4.4]);
        let bays = (half / 4.3).round() as usize;
        for i in 0..bays {
            let u = -half + half * (2 * i + 1) as f32 / bays as f32;
            for side in [-1.0, 1.0] {
                fronts::strut(
                    s,
                    RED,
                    f.p(u, y + 2.3, 0.15),
                    f.p(u + side * half / bays as f32 * 0.96, y + 0.35, 4.2),
                    0.16,
                );
            }
        }
    }
    for x in [-391.0, -357.0f32] {
        let y = map::ground(vec2(x, 696.6)) - 0.05;
        let f = Face::new(Vec3::new(x, 0.0, 697.2), Vec3::NEG_Z);
        slab(s, RED, f, [-2.4, 2.4], [y, y + 3.2], [0.02, 0.3]);
        slab(s, WHITE, f, [-1.6, 1.6], [y, y + 2.75], [0.3, 0.34]);
        for u in [-0.76, 0.76] {
            panel(s, PANE, f, [u - 0.7, u + 0.7], [y + 0.08, y + 2.3], 0.36);
        }
    }
    // The names over the drive: green-blue and red on the pale wall, and red on a white board.
    let f = Face::new(Vec3::new(-326.6, 0.0, 697.2), Vec3::NEG_Z);
    let disc: Vec<[f32; 2]> = (0..24)
        .map(|i| (i as f32 * std::f32::consts::TAU / 24.0).sin_cos())
        .map(|(a, b)| [a * 0.95, 23.4 + b * 0.95])
        .collect();
    prism(s, TEAL, f, &disc, [0.0, 0.12]);

    s.letters(
        Mat::Plum,
        "MACON MEDICAL CENTER",
        f.p(0.0, 21.5, 0.05),
        f.right,
        f.out,
        0.085,
    );
    s.letters(Mat::Maroon, "EMERGENCY", f.p(0.0, 20.4, 0.05), f.right, f.out, 0.125);
    let f = Face::new(Vec3::new(-335.6, 0.0, 691.4), Vec3::NEG_Z);
    slab(s, WHITE, f, [-1.7, 1.7], [18.35, 19.25], [-0.2, 0.0]);
    s.letters(Mat::Maroon, "EMERGENCY", f.p(0.0, 18.98, 0.01), f.right, f.out, 0.05);
    s.letters(
        Mat::Maroon,
        "LEVEL 1 TRAUMA CENTER",
        f.p(0.0, 18.57, 0.01),
        f.right,
        f.out,
        0.024,
    );
    // The glass at the back of the drive, over the steps.
    let f = Face::new(Vec3::new(-331.2, 0.0, 712.5), Vec3::NEG_Z);
    panel(s, DARK, f, [-9.0, 9.0], [16.4, 18.8], 0.03);
    for i in 0..=12 {
        let u = -9.0 + 1.5 * i as f32;
        slab(s, M(Mat::Steel), f, [u - 0.04, u + 0.04], [16.4, 18.8], [0.03, 0.08]);
    }
    // The ambulances' lane: the bar over it, and the way in below the building.
    let y = map::ground(vec2(-409.0, 692.0));
    let f = Face::new(Vec3::new(-409.1, 0.0, 691.8), Vec3::NEG_Z);
    slab(s, WHITE, f, [-3.9, 3.9], [y + 3.3, y + 3.75], [-0.2, 0.0]);
    s.letters(
        Mat::Maroon,
        "AMBULANCE ONLY",
        f.p(0.0, y + 3.52, 0.02),
        f.right,
        f.out,
        0.045,
    );
    let f = Face::new(Vec3::new(-405.0, 0.0, 717.0), Vec3::NEG_X);
    let y = map::ground(vec2(-406.0, 717.0));
    slab(s, DARK, f, [-4.2, 4.2], [y, y + 3.4], [0.0, 0.05]);
    // The children's emergency room: its roof over the drive, its doors, and red words on the pale wall beside it.
    let plan = kit::wound(CHILD.to_vec());
    ink(s, C(0xaeb3b6), |b| {
        b.walls(&plan, 23.6, 24.35);
        b.sheet(&plan, 24.35, true);
        b.sheet(&plan, 23.6, false);
    });
    let f = Face::new(Vec3::new(-437.6, 0.0, 702.0), Vec3::NEG_Z);
    let y = map::ground(vec2(-440.0, 701.0));
    panel(
        s,
        DARK,
        Face::new(Vec3::new(-450.0, 0.0, 702.0), Vec3::NEG_Z),
        [-9.4, 13.8],
        [y + 0.4, 23.3],
        0.03,
    );
    slab(s, WHITE, f, [-1.2, 1.2], [y, y + 2.5], [0.03, 0.1]);
    for u in [-0.56, 0.56] {
        panel(s, PANE, f, [u - 0.5, u + 0.5], [y + 0.08, y + 2.3], 0.12);
    }
    let y = map::ground(vec2(-448.2, 688.4));
    let f = Face::new(Vec3::new(-448.2, 0.0, 688.4), Vec3::new(0.78, 0.0, -0.624));
    s.letters(Mat::Maroon, "PEDIATRIC", f.p(0.0, y + 2.3, 0.18), f.right, f.out, 0.062);
    s.letters(
        Mat::Maroon,
        "EMERGENCY",
        f.p(0.0, y + 1.65, 0.18),
        f.right,
        f.out,
        0.074,
    );
    // The sign of the Surgery Center.
    let y = map::ground(vec2(-403.0, 691.0));
    let f = Face::new(Vec3::new(-403.0, 0.0, 690.8), Vec3::NEG_Z);
    slab(s, TEAL, f, [-1.3, 1.3], [y - 0.2, y + 2.5], [-0.5, 0.0]);
    slab(s, C(0xb9bdbd), f, [-1.3, 1.3], [y + 2.5, y + 3.4], [-0.5, 0.0]);

    for (text, up, dot) in [
        ("MACON MEDICAL CENTER", 2.95, 0.0195),
        ("SURGERY CENTER &", 2.0, 0.022),
        ("PROFESSIONAL BUILDING", 1.7, 0.018),
        ("840", 0.5, 0.028),
    ] {
        s.letters(
            if up > 2.5 { Mat::Plum } else { Mat::Trim },
            text,
            f.p(0.0, y + up, 0.012),
            f.right,
            f.out,
            dot,
        );
    }
}
