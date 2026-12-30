//! The mural on the parking lot side of H&H, painted by Steven Teller in 2021 and 2022: Inez Hill and
//! Louise Hudson, the Allman Brothers Band at their table, and a guitarist's hands on a gold Les Paul,
//! among peonies and mushrooms.
//!
//! It is redrawn here by eye as flat shapes, over a photo of it squared up, at 100 pixels a metre. It is a
//! likeness, not a copy: no photo is in the game.

use std::f32::consts::TAU;

use crate::city::world::art::{Rgb, Shape};

pub const SIZE: [f32; 2] = [2070.0, 750.0];

/// The corners of a polygon.
fn poly(colour: Rgb, points: &[[f32; 2]]) -> Shape {
    Shape::Poly(colour, points.to_vec())
}

fn line(colour: Rgb, width: f32, points: &[[f32; 2]]) -> Shape {
    Shape::Line(colour, width, points.to_vec())
}

fn oval(colour: Rgb, x: f32, y: f32, rx: f32, ry: f32) -> Shape {
    Shape::Ellipse(colour, [x, y], [rx, ry], 0.0)
}

/// A peony: rings of petals, light at their tips, round a few stamens.
fn peony(shapes: &mut Vec<Shape>, x: f32, y: f32, radius: f32, [shade, petal, light]: [Rgb; 3]) {
    shapes.push(oval(shade, x, y, radius, radius * 0.94));
    for (ring, count, turn) in [(0.72, 9, 0.0), (0.46, 7, 0.4), (0.2, 5, 0.9)] {
        for i in 0..count {
            let angle = turn + TAU * i as f32 / count as f32;
            let at = [x + angle.cos() * radius * ring, y + angle.sin() * radius * ring];
            let size = [radius * 0.3, radius * 0.19];
            shapes.push(Shape::Ellipse(light, at, size, angle.to_degrees() + 90.0));
            let inner = [
                x + angle.cos() * radius * (ring - 0.07),
                y + angle.sin() * radius * (ring - 0.07),
            ];
            shapes.push(Shape::Ellipse(
                petal,
                inner,
                [size[0] * 0.92, size[1] * 0.8],
                angle.to_degrees() + 90.0,
            ));
        }
    }
    for i in 0..6 {
        let angle = TAU * i as f32 / 6.0;
        shapes.push(oval(
            0xd9a02c,
            x + angle.cos() * radius * 0.1,
            y + angle.sin() * radius * 0.1,
            radius * 0.03,
            radius * 0.03,
        ));
    }
}

/// The underside of a mushroom cap: gills out from its stem.
fn mushroom(shapes: &mut Vec<Shape>, x: f32, y: f32, rx: f32, ry: f32) {
    shapes.push(oval(0xb85414, x, y, rx, ry));
    shapes.push(oval(0xd97a1e, x, y, rx * 0.92, ry * 0.9));
    let stem = [x, y + ry * 0.55];
    for i in 0..22 {
        let angle = TAU * i as f32 / 22.0;
        let end = [x + angle.cos() * rx * 0.9, y + angle.sin() * ry * 0.88];
        shapes.push(line(0x8c3410, 5.0, &[stem, end]));
        shapes.push(line(0xf0a63c, 3.0, &[stem, [end[0] + 6.0, end[1] + 4.0]]));
    }
    shapes.push(oval(0x6e2a12, stem[0], stem[1], rx * 0.13, ry * 0.13));
}

/// A face with its eyes, nose and mouth, lit from the right.
fn face(shapes: &mut Vec<Shape>, x: f32, y: f32, rx: f32, ry: f32, [skin, light, shade]: [Rgb; 3]) {
    shapes.push(oval(skin, x, y, rx, ry));
    shapes.push(oval(light, x + rx * 0.3, y + ry * 0.1, rx * 0.42, ry * 0.55));
    shapes.push(oval(skin, x + rx * 0.08, y + ry * 0.12, rx * 0.3, ry * 0.42));
    for side in [-0.42, 0.38] {
        shapes.push(line(
            shade,
            ry * 0.09,
            &[
                [x + rx * (side - 0.22), y - ry * 0.24],
                [x + rx * (side + 0.22), y - ry * 0.27],
            ],
        ));
        shapes.push(oval(0x2a0c10, x + rx * side, y - ry * 0.1, rx * 0.13, ry * 0.055));
    }
    shapes.push(line(
        shade,
        rx * 0.1,
        &[
            [x, y - ry * 0.08],
            [x - rx * 0.1, y + ry * 0.22],
            [x + rx * 0.1, y + ry * 0.25],
        ],
    ));
    shapes.push(line(
        shade,
        ry * 0.1,
        &[
            [x - rx * 0.34, y + ry * 0.47],
            [x + rx * 0.02, y + ry * 0.52],
            [x + rx * 0.36, y + ry * 0.45],
        ],
    ));
}

