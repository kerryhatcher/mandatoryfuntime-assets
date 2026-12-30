//! 596 Cherry and the narrow blue house on the same lot. See notes/second-st-424.md.
use crate::city::{
    Scene,
    world::{
        kit::{Frame, Model},
        outdoors::{rect, round, shrub, young_tree},
        parcel::*,
    },
};
use glam::{IVec2, Vec2, Vec3};
use std::sync::LazyLock;

pub const AT: Vec2 = vec2(38.5, 188.9);
pub const LEVEL: f32 = 0.46;
pub const DOOR: &str = "second-424";
const FRAME: Frame = Frame {
    origin: Vec2::ZERO,
    u: Vec2::X,
    v: Vec2::Y,
};
const SAGE: [f32; 4] = [38.4, 166.2, 47.4, 187.4];
const BLUE: [f32; 4] = [38.5, 187.4, 47.4, 190.4];

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0360"],
    address: "596 Cherry St",
    evidence: &[
        Evidence {
            what: "Blue front, width and roof heights",
            known: Known::Measured,
            from: "Macon-Bibb aerial 2025 and lidar 2019-20, notes/second-st-424.md",
        },
        Evidence {
            what: "Colors, windows, cornices and door number",
            known: Known::Seen,
            from: "June 2023 street view, notes/second-st-424.md",
        },
        Evidence {
            what: "Depth of 424 and invented laser tag lobby",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&Detail {
        at: vec2(42., 178.),
        open_ground: false,

        cellars: Vec::new,
        doors: || vec![door()],

        tops: || vec![(FRAME.rect(SAGE), 13.4), (FRAME.rect(BLUE), 8.4)],

        contents,
        ground,
    }),
    ..Parcel::EMPTY
};

/// The map joins the gabled neighbor to 596 on the lot line. Cut out only the measured overlap with 424.
pub fn fit_neighbor(points: &mut Vec<[f32; 2]>) {
    if points.first() == Some(&[56.9, 189.5]) && points.last() == Some(&[38.4, 189.6]) {
        points.pop();
        points.extend([[38.4, BLUE[3]], [BLUE[2], BLUE[3]], [BLUE[2], 189.55]]);
    }
}

