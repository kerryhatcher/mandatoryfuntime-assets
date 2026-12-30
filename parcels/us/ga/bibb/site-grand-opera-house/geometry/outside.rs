//! The outside: the walls, the roofs, the four sides with their windows, the marquee and the fire stairs.

use super::*;

/// The height of the ground at the door on First Street that led to the second balcony.
pub(super) const GALLERY_DOOR: f32 = -4.2;
/// The brick paving before the front, and the walk along First Street at the height of the stage.
pub(super) const PLAZA: [f32; 4] = [-78.0, -54.7, -46.0, -48.0];
pub(super) const WALK: [f32; 4] = [-78.2, -116.7, -75.9, -92.0];
/// The brick of the old theatre behind the office block.
const OLD: Mat = Mat::OrangeBrick;
/// The top of the auditorium's walls, and of the sides of the stage house.
const HALL_WALL: f32 = 14.7;
const SIDE_WALL: f32 = 16.0;
/// The stepped gable at the back, from the First Street side of the middle: how far out, and how high.
const GABLE: [(f32, f32); 4] = [(2.1, 25.0), (5.6, 23.4), (9.1, 21.7), (14.2, 16.1)];

/// Where the front has a gap: its doors, and the windows of the two reception rooms.
const DOORS: [[f32; 2]; 2] = [[XC - 2.9, XC - 0.9], [XC + 0.9, XC + 2.9]];
const SHOPS: [[f32; 2]; 2] = [[XC - 14.4, XC - 9.6], [XC + 10.3, XC + 15.1]];

pub(super) fn solids() -> Vec<Vec<[f32; 2]>> {
    // The posts along the front of the paving.
    (0..8)
        .map(|i| rect([XC - 12.1 + 3.4 * i as f32, -50.3, XC - 11.9 + 3.4 * i as f32, -50.1]))
        .collect()
}

pub(super) fn ground(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::RedPaver, &rect(PLAZA), -1);
    for x in [XC - 8.0, XC - 4.0, XC, XC + 4.0, XC + 8.0] {
        s.paint_in(tile, Mat::Concrete, &rect([x - 0.2, -54.7, x + 0.2, -48.0]), 0);
    }
}