/// The band's name, in the curling script of their record sleeves.
fn lettering(shapes: &mut Vec<Shape>) {
    let green = 0xc4e85a;
    let mut write = |width: f32, points: &[[f32; 2]]| shapes.push(line(green, width, points));
    // The.
    write(7.0, &[[152.0, 30.0], [178.0, 24.0]]);
    write(7.0, &[[165.0, 27.0], [160.0, 48.0]]);
    write(6.0, &[[176.0, 30.0], [173.0, 48.0], [182.0, 40.0], [184.0, 50.0]]);
    // Allman.
    write(
        14.0,
        &[
            [72.0, 122.0],
            [92.0, 70.0],
            [122.0, 42.0],
            [128.0, 72.0],
            [118.0, 128.0],
        ],
    );
    write(9.0, &[[58.0, 96.0], [76.0, 126.0], [106.0, 134.0]]);
    write(8.0, &[[84.0, 94.0], [130.0, 88.0]]);
    write(9.0, &[[146.0, 52.0], [136.0, 104.0], [146.0, 108.0]]);
    write(9.0, &[[167.0, 56.0], [158.0, 106.0], [169.0, 108.0]]);
    write(
        9.0,
        &[
            [182.0, 106.0],
            [190.0, 74.0],
            [197.0, 92.0],
            [207.0, 70.0],
            [205.0, 104.0],
            [218.0, 76.0],
            [222.0, 102.0],
        ],
    );
    write(
        8.0,
        &[
            [252.0, 76.0],
            [232.0, 82.0],
            [234.0, 101.0],
            [252.0, 84.0],
            [252.0, 103.0],
            [262.0, 98.0],
        ],
    );
    write(
        9.0,
        &[
            [270.0, 102.0],
            [276.0, 70.0],
            [278.0, 84.0],
            [294.0, 68.0],
            [290.0, 100.0],
            [305.0, 92.0],
        ],
    );
    // Brothers.
    write(12.0, &[[115.0, 138.0], [103.0, 196.0]]);
    write(
        9.0,
        &[
            [96.0, 148.0],
            [146.0, 128.0],
            [144.0, 150.0],
            [114.0, 164.0],
            [142.0, 164.0],
            [132.0, 188.0],
            [98.0, 196.0],
        ],
    );
    write(8.0, &[[156.0, 176.0], [163.0, 150.0], [164.0, 162.0], [178.0, 148.0]]);
    write(
        8.0,
        &[
            [186.0, 150.0],
            [178.0, 170.0],
            [190.0, 174.0],
            [198.0, 156.0],
            [186.0, 150.0],
        ],
    );
    write(8.0, &[[214.0, 130.0], [204.0, 172.0]]);
    write(6.0, &[[200.0, 148.0], [226.0, 142.0]]);
    write(
        8.0,
        &[
            [236.0, 126.0],
            [224.0, 170.0],
            [236.0, 148.0],
            [246.0, 146.0],
            [240.0, 166.0],
        ],
    );
    write(
        8.0,
        &[
            [254.0, 158.0],
            [272.0, 148.0],
            [264.0, 142.0],
            [252.0, 156.0],
            [258.0, 170.0],
            [274.0, 162.0],
        ],
    );
    write(8.0, &[[284.0, 168.0], [290.0, 142.0], [292.0, 154.0], [304.0, 140.0]]);
    write(
        8.0,
        &[
            [332.0, 118.0],
            [308.0, 130.0],
            [322.0, 144.0],
            [318.0, 160.0],
            [296.0, 166.0],
        ],
    );
}

