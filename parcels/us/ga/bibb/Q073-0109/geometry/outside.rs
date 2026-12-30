//! The walls and what is on them: windows of small panes, the leaded lights of the stair, timbered gables, the porch, the sun
//! room and the drainpipes.

use super::*;

const WALL: f32 = 0.32;
/// How far the glass sits behind the brick.
const DEEP: f32 = 0.13;

/// How a window is filled.
#[derive(Clone, Copy)]
enum Fill {
    /// Sashes: how many side by side, and the panes across and up each half.
    Sash(usize, [usize; 2]),
    /// Casements: how many side by side, and the panes across and up each.
    Casement(usize, [usize; 2]),
    /// Leaded in diamonds: how many side by side, and where a bar crosses.
    Leaded(usize, f32),
    /// Large sheets of glass between two posts.
    Plain,
}
use Fill::*;

fn gap(u: [f32; 2], y: [f32; 2]) -> Gap {
    Gap::new((u[0] + u[1]) / 2.0, (u[1] - u[0]) / 2.0, y, 0.0)
}

fn glaze(s: &mut Scene, f: Face, o: &Gap, fill: Fill) {
    let (a, b, low, high) = (o.u - o.half, o.u + o.half, o.foot, o.top());
    let f = f.moved(0.0, 0.0, -DEEP);
    let outline: Vec<_> = o.head(0.0).into_iter().chain([[b, low], [a, low]]).collect();
    poly(s, M(Mat::Glass), f, &outline, 0.0);
    let edge = 0.085;
    for u in [[a, a + edge], [b - edge, b]] {
        slab(s, TRIM, f, u, [low, o.spring], [0.0, 0.09]);
    }
    slab(s, TRIM, f, [a + edge, b - edge], [low, low + edge], [0.0, 0.09]);
    if o.rise > 0.02 {
        let inner = Gap {
            half: o.half - edge,
            rise: o.rise - 0.05,
            ..*o
        };
        band(s, TRIM, f, &inner.head(0.0), &o.head(0.0), [0.0, 0.09]);
    } else {
        slab(s, TRIM, f, [a + edge, b - edge], [high - edge, high], [0.0, 0.09]);
    }
    let many = match fill {
        Sash(n, _) | Casement(n, _) | Leaded(n, _) => n,
        Plain => 3,
    };
    let wide = (b - a) / many as f32;
    for i in 1..many {
        let u = a + wide * i as f32;
        let top = if o.rise > 0.02 {
            o.spring + o.rise * 0.86
        } else {
            high - edge
        };
        slab(s, TRIM, f, [u - 0.045, u + 0.045], [low + edge, top], [0.0, 0.085]);
    }
    let mut bars = |u: [f32; 2], y: [f32; 2], [across, up]: [usize; 2]| {
        for i in 1..across {
            let at = u[0] + (u[1] - u[0]) * i as f32 / across as f32;
            slab(s, TRIM, f, [at - 0.011, at + 0.011], y, [0.0, 0.026]);
        }
        for i in 1..up {
            let at = y[0] + (y[1] - y[0]) * i as f32 / up as f32;
            slab(s, TRIM, f, u, [at - 0.011, at + 0.011], [0.0, 0.03]);
        }
    };
    let (foot, head, middle) = (low + edge, high - edge, (low + high) / 2.0);
    for i in 0..many {
        let u = [a + wide * i as f32 + 0.05, a + wide * (i + 1) as f32 - 0.05];
        match fill {
            Sash(_, panes) => {
                bars(u, [foot, middle - 0.03], panes);
                bars(u, [middle + 0.03, head], panes);
            }
            Casement(_, panes) => bars(u, [foot, head], panes),
            _ => {}
        }
    }
    for i in 0..many {
        let u = [a + wide * i as f32 + 0.05, a + wide * (i + 1) as f32 - 0.05];
        match fill {
            Sash(..) => slab(s, TRIM, f, u, [middle - 0.03, middle + 0.03], [0.0, 0.05]),
            Leaded(_, cross) => {
                slab(s, TRIM, f, u, [cross - 0.04, cross + 0.04], [0.0, 0.08]);
                diamonds(s, f, u, [foot, cross - 0.04]);
                diamonds(s, f, u, [cross + 0.04, head]);
            }
            _ => {}
        }
    }
}