pub(super) fn build(m: &mut Model) {
    let [x0, z0, x1, z1] = FRONT;
    // The front, brick outside and painted within, with its doors and shop windows.
    let mut openings: Vec<[f32; 4]> = DOORS.iter().map(|&[a, b]| [a, b, STAGE, STAGE + 2.55]).collect();
    openings.extend(SHOPS.map(|[a, b]| [a, b, STAGE + 0.6, STAGE + 3.0]));
    along_x(
        m,
        Mat::Lemon,
        z1 - 0.15,
        (x0, x1),
        0.3,
        (BASEMENT - 0.3, SIDEWALK + 4.7),
        &openings,
    );
    along_x(
        m,
        Mat::Cream,
        z1 - 0.4,
        (x0 + 0.5, x1 - 0.5),
        0.2,
        (STAGE - 0.3, STAGE + 4.5),
        &openings,
    );
    along_x(
        m,
        Mat::TanBrick,
        z1 - 0.25,
        (x0, x1),
        0.5,
        (SIDEWALK + 4.7, PARAPET),
        &[],
    );
    for [a, b] in SHOPS {
        m.solid(
            Mat::ClearGlass,
            rect([a, z1 - 0.22, b, z1 - 0.18]),
            STAGE + 0.6,
            STAGE + 3.0,
        );
    }
    // The First Street side, the side against the courthouse, and the back above the auditorium.
    let gallery = [-74.35, -73.35, GALLERY_DOOR, GALLERY_DOOR + 2.35];
    along_z(
        m,
        Mat::TanBrick,
        x0 + 0.25,
        (z0, z1 - 0.5),
        0.5,
        (BASEMENT - 0.3, PARAPET),
        &[gallery],
    );
    along_z(
        m,
        Mat::TanBrick,
        x1 - 0.25,
        (z0, z1 - 0.5),
        0.5,
        (BASEMENT - 0.3, PARAPET),
        &[],
    );
    let back = [
        [XC - 8.2, XC - 6.8, STAGE, STAGE + 2.4],
        [XC - 1.7, XC - 0.3, STAGE, STAGE + 2.4],
        [XC + 7.0, XC + 8.4, STAGE, STAGE + 2.4],
        [XC + 6.3, XC + 7.7, house::BALCONY_BACK, house::BALCONY_BACK + 2.3],
        [-74.8, -73.6, house::GALLERY_BACK, house::GALLERY_BACK + 2.3],
    ];
    along_x(
        m,
        Mat::Coral,
        z0 - 0.15,
        (x0 + 0.5, x1 - 0.5),
        0.3,
        (BASEMENT - 0.3, 14.7),
        &back,
    );
    along_x(m, Mat::TanBrick, z0 + 0.25, (x0, x1), 0.5, (14.7, PARAPET), &[]);
    m.show(
        Mat::Roof,
        rect([x0 + 0.5, z0 + 0.5, x1 - 0.5, z1 - 0.5]),
        ROOF - 0.2,
        ROOF,
    );
    // The lift's penthouse.
    m.show(Mat::Cream, rect([-70.0, -69.0, -61.0, -62.0]), ROOF, 33.4);

    // The auditorium's side walls.
    let [x0, z0, x1, z1] = HALL;
    for x in [x0 + 0.3, x1 - 0.3] {
        along_z(m, OLD, x, (z0, z1), 0.6, (BASEMENT - 0.3, HALL_WALL), &[]);
    }
    // The stage house: its sides, and the back with its doors.
    let [x0, z0, x1, z1] = STAGE_HOUSE;
    for x in [x0 + 0.3, x1 - 0.3] {
        along_z(m, OLD, x, (z0, z1), 0.6, (BASEMENT - 0.3, SIDE_WALL), &[]);
    }
    let rear = [
        [-69.6, -67.6, BASEMENT, BASEMENT + 2.25],
        [-62.4, -60.0, STAGE, STAGE + 3.5],
        [-55.6, -53.6, BASEMENT, BASEMENT + 2.25],
    ];
    along_x(
        m,
        OLD,
        z0 + 0.3,
        (x0 + 0.6, x1 - 0.6),
        0.6,
        (BASEMENT - 0.3, SIDE_WALL),
        &rear,
    );
    // The loading doors are shut. Their lift stands outside.
    m.solid(
        Mat::Metal,
        rect([-62.4, z0 + 0.25, -60.0, z0 + 0.35]),
        STAGE,
        STAGE + 3.5,
    );
    m.solid(Mat::Metal, rect([-62.4, z0 - 2.2, -60.0, z0]), BASEMENT - 0.3, STAGE);
    m.show(Mat::Steel, rect([-62.7, z0 - 2.4, -59.7, z0]), STAGE + 3.9, STAGE + 4.0);
    // The stepped gables, at the back and between the stage and the auditorium.
    for z in [z0 + 0.3, z1 - 0.3] {
        let mut inner = 0.0;
        for (out, top) in GABLE {
            for side in [-1.0, 1.0] {
                let (a, b) = (XC + side * inner, XC + side * out);
                let low = if z > z0 + 1.0 { HALL_WALL } else { SIDE_WALL };
                m.show(OLD, rect([a.min(b), z - 0.3, a.max(b), z + 0.3]), low, top);
                m.show(
                    Mat::Stone,
                    rect([a.min(b), z - 0.35, a.max(b), z + 0.35]),
                    top,
                    top + 0.15,
                );
            }
            inner = out;
        }
    }
    // The walk along First Street, at the height of the stage.
    m.solid(Mat::Concrete, rect(WALK), BASEMENT - 0.3, STAGE);
    m.solid(
        Mat::Metal,
        rect([WALK[0], WALK[1], WALK[0] + 0.08, WALK[3]]),
        STAGE,
        STAGE + 1.0,
    );
}

/// One side of the building: `at(u, y)` is a place on it, `u` along it, and `out` points away from it.
struct Face {
    origin: Vec3,
    right: Vec3,
    out: Vec3,
}

impl Face {
    fn at(&self, u: f32, y: f32) -> Vec3 {
        self.origin + self.right * u + Vec3::Y * y
    }