/// Inez Hill, to the left, and Louise Hudson, with her arms folded.
fn cooks(shapes: &mut Vec<Shape>) {
    let flowers = [0x8a4a96, 0xd69ad2, 0xf2d4ee];
    for (x, y, r) in [
        (30.0, 370.0, 75.0),
        (20.0, 490.0, 90.0),
        (45.0, 640.0, 110.0),
        (430.0, 420.0, 95.0),
        (490.0, 540.0, 105.0),
        (465.0, 690.0, 100.0),
        (350.0, 340.0, 70.0),
    ] {
        peony(shapes, x, y, r, flowers);
    }
    // Inez Hill: short hair, round glasses.
    shapes.push(oval(0x86241c, 118.0, 265.0, 82.0, 98.0));
    shapes.push(oval(0xa83418, 108.0, 238.0, 58.0, 52.0));
    shapes.push(poly(
        0xc8480e,
        &[
            [60.0, 400.0],
            [115.0, 370.0],
            [190.0, 385.0],
            [230.0, 470.0],
            [200.0, 560.0],
            [50.0, 560.0],
            [25.0, 470.0],
        ],
    ));
    shapes.push(poly(
        0xf08c14,
        &[
            [65.0, 430.0],
            [130.0, 395.0],
            [160.0, 460.0],
            [120.0, 540.0],
            [55.0, 520.0],
        ],
    ));
    face(shapes, 124.0, 302.0, 55.0, 75.0, [0xb8420f, 0xd8681a, 0x6c1a10]);
    shapes.push(line(0xf6e2b0, 8.0, &[[108.0, 338.0], [138.0, 336.0]]));
    for x in [100.0, 148.0] {
        shapes.push(line(
            0x5a1a14,
            3.0,
            &[
                [x - 18.0, 286.0],
                [x - 10.0, 300.0],
                [x + 10.0, 300.0],
                [x + 18.0, 286.0],
                [x + 8.0, 277.0],
                [x - 10.0, 277.0],
                [x - 18.0, 286.0],
            ],
        ));
    }
    // Louise Hudson: a full head of hair, a wide smile, a yellow and white blouse.
    shapes.push(oval(0x4c1424, 298.0, 220.0, 108.0, 122.0));
    shapes.push(oval(0x6c1c24, 320.0, 190.0, 72.0, 72.0));
    shapes.push(poly(
        0x8c2410,
        &[[245.0, 345.0], [350.0, 345.0], [365.0, 440.0], [235.0, 440.0]],
    ));
    shapes.push(poly(
        0xe8900e,
        &[
            [150.0, 440.0],
            [235.0, 378.0],
            [290.0, 465.0],
            [362.0, 372.0],
            [455.0, 425.0],
            [470.0, 560.0],
            [420.0, 750.0],
            [95.0, 750.0],
            [110.0, 570.0],
        ],
    ));
    shapes.push(poly(
        0xfcc822,
        &[
            [150.0, 450.0],
            [232.0, 400.0],
            [258.0, 500.0],
            [215.0, 600.0],
            [135.0, 560.0],
        ],
    ));
    shapes.push(poly(
        0xfff0c0,
        &[
            [300.0, 455.0],
            [368.0, 388.0],
            [446.0, 432.0],
            [462.0, 540.0],
            [420.0, 570.0],
            [390.0, 470.0],
            [320.0, 500.0],
        ],
    ));
    shapes.push(poly(
        0xf6b020,
        &[
            [300.0, 500.0],
            [388.0, 480.0],
            [420.0, 580.0],
            [360.0, 640.0],
            [280.0, 600.0],
        ],
    ));
    for (x, y) in [(330.0, 425.0), (375.0, 415.0), (415.0, 455.0), (430.0, 505.0)] {
        shapes.push(oval(0xfff8e4, x, y, 20.0, 14.0));
    }
    shapes.push(line(0x7a2a10, 6.0, &[[235.0, 385.0], [288.0, 465.0], [355.0, 380.0]]));
    face(shapes, 292.0, 285.0, 68.0, 90.0, [0xb03410, 0xd85a14, 0x641410]);
    shapes.push(poly(
        0xfff6dc,
        &[
            [260.0, 318.0],
            [292.0, 326.0],
            [334.0, 314.0],
            [316.0, 340.0],
            [284.0, 344.0],
        ],
    ));
    shapes.push(line(0x8a2410, 3.0, &[[262.0, 330.0], [330.0, 324.0]]));
    // Her chain and its tassel.
    shapes.push(line(0x8a4410, 4.0, &[[262.0, 420.0], [232.0, 470.0]]));
    for x in [222.0, 230.0, 238.0] {
        shapes.push(line(0xb87014, 4.0, &[[232.0, 478.0], [x, 545.0]]));
    }
    // Arms folded.
    shapes.push(poly(
        0x9c1c10,
        &[
            [35.0, 525.0],
            [105.0, 515.0],
            [130.0, 590.0],
            [300.0, 590.0],
            [385.0, 630.0],
            [300.0, 690.0],
            [70.0, 665.0],
            [20.0, 600.0],
        ],
    ));
    shapes.push(poly(
        0xc23a0c,
        &[
            [455.0, 575.0],
            [470.0, 625.0],
            [430.0, 690.0],
            [300.0, 715.0],
            [170.0, 690.0],
            [185.0, 640.0],
            [330.0, 625.0],
            [405.0, 570.0],
        ],
    ));
    shapes.push(poly(
        0xe46a10,
        &[
            [440.0, 590.0],
            [455.0, 640.0],
            [425.0, 675.0],
            [350.0, 690.0],
            [405.0, 620.0],
        ],
    ));
    shapes.push(line(0x6a1008, 5.0, &[[130.0, 590.0], [300.0, 600.0], [380.0, 630.0]]));
    for y in [628.0, 646.0, 663.0, 678.0] {
        shapes.push(line(0xd0480c, 13.0, &[[105.0, y], [195.0, y + 8.0]]));
    }
}

