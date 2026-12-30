//! The inside of the sanctuary: the vestibule, the nave with its pews, and the passages beside the choir. What is felt
//! is here too. Its own axes have `u` to the west of the middle and `v` back from the front of the portico, and heights
//! are above the nave's floor.

use super::*;
use crate::city::world::{
    facade::*,
    house::Site,
    kit::Frame,
    parcel::Door,
    parcels::st_joseph_church::shapes::{
        Ink::{self, M},
        *,
    },
};

pub const SITE: Site = Site(Frame {
    origin: Vec2::new(FRONT.x - BACK.y * AXIS, FRONT.y + BACK.x * AXIS),
    u: Vec2::new(-BACK.y, BACK.x),
    v: BACK,
});

/// Half the width of the building, and of the room.
pub const OUTER: f32 = 8.2;

/// The front wall, the wall between the vestibule and the nave, and the wall round the chancel: from and to.
pub const STREET: [f32; 2] = [4.4, 4.75];

pub const END: [f32; 2] = [34.8, 35.2];

pub const RAIL: f32 = 1.2;

/// The front doors: the middle of each, half its width, and their height.
pub const FRONT_DOORS: [[f32; 2]; 3] = [[-3.6, 0.625], [0.0, 1.15], [3.6, 0.625]];
pub const FRONT_HIGH: f32 = 3.05;
const NAVE_DOORS: [[f32; 2]; 3] = [[-3.25, 0.5], [0.0, 0.83], [3.25, 0.5]];
const NAVE_HIGH: f32 = 2.15;
pub const SIDE_DOOR: [f32; 2] = [6.55, 0.5];
pub const SIDE_HIGH: f32 = 2.2;

const CLEAR: Ink = M(Mat::ClearGlass);

/// The height of the nave's floor.
pub fn level() -> f32 {
    floor() + 0.12
}

/// The middles of the windows that light the nave. One more, at the front, lights a room beside the vestibule.
pub fn windows() -> impl Iterator<Item = f32> {
    (1..WINDOWS.2).map(|i| WINDOWS.0 + WINDOWS.1 * i as f32)
}

pub fn doors() -> Vec<Door> {
    let f = level();
    let (west, back) = (SITE.0.u, SITE.0.v);
    let mut all = Vec::new();
    let mut hang = |id, label, hinge: [f32; 2], along: Vec2, into: Vec2, width: f32, height: f32, mat, open| {
        all.push(Door {
            id,
            label,
            hinge: SITE.p3(hinge[0], f, hinge[1]),
            along,
            into,
            width,
            height: height - 0.02,
            mat,
            panes: 0,
            open,
        });
    };
    let [_, [_, wide], [u, half]] = FRONT_DOORS;
    hang(
        "hhbc_front_east",
        "Front door",
        [-wide + 0.07, 4.6],
        west,
        back,
        wide - 0.085,
        FRONT_HIGH,
        Mat::Putty,
        false,
    );
    hang(
        "hhbc_front_west",
        "Front door",
        [wide - 0.07, 4.6],
        -west,
        back,
        wide - 0.085,
        FRONT_HIGH,
        Mat::Putty,
        false,
    );
    hang(
        "hhbc_front_side_east",
        "Front door",
        [-u - half + 0.07, 4.6],
        west,
        back,
        half * 2.0 - 0.12,
        FRONT_HIGH,
        Mat::Putty,
        false,
    );
    hang(
        "hhbc_front_side_west",
        "Front door",
        [u + half - 0.07, 4.6],
        -west,
        back,
        half * 2.0 - 0.12,
        FRONT_HIGH,
        Mat::Putty,
        false,
    );
    let [_, [_, wide], [u, half]] = NAVE_DOORS;
    hang(
        "hhbc_nave_east",
        "Sanctuary door",
        [-wide + 0.07, 8.97],
        west,
        -back,
        wide - 0.085,
        NAVE_HIGH,
        Mat::Buff,
        true,
    );
    hang(
        "hhbc_nave_west",
        "Sanctuary door",
        [wide - 0.07, 8.97],
        -west,
        -back,
        wide - 0.085,
        NAVE_HIGH,
        Mat::Buff,
        true,
    );
    hang(
        "hhbc_nave_side_east",
        "Sanctuary door",
        [-u - half + 0.07, 8.97],
        west,
        -back,
        half * 2.0 - 0.12,
        NAVE_HIGH,
        Mat::Buff,
        false,
    );
    hang(
        "hhbc_nave_side_west",
        "Sanctuary door",
        [u + half - 0.07, 8.97],
        -west,
        -back,
        half * 2.0 - 0.12,
        NAVE_HIGH,
        Mat::Buff,
        false,
    );
    let [u, half] = SIDE_DOOR;
    hang(
        "hhbc_passage_east",
        "Door",
        [-u + half - 0.07, 35.0],
        -west,
        back,
        half * 2.0 - 0.12,
        SIDE_HIGH,
        Mat::Trim,
        true,
    );
    hang(
        "hhbc_passage_west",
        "Door",
        [u - half + 0.07, 35.0],
        west,
        back,
        half * 2.0 - 0.12,
        SIDE_HIGH,
        Mat::Trim,
        false,
    );
    all
}

