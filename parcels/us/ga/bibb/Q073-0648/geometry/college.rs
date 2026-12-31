// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! College Street end of Washington Park. Heights and small offsets estimated from the December walk.
//! The pale arc in the survey is a sign with a name on both sides (6838 and 6839).
use super::*;
use crate::shapes::{
    Face,
    Ink::{C, M},
    bar, slab,
};

const ARC: [Vec2; 4] = [
    vec2(-891.3, 422.3),
    vec2(-890.8, 423.6),
    vec2(-890.0, 424.8),
    vec2(-889.0, 425.8),
];
const BEAR: Vec2 = vec2(-893.8, 408.2);
const BOARD: Vec2 = vec2(-901.6, 400.0);
const BIN: Vec2 = vec2(-903.3, 398.4);
const ALONG: Vec2 = vec2(0.31, 0.951);
const LIGHTS: [Vec2; 4] = [
    vec2(-892.6, 424.5),
    vec2(-891.5, 426.1),
    vec2(-889.3, 422.2),
    vec2(-888.2, 423.8),
];

pub(super) fn build(m: &mut Model) {
    let y = map::ground(ARC[1].lerp(ARC[2], 0.5));
    for w in ARC.windows(2) {
        let v = (w[1] - w[0]).normalize() * 0.035;
        m.solid(
            Mat::RealRubble,
            Model::band(w[0] - v, w[1] + v, 0.46),
            y - 0.45,
            y + 1.34,
        );
        for (bottom, top, width) in [(-0.5, 0.14, 0.65), (1.34, 1.43, 0.62)] {
            m.show(
                Mat::RealConcrete,
                Model::band(w[0] - v, w[1] + v, width),
                y + bottom,
                y + top,
            );
        }
    }
    m.group("college-bear");
    let y = map::ground(BEAR);
    m.solid(
        Mat::RealConcrete,
        Model::band(BEAR - ALONG * 0.48, BEAR + ALONG * 0.48, 0.92),
        y - 0.25,
        y + 0.09,
    );
    m.edge(BEAR - ALONG * 0.34, BEAR + ALONG * 0.34, 0.68, y, y + 1.88);
    let y = map::ground(BOARD);
    m.edge(
        BOARD - ALONG * 0.69,
        BOARD + ALONG * 0.69,
        0.12,
        y - 0.3,
        y + 2.08,
    );
    let y = map::ground(BIN);
    m.edge(
        BIN - ALONG * 0.27,
        BIN + ALONG * 0.27,
        0.52,
        y - 0.2,
        y + 1.12,
    );
}

// 6838–39. The same character spacing continues across each bend.
// The inner face is shorter than the outer one at both joints.
const DOT: f32 = 0.046;
const INK: f32 = 0.272;