/// One of the band at the table: long hair, a face bent over supper, and a shirt.
fn player(shapes: &mut Vec<Shape>, [x, y]: [f32; 2], lean: f32, [hair, skin, shirt]: [Rgb; 3], beard: bool) {
    shapes.push(poly(
        shirt,
        &[
            [x - 85.0, y + 110.0],
            [x - 40.0, y + 65.0],
            [x + 45.0, y + 68.0],
            [x + 88.0, y + 120.0],
            [x + 80.0, y + 215.0],
            [x - 80.0, y + 215.0],
        ],
    ));
    shapes.push(oval(hair, x, y + 8.0, 58.0, 74.0));
    shapes.push(poly(
        hair,
        &[
            [x - 56.0, y],
            [x - 68.0, y + 105.0],
            [x - 30.0, y + 118.0],
            [x + 20.0, y + 40.0],
            [x + 56.0, y],
            [x + 66.0, y + 100.0],
            [x + 30.0, y + 112.0],
        ],
    ));
    face(shapes, x + lean, y + 22.0, 30.0, 45.0, [skin, 0xe0641a, 0x541014]);
    shapes.push(line(
        hair,
        16.0,
        &[
            [x + lean - 36.0, y - 6.0],
            [x + lean, y - 28.0],
            [x + lean + 34.0, y - 2.0],
        ],
    ));
    if beard {
        shapes.push(poly(
            hair,
            &[
                [x + lean - 26.0, y + 44.0],
                [x + lean, y + 52.0],
                [x + lean + 26.0, y + 42.0],
                [x + lean + 14.0, y + 80.0],
                [x + lean - 12.0, y + 82.0],
            ],
        ));
    }
}

/// The band at a table of soul food.
fn band(shapes: &mut Vec<Shape>) {
    peony(shapes, 790.0, 30.0, 120.0, [0x7a4a8c, 0xc08ac4, 0xe4c4e2]);
    peony(shapes, 1065.0, 60.0, 135.0, [0x4a6a8c, 0x9cb4c8, 0xd0dce8]);
    for (colour, x) in [
        (0xc03420, 535.0),
        (0xe08a1c, 585.0),
        (0xf0e4c0, 635.0),
        (0x2a80a0, 660.0),
    ] {
        shapes.push(Shape::rect(colour, [x, 0.0, x + 45.0, 120.0]));
    }
    player(shapes, [478.0, 130.0], 18.0, [0x68141c, 0xc8440e, 0xb03010], false);
    player(shapes, [545.0, 112.0], 6.0, [0x7c1c18, 0xd04c0e, 0xd8540e], true);
    player(shapes, [668.0, 118.0], -4.0, [0x561220, 0xc84a0e, 0x3c1430], true);
    player(shapes, [815.0, 102.0], 14.0, [0x741a1c, 0xc4400e, 0x4a1832], false);
    player(shapes, [925.0, 85.0], -6.0, [0xa8300c, 0xc4440e, 0x6c1c24], false);
    player(shapes, [1060.0, 112.0], 8.0, [0x45101e, 0xb4360e, 0x84201c], false);
    // The table and what is on it.
    shapes.push(poly(
        0x8c1c1c,
        &[[470.0, 340.0], [1090.0, 300.0], [1110.0, 420.0], [520.0, 470.0]],
    ));
    shapes.push(line(
        0xe0580e,
        14.0,
        &[[520.0, 400.0], [700.0, 425.0], [900.0, 430.0], [1090.0, 385.0]],
    ));
    for (x, y, r) in [
        (575.0, 360.0, 62.0),
        (690.0, 385.0, 78.0),
        (855.0, 395.0, 66.0),
        (970.0, 372.0, 52.0),
    ] {
        shapes.push(oval(0xd4500e, x, y, r, r * 0.3));
        shapes.push(oval(0xf07c14, x - 8.0, y - 6.0, r * 0.66, r * 0.2));
        shapes.push(oval(0x9a2c0e, x + 10.0, y - 10.0, r * 0.3, r * 0.14));
    }
    for x in [640.0, 752.0, 772.0, 910.0] {
        shapes.push(line(0xe8681a, 15.0, &[[x, 300.0], [x, 368.0]]));
        shapes.push(line(0xf49028, 6.0, &[[x, 285.0], [x, 300.0]]));
    }
    // A drink passed across, and a song sheet.
    shapes.push(poly(
        0xf08a14,
        &[[775.0, 272.0], [842.0, 232.0], [868.0, 285.0], [805.0, 335.0]],
    ));
    shapes.push(oval(0xe86a14, 865.0, 180.0, 26.0, 22.0));
    for (x, y) in [(560.0, 300.0), (800.0, 312.0), (960.0, 290.0), (1045.0, 285.0)] {
        shapes.push(oval(0xd0500e, x, y, 30.0, 17.0));
    }
}

