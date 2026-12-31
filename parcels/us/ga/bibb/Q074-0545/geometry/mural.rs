//! An original breakfast mural. Sunrise over a stack of pancakes and a cup of cocoa.
use crate::city::world::art::Shape::{self, Ellipse, Line, Poly, Text};

pub const SIZE: [f32; 2] = [2070.0, 750.0];

pub fn mural() -> Vec<Shape> {
    let mut art = vec![Shape::rect(0x223e52, [0., 0., 2070., 750.])];
    for i in 0..16 {
        let ray = |t: f32| {
            let (x, y) = (std::f32::consts::PI * (i as f32 + t) / 16.).sin_cos();
            [520. + y * 740., 620. - x * 740.]
        };
        art.push(Poly(0x326464, vec![[520., 620.], ray(0.), ray(0.65)]));
    }
    art.extend([
        Ellipse(0xf8bb55, [520., 435.], [300., 300.], 0.),
        Shape::rect(0x173040, [0., 590., 2070., 750.]),
        Ellipse(0xfaf0d6, [520., 600.], [450., 90.], 0.),
        Ellipse(0x7dbeb0, [520., 590.], [385., 67.], 0.),
    ]);
    for i in 0..4 {
        let y = 545. - 52. * i as f32;
        art.push(Ellipse(0xab5032, [520., y], [298., 90.], 0.));
        art.push(Ellipse(0xf4af62, [520., y - 28.], [298., 90.], 0.));
    }
    art.push(Poly(
        0xffed99,
        vec![[400., 365.], [480., 318.], [650., 345.], [570., 397.]],
    ));
    art.push(Text(0xffefd6, "BREAKFAST", [1500., 150.], 16.));
    art.push(Ellipse(0xffefd6, [1680., 485.], [106., 87.], 0.));
    art.push(Ellipse(0x223e52, [1680., 485.], [65., 54.], 0.));
    art.push(Ellipse(0x76beaa, [1460., 422.], [225., 207.], 0.));
    art.push(Shape::rect(0x223e52, [1225., 220., 1690., 412.]));
    art.push(Ellipse(0xffefd6, [1460., 412.], [225., 43.], 0.));
    art.push(Ellipse(0x713e30, [1460., 412.], [198., 29.], 0.));
    for x in [1380., 1460., 1540.] {
        art.push(Line(
            0xffefd6,
            14.,
            vec![[x, 376.], [x + 19., 339.], [x - 9., 294.], [x, 259.]],
        ));
    }
    art
}