    /// A slab on the face from (`u0`, `y0`) to (`u1`, `y1`), standing `proud` of it.
    fn slab(&self, s: &mut Scene, mat: Mat, (u0, u1): (f32, f32), (y0, y1): (f32, f32), proud: f32) {
        let at = self.at((u0 + u1) / 2.0, (y0 + y1) / 2.0) + self.out * (proud / 2.0);
        s.mat(mat).block(at, self.right, Vec3::new(u1 - u0, y1 - y0, proud));
    }

    /// The half circle over a window, or a half ring round it.
    #[allow(clippy::too_many_arguments)] // An arch is that much.
    fn arch(&self, s: &mut Scene, mat: Mat, u: f32, y: f32, inner: f32, radius: f32, proud: f32) {
        const PARTS: usize = 10;
        for i in 0..PARTS {
            let at = |k: usize, r: f32| {
                let (sin, cos) = (k as f32 * PI / PARTS as f32).sin_cos();
                self.at(u + cos * r, y + sin * r) + self.out * proud
            };
            s.mat(mat).quad(
                [at(i, inner), at(i, radius), at(i + 1, radius), at(i + 1, inner)],
                self.out,
            );
        }
    }

    /// A sash window of dark glass with a stone lintel and sill.
    fn sash(&self, s: &mut Scene, u: f32, (y0, y1): (f32, f32), width: f32) {
        let (a, b) = (u - width / 2.0, u + width / 2.0);
        self.slab(s, Mat::Glass, (a, b), (y0, y1), 0.04);
        self.slab(
            s,
            Mat::Metal,
            (a, b),
            ((y0 + y1) / 2.0 - 0.04, (y0 + y1) / 2.0 + 0.04),
            0.07,
        );
        self.slab(s, Mat::Stone, (a - 0.15, b + 0.15), (y0 - 0.14, y0), 0.12);
        self.slab(s, Mat::Cream, (a - 0.25, b + 0.25), (y1, y1 + 0.3), 0.08);
        self.slab(s, Mat::Stone, (u - 0.14, u + 0.14), (y1, y1 + 0.45), 0.12);
    }

    /// A window with a segmental head, as the old theatre has. Sealed ones are painted.
    fn old_window(&self, s: &mut Scene, mat: Mat, u: f32, (y0, y1): (f32, f32), width: f32) {
        let (a, b) = (u - width / 2.0, u + width / 2.0);
        self.slab(s, mat, (a, b), (y0, y1), 0.04);
        self.slab(s, Mat::Stone, (a - 0.1, b + 0.1), (y0 - 0.12, y0), 0.1);
        self.slab(s, Mat::RedBrick, (a - 0.15, b + 0.15), (y1, y1 + 0.2), 0.1);
        self.slab(s, Mat::RedBrick, (a + 0.1, b - 0.1), (y1 + 0.2, y1 + 0.32), 0.1);
    }
}

pub(super) fn draw(s: &mut Scene) {
    front(s);
    marquee(s);
    first_street(s);
    rear(s);
    roofs(s);
    // The posts before the doors.
    for post in solids() {
        let at = Vec3::new(post[0][0] + 0.1, SIDEWALK + 0.45, post[0][1] + 0.1);
        s.mat(Mat::Metal).block(at, Vec3::X, Vec3::new(0.14, 0.9, 0.14));
    }
}