/// The yellow disc with the restaurant's mushroom and name.
fn sign(shapes: &mut Vec<Shape>) {
    let (yellow, ink) = (0xe6d23c, 0x3c1038);
    for y in [568.0, 594.0] {
        shapes.push(Shape::rect(yellow, [580.0, y, 885.0, y + 13.0]));
    }
    shapes.push(oval(yellow, 718.0, 612.0, 96.0, 102.0));
    shapes.push(poly(
        ink,
        &[
            [689.0, 578.0],
            [697.0, 560.0],
            [705.0, 546.0],
            [718.0, 540.0],
            [732.0, 546.0],
            [740.0, 560.0],
            [748.0, 577.0],
            [735.0, 586.0],
            [725.0, 582.0],
            [728.0, 603.0],
            [710.0, 603.0],
            [712.0, 582.0],
            [700.0, 586.0],
        ],
    ));
    shapes.push(line(
        ink,
        5.0,
        &[[690.0, 612.0], [705.0, 607.0], [732.0, 607.0], [747.0, 612.0]],
    ));
    shapes.push(Shape::Text(ink, "H&H", [718.0, 633.0], 4.2));
    shapes.push(Shape::Text(ink, "RESTAURANT", [718.0, 666.0], 2.8));
}

/// The guitarist's embroidered red shirt, hands and gold guitar.
fn guitarist(shapes: &mut Vec<Shape>) {
    // Tomatoes or peaches behind the arm.
    for (x, y, rx, ry) in [
        (912.0, 500.0, 56.0, 44.0),
        (905.0, 570.0, 50.0, 46.0),
        (985.0, 468.0, 48.0, 44.0),
        (1030.0, 540.0, 55.0, 46.0),
        (960.0, 620.0, 58.0, 48.0),
        (1055.0, 455.0, 45.0, 48.0),
    ] {
        shapes.push(oval(0xc8380c, x, y, rx, ry));
        shapes.push(oval(0xf07412, x - 7.0, y - 9.0, rx * 0.72, ry * 0.68));
        shapes.push(oval(0xfcb030, x - 14.0, y - 18.0, rx * 0.28, ry * 0.22));
    }
    let shirt = [
        [1150.0, 62.0],
        [1540.0, 46.0],
        [1590.0, 185.0],
        [1605.0, 340.0],
        [1560.0, 420.0],
        [1400.0, 500.0],
        [1310.0, 640.0],
        [1200.0, 590.0],
        [1100.0, 500.0],
        [1025.0, 375.0],
        [1032.0, 325.0],
        [1088.0, 225.0],
    ];
    shapes.push(poly(0x9a1c28, &shirt));
    shapes.push(poly(
        0x7c1224,
        &[
            [1040.0, 345.0],
            [1150.0, 320.0],
            [1300.0, 470.0],
            [1320.0, 600.0],
            [1200.0, 560.0],
            [1090.0, 470.0],
        ],
    ));
    shapes.push(poly(
        0xbc2c20,
        &[[1280.0, 60.0], [1450.0, 55.0], [1420.0, 300.0], [1250.0, 310.0]],
    ));
    // Long dark hair over the shoulder, and a beard's edge.
    shapes.push(poly(
        0x581024,
        &[
            [1445.0, 52.0],
            [1530.0, 50.0],
            [1565.0, 200.0],
            [1545.0, 380.0],
            [1500.0, 300.0],
            [1470.0, 180.0],
        ],
    ));
    shapes.push(poly(
        0x6c1420,
        &[[1170.0, 330.0], [1220.0, 280.0], [1260.0, 420.0], [1215.0, 470.0]],
    ));
    shapes.push(oval(0xd86a20, 1335.0, 225.0, 55.0, 62.0));
    let gold = 0xf0a838;
    let mut outline = shirt.to_vec();
    outline.truncate(12);
    outline.push(shirt[0]);
    shapes.push(line(gold, 7.0, &outline[4..]));
    shapes.push(line(gold, 7.0, &outline[1..4]));
    let curls: [&[[f32; 2]]; 11] = [
        &[
            [1110.0, 215.0],
            [1150.0, 150.0],
            [1205.0, 122.0],
            [1232.0, 150.0],
            [1205.0, 168.0],
            [1192.0, 150.0],
        ],
        &[
            [1150.0, 160.0],
            [1190.0, 185.0],
            [1240.0, 180.0],
            [1215.0, 215.0],
            [1160.0, 225.0],
            [1110.0, 275.0],
        ],
        &[
            [1300.0, 70.0],
            [1318.0, 130.0],
            [1290.0, 190.0],
            [1330.0, 240.0],
            [1390.0, 250.0],
            [1420.0, 290.0],
        ],
        &[
            [1330.0, 120.0],
            [1360.0, 190.0],
            [1415.0, 165.0],
            [1400.0, 120.0],
            [1430.0, 100.0],
            [1445.0, 130.0],
        ],
        &[[1405.0, 110.0], [1380.0, 160.0], [1415.0, 210.0], [1395.0, 262.0]],
        &[
            [1270.0, 250.0],
            [1320.0, 290.0],
            [1370.0, 285.0],
            [1405.0, 330.0],
            [1440.0, 345.0],
        ],
        &[
            [1062.0, 340.0],
            [1090.0, 310.0],
            [1125.0, 330.0],
            [1100.0, 370.0],
            [1072.0, 420.0],
            [1095.0, 445.0],
        ],
        &[[1285.0, 370.0], [1330.0, 395.0], [1345.0, 370.0], [1325.0, 355.0]],
        &[
            [1372.0, 372.0],
            [1430.0, 360.0],
            [1450.0, 395.0],
            [1425.0, 420.0],
            [1405.0, 400.0],
        ],
        &[
            [1500.0, 150.0],
            [1520.0, 215.0],
            [1490.0, 270.0],
            [1520.0, 330.0],
            [1500.0, 370.0],
        ],
        &[[1410.0, 440.0], [1440.0, 415.0], [1455.0, 440.0]],
    ];
    for curl in curls {
        shapes.push(line(gold, 5.0, curl));
    }
    // The guitar: gold at the top of its sunburst and red at its edges.
    let body = [
        [1128.0, 625.0],
        [1140.0, 560.0],
        [1168.0, 512.0],
        [1225.0, 505.0],
        [1285.0, 530.0],
        [1330.0, 540.0],
        [1345.0, 505.0],
        [1330.0, 470.0],
        [1288.0, 438.0],
        [1345.0, 440.0],
        [1405.0, 458.0],
        [1440.0, 440.0],
        [1480.0, 400.0],
        [1530.0, 374.0],
        [1600.0, 383.0],
        [1642.0, 440.0],
        [1632.0, 500.0],
        [1602.0, 540.0],
        [1620.0, 590.0],
        [1690.0, 628.0],
        [1665.0, 690.0],
        [1590.0, 750.0],
        [1190.0, 750.0],
        [1140.0, 700.0],
    ];
    shapes.push(poly(0xc4340c, &body));
    let [cx, cy] = [1400.0, 565.0];
    for (scale, colour) in [(0.9, 0xe0660e), (0.78, 0xf29210), (0.62, 0xfcb616)] {
        shapes.push(Shape::Poly(
            colour,
            body.iter()
                .map(|&[x, y]| [cx + (x - cx) * scale, cy + (y - cy) * scale])
                .collect(),
        ));
    }
    shapes.push(oval(0xfcb616, 1530.0, 430.0, 85.0, 45.0));
    shapes.push(oval(0xfcd030, 1215.0, 590.0, 55.0, 65.0));
    shapes.push(line(
        0xfce080,
        8.0,
        &[
            [1290.0, 440.0],
            [1345.0, 442.0],
            [1405.0, 460.0],
            [1478.0, 402.0],
            [1530.0, 376.0],
            [1598.0, 385.0],
            [1640.0, 440.0],
        ],
    ));
    // Switch, pickups and tailpiece.
    shapes.push(oval(0x7a3810, 1549.0, 413.0, 11.0, 11.0));
    shapes.push(line(0xf8e8b0, 8.0, &[[1549.0, 413.0], [1545.0, 392.0]]));
    shapes.push(poly(
        0xf4e0a8,
        &[[1508.0, 478.0], [1556.0, 458.0], [1610.0, 560.0], [1560.0, 594.0]],
    ));
    shapes.push(poly(
        0xb8741c,
        &[[1518.0, 486.0], [1552.0, 473.0], [1596.0, 556.0], [1562.0, 578.0]],
    ));
    for i in 0..4 {
        let t = i as f32 / 4.0;
        shapes.push(line(
            0xf4e0a8,
            3.0,
            &[
                [1524.0 + 48.0 * t, 488.0 + 84.0 * t],
                [1550.0 + 48.0 * t, 478.0 + 82.0 * t],
            ],
        ));
    }
    // The neck, its frets, inlays and strings.
    shapes.push(poly(
        0x6c180c,
        &[[1560.0, 490.0], [2000.0, 300.0], [2030.0, 372.0], [1600.0, 578.0]],
    ));
    shapes.push(poly(
        0xa83c10,
        &[[1568.0, 498.0], [2000.0, 312.0], [2022.0, 362.0], [1596.0, 562.0]],
    ));
    for i in 1..17 {
        let t = i as f32 / 17.0;
        let (top, bottom) = (
            [1568.0 + 432.0 * t, 498.0 - 186.0 * t],
            [1596.0 + 426.0 * t, 562.0 - 200.0 * t],
        );
        shapes.push(line(0xf0b860, 4.0, &[top, bottom]));
        if i % 2 == 0 {
            shapes.push(oval(
                0xfce4a0,
                (top[0] + bottom[0]) / 2.0 - 12.0,
                (top[1] + bottom[1]) / 2.0 + 5.0,
                11.0,
                14.0,
            ));
        }
    }
    for t in [0.12, 0.32, 0.52, 0.72, 0.9] {
        shapes.push(line(
            0xf8d890,
            2.0,
            &[[1536.0, 500.0 + 80.0 * t], [2015.0, 308.0 + 56.0 * t]],
        ));
    }
    // The picking hand over the pickups.
    shapes.push(poly(
        0x6c1418,
        &[
            [1180.0, 470.0],
            [1260.0, 450.0],
            [1390.0, 560.0],
            [1340.0, 610.0],
            [1230.0, 560.0],
        ],
    ));
    shapes.push(poly(
        0xc85410,
        &[
            [1322.0, 532.0],
            [1372.0, 500.0],
            [1440.0, 505.0],
            [1490.0, 530.0],
            [1470.0, 580.0],
            [1420.0, 600.0],
            [1360.0, 585.0],
        ],
    ));
    for finger in [
        [[1420.0, 520.0], [1490.0, 540.0], [1538.0, 560.0]],
        [[1410.0, 545.0], [1470.0, 575.0], [1522.0, 596.0]],
        [[1390.0, 570.0], [1440.0, 605.0], [1498.0, 628.0]],
        [[1365.0, 585.0], [1405.0, 620.0], [1460.0, 646.0]],
    ] {
        shapes.push(line(0x8c2410, 30.0, &finger));
        shapes.push(line(0xe8780e, 22.0, &finger));
    }
    shapes.push(line(
        0xf49a18,
        26.0,
        &[[1345.0, 525.0], [1400.0, 512.0], [1460.0, 500.0]],
    ));
    shapes.push(line(0xfce8a0, 10.0, &[[1445.0, 594.0], [1468.0, 604.0]]));
    // The cuff.
    shapes.push(poly(
        0xf0e4d8,
        &[
            [1262.0, 500.0],
            [1284.0, 448.0],
            [1308.0, 448.0],
            [1318.0, 535.0],
            [1285.0, 560.0],
        ],
    ));
    shapes.push(poly(
        0x9a1c28,
        &[[1272.0, 505.0], [1290.0, 470.0], [1306.0, 545.0], [1286.0, 552.0]],
    ));
    // The fretting hand.
    shapes.push(poly(
        0xc8480e,
        &[[1935.0, 320.0], [2050.0, 305.0], [2070.0, 400.0], [1975.0, 440.0]],
    ));
    for (x, y) in [(1868.0, 345.0), (1900.0, 335.0), (1932.0, 325.0), (1962.0, 318.0)] {
        let finger = [[x + 45.0, y - 5.0], [x, y + 10.0], [x + 5.0, y + 75.0]];
        shapes.push(line(0x8c2410, 30.0, &finger));
        shapes.push(line(0xec7410, 21.0, &finger));
    }
}

