//! The porch on the street, the room behind it, and the stair to the roof.

use super::*;

/// The pair of doors in the glass front.
const WAY: [f32; 2] = [4.7, 6.5];
/// The height of the head of the glass front, and of the ceiling of the room.
const HEAD: f32 = 0.0;

const KITCHEN: f32 = 18.9;

pub fn doors() -> Vec<Door> {
    let door = |id, hinge: f32, along: f32| Door {
        id,
        label: "Pepperfin Seafood",
        hinge: SITE.p3(hinge, FLOOR, PORCH),
        along: turn(Vec2::new(along, 0.0)),
        into: turn(Vec2::Y),
        width: 0.82,
        height: 2.1,
        mat: Mat::Steel,
        panes: 1,
        open: false,
    };
    vec![
        door("kudzu_porch_l", WAY[0] + 0.06, 1.0),
        door("kudzu_porch_r", WAY[1] - 0.06, -1.0),
    ]
}

pub fn build(m: &mut Model) {
    let w = WIDE - 0.28;
    m.floor(
        SITE.plan([0.25, 0.06, w + 0.03, REAR]),
        FLOOR,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    firm(m, Mat::Concrete, [0.0, 0.0, WIDE, 0.06], [FOOT, FLOOR]);
    show(
        m,
        Mat::OakFloor,
        [0.28, PORCH + 0.1, w, KITCHEN],
        [FLOOR - 0.02, FLOOR + 0.013],
    );
    // The brick on both sides.
    firm(m, Mat::TanBrick, [0.0, 0.06, 0.28, REAR], [FOOT, 3.06]);
    firm(m, Mat::TanBrick, [w, 0.06, WIDE, REAR], [FOOT, 3.06]);
    firm(m, Mat::OrangeBrick, [0.0, 0.02, 0.8, 0.5], [FOOT, 1.66]);
    firm(m, Mat::OrangeBrick, [WIDE - 0.62, 0.02, WIDE, 0.5], [FOOT, 1.66]);
    firm(m, Mat::Charcoal, [0.0, 0.0, WIDE, 0.3], [1.66, 3.05]);
    // Old posts of wood under a beam.
    for u in [2.7, 4.85] {
        firm(m, Mat::Paver, [u - 0.14, 0.1, u + 0.14, 0.38], [FLOOR, FLOOR + 0.4]);
        firm(m, Mat::Paver, [u - 0.1, 0.14, u + 0.1, 0.34], [FLOOR + 0.4, 0.25]);
        firm(m, Mat::Paver, [u - 0.16, 0.08, u + 0.16, 0.4], [0.25, 0.55]);
    }
    firm(m, Mat::Paver, [0.8, 0.12, WIDE - 0.62, 0.36], [0.55, 0.82]);
    rail(m, [0.8, 2.56], 0.24, FLOOR);
    rail(m, [4.99, WIDE - 0.62], 0.24, FLOOR);
    // Joists under the roof deck.
    show(m, Mat::Bark, [0.28, 0.3, w, PORCH], [2.98, 3.06]);
    for i in 0..13 {
        let v = 0.7 + 0.42 * i as f32;
        show(m, Mat::Bark, [0.28, v - 0.03, w, v + 0.03], [2.78, 2.98]);
    }
    // The glass front, with wood over it.
    let (a, b) = (SITE.at(0.28, PORCH), SITE.at(w, PORCH));
    let ways = [[WAY[0] - 0.28, WAY[1] - 0.28, FLOOR - 0.06, FLOOR + 2.2]];
    m.wall(Mat::ClearGlass, a, b, 0.03, FLOOR, HEAD, &ways);
    m.wall(Mat::Bark, a, b, 0.14, HEAD, 2.98, &[]);
    let frame =
        |m: &mut Model, u: [f32; 2], y: [f32; 2]| firm(m, Mat::Steel, [u[0], PORCH - 0.05, u[1], PORCH + 0.05], y);
    for u in [0.31, 1.3, 2.35, 3.3, WAY[0] - 0.04, WAY[1] + 0.04, w - 0.03] {
        frame(m, [u - 0.035, u + 0.035], [FLOOR, HEAD]);
    }
    for u in [[0.28, WAY[0] - 0.05], [WAY[1] + 0.05, w]] {
        frame(m, u, [FLOOR + 0.02, FLOOR + 0.12]);
    }
    frame(m, [0.28, w], [FLOOR + 2.18, FLOOR + 2.28]);
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    // The cornice along the edge of the roof deck, teal under black.
    slab(s, C(0x2f5a66), f, [-0.05, WIDE], [1.5, 1.86], [-0.02, 0.1]);
    cornice(
        s,
        f,
        [0.0, WIDE - 0.02],
        &Cornice {
            y: [1.9, 2.74],
            out: 0.5,
            board: C(0x24282c),
            shelf: C(0x2b3035),
            brackets: None,
            teeth: None,
        },
    );
    slab(s, C(0x5b544c), f, [0.0, WIDE - 0.02], [2.8, 3.04], [0.0, 0.06]);
    // The truss over the porch.
    let wood = C(0x8a7565);
    let back = f.moved(0.0, 0.0, -0.24);
    for side in [-1.0, 1.0] {
        bar(
            s,
            wood,
            back,
            [3.95 + side * 2.9, 0.86],
            [3.95 + side * 0.05, 1.6],
            0.14,
            [-0.06, 0.06],
        );
        for (u, top) in [(1.0, 1.32), (2.1, 1.06)] {
            slab(
                s,
                wood,
                back,
                [3.95 + side * u - 0.06, 3.95 + side * u + 0.06],
                [0.82, top],
                [-0.05, 0.05],
            );
        }
    }
    slab(s, wood, back, [3.88, 4.02], [0.82, 1.62], [-0.055, 0.055]);
    // On the east wall of the porch, a sea painting, as plain shapes.
    let east = SITE.right(0.28);
    let blue = C(0x4f8ba0);
    for (v, y, r) in [(2.2, -2.5, 0.75), (3.1, -2.7, 0.6), (2.7, -1.9, 0.5)] {
        disc(s, blue, east, [v, y], r, 0.012 + r * 0.01);
    }
    for (v, y, r) in [(2.6, -0.9, 0.34), (2.75, -1.35, 0.26)] {
        disc(s, C(0x3b4348), east, [v, y], r, 0.02 + r * 0.03);
    }
    bar(s, C(0x3b4348), east, [3.0, -1.2], [4.2, -0.3], 0.07, [0.0, 0.02]);
    for i in 0..3 {
        bar(
            s,
            C(0x3b4348),
            east,
            [4.05, -0.45],
            [4.3 + 0.12 * i as f32, 0.0 - 0.16 * i as f32],
            0.04,
            [0.0, 0.024],
        );
    }
    // Window panels in the wood over the glass, and a ship's wheel behind it.
    let front = SITE.facing(PORCH - 0.07);
    for u in [1.4, 3.1, 4.8, 6.4] {
        slab(s, C(0x9b5a2f), front, [u - 0.55, u + 0.55], [0.5, 1.7], [0.0, 0.04]);
        slab(s, C(0x2a2f33), front, [u - 0.45, u + 0.45], [0.6, 1.6], [0.0, 0.055]);
    }
    let hung = SITE.facing(PORCH + 0.4);
    ring(s, C(0x7a5230), hung, [1.8, -1.5], 0.42, 0.52, [-0.03, 0.03]);
    for i in 0..4 {
        let way = Vec2::from_angle(std::f32::consts::PI * i as f32 / 4.0) * 0.68;
        bar(
            s,
            C(0x7a5230),
            hung,
            [1.8 - way.x, -1.5 - way.y],
            [1.8 + way.x, -1.5 + way.y],
            0.045,
            [-0.02, 0.02],
        );
    }
    bar(s, C(0x33302c), hung, [1.8, -0.98], [1.8, 2.7], 0.015, [-0.006, 0.006]);
    // Lamps of white leaves over the porch, and plain ones inside.
    for v in [2.0, 4.6] {
        let at = SITE.at(3.9, v);
        SITE.cuboid(s, C(0x33302c), [3.89, 3.91], [1.6, 2.98], [v - 0.01, v + 0.01]);
        for (y, r) in [(1.55, 0.12), (1.42, 0.2), (1.28, 0.24), (1.14, 0.16)] {
            drum(
                s,
                M(Mat::SignGlow),
                [at.x, at.y],
                (y - 0.08, r),
                (y + 0.05, r * 0.5),
                9,
                y * 7.0,
            );
        }
    }
    // The back: a brick storey under the lower deck.
    let south = SITE.behind(END);
    brickwork(s, C(0x87503f), south, [-WIDE, 0.0], [FOOT, 1.36], 0.3, &[]);
    slab(s, C(0x4b5258), south, [-5.0, -3.9], [-3.5, -1.2], [0.0, 0.04]);
    brickwork(
        s,
        C(0x87503f),
        SITE.left(0.0),
        [-END + 0.31, -REAR],
        [FOOT, 1.36],
        0.3,
        &[],
    );
    brickwork(
        s,
        C(0x87503f),
        SITE.right(WIDE),
        [REAR, END - 0.31],
        [FOOT, 1.36],
        0.3,
        &[],
    );
}