fn front(s: &mut Scene) {
    let [x0, _, x1, z1] = FRONT;
    let face = Face {
        origin: Vec3::new(XC, SIDEWALK, z1),
        right: Vec3::X,
        out: Vec3::Z,
    };
    let wide = (x0 - XC, x1 - XC);
    // The painted band over the ground floor, the rusticated floor, and the belts.
    face.slab(s, Mat::Teal, wide, (4.35, 4.75), 0.2);
    face.slab(s, Mat::Maroon, wide, (4.75, 5.55), 0.12);
    face.slab(s, Mat::Cream, wide, (5.55, 5.85), 0.3);
    for i in 0..9 {
        face.slab(
            s,
            Mat::Cream,
            wide,
            (6.1 + 0.45 * i as f32, 6.2 + 0.45 * i as f32),
            0.05,
        );
    }
    for (y, deep) in [(10.3, 0.35), (25.1, 0.3)] {
        face.slab(s, Mat::Cream, wide, (y, y + 0.35), deep);
    }
    // The end bays stand out a little, and two piers part the middle.
    for u in [-15.75, -8.6, -2.95, 2.95, 8.6, 15.75] {
        face.slab(s, Mat::TanBrick, (u - 0.25, u + 0.25), (10.65, 25.1), 0.2);
        face.slab(s, Mat::Cream, (u - 0.32, u + 0.32), (24.6, 25.1), 0.25);
    }
    let windows = [-13.3, -10.65, -6.5, -4.8, -0.85, 0.85, 4.8, 6.5, 10.65, 13.3];
    for u in windows {
        for y in [6.4, 11.0, 14.5, 18.1, 21.6] {
            face.sash(s, u, (y, y + 2.3), 1.25);
        }
    }
    // The top floor: pairs at the ends, and three round-headed triples between.
    for u in [-13.3, -10.65, 10.65, 13.3] {
        face.sash(s, u, (25.8, 28.1), 1.2);
    }
    for middle in [-5.65, 0.0, 5.65] {
        for u in [middle - 1.15, middle, middle + 1.15] {
            face.slab(s, Mat::Glass, (u - 0.36, u + 0.36), (25.8, 27.6), 0.04);
            face.arch(s, Mat::Glass, u, 27.6, 0.0, 0.36, 0.05);
            face.arch(s, Mat::Cream, u, 27.6, 0.36, 0.62, 0.09);
        }
        face.slab(s, Mat::Stone, (middle - 1.75, middle + 1.75), (25.65, 25.8), 0.15);
    }
    // The cornice on its blocks, and the parapet.
    face.slab(s, Mat::Stone, (wide.0 - 0.3, wide.1 + 0.3), (29.0, 29.4), 0.35);
    for i in 0..40 {
        let u = -15.6 + 0.8 * i as f32;
        face.slab(s, Mat::Stone, (u - 0.15, u + 0.15), (29.4, 29.9), 0.75);
    }
    face.slab(s, Mat::Stone, (wide.0 - 0.6, wide.1 + 0.6), (29.9, 30.35), 1.0);
    face.slab(s, Mat::TanBrick, wide, (30.35, 31.2), 0.02);
    face.slab(s, Mat::Cream, wide, (31.1, 31.25), 0.1);
    // The ground floor: stone piers, the shop windows' frames and the marble at the sides of the doors.
    for u in [-15.7, -8.4, 8.4, 15.7] {
        face.slab(s, Mat::Cream, (u - 0.3, u + 0.3), (0.0, 4.35), 0.15);
    }
    for [a, b] in SHOPS {
        let (a, b) = (a - XC, b - XC);
        for u in [a, a + (b - a) / 3.0, a + (b - a) * 2.0 / 3.0, b] {
            face.slab(s, Mat::Metal, (u - 0.05, u + 0.05), (0.7, 3.1), 0.08);
        }
        for y in [0.7, 2.45, 3.1] {
            face.slab(s, Mat::Metal, (a, b), (y - 0.05, y + 0.05), 0.08);
        }
    }
    for u in [-3.55, 3.55] {
        face.slab(s, Mat::Stone, (u - 0.45, u + 0.45), (0.0, 0.8), 0.3);
        face.slab(s, Mat::Cream, (u - 0.3, u + 0.3), (0.8, 3.7), 0.2);
    }
    face.slab(s, Mat::Metal, (-2.9, 2.9), (2.65, 2.75), 0.08);
}

