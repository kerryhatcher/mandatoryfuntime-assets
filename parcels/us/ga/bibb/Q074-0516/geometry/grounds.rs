//! The porch with its rails and chairs, the walk down to High Street, the drive, and the planting.

use super::*;

pub const FLOOR: f32 = 34.4;
/// Left and front, then right and back.
pub const PORCH: [f32; 4] = [-5.95, -3.6, 5.95, 0.0];
const POSTS: [f32; 6] = [-5.75, -3.45, -1.3, 1.3, 3.45, 5.75];
/// How far out the posts and the rail stand.
const LINE_OF_POSTS: f32 = -3.4;

/// The rail beside the walk at the street, and the lantern at the ivy, in block coordinates, from the aerial photo.
const STREET_RAIL: [Vec2; 2] = [Vec2::new(-584.5, 483.5), Vec2::new(-586.1, 481.0)];
const STREET_LANTERN: Vec2 = Vec2::new(-585.3, 481.0);
const PEBBLE: Mat = Mat::Concrete;

fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&[u, b]| HOUSE.at(u, b)).collect()
}
fn walk() -> Vec<Vec2> {
    line(&[[0.0, -5.0], [0.0, -20.4]])
}
fn drive() -> Vec<Vec2> {
    line(&[[-10.4, -21.0], [-10.6, -8.0], [-9.8, 4.0], [-9.7, 21.0]])
}
fn beds() -> [Vec<[f32; 2]>; 3] {
    [
        HOUSE.rect([-6.4, -4.8, -1.9, -3.6]),
        HOUSE.rect([1.9, -4.8, 6.4, -3.6]),
        HOUSE.rect([1.4, -19.6, 10.8, -16.8]),
    ]
}

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [u0, b0, u1, b1] = PORCH;
    m.floor(
        HOUSE.rect([u0, b0, u1, b1 + 0.02]),
        FLOOR,
        0.14,
        Mat::Concrete,
        Mat::Trim,
    );
    m.solid(
        Mat::Trim,
        HOUSE.rect([u0 + 0.05, b0 + 0.05, u1 - 0.05, b1]),
        FOOT,
        FLOOR - 0.14,
    );
    // Six treads as wide as the middle bay.
    let (foot, head) = (HOUSE.at(0.0, b0 - 1.75), HOUSE.at(0.0, b0));
    let low = map::ground(foot);
    outdoors::steps(&mut m, foot, head, 2.5, [low, FLOOR], Mat::Concrete);
    for u in [-1.36, 1.36] {
        outdoors::handrail(
            &mut m,
            HOUSE.at(u, b0 - 1.75),
            HOUSE.at(u, b0 - 0.02),
            [low, FLOOR],
            Mat::Metal,
        );
    }
    // The rail at the street end of the walk.
    let [foot, head] = STREET_RAIL;
    outdoors::handrail(&mut m, foot, head, [map::ground(foot), map::ground(head)], Mat::Metal);
    for u in POSTS {
        let part = |r: f32| HOUSE.rect([u - r, LINE_OF_POSTS - r, u + r, LINE_OF_POSTS + r]);
        m.solid(Mat::Trim, part(0.125), FLOOR, 36.9);
        m.show(Mat::Trim, part(0.17), FLOOR, FLOOR + 0.16);
        m.show(Mat::Trim, part(0.18), 36.72, 36.9);
    }
    let mut rail = |a: [f32; 2], b: [f32; 2]| {
        let (a, b) = (HOUSE.at(a[0], a[1]), HOUSE.at(b[0], b[1]));
        m.solid(Mat::Trim, Model::band(a, b, 0.09), FLOOR + 0.78, FLOOR + 0.86);
        m.show(Mat::Trim, Model::band(a, b, 0.05), FLOOR + 0.1, FLOOR + 0.16);
        let count = (a.distance(b) / 0.14) as usize;
        for i in 1..count {
            let p = a.lerp(b, i as f32 / count as f32);
            let way = (b - a).normalize() * 0.018;
            m.show(
                Mat::Trim,
                Model::band(p - way, p + way, 0.036),
                FLOOR + 0.16,
                FLOOR + 0.78,
            );
        }
    };
    for (i, pair) in POSTS.windows(2).enumerate() {
        if i != 2 {
            rail([pair[0] + 0.125, LINE_OF_POSTS], [pair[1] - 0.125, LINE_OF_POSTS]);
        }
    }
    for u in [POSTS[0], POSTS[5]] {
        rail([u, LINE_OF_POSTS + 0.125], [u, -0.03]);
    }
    m
});

/// The rocking chairs, and the ferns beside the door.
const CHAIRS: [f32; 5] = [-4.6, -3.0, 2.2, 3.6, 4.9];
const FERNS: [f32; 2] = [-1.0, 1.0];

