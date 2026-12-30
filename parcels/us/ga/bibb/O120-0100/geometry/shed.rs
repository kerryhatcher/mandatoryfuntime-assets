//! The open shed at the end of the yard, where the engines stand. Its outline, ridge and posts are measured on the county's aerial photo of 2025, and
//! its height by its shadow and by how the photo leans, to about half a meter. That its south-west bay is closed is seen in the county's film; what is
//! in that bay is not known.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::{
    super::st_joseph_church::shapes::{
        Ink::{self, C},
        sheet3,
    },
    tower,
    works::{
        BLACK, CONCRETE,
        Finish::Ribs,
        RIBBED,
        Run::{U, V},
        STEEL, Works,
    },
};
use crate::city::{Mat, Scene, world::kit::Frame};

/// It stands square to the training building.
pub const FRAME: Frame = Frame {
    origin: Vec2::new(1985.8, 9945.0),
    ..tower::FRAME
};
/// Its floor above the lab's.
pub const BASE: f32 = 0.93;
/// Its south-west, north-west, north-east and south-east side: it is open to the north-west, where the yard is.
const PLAN: [f32; 4] = [-14.55, -7.4, 16.05, 8.1];
const POSTS: [f32; 5] = [-14.45, -6.9, 0.7, 8.3, 15.95];
/// How high its eaves and its ridge are: known to about half a meter.
const EAVES: f32 = 4.95;
const RIDGE: f32 = 5.6;
const RAFTER: Ink = C(0x6d5a52);

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let mut m = Works::new(FRAME, BASE);
    let [u0, v0, u1, v1] = PLAN;
    let middle = (v0 + v1) / 2.0;
    m.put(CONCRETE, [u0 - 0.05, v0 - 0.05, u1 + 0.05, v1 + 0.05], [-0.9, -0.02]);
    m.floor(PLAN, 0.0, 0.2, [Mat::Concrete; 2]);
    for u in POSTS {
        for v in [v0 + 0.15, v1 - 0.15] {
            m.solid(STEEL, [u - 0.1, v - 0.12, u + 0.1, v + 0.12], [-0.02, EAVES - 0.1]);
        }
        for v in [v0 + 0.15, v1 - 0.15] {
            m.bar(RAFTER, m.at([u, v], EAVES - 0.2), m.at([u, middle], RIDGE - 0.2), 0.2);
        }
    }
    // Purlins under the roof, and the ribs on it.
    for i in 0..=8 {
        let v = v0 + (v1 - v0) * i as f32 / 8.0;
        let h = RIDGE - (RIDGE - EAVES) * (v - middle).abs() / (middle - v0);
        m.bar(RAFTER, m.at([u0, v], h - 0.09), m.at([u1, v], h - 0.09), 0.08);
    }
    for i in 0..=30 {
        let u = u0 + (u1 - u0) * i as f32 / 30.0;
        for v in [v0 - 0.25, v1 + 0.25] {
            m.bar(C(0xc3cbcf), m.at([u, v], EAVES), m.at([u, middle], RIDGE), 0.05);
        }
    }
    // The closed bay, with a dark door as wide as a car toward the yard.
    let inner = [u0 + 0.05, POSTS[1]];
    m.wall(RIBBED, V(u0 + 0.05), [v0, v1], [0.0, EAVES], &[], Ribs);
    m.wall(RIBBED, V(POSTS[1]), [v0, v1], [0.0, EAVES], &[], Ribs);
    m.wall(RIBBED, U(v0 + 0.05), inner, [0.0, EAVES - 0.05], &[], Ribs);
    m.wall(RIBBED, U(v1 - 0.05), inner, [0.0, EAVES - 0.05], &[], Ribs);
    m.put(BLACK, [-10.4, v0 - 0.06, -7.7, v0 - 0.03], [0.02, 3.1]);
    m
});

pub fn cellar() -> (Vec<[f32; 2]>, f32) {
    (FRAME.rect(PLAN), BASE)
}

pub fn top() -> (Vec<[f32; 2]>, f32) {
    (FRAME.rect(PLAN), BASE + RIDGE)
}

pub fn draw(s: &mut Scene) {
    WORKS.draw(s);
    let [u0, v0, u1, v1] = PLAN;
    let middle = (v0 + v1) / 2.0;
    for v in [v0 - 0.25, v1 + 0.25] {
        for (ink, less, up) in [(C(0xb4bdc3), 0.0, 9.0), (C(0x868d91), 0.05, -9.0)] {
            let corners = [[u0 - 0.2, v], [u1 + 0.2, v], [u1 + 0.2, middle], [u0 - 0.2, middle]]
                .map(|p| WORKS.at(p, if p[1] == middle { RIDGE } else { EAVES } - less));
            sheet3(s, ink, &corners, corners[0].lerp(corners[2], 0.5) + Vec3::Y * up);
        }
    }
    // The gables over the ends.
    for (u, out) in [(u0, -9.0), (u1, 9.0)] {
        for side in [out, -out] {
            let u = u + if side > 0.0 { 0.03 } else { -0.03 };
            let corners = [
                WORKS.at([u, v0], EAVES),
                WORKS.at([u, v1], EAVES),
                WORKS.at([u, middle], RIDGE - 0.05),
            ];
            sheet3(s, RIBBED, &corners, WORKS.at([u + side, middle], EAVES));
        }
    }
}