pub(in crate::city) fn draw(s: &mut Scene) {
    outside(s);
}

/// The opening of a window of the nave, on a wall whose own `u` is `v` or `-v`.
fn window(u: f32, base: f32) -> Gap {
    Gap::new(u, 0.52, [base + RAIL + 0.03, base + 5.4], 0.0)
}

/// The brick outside, with the windows in it.
fn outside(s: &mut Scene) {
    let (base, brick, putty) = (level(), M(Mat::OrangeBrick), M(Mat::Putty));
    let foot = floor() - 3.6;
    let eaves = floor() + NAVE.eaves;
    for (f, way) in [(SITE.right(OUTER), 1.0), (SITE.left(-OUTER), -1.0)] {
        let ends = if way > 0.0 {
            [STREET[0], END[1]]
        } else {
            [-END[1], -STREET[0]]
        };
        let gaps: Vec<_> = windows().map(|v| window(v * way, base)).collect();
        brickwork(s, brick, f, ends, [foot, eaves], 0.3, &gaps);
        for g in &gaps {
            glazed(
                s,
                f,
                g,
                0.2,
                Sash {
                    frame: putty,
                    glass: CLEAR,
                    panes: [2, 3],
                    blind: None,
                },
            );
            hood(s, putty, f, g, 0.16, g.spring - g.foot, 0.05);
            slab(
                s,
                putty,
                f,
                [g.u - 0.8, g.u + 0.8],
                [g.foot - 0.14, g.foot + 0.01],
                [-0.2, 0.14],
            );
        }
        // The choir over the flat roofs beside it, and behind them.
        let choir = if way > 0.0 {
            SITE.right(CHOIR.b.1 - AXIS)
        } else {
            SITE.left(CHOIR.b.0 - AXIS)
        };
        let along = |a: f32, b: f32| if way > 0.0 { [a, b] } else { [-b, -a] };
        panel(
            s,
            brick,
            choir,
            along(END[1], 42.0),
            [floor() + 3.5, floor() + CHOIR.eaves],
            0.0,
        );
        panel(
            s,
            brick,
            choir,
            along(42.0, CHOIR.a.1),
            [foot, floor() + CHOIR.eaves],
            0.0,
        );
        let flat = if way > 0.0 { SITE.right(9.15) } else { SITE.left(-9.15) };
        panel(s, brick, flat, along(END[1], 42.0), [foot, floor() + 3.6], 0.0);
        let u = if way > 0.0 {
            [OUTER - 0.3, 9.15]
        } else {
            [-9.15, 0.3 - OUTER]
        };
        panel(s, brick, SITE.facing(END[1]), u, [foot, floor() + 3.6], 0.0);
        let u = if way > 0.0 { [-OUTER, -6.6] } else { [6.6, OUTER] };
        panel(s, brick, SITE.behind(END[1]), u, [floor() + 3.5, eaves], 0.0);
    }
    panel(
        s,
        brick,
        SITE.behind(CHOIR.a.1),
        [-CHOIR.b.1 + AXIS, -CHOIR.b.0 + AXIS],
        [foot, floor() + CHOIR.eaves],
        0.0,
    );
    // The front, with a frame round each door.
    let f = SITE.facing(STREET[0]);
    let gaps = FRONT_DOORS.map(|[u, half]| Gap::new(u, half, [base - 0.2, base + FRONT_HIGH], 0.0));
    brickwork(s, brick, f, [-OUTER, OUTER], [foot, eaves], 0.3, &gaps);
    for g in gaps {
        hood(s, putty, f, &g, 0.18, g.spring - g.foot, 0.08);
        for u in [[g.u - g.half, g.u - g.half + 0.02], [g.u + g.half - 0.02, g.u + g.half]] {
            slab(s, putty, f, u, [base, g.spring], [-0.345, -0.005]);
        }
        slab(
            s,
            putty,
            f,
            [g.u - g.half, g.u + g.half],
            [g.spring - 0.012, g.spring + 0.02],
            [-0.345, -0.005],
        );
    }
}