fn bushes() -> impl Iterator<Item = Vec2> {
    [2.35, 3.35, 4.35, 5.35, 6.2]
        .into_iter()
        .flat_map(|u| [HOUSE.at(-u, -4.25), HOUSE.at(u, -4.25)])
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &HOUSE.rect([-12.6, -20.0, 13.0, 27.0]), 1);
    for bed in beds() {
        s.lay(tile, Mat::Mulch, &bed, 2);
    }
    let garden = HOUSE.at(-3.6, 26.0);
    s.lay(tile, Mat::Mulch, &outdoors::round(garden, 5.0, 24), 2);
    s.lay_path(tile, Mat::Concrete, &drive(), 3.0, 3);
    s.lay(tile, Mat::Concrete, &HOUSE.rect([-8.6, 16.4, 0.2, 20.6]), 4);
    s.lay_path(tile, PEBBLE, &walk(), 1.9, 3);
}

pub fn draw(s: &mut Scene) {
    for p in bushes() {
        shrub(s, p, 0.42, Mat::DarkLeaf);
    }
    // Ivy over the bank beside the walk.
    for i in 0..11 {
        for k in 0..3 {
            let p = HOUSE.at(2.0 + i as f32 * 0.82, -19.0 + k as f32 * 0.85);
            s.mat(Mat::DarkLeaf).tuft(up(p, 0.02), Vec3::new(0.6, 0.16, 0.6));
        }
    }
    outdoors::lantern(s, HOUSE.at(-8.0, -5.4));
    outdoors::lantern(s, STREET_LANTERN);
    let y = FLOOR;
    for u in CHAIRS {
        chair(s, u);
    }
    for u in FERNS {
        let p = at(u, y, -0.45);
        lathe(s, BLACK, [p.x, p.z], &[(y + 0.01, 0.12), (y + 0.3, 0.2)], 10, 0.0);
        s.mat(Mat::FreshLeaf)
            .tuft(p + Vec3::Y * 0.55, Vec3::new(0.36, 0.33, 0.3));
    }
    // Openings in the brick under the porch.
    let (f, _) = side(PORCH, Way::Street);
    for u in [-4.6, -2.4, 2.4, 4.6] {
        for i in 0..5 {
            let x = u - 0.4 + i as f32 * 0.2;
            slab(s, C(0x33312d), f, [x - 0.05, x + 0.05], [33.72, 34.02], [-0.05, -0.04]);
        }
    }
    marker(s);
}

/// A white rocking chair that looks at the street.
fn chair(s: &mut Scene, u: f32) {
    let b = -0.75;
    let (f, _) = side([u - 0.29, b - 0.3, u + 0.29, b + 0.3], Way::Street);
    let y = FLOOR;
    for x in [-0.27, 0.27] {
        slab(s, WHITE, f, [x - 0.02, x + 0.02], [y + 0.01, y + 0.05], [-0.75, 0.1]);
        slab(s, WHITE, f, [x - 0.02, x + 0.02], [y + 0.05, y + 0.62], [-0.08, -0.04]);
        slab(s, WHITE, f, [x - 0.02, x + 0.02], [y + 0.05, y + 1.1], [-0.56, -0.52]);
        slab(s, WHITE, f, [x - 0.04, x + 0.04], [y + 0.62, y + 0.65], [-0.56, 0.0]);
    }
    slab(s, WHITE, f, [-0.25, 0.25], [y + 0.38, y + 0.42], [-0.55, -0.02]);
    slab(s, WHITE, f, [-0.29, 0.29], [y + 1.02, y + 1.12], [-0.57, -0.51]);
    for i in 0..5 {
        let x = -0.18 + i as f32 * 0.09;
        slab(s, WHITE, f, [x - 0.02, x + 0.02], [y + 0.42, y + 1.02], [-0.55, -0.53]);
    }
}

/// The state's marker on its post in the ivy. Its words are in `src/city/markers.rs`.
fn marker(s: &mut Scene) {
    let p = HOUSE.at(3.0, -18.6);
    let f = Face::new(up(p, 0.0), Vec3::new(-HOUSE.v.x, 0.0, -HOUSE.v.y));
    lathe(
        s,
        C(0x8d9088),
        p.into(),
        &[
            (f.at.y - 0.3, 0.07),
            (f.at.y + 1.0, 0.06),
            (f.at.y + 1.05, 0.1),
            (f.at.y + 1.15, 0.05),
        ],
        8,
        0.0,
    );
    slab(s, C(0x4a5446), f, [-0.52, 0.52], [1.15, 2.0], [-0.03, 0.03]);
    prism(s, C(0x4a5446), f, &arch(0.0, 0.3, 2.0, 0.28, 8), [-0.03, 0.03]);
    disc(s, C(0xc0a860), f, [0.0, 2.06], 0.14, 0.035);
    for i in 0..6 {
        slab(
            s,
            C(0xc0a860),
            f,
            [-0.42, 0.42],
            [1.24 + i as f32 * 0.11, 1.27 + i as f32 * 0.11],
            [0.03, 0.035],
        );
    }
}