fn marquee(s: &mut Scene) {
    let z = FRONT[3];
    let face = Face {
        origin: Vec3::new(XC, SIDEWALK, z + 2.6),
        right: Vec3::X,
        out: Vec3::Z,
    };
    // The canopy, its bands, and the board on its front.
    let body = |s: &mut Scene, mat, wide: f32, (y0, y1): (f32, f32), deep: f32| {
        s.mat(mat).block(
            Vec3::new(XC, SIDEWALK + (y0 + y1) / 2.0, z + deep / 2.0),
            Vec3::X,
            Vec3::new(wide, y1 - y0, deep),
        );
    };
    body(s, Mat::Maroon, 13.2, (3.75, 5.15), 2.6);
    body(s, Mat::Teal, 13.5, (3.6, 3.78), 2.75);
    body(s, Mat::Teal, 13.5, (5.12, 5.35), 2.75);
    body(s, Mat::Gold, 13.3, (5.35, 5.45), 2.65);
    face.slab(s, Mat::Plum, (-5.7, 5.7), (3.9, 5.0), 0.05);
    let out = Vec3::Z;

    s.letters(
        Mat::LitSign,
        "GRAND OPERA HOUSE",
        face.at(0.0, 4.45) + out * 0.08,
        Vec3::X,
        out,
        0.11,
    );
    for i in 0..34 {
        let u = -6.4 + 12.8 * i as f32 / 33.0;
        s.mat(Mat::LitGlass).lantern(face.at(u, 3.55), 0.05);
    }
    // The oval sign above it, and its wings.
    let oval = |s: &mut Scene, mat, wide: f32, high: f32, proud: f32| {
        let middle = face.at(0.0, 6.35) + out * proud;
        for i in 0..24 {
            let at = |k: usize| {
                let (sin, cos) = (k as f32 * PI / 12.0).sin_cos();
                middle + Vec3::new(cos * wide, sin * high, 0.0)
            };
            s.mat(mat).triangle([middle, at(i), at(i + 1)], out);
        }
    };
    face.slab(s, Mat::Maroon, (-3.6, 3.6), (5.45, 5.85), 0.05);
    face.slab(s, Mat::Teal, (-3.0, 3.0), (5.85, 6.0), 0.05);
    oval(s, Mat::Gold, 2.3, 1.15, 0.06);
    oval(s, Mat::Coral, 2.18, 1.05, 0.08);
    oval(s, Mat::Teal, 1.95, 0.88, 0.1);
    s.letters(
        Mat::LitSign,
        "GRAND",
        face.at(0.0, 6.6) + out * 0.12,
        Vec3::X,
        out,
        0.09,
    );
    s.letters(
        Mat::LitSign,
        "OPERA HOUSE",
        face.at(0.0, 5.95) + out * 0.12,
        Vec3::X,
        out,
        0.045,
    );
    // The rods that hang it from the wall.
    for u in [-6.0, -3.0, 3.0, 6.0] {
        let (a, b) = (
            face.at(u, 5.45) - out * 0.3,
            Vec3::new(XC + u * 0.75, SIDEWALK + 9.8, z + 0.1),
        );
        let side = Vec3::X * 0.025;
        s.mat(Mat::Steel).quad([a - side, a + side, b + side, b - side], out);
    }
}