/// Lead lines both ways over a light, cut off at its edges.
fn diamonds(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2]) {
    let (steep, every) = (1.55, 0.34);
    let (w, h) = (u1 - u0, y1 - y0);
    let count = ((h + steep * w) / every).ceil() as i32;
    for i in 0..count {
        // y = rise + steep * x, from the light's lower left corner.
        let rise = i as f32 * every - steep * w + 0.1;
        let (from, to) = ((-rise / steep).max(0.0), ((h - rise) / steep).min(w));
        if to - from < 0.03 {
            continue;
        }
        let line = [[from, rise + steep * from], [to, rise + steep * to]];
        for (mirror, d) in [(false, 0.012), (true, 0.018)] {
            let at = |[x, y]: [f32; 2]| [if mirror { u1 - x } else { u0 + x }, y0 + y];
            bar(s, LEAD_LINE, f, at(line[0]), at(line[1]), 0.016, [0.0, d]);
        }
    }
}

/// A wall of brick with its windows, each on a sill of bricks on edge.
fn wall(s: &mut Scene, f: Face, u: [f32; 2], y: [f32; 2], windows: &[(Gap, Fill)]) {
    let gaps: Vec<Gap> = windows.iter().map(|w| w.0).collect();
    brickwork(s, BRICK, f, u, y, WALL, &gaps);
    for (o, fill) in windows {
        glaze(s, f, o, *fill);
        sill(s, DARK_BRICK, f, o);
        // The brick at the sides of the opening is in shadow.
        slab(
            s,
            DARK_BRICK,
            f,
            [o.u - o.half, o.u + o.half],
            [o.foot - 0.02, o.foot + 0.004],
            [-DEEP + 0.09, 0.02],
        );
    }
}

/// A gable filled with plaster between timbers. It stands on a board at `foot`, with its peak at `peak` over `u`; `slope` is
/// that of its left edge and its right one, and `ends` where it stops at the sides. The window is half as wide as `window[0]`, from `[1]` to `[2]`.
fn timbered(
    s: &mut Scene,
    f: Face,
    u: f32,
    [foot, peak]: [f32; 2],
    slope: [f32; 2],
    ends: [f32; 2],
    window: [f32; 3],
    curved: bool,
) {
    let edge = |x: f32| peak - slope[usize::from(x > u)] * (x - u).abs();
    let field = [
        [ends[0], foot],
        [ends[1], foot],
        [ends[1], edge(ends[1]).max(foot + 0.01)],
        [u, peak],
        [ends[0], edge(ends[0]).max(foot + 0.01)],
    ];
    prism(s, STUCCO, f, &field, [-0.12, 0.0]);
    let wood = [0.0, 0.045];
    slab(s, TRIM, f, ends, [foot - 0.1, foot + 0.16], [-0.02, 0.09]);
    slab(s, TRIM_SHADE, f, ends, [foot + 0.16, foot + 0.21], [0.0, 0.06]);
    let [half, low, high] = window;
    let mut beam = |a: [f32; 2], b: [f32; 2]| bar(s, TRIM, f, a, b, 0.12, wood);
    for way in [-1.0, 1.0] {
        let reach = |y: f32| (peak - y) / slope[usize::from(way > 0.0)];
        let at = |x: f32, y: f32| [(u + way * x).clamp(ends[0], ends[1]), y];
        beam(at(half + 0.06, foot), at(half + 0.06, high + 0.1));
        beam(
            at(half + 0.06, low - 0.06),
            at(reach(low - 0.06).max(half + 0.1), low - 0.06),
        );
        beam(
            at(half + 0.06, high + 0.06),
            at(reach(high + 0.06).max(half + 0.1), high + 0.06),
        );
        let out = (half + reach(foot)) / 2.0 + 0.1;
        beam(at(out, foot), at(out, edge(u + way * out)));
        let far = (out + reach(foot)) / 2.0;
        beam(at(far, foot), at(far, edge(u + way * far).max(foot + 0.1)));
        if curved {
            // Braces like the ribs of a leaf: up beside the window, over its head, and at the foot.
            for (from, to, bow) in [
                ([half + 0.1, low], [out, high], 0.16),
                (
                    [0.05, high + 0.1],
                    [half * 0.95, edge(u + way * half * 0.95) - 0.05],
                    0.12,
                ),
                ([half + 0.1, foot + 0.2], [out, low - 0.1], -0.12),
                ([out, foot + 0.2], [far + 0.1, low - 0.1], -0.12),
            ] {
                let (from, to) = (Vec2::from(from), Vec2::from(to));
                let side = (to - from).normalize().perp() * -bow;
                let place = |t: f32| (from.lerp(to, t) + side * 4.0 * t * (1.0 - t)).to_array();
                for i in 0..4 {
                    let [a, b] = [place(i as f32 / 4.0), place((i + 1) as f32 / 4.0)];
                    beam(at(a[0], a[1]), at(b[0], b[1]));
                }
            }
        } else {
            beam(at(half + 0.1, low - 0.1), at(0.04, foot + 0.2));
            beam(at(half + 0.1, high), at(out, low));
        }
    }
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.06, u + half + 0.06],
        [high, high + 0.12],
        [0.0, 0.05],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.06, u + half + 0.06],
        [low - 0.1, low],
        [0.0, 0.07],
    );
    glaze(
        s,
        f.moved(0.0, 0.0, DEEP + 0.01),
        &gap([u - half, u + half], [low, high]),
        Sash(1, [4, 3]),
    );
    if peak - high > 0.8 {
        slab(
            s,
            TRIM,
            f,
            [u - 0.06, u + 0.06],
            [high + 0.12, peak - 0.1],
            [0.0, 0.045],
        );
    }
}