/// The flowers and mushrooms round the guitar's neck.
fn garden(shapes: &mut Vec<Shape>) {
    mushroom(shapes, 1745.0, 225.0, 100.0, 80.0);
    mushroom(shapes, 1875.0, 295.0, 75.0, 52.0);
    mushroom(shapes, 1955.0, 540.0, 115.0, 100.0);
    mushroom(shapes, 1820.0, 660.0, 45.0, 90.0);
    peony(shapes, 1638.0, 165.0, 82.0, [0x9a5a9c, 0xd8a0d4, 0xf4dcf0]);
    peony(shapes, 1660.0, 312.0, 100.0, [0x6a5aa0, 0xcabce4, 0xf0ecfc]);
    peony(shapes, 1765.0, 330.0, 82.0, [0x8a6aa8, 0xe0c4e8, 0xfaeefc]);
    peony(shapes, 1738.0, 605.0, 150.0, [0x70307c, 0xb45cb0, 0xe0a0dc]);
}

/// The whole mural, the farthest paint first.
pub fn mural() -> Vec<Shape> {
    let mut shapes = vec![
        Shape::rect(0x6c1632, [0.0, 0.0, 2070.0, 750.0]),
        poly(
            0x1c9c9c,
            &[[0.0, 0.0], [600.0, 0.0], [620.0, 180.0], [430.0, 420.0], [0.0, 520.0]],
        ),
        poly(0x2a9a78, &[[330.0, 0.0], [530.0, 0.0], [480.0, 180.0], [340.0, 150.0]]),
        poly(
            0x2c3c96,
            &[
                [0.0, 470.0],
                [430.0, 400.0],
                [640.0, 540.0],
                [900.0, 560.0],
                [880.0, 750.0],
                [0.0, 750.0],
            ],
        ),
        poly(
            0x5c2496,
            &[[620.0, 640.0], [900.0, 610.0], [890.0, 750.0], [520.0, 750.0]],
        ),
        poly(
            0x5a1440,
            &[[430.0, 420.0], [1100.0, 400.0], [900.0, 560.0], [640.0, 540.0]],
        ),
        poly(
            0x9c1c38,
            &[
                [1090.0, 40.0],
                [1500.0, 40.0],
                [1560.0, 750.0],
                [900.0, 750.0],
                [1000.0, 300.0],
            ],
        ),
        poly(
            0x5c229a,
            &[
                [1520.0, 0.0],
                [2070.0, 0.0],
                [2070.0, 480.0],
                [1700.0, 480.0],
                [1580.0, 250.0],
            ],
        ),
        poly(
            0x780e70,
            &[[1780.0, 200.0], [2070.0, 180.0], [2070.0, 460.0], [1850.0, 450.0]],
        ),
        poly(
            0x1c5c5a,
            &[[1540.0, 90.0], [1640.0, 300.0], [1600.0, 420.0], [1530.0, 250.0]],
        ),
        poly(
            0x103c32,
            &[
                [1680.0, 750.0],
                [1700.0, 560.0],
                [1900.0, 520.0],
                [2070.0, 560.0],
                [2070.0, 750.0],
            ],
        ),
    ];
    // Leaves on the green, and drops of paint on the blues.
    for i in 0..40 {
        let (x, y) = (1700.0 + (i * 97 % 360) as f32, 640.0 + (i * 41 % 105) as f32);
        shapes.push(Shape::Ellipse(0x2c7048, [x, y], [24.0, 10.0], (i * 67 % 180) as f32));
    }
    for i in 0..60 {
        let (x, y) = ((i * 173 % 900) as f32, 480.0 + (i * 71 % 270) as f32);
        shapes.push(oval(
            0x4ca8d8,
            x,
            y,
            3.0 + (i % 3) as f32 * 2.0,
            3.0 + (i % 3) as f32 * 2.0,
        ));
    }
    lettering(&mut shapes);
    band(&mut shapes);
    cooks(&mut shapes);
    guitarist(&mut shapes);
    garden(&mut shapes);
    sign(&mut shapes);
    // What the paint goes over: a conduit, a small window drawn in white, and two small boxes.
    shapes.push(line(0x6c1838, 20.0, &[[1150.0, 165.0], [1560.0, 172.0]]));
    shapes.push(line(0xa83cb0, 16.0, &[[1730.0, 176.0], [1990.0, 188.0]]));
    shapes.push(line(0x7c2030, 9.0, &[[1445.0, 30.0], [1440.0, 300.0]]));
    shapes.push(line(
        0xd0b0e0,
        7.0,
        &[
            [1862.0, 75.0],
            [1912.0, 75.0],
            [1912.0, 132.0],
            [1862.0, 132.0],
            [1862.0, 75.0],
        ],
    ));
    shapes.push(line(
        0xd0b0e0,
        5.0,
        &[
            [1887.0, 85.0],
            [1887.0, 122.0],
            [1900.0, 122.0],
            [1900.0, 85.0],
            [1887.0, 85.0],
        ],
    ));
    shapes.push(Shape::rect(0x2c0c14, [1270.0, 305.0, 1287.0, 330.0]));
    shapes
}