/// The First Street side. `u` is the map's z, so what is here reads as on the county's elevation.
fn first_street(s: &mut Scene) {
    // The office block.
    let face = Face {
        origin: Vec3::new(FRONT[0], SIDEWALK, 0.0),
        right: Vec3::Z,
        out: Vec3::NEG_X,
    };
    for (y, deep) in [(5.55, 0.25), (10.3, 0.3), (25.1, 0.25), (29.2, 0.6), (30.0, 0.9)] {
        face.slab(s, Mat::Cream, (FRONT[1], FRONT[3]), (y, y + 0.35), deep);
    }
    for i in 0..6 {
        let z = -71.8 + 3.0 * i as f32;
        for y in [2.2, 6.4, 11.0, 14.5, 18.1, 21.6, 25.8] {
            face.sash(s, z, (y, y + 2.2), 1.1);
        }
    }
    // The auditorium and the stage house: piers, and the windows of the county's drawing.
    for (x, far) in [(HALL[0], true), (HALL[2], false)] {
        let face = Face {
            origin: Vec3::new(x, STAGE, 0.0),
            right: Vec3::Z,
            out: Vec3::new(if far { -1.0 } else { 1.0 }, 0.0, 0.0),
        };
        for z in [-116.5, -111.6, -105.9, -99.1, -94.9, -89.9, -86.0, -82.3, -78.0, -74.8] {
            face.slab(s, OLD, (z - 0.2, z + 0.2), (8.0, 15.9), 0.15);
        }
        face.slab(
            s,
            Mat::Stone,
            (STAGE_HOUSE[1], STAGE_HOUSE[3]),
            (SIDE_WALL - STAGE, SIDE_WALL - STAGE + 0.2),
            0.2,
        );
        face.slab(
            s,
            Mat::Stone,
            (HALL[1], HALL[3]),
            (HALL_WALL - STAGE, HALL_WALL - STAGE + 0.2),
            0.2,
        );
        if !far {
            continue;
        }
        let sealed = Mat::Buff;
        let row = |py: f32| (957.0 - py) / 24.6;
        let z = |px: f32| -116.7 + (px - 556.0) / 24.6;
        let mut window = |px: f32, top: f32, foot: f32| face.old_window(s, sealed, z(px), (row(foot), row(top)), 1.05);
        for px in [603.0, 662.0, 740.0, 810.0, 885.0, 953.0] {
            for (top, foot) in [
                (590.0, 635.0),
                (672.0, 735.0),
                (765.0, 818.0),
                (825.0, 872.0),
                (890.0, 938.0),
            ] {
                if (px, foot) != (953.0, 938.0) {
                    window(px, top, foot);
                }
            }
        }
        for px in [775.0] {
            for (top, foot) in [(765.0, 818.0), (825.0, 872.0), (890.0, 938.0)] {
                window(px, top, foot);
            }
        }
        for (px, rows) in [(1043.0, 5), (1165.0, 2), (1450.0, 5), (1560.0, 3)] {
            for (i, (top, foot)) in [
                (590.0, 635.0),
                (672.0, 735.0),
                (742.0, 802.0),
                (825.0, 872.0),
                (890.0, 952.0),
            ]
            .into_iter()
            .enumerate()
            {
                if i < rows && !(px == 1450.0 && i == 1) {
                    window(px, top, foot);
                }
            }
        }
        // The doors to the fire stairs, and the iron stairs themselves.
        for (px, top, foot) in [
            (1347.0, 632.0, 702.0),
            (1248.0, 697.0, 768.0),
            (1165.0, 765.0, 820.0),
            (1347.0, 770.0, 830.0),
            (1248.0, 797.0, 862.0),
            (1165.0, 827.0, 887.0),
            (1165.0, 892.0, 957.0),
            (1248.0, 892.0, 957.0),
            (1347.0, 887.0, 955.0),
            (1560.0, 853.0, 955.0),
            (948.0, 888.0, 956.0),
        ] {
            face.old_window(s, Mat::Maroon, z(px), (row(foot), row(top)), 1.3);
        }
        let mut iron = |a: (f32, f32), b: (f32, f32)| {
            let (p, q) = (face.at(z(a.0), row(a.1)), face.at(z(b.0), row(b.1)));
            for (out, high) in [(1.2, 0.0), (1.2, 0.9), (0.2, 0.0)] {
                let (p, q) = (p + face.out * out + Vec3::Y * high, q + face.out * out + Vec3::Y * high);
                s.mat(Mat::Metal)
                    .quad([p, q, q + Vec3::Y * 0.08, p + Vec3::Y * 0.08], face.out);
            }
            s.mat(Mat::Metal).quad(
                [
                    p + face.out * 0.2,
                    q + face.out * 0.2,
                    q + face.out * 1.2,
                    p + face.out * 1.2,
                ],
                Vec3::Y,
            );
        };
        for (px0, px1, py) in [
            (1320.0, 1415.0, 705.0),
            (1220.0, 1350.0, 771.0),
            (1045.0, 1220.0, 823.0),
            (1045.0, 1415.0, 890.0),
        ] {
            iron((px0, py), (px1, py));
        }
        for (a, b) in [
            ((1320.0, 705.0), (1250.0, 771.0)),
            ((1220.0, 771.0), (1140.0, 823.0)),
            ((1125.0, 823.0), (1045.0, 890.0)),
            ((1045.0, 890.0), (1130.0, 956.0)),
            ((1220.0, 890.0), (1300.0, 823.0)),
            ((1300.0, 890.0), (1385.0, 956.0)),
        ] {
            iron(a, b);
        }
        for px in [1045.0, 1220.0, 1320.0, 1405.0] {
            face.slab(
                s,
                Mat::Metal,
                (z(px) - 0.06, z(px) + 0.06),
                (-2.6, row(705.0)),
                1.2 * 0.1,
            );
        }
    }
}