/// A drainpipe with a head like a small box, from the gutter at `[y1]` down to `[y0]`.
fn drain(s: &mut Scene, paint: Ink, f: Face, u: f32, [y0, y1]: [f32; 2]) {
    slab(s, paint, f, [u - 0.055, u + 0.055], [y0, y1 - 0.9], [0.02, 0.12]);
    slab(s, paint, f, [u - 0.13, u + 0.13], [y1 - 0.9, y1 - 0.62], [0.0, 0.2]);
    slab(s, paint, f, [u - 0.17, u + 0.17], [y1 - 0.62, y1 - 0.55], [0.0, 0.24]);
    for y in [y0 + 1.7, y0 + 3.6] {
        slab(s, paint, f, [u - 0.1, u + 0.1], [y, y + 0.09], [0.0, 0.13]);
    }
}

pub fn draw(s: &mut Scene) {
    front(s);
    ends(s);
    back(s);
    sun_room(s);
    porch(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(FORE);
    let door = gap([4.1, 5.1], [FLOOR, FLOOR + 2.15]);
    wall(
        s,
        f,
        [LEFT, TURN],
        [FOOT, 42.62],
        &[(gap([4.35, 5.6], [40.5, 42.1]), Casement(2, [2, 5]))],
    );
    // The door is behind the porch: a frame on the brick, so that the wall behind it stays whole.
    slab(
        s,
        TRIM,
        f,
        [door.u - 0.62, door.u + 0.62],
        [FLOOR, FLOOR + 2.27],
        [0.0, 0.05],
    );
    leaf(s, f, [door.u, 0.5], [FLOOR, FLOOR + 2.15], [C(0x4f6b62), TRIM_SHADE]);
    panel(
        s,
        M(Mat::Glass),
        f,
        [door.u - 0.3, door.u + 0.3],
        [FLOOR + 1.3, FLOOR + 1.95],
        0.09,
    );
    slab(s, C(0x9b8a55), f, [5.5, 5.8], [37.15, 37.36], [0.0, 0.015]);
    slab(s, C(0x231f1c), f, [5.515, 5.785], [37.165, 37.345], [0.015, 0.02]);
    // The brick gable beside the chimney.
    let light = gap([4.55, 5.35], [43.3, 44.6]);
    let (peak, half) = (roofs::BRICK_GABLE.peak - 0.12, 1.65);
    let edge = |u: f32| peak - roofs::BRICK_GABLE.slope * (u - roofs::BRICK_GABLE.u).abs();
    for [a, b] in [
        [TURN - half * 2.0 + 0.05, light.u - light.half],
        [light.u + light.half, TURN],
    ] {
        let mut shape = vec![[a, 42.62], [b, 42.62], [b, edge(b)], [a, edge(a)]];
        shape.retain(|p| p[1] >= 42.62);
        prism(s, BRICK, f, &shape, [-WALL, 0.0]);
    }
    let (a, b) = (light.u - light.half, light.u + light.half);
    slab(s, BRICK, f, [a, b], [42.62, light.foot], [-WALL, 0.0]);
    prism(
        s,
        BRICK,
        f,
        &[
            [a, light.top()],
            [b, light.top()],
            [b, edge(b)],
            [roofs::BRICK_GABLE.u, peak],
            [a, edge(a)],
        ],
        [-WALL, 0.0],
    );
    glaze(s, f, &light, Sash(1, [3, 3]));
    sill(s, DARK_BRICK, f, &light);
    drain(s, TRIM, f, 0.4, [35.2, 41.9]);

    // The side of the step in the wall, and the stair's side of the front.
    wall(s, SITE.right(TURN), [FORE, 0.0], [FOOT, 43.3], &[]);
    let f = SITE.facing(0.0);
    let stair = [(6.95, 39.15), (7.82, 39.75), (8.69, 40.2), (9.56, 40.7)];
    let mut windows = stair
        .map(|(u, foot)| (gap([u, u + 0.87], [foot, 42.2]), Leaded(1, 41.45)))
        .to_vec();
    windows.push((gap([11.25, 12.0], [39.15, 42.2]), Leaded(1, 41.45)));
    windows.push((gap([13.2, 13.95], [40.7, 42.25]), Sash(1, [3, 3])));
    windows.push((gap([9.35, 10.5], [37.2, 38.85]), Sash(1, [4, 3])));
    windows.push((gap([11.35, 12.1], [37.85, 38.85]), Casement(1, [3, 4])));
    wall(s, f, [TURN, RIGHT], [FOOT, 42.62], &windows);
    drain(s, C(0x2b2624), f, TURN + 0.14, [35.2, 42.7]);
    drain(s, TRIM, f, RIGHT - 0.2, [35.2, 42.7]);
    let g = &roofs::STAIR_GABLE;
    timbered(
        s,
        f,
        g.u,
        [42.72, g.peak - 0.1],
        [g.slope; 2],
        [9.45, 13.75],
        [0.42, 43.4, 44.75],
        false,
    );
    // Flowers in a box under the kitchen's window.
    slab(s, C(0x3a2a22), f, [9.5, 10.4], [36.9, 37.08], [0.02, 0.24]);
    for i in 0..4 {
        let p = f.p(9.6 + i as f32 * 0.23, 37.08 - 0.07 * (i % 2) as f32, 0.2);
        s.mat(if i % 2 == 0 { Mat::DarkLeaf } else { Mat::Plum })
            .tuft(p, Vec3::new(0.2, 0.2, 0.16));
    }
}

fn ends(s: &mut Scene) {
    // The end over the sun room. Its own `u` runs from the back to the front.
    let f = SITE.left(LEFT);
    let ridge = roofs::RIDGE[0];
    wall(
        s,
        f,
        [-BACK, -FORE],
        [FOOT, 42.0],
        &[
            (gap([-ridge - 1.75, -ridge + 1.75], [39.95, 41.55]), Sash(5, [3, 3])),
            (gap([-5.9, -4.85], [36.35, 38.4]), Sash(1, [4, 3])),
        ],
    );
    let peak = roofs::RIDGE[1] - 0.1;
    timbered(
        s,
        f,
        -ridge,
        [42.1, peak],
        [roofs::REAR, roofs::FRONT],
        [-BACK + 0.02, -FORE - 0.02],
        [0.62, 43.3, 45.15],
        true,
    );
    // The other end, over its door.
    let f = SITE.right(RIGHT);
    let windows = [
        (gap([2.6, 3.7], [36.8, 38.6]), Sash(1, [4, 3])),
        (gap([2.2, 4.6], [39.95, 41.55]), Sash(3, [3, 3])),
        (gap([8.6, 9.7], [36.5, 38.3]), Sash(1, [4, 3])),
        (gap([8.6, 9.7], [39.9, 41.4]), Sash(1, [4, 3])),
    ];
    wall(s, f, [0.0, FAR_WING[1]], [FOOT, 41.75], &windows);
    slab(s, BRICK, f, [0.0, BACK], [41.75, 42.0], [-WALL, 0.0]);
    timbered(
        s,
        f,
        ridge,
        [42.1, peak],
        [roofs::FRONT, roofs::REAR],
        [0.02, BACK - 0.02],
        [0.62, 43.3, 45.15],
        true,
    );
    slab(s, TRIM, f, [0.75, 1.95], [35.45, 37.85], [0.0, 0.05]);
    leaf(s, f, [1.35, 0.48], [35.45, 37.7], [C(0x2e3a36), C(0x222b28)]);
    crate::city::world::facade::cloth(s, C(0x1f6a4c), f, [0.55, 2.15], [38.75, 38.2, 38.0], 0.9);
}

fn back(s: &mut Scene) {
    // Walls at the back have their own `u` the other way round.
    let f = SITE.behind(BACK);
    wall(
        s,
        f,
        [-WING[0], -LEFT],
        [FOOT, 42.0],
        &[
            (gap([-4.35, -1.75], [36.35, 38.4]), Casement(5, [2, 5])),
            (gap([-3.5, -2.35], [39.9, 41.6]), Sash(1, [4, 3])),
            (gap([-4.65, -4.15], [40.1, 41.5]), Casement(1, [2, 5])),
        ],
    );
    // Its gable goes up past the roof behind.
    let (u, peak, slope) = (-roofs::BACK_GABLE.u, 46.5, roofs::BACK_GABLE.slope);
    let shoulder = 2.0;
    let y = peak - slope * shoulder;
    prism(
        s,
        BRICK,
        f,
        &[
            [-WING[0], 42.0],
            [u + shoulder, 42.0],
            [u + shoulder, y],
            [u, peak],
            [-WING[0], peak - slope * (u + WING[0])],
        ],
        [-WALL, 0.0],
    );
    bar(
        s,
        TRIM,
        f,
        [u, peak + 0.02],
        [u + shoulder, y + 0.02],
        0.08,
        [-WALL - 0.02, 0.03],
    );
    bar(
        s,
        TRIM,
        f,
        [u, peak + 0.02],
        [-WING[0], peak - slope * (u + WING[0]) + 0.02],
        0.08,
        [-WALL - 0.02, 0.03],
    );
    slab(
        s,
        BRICK,
        f,
        [u + shoulder, u + shoulder + 0.28],
        [42.0, y - 0.12],
        [-WALL, 0.0],
    );
    slab(
        s,
        DARK_BRICK,
        f,
        [u + shoulder - 0.02, u + shoulder + 0.34],
        [y - 0.12, y - 0.02],
        [-WALL - 0.03, 0.05],
    );
    // The pipe that runs aslant across the wall.
    bar(s, TRIM, f, [-1.55, 40.05], [-4.85, 38.75], 0.1, [0.01, 0.1]);
    slab(s, TRIM, f, [-1.6, -1.5], [40.0, 41.6], [0.01, 0.1]);
    drain(s, TRIM, f, -4.95, [34.7, 42.4]);

    // The middle wing, with a timbered gable.
    let f = SITE.left(WING[0]);
    wall(
        s,
        f,
        [-WING[1], -BACK],
        [FOOT, 42.0],
        &[
            (gap([-8.35, -7.65], [36.35, 38.35]), Sash(1, [3, 3])),
            (gap([-8.35, -7.65], [39.85, 41.6]), Sash(1, [3, 3])),
        ],
    );
    slab(s, C(0xd8d8d2), f, [-8.27, -7.73], [39.95, 40.35], [-DEEP + 0.09, 0.32]);
    let f = SITE.behind(WING[1]);
    let row = |y: [f32; 2]| (gap([-9.35, -5.75], y), Casement(6, [2, 5]));
    wall(
        s,
        f,
        [-FAR_WING[0], -WING[0]],
        [FOOT, 42.0],
        &[row([36.35, 38.35]), row([39.85, 41.55])],
    );
    let g = &roofs::WING_GABLE;
    timbered(
        s,
        f,
        -g.u,
        [42.08, g.peak - 0.1],
        [g.slope; 2],
        [-FAR_WING[0], -WING[0]],
        [0.4, 43.2, 44.5],
        false,
    );

    // The far wing, under a flat roof with a brick gable at its end.
    let f = SITE.left(FAR_WING[0]);
    wall(
        s,
        f,
        [-FAR_WING[1], -WING[1]],
        [FOOT, 43.1],
        &[
            (gap([-11.1, -9.5], [36.35, 38.3]), Sash(2, [3, 3])),
            (gap([-11.1, -9.5], [39.9, 41.6]), Sash(2, [3, 3])),
        ],
    );
    drain(s, C(0x33413d), f, -9.15, [34.5, 43.0]);
    let f = SITE.behind(FAR_WING[1]);
    wall(
        s,
        f,
        [-RIGHT, -FAR_WING[0]],
        [FOOT, 41.9],
        &[
            (gap([-13.4, -10.5], [36.2, 38.2]), Sash(3, [3, 3])),
            (gap([-12.5, -10.9], [39.9, 41.6]), Sash(2, [3, 3])),
        ],
    );
    let line = [[-RIGHT, 42.35], [-11.2, 44.85], [-10.35, 43.95], [-FAR_WING[0], 43.95]];
    prism(
        s,
        BRICK,
        f,
        &[[-RIGHT, 41.9], [-FAR_WING[0], 41.9], line[3], line[2], line[1], line[0]],
        [-WALL, 0.0],
    );
    let mut capped = line;
    capped[3][0] += 0.02;
    for w in capped.windows(2) {
        bar(s, TRIM, f, w[0], w[1], 0.09, [-WALL - 0.02, 0.035]);
    }
}

/// The sun room, a later-looking box of the same brick with a wide arched window in each side and battlements on top.
fn sun_room(s: &mut Scene) {
    let [u0, v0, _, v1] = SUN;
    let long = v1 - v0;
    let sides = [
        (SITE.facing(v0), [u0, LEFT], -2.05, 1.32),
        (SITE.left(u0), [-v1, -v0], -(v0 + long / 2.0), 1.5),
        (SITE.behind(v1), [-LEFT, -u0], 2.05, 1.4),
    ];
    for (f, [a, b], u, half) in sides {
        let o = Gap::new(u, half, [36.05, 38.55], 0.75);
        let [y0, y1] = [FOOT, 39.75];
        wall(s, f, [a, b], [y0, y1], &[(o, Plain)]);
        // The bricks on end round its head.
        let (inner, outer) = (o.head(0.0), o.head(0.24));
        band(s, DARK_BRICK, f, &inner, &outer, [0.0, 0.012]);
        let count = 26;
        let place = |line: &[[f32; 2]], t: f32| {
            let at = t * (line.len() - 1) as f32;
            let i = (at as usize).min(line.len() - 2);
            Vec2::from(line[i])
                .lerp(Vec2::from(line[i + 1]), at - i as f32)
                .to_array()
        };
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            bar(s, BRICK, f, place(&inner, t), place(&outer, t), 0.075, [0.012, 0.02]);
        }
        // Battlements: a raised piece of wall, then a low one, each under a course of bricks on edge.
        let pieces = ((b - a) / 0.56).round() as usize | 1;
        let wide = (b - a) / pieces as f32;
        for i in 0..pieces {
            let at = [a + wide * i as f32, a + wide * (i + 1) as f32];
            let top = y1 + if i % 2 == 0 { 0.26 } else { 0.06 };
            slab(s, BRICK, f, at, [y1, top], [-WALL, 0.0]);
            slab(
                s,
                DARK_BRICK,
                f,
                [at[0] - 0.03, at[1] + 0.03],
                [top, top + 0.07],
                [-WALL - 0.04, 0.045 + if i % 2 == 0 { 0.004 } else { 0.0 }],
            );
        }
    }
    SITE.level(
        s,
        C(0x77787a),
        &[
            [u0 + 0.2, v0 + 0.2],
            [LEFT, v0 + 0.2],
            [LEFT, v1 - 0.2],
            [u0 + 0.2, v1 - 0.2],
        ],
        39.4,
        true,
    );
    drain(s, C(0x35241f), SITE.facing(v0), -0.24, [35.2, 40.3]);
    drain(s, C(0x35241f), SITE.behind(v1), 0.24, [34.7, 40.3]);
}