fn panels(y: f32, side: f32) -> [(Face, &'static str, f32, f32); 3] {
    let face = |i: usize| {
        let p = ARC[i].lerp(ARC[i + 1], 0.5);
        let dir = (ARC[i + 1] - ARC[i]).normalize().perp() * side;
        Face::new(Vec3::new(p.x, y, p.y), Vec3::new(dir.x, 0., dir.y))
    };
    let center = face(1);
    [0, 1, 2].map(|part| {
        let i = if side > 0.0 { part } else { 2 - part };
        let f = face(i);
        // Project the next letter center beyond either end of NGTON onto
        // its neighbor. Two more advances put us at that panel's middle.
        let advance = (part as f32 - 1.0) * 6.0 * DOT;
        let next = center.p(3.0 * advance, 0., INK);
        let middle = (next - f.at).dot(f.right) + 2.0 * advance;
        let half = ARC[i].distance(ARC[i + 1]) * 0.5 + 0.07;
        (f, ["WASHI", "NGTON", " PARK"][part], middle, half)
    })
}

#[test]
fn washington_has_one_letter_pitch_on_both_faces() {
    for side in [-1.0, 1.0] {
        let mut centers = Vec::new();
        let mut text = String::new();
        for (f, name, middle, half) in panels(0., side) {
            text.push_str(name);
            for (i, c) in name.chars().enumerate() {
                let x = middle + (i as f32 - 2.0) * 6.0 * DOT;
                let radius = (if c == 'I' { 1.5 } else { 2.5 }) * DOT;
                if c != ' ' {
                    assert!(x.abs() + radius < half - 0.012);
                }
                centers.push(f.p(x, 0., INK));
            }
        }
        assert_eq!(text, "WASHINGTON PARK");
        for pair in centers.windows(2) {
            assert!((pair[0].distance(pair[1]) - 6.0 * DOT).abs() < 0.006);
        }
    }
}

pub(super) fn draw(s: &mut Scene) {
    let y = map::ground(ARC[1].lerp(ARC[2], 0.5));
    for side in [-1.0, 1.0] {
        for (f, name, middle, half) in panels(y, side) {
            slab(s, C(0x52483d), f, [-half, half], [0.47, 1.01], [0.22, 0.25]);
            slab(
                s,
                M(Mat::FloodlitStone),
                f,
                [0.012 - half, half - 0.012],
                [0.49, 0.99],
                [0.25, 0.265],
            );
            s.letters(
                Mat::Charcoal,
                name,
                f.p(middle, 0.74, INK),
                f.right,
                f.out,
                DOT,
            );
        }
    }
    for p in LIGHTS {
        // Two floods face each panel (6838–39). Wrap the lens toward
        // the lettering so its lit edge is visible above the housing.
        let way = ARC[1].lerp(ARC[2], 0.5) - p;
        let f = Face::new(up(p, 0.), Vec3::new(way.x, 0., way.y));
        slab(
            s,
            M(Mat::Metal),
            f,
            [-0.023, 0.023],
            [-0.12, 0.23],
            [-0.022, 0.022],
        );
        slab(
            s,
            M(Mat::Charcoal),
            f,
            [-0.105, 0.105],
            [0.21, 0.34],
            [-0.08, 0.08],
        );
        slab(
            s,
            M(Mat::LampPale),
            f,
            [-0.09, 0.09],
            [0.222, 0.329],
            [0.08, 0.085],
        );
        slab(
            s,
            M(Mat::LampPale),
            f,
            [-0.09, 0.09],
            [0.34, 0.346],
            [0.04, 0.079],
        );
    }
    s.group("college-bear");
    bear(s);
    s.group("college-directory");
    directory(s);
}

// 6840–45. A standing bear in a patchwork coat, on a green plinth. Original colors and pattern.
fn bear(s: &mut Scene) {
    let f = Face::new(up(BEAR, 0.09), Vec3::new(-0.95, 0., 0.31));
    slab(s, C(0x246651), f, [-0.38, 0.38], [0., 0.055], [-0.31, 0.31]);
    let mut oval = |color, x, y, z, a, b, c| {
        s.tinted(color, |batch| batch.tuft(f.p(x, y, z), Vec3::new(a, b, c)))
    };
    for side in [-1., 1.] {
        oval(0x254a45, side * 0.18, 0.34, 0., 0.17, 0.36, 0.155);
        oval(0x142926, side * 0.18, 0.13, 0.11, 0.21, 0.105, 0.15);
        oval(0x225c59, side * 0.34, 1.03, 0.08, 0.17, 0.34, 0.12);
        oval(0x192e29, side * 0.18, 1.72, -0.04, 0.073, 0.086, 0.079);
    }
    oval(0x23645f, 0., 0.86, 0., 0.34, 0.6, 0.39);
    oval(0xebdec6, 0., 1.48, 0., 0.235, 0.27, 0.249);
    oval(0xe0c49d, 0., 1.43, 0.182, 0.17, 0.106, 0.13);
    oval(0x142422, 0., 1.47, 0.33, 0.048, 0.044, 0.067);
    for side in [-1., 1.] {
        oval(0x141716, side * 0.1, 1.56, 0.205, 0.034, 0.033, 0.03);
    }
    for i in 0..42 {
        let angle = i as f32 * 2.4;
        let h = (i as f32 - 20.5) / 24.;
        let scale = (1. - h * h).sqrt();
        oval(
            [0xebca63, 0xb34239, 0x9bbdc4, 0xe4ddc6, 0x183d55][i % 5],
            0.36 * scale * angle.cos(),
            0.86 + h * 0.6,
            0.32 * scale * angle.sin(),
            0.085,
            0.072,
            0.085,
        );
    }
}

fn directory(s: &mut Scene) {
    let out = Vec3::new(-ALONG.y, 0., ALONG.x);
    let f = Face::new(up(BOARD, 0.), out);
    let frame = M(Mat::Metal);
    for x in [-0.65, 0.65] {
        slab(
            s,
            frame,
            f,
            [x - 0.035, x + 0.035],
            [-0.32, 2.08],
            [-0.04, 0.04],
        );
    }
    slab(s, frame, f, [-0.63, 0.63], [0.62, 2.03], [-0.045, 0.045]);
    slab(
        s,
        C(0xf1ead5),
        f,
        [-0.58, 0.58],
        [0.67, 1.98],
        [0.045, 0.05],
    );
    // Original schematic, with the river at top right and a diagonal street grid.
    bar(
        s,
        C(0x589ab2),
        f,
        [0.22, 1.94],
        [0.54, 1.55],
        0.06,
        [0.05, 0.052],
    );
    for (x, y) in [(-0.35, 1.14), (0.17, 1.41), (-0.11, 1.25)] {
        slab(
            s,
            C(0x97b46b),
            f,
            [x - 0.1, x + 0.1],
            [y - 0.065, y + 0.065],
            [0.05, 0.053],
        );
    }
    for i in 0..7 {
        let t = i as f32 * 0.106;
        bar(
            s,
            C(0xb39673),
            f,
            [-0.54, 0.99 + t],
            [0.28, 0.73 + t],
            0.013,
            [0.054, 0.056],
        );
        bar(
            s,
            C(0xb39673),
            f,
            [-0.37 + t, 0.79],
            [-0.05 + t, 1.6],
            0.013,
            [0.056, 0.058],
        );
    }
    let title = "AREA MAP";
    s.letters(
        Mat::Charcoal,
        title,
        f.p(-0.17, 1.83, 0.06),
        f.right,
        f.out,
        0.01,
    );
    slab(
        s,
        C(0xad3323),
        f,
        [-0.21, -0.16],
        [1.18, 1.23],
        [0.058, 0.063],
    );
    s.group("college-bin");
    let f = Face::new(up(BIN, 0.), out);
    slab(
        s,
        C(0x474443),
        f,
        [-0.27, 0.27],
        [-0.15, 0.82],
        [-0.26, 0.26],
    );
    slab(s, frame, f, [-0.27, 0.27], [0.82, 1.06], [-0.26, 0.18]);
    for x in [-0.245, 0.245] {
        slab(
            s,
            C(0x474443),
            f,
            [x - 0.025, x + 0.025],
            [0.82, 1.06],
            [0.18, 0.26],
        );
    }
    slab(
        s,
        C(0x565351),
        f,
        [-0.28, 0.28],
        [1.06, 1.12],
        [-0.27, 0.27],
    );
}