/// The back, on the alley.
fn rear(s: &mut Scene) {
    let z = STAGE_HOUSE[1];
    let face = Face {
        origin: Vec3::new(STAGE_HOUSE[2], BASEMENT, z),
        right: Vec3::NEG_X,
        out: Vec3::NEG_Z,
    };
    let u = |px: f32| (px - 660.0) / 24.6;
    let row = |py: f32| (1037.0 - py) / 24.6;
    let mut window = |px: f32, top: f32, foot: f32| face.old_window(s, Mat::Buff, u(px), (row(foot), row(top)), 1.05);
    for px in [916.0, 1003.0, 1089.0] {
        window(px, 395.0, 438.0);
        window(px, 767.0, 810.0);
    }
    for px in [726.0, 754.0] {
        window(px, 675.0, 735.0);
    }
    for px in [1248.0, 1309.0] {
        for (top, foot) in [(675.0, 735.0), (762.0, 805.0), (828.0, 870.0), (895.0, 937.0)] {
            window(px, top, foot);
        }
    }
    for x in [690.0, 800.0, 866.0, 952.0, 1054.0, 1140.0, 1227.0, 1320.0] {
        face.slab(s, OLD, (u(x) - 0.2, u(x) + 0.2), (3.5, 21.0), 0.15);
    }
    // The spiral stair up the First Street corner.
    let middle = Vec2::new(-72.4, z - 0.9);
    s.mat(Mat::Metal).block(
        Vec3::new(middle.x, BASEMENT + 6.6, middle.y),
        Vec3::X,
        Vec3::new(0.14, 13.2, 0.14),
    );
    for i in 0..66 {
        let turn = Vec2::from_angle(i as f32 * PI / 7.0);
        let at = middle + turn * 0.45;
        s.mat(Mat::Metal).block(
            Vec3::new(at.x, BASEMENT + 0.2 * i as f32 + 0.1, at.y),
            Vec3::new(turn.x, 0.0, turn.y),
            Vec3::new(0.8, 0.05, 0.3),
        );
    }
}

fn roofs(s: &mut Scene) {
    // Each pitched roof: from and to along z, and its sides with their heights, from First Street across.
    let pitched = |s: &mut Scene, (z0, z1): (f32, f32), profile: &[(f32, f32)]| {
        for pair in profile.windows(2) {
            let [(a, ya), (b, yb)] = [pair[0], pair[1]];
            let normal = Vec3::new(ya - yb, b - a, 0.0).normalize();
            let corners = [
                Vec3::new(a, ya, z0),
                Vec3::new(b, yb, z0),
                Vec3::new(b, yb, z1),
                Vec3::new(a, ya, z1),
            ];
            s.mat(Mat::Shingle).quad(corners, normal);
            // Its underside, which the fly loft sees.
            s.mat(Mat::Charcoal).quad(corners.map(|p| p - Vec3::Y * 0.1), -normal);
        }
    };
    pitched(
        s,
        (HALL[1], HALL[3]),
        &[(HALL[0] + 0.3, 15.2), (XC, 20.4), (HALL[2] - 0.3, 15.2)],
    );
    pitched(
        s,
        (STAGE_HOUSE[1] + 0.6, STAGE_HOUSE[3] - 0.6),
        &[
            (-75.4, 15.8),
            (-71.5, 15.8),
            (-71.4, 20.7),
            (XC, 24.0),
            (-52.0, 20.7),
            (-51.9, 15.8),
            (-48.0, 15.8),
        ],
    );
    // The gable ends of the auditorium's roof.
    for (z, out) in [(HALL[3], Vec3::Z), (HALL[1], Vec3::NEG_Z)] {
        let [a, b, c] = [(HALL[0], HALL_WALL), (HALL[2], HALL_WALL), (XC, 20.4)].map(|(x, y)| Vec3::new(x, y, z));
        s.mat(OLD).triangle([a, b, c], out);
    }
}