/// The brick walls at the sides of the porch.
const RAIL: [f32; 2] = [FLOOR, FLOOR + 0.95];
/// The front posts, two at each corner.
const POSTS: [f32; 4] = [
    PORCH - PORCH_HALF,
    PORCH - PORCH_HALF + 0.36,
    PORCH + PORCH_HALF - 0.36,
    PORCH + PORCH_HALF,
];

fn porch(s: &mut Scene) {
    let beam = [37.78, 38.0];
    for u in POSTS {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.085, u + 0.085],
            [FLOOR, beam[0]],
            [PORCH_FRONT - 0.085, PORCH_FRONT + 0.085],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.11, u + 0.11],
            [FLOOR, FLOOR + 1.1],
            [PORCH_FRONT - 0.11, PORCH_FRONT + 0.11],
        );
    }
    for way in [-1.0, 1.0] {
        let u = PORCH + way * PORCH_HALF;
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.085, u + 0.085],
            [FLOOR, beam[0]],
            [FORE - 0.2, FORE - 0.01],
        );
        SITE.cuboid(s, TRIM, [u - 0.09, u + 0.09], beam, [PORCH_FRONT + 0.1, FORE]);
        SITE.cuboid(
            s,
            DARK_BRICK,
            [u - 0.055, u + 0.055],
            [RAIL[0], RAIL[1] - 0.08],
            [PORCH_FRONT + 0.11, FORE - 0.2],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.075, u + 0.075],
            [RAIL[1] - 0.08, RAIL[1]],
            [PORCH_FRONT + 0.11, FORE - 0.2],
        );
        // Herringbone.
        for (f, middle) in [
            (SITE.right(u + 0.055), (PORCH_FRONT + FORE) / 2.0 - 0.05),
            (SITE.left(u - 0.055), -(PORCH_FRONT + FORE) / 2.0 + 0.05),
        ] {
            for i in 0..7 {
                let y = RAIL[0] + 0.02 + i as f32 * 0.115;
                for side in [-1.0, 1.0] {
                    let to = (y + 0.38 - (RAIL[1] - 0.1)).max(0.0);
                    bar(
                        s,
                        BRICK,
                        f,
                        [middle, y],
                        [middle + side * (0.38 - to), y + 0.38 - to],
                        0.055,
                        [0.0, 0.006],
                    );
                }
            }
        }
        // The arched piece between the two posts of a corner.
        let (a, b) = if way < 0.0 {
            (POSTS[0], POSTS[1])
        } else {
            (POSTS[2], POSTS[3])
        };
        let f = SITE.facing(PORCH_FRONT);
        slab(
            s,
            TRIM,
            f,
            [a + 0.08, b - 0.08],
            [beam[0] - 0.12, beam[0]],
            [-0.05, 0.05],
        );
        slab(s, TRIM, f, [a + 0.08, b - 0.08], [36.75, 36.9], [-0.05, 0.05]);
    }
    let f = SITE.facing(PORCH_FRONT);
    let half = PORCH_HALF + 0.55;
    slab(s, TRIM, f, [PORCH - half, PORCH + half], beam, [-0.1, 0.11]);
    s.letters(Mat::Trim, "1238", f.p(PORCH, 37.89, 0.112), f.right, f.out, 0.02);
    // The open gable: upright timbers and two curved braces.
    let g = &roofs::PORCH_GABLE;
    let edge = |u: f32| g.peak - 0.14 - g.slope * (u - PORCH).abs();
    for i in -2..=2 {
        let u = PORCH + i as f32 * 0.38;
        slab(s, TRIM, f, [u - 0.055, u + 0.055], [beam[1], edge(u)], [-0.05, 0.05]);
    }
    for way in [-1.0, 1.0] {
        let line: Vec<[f32; 2]> = (0..=5)
            .map(|i| i as f32 / 5.0)
            .map(|t| [PORCH + way * (0.03 + 0.6 * t * t), 38.1 + 1.05 * t])
            .collect();
        for w in line.windows(2) {
            bar(s, TRIM, f, w[0], w[1], 0.09, [-0.04, 0.04]);
        }
    }
}