fn door() -> Door {
    Door {
        id: DOOR,
        label: "424 Second Street",
        hinge: Vec3::new(AT.x, LEVEL, AT.y - 0.55),
        along: Vec2::Y,
        into: Vec2::X,
        width: 1.1,
        height: 2.25,
        mat: Mat::Trim,
        panes: ALL_GLASS + 1,
        open: false,
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(build);

fn build() -> Model {
    use Mat::*;
    let mut m = Model::default();
    let rect = |plan| FRAME.rect(plan);
    m.mass(Sage, Roof, Trim, rect(SAGE), -1., 13.15, 13.4);
    for z in [167.7, 170.7, 173.7, 176.7, 179.7, 182.7, 185.7] {
        for y in [5., 9.] {
            m.show(Glass, rect([38.35, z - 0.77, 38.41, z + 0.77]), y, y + 2.45);
            for h in [y - 0.1, y + 2.45] {
                m.show(Trim, rect([38.15, z - 0.96, 38.4, z + 0.96]), h, h + 0.17);
            }
            m.show(Trim, rect([38.3, z - 0.77, 38.36, z + 0.77]), y + 1.24, y + 1.31);
        }
        let low = if z > 182. { 0.25 } else { 1.55 };
        m.show(Glass, rect([38.34, z - 0.8, 38.4, z + 0.8]), low, 3.45);
        m.show(Trim, rect([38.22, z - 0.94, 38.4, z + 0.94]), 3.45, 3.59);
    }
    for z in [166.45, 181.1, 187.12] {
        for i in 0..24 {
            let y = 0.2 + i as f32 * 0.52;
            m.show(Trim, rect([38.29, z - 0.25, 38.4, z + 0.25]), y, y + 0.33);
        }
    }
    // Two shop doors, projecting courses and the stepped cap along Second Street.
    for z in [182.7, 185.7] {
        for dz in [-0.69, 0., 0.69] {
            m.show(Trim, rect([38.26, z + dz - 0.04, 38.34, z + dz + 0.04]), 0.25, 3.45);
        }
        m.show(Trim, rect([38.24, z - 0.76, 38.34, z + 0.76]), 2.69, 2.8);
        m.show(Metal, rect([38.2, z + 0.09, 38.34, z + 0.13]), 1.22, 1.6);
    }
    for (x, y) in [
        (38.19, 3.89),
        (38.25, 8.34),
        (38.23, 12.78),
        (38.11, 13.03),
        (37.98, 13.25),
    ] {
        m.show(Trim, rect([x, 166.2, 38.41, 187.4]), y, y + 0.14);
    }
    // Entry, two long walls, and the back of the invented lobby.
    m.wall(
        Slate,
        vec2(38.6, 187.4),
        vec2(38.6, 190.4),
        0.2,
        -1.,
        8.4,
        &[[0.95, 2.05, -1., LEVEL + 2.25]],
    );
    for z in [187.52, 190.28] {
        m.solid(Slate, rect([38.7, z - 0.12, 47.4, z + 0.12]), -1., 8.4);
    }
    m.solid(Slate, rect([44.4, 187.64, 47.4, 190.16]), -1., 8.4);
    m.floor(rect([38.5, 187.64, 44.4, 190.16]), LEVEL, 0.1, Charcoal, Slate);
    m.floor(rect(BLUE), 3.85, 0.18, Slate, Charcoal);
    m.floor(rect(BLUE), 8.3, 0.15, Roof, Slate);
    m.stops(&door(), true);
    for side in [-1., 1.] {
        let z = AT.y + 0.82 * side;
        m.show(Trim, rect([38.42, z - 0.26, 38.5, z + 0.26]), LEVEL, 3.25);
        m.show(Glass, rect([38.41, z - 0.14, 38.42, z + 0.14]), 1.1, 2.68);
    }
    m.show(Trim, rect([38.42, 188.35, 38.5, 189.45]), 2.71, 3.25);
    m.show(Glass, rect([38.4, 188.44, 38.42, 189.36]), 2.82, 3.16);
    for y in [3.54, 8.18] {
        m.show(Trim, rect([38.29, 187.4, 38.51, 190.4]), y, y + 0.17);
        for i in 0..9 {
            let z = 187.57 + i as f32 * 0.33;
            m.show(Trim, rect([38.32, z - 0.07, 38.48, z + 0.07]), y - 0.21, y);
        }
    }
    m.show(Glass, rect([38.45, 188.15, 38.5, 189.65]), 4.25, 6.55);
    for z in [188.15, 188.525, 188.9, 189.275, 189.65] {
        m.show(Trim, rect([38.39, z - 0.023, 38.46, z + 0.023]), 4.25, 6.55);
    }
    for y in [4.25, 4.82, 5.4, 5.98, 6.55] {
        m.show(Trim, rect([38.36, 188.1, 38.46, 189.7]), y, y + 0.055);
    }
    for x in [39.6, 41.1, 42.5, 43.9, 45.3, 46.6] {
        m.show(Metal, rect([x - 0.45, 189.05, x + 0.45, 189.95]), 8.3, 8.94);
        m.show(Charcoal, round(vec2(x, 189.5), 0.35, 16), 8.94, 8.97);
        m.show(Metal, round(vec2(x, 189.5), 0.09, 8), 8.97, 9.);
        for dz in [-0.24, -0.12, 0., 0.12, 0.24] {
            m.show(Metal, rect([x - 0.33, 189.49 + dz, x + 0.33, 189.51 + dz]), 8.97, 8.99);
        }
    }
    // The rain head and downspout curve left from the upper window.
    m.show(Metal, rect([38.18, 187.53, 38.31, 187.67]), 0.25, 7.58);
    m.show(Metal, rect([38.18, 187.53, 38.31, 188.24]), 7.45, 7.58);
    m.show(Charcoal, rect([38.11, 188.04, 38.43, 188.37]), 7.53, 7.85);
    for z in [181.6, 182.34, 183.08] {
        m.show(RedCloth, rect([37.61, z - 0.31, 38.25, z + 0.31]), 0.34, 1.29);
        m.show(Charcoal, rect([37.58, z - 0.33, 38.28, z + 0.33]), 1.29, 1.36);
    }
    m.show(Yellow, rect([38.12, 175.78, 38.36, 177.02]), 0.28, 2.58);
    m.show(Charcoal, rect([38.08, 175.97, 38.13, 176.83]), 1., 1.92);
    for z in [175.34, 177.45] {
        m.show(Metal, rect([38.17, z - 0.18, 38.4, z + 0.18]), 2.18, 2.31);
    }
    m.show(Trim, rect([37.66, 184.52, 38.4, 186.92]), 3.6, 3.76);
    m.show(Metal, rect([35.14, 194.54, 35.26, 194.66]), 0.18, 1.45);
    m.show(Charcoal, rect([35.08, 194.48, 35.32, 194.72]), 1.45, 1.77);
    m.show(Metal, rect([35.25, 194.05, 35.35, 194.15]), 0.18, 1.17);
    m
}

// Positions along the curb are approximate. See the June 2023 photograph in the survey note.
fn ground(s: &mut Scene, tile: IVec2) {
    use Mat::*;
    s.lay(tile, RedPaver, &rect([35., 166.2, 35.45, 190.4]), 3);
    for z in [181., 187.4, 190.2] {
        s.lay(tile, RedPaver, &rect([35.45, z, 38.4, z + 0.18]), 3);
    }
    s.lay(tile, Mulch, &rect([35., 177.4, 36.3, 179.5]), 4);
    s.lay(tile, Mulch, &rect([35., 190.6, 36.1, 191.7]), 4);
    s.lay(
        tile,
        Concrete,
        &[[34.3, 184.6], [35.8, 185.2], [35.8, 186.4], [34.3, 187.]],
        4,
    );
    s.lay(tile, RedPaver, &rect([34.4, 185.2, 35., 186.4]), 5);
    s.lay(tile, YellowPaint, &rect([38.02, 188.38, 38.48, 189.42]), 5);

    // The striped aisle and wheelchair symbol on the street.
    for z in [187.3, 191.4, 193.] {
        s.lay_path(tile, WhitePaint, &[vec2(31.35, z), vec2(33.95, z)], 0.09, 6);
    }
    for i in 0..4 {
        let x = 31.4 + i as f32 * 0.57;
        s.lay_path(tile, WhitePaint, &[vec2(x, 191.44), vec2(x + 0.72, 192.96)], 0.09, 6);
    }
    let center = vec2(32.6, 189.8);
    let wheel: Vec<_> = (0..=16)
        .map(|i| center + Vec2::from_angle(0.3 + i as f32 * 0.3) * 0.4)
        .collect();
    s.lay_path(tile, WhitePaint, &wheel, 0.085, 6);
    s.lay(tile, WhitePaint, &round(center + vec2(-0.1, -0.77), 0.13, 12), 6);
    let seat = [(-0.1, -0.57), (0., -0.1), (0.45, -0.1), (0.6, 0.23), (0.77, 0.17)];
    s.lay_path(tile, WhitePaint, &seat.map(|(x, z)| center + vec2(x, z)), 0.1, 6);
}

fn contents(s: &mut Scene) {
    young_tree(s, vec2(35.62, 178.4), 5.2, Mat::DarkLeaf);
    young_tree(s, vec2(35.55, 191.15), 4.6, Mat::FreshLeaf);
    for z in [177.76, 178.04, 178.86, 179.23] {
        shrub(s, vec2(35.64, z), 0.42, Mat::FreshLeaf);
    }
    MODEL.draw(s);
    const CHERRY: StreetFront = StreetFront {
        line: [vec2(47.4, 166.2), vec2(38.4, 166.2)],
        depth: 21.2,
        storeys: 3,
        wall: Mat::Sage,
        base: Mat::Sage,
        trim: Mat::Trim,
        windows: Windows::Arched,
        count: 4,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    };
    s.street_front(&CHERRY, Vec3::new(42.9, 0., 166.2), Vec3::NEG_X, Vec3::NEG_Z, 9., 13.4);
    for i in 0..20 {
        let point = |k: i32| {
            let (a, b) = (std::f32::consts::TAU * k as f32 / 20.).sin_cos();
            Vec3::new(35.3, 1.12 + 0.31 * a, 194.1 + 0.31 * b)
        };
        let (a, b) = (point(i), point(i + 1));
        s.mat(Mat::Metal).tilted_block(
            (a + b) / 2.,
            (b - a).normalize(),
            Vec3::X,
            Vec3::new(a.distance(b), 0.04, 0.04),
        );
    }
    let at = |angle: f32, radius: f32| Vec3::new(38.38, 6.55 + radius * angle.sin(), AT.y + radius * angle.cos());
    for i in 0..24 {
        let a = std::f32::consts::PI * i as f32 / 24.;
        let b = a + std::f32::consts::PI / 24.;
        s.mat(Mat::Glass)
            .triangle([at(a, 0.), at(a, 0.75), at(b, 0.75)], Vec3::NEG_X);
        s.mat(Mat::Trim)
            .quad([at(a, 0.75), at(b, 0.75), at(b, 0.91), at(a, 0.91)], Vec3::NEG_X);
    }
}
