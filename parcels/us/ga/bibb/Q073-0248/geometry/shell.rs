// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The library's outer walls with every window and doorway in them. What is seen, what is solid and what can be seen
//! through all come from one list of sides.

use super::*;

/// How thick the outer walls are: stone or brick outside, plaster inside.
pub(super) const THICK: f32 = 0.4;
const STONE: f32 = 0.25;
/// How far in from the outer face the panes and their frames are.
const PANE: f32 = 0.19;

/// A straight wall, along `v` if it stands at one `u`, or else along `u`.
#[derive(Clone, Copy)]
pub(super) struct Side {
    pub at_u: bool,
    pub at: f32,
    pub from: f32,
    pub to: f32,
    /// Whether its outer face looks the way that the other axis grows.
    pub ahead: bool,
    pub foot: f32,
    pub top: f32,
    pub paint: Mat,
    /// The part of it that is out of doors at street level.
    pub open: Option<[f32; 2]>,
    /// Which ends turn inwards, so that the wall must fill the corner.
    pub turns: [bool; 2],
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// Three lights together, the middle one a pair.
    Triple,
    /// Panes, across and up.
    Panes(usize, usize),
    /// Bars in the shape of a fan under a round head.
    Fan,
    /// Nothing in it.
    Way,
}

#[derive(Clone, Copy)]
pub(super) struct Hole {
    pub along: f32,
    pub wide: f32,
    pub low: f32,
    /// The head, or where the curve of a round head starts.
    pub high: f32,
    pub round: bool,
    pub kind: Kind,
}

impl Hole {
    fn crown(&self) -> f32 {
        self.high + if self.round { self.wide / 2.0 } else { 0.0 }
    }

    /// The top of the opening at `aside` from its middle.
    fn head(&self, aside: f32) -> f32 {
        let r = self.wide / 2.0;
        self.high
            + if self.round {
                (r * r - aside * aside).max(0.0).sqrt()
            } else {
                0.0
            }
    }
}

impl Side {
    /// The plan of a part of the wall, from `out` to `back` metres out from its outer face.
    pub fn part(&self, a: f32, b: f32, out: f32, back: f32) -> Vec<[f32; 2]> {
        let way = if self.ahead { 1.0 } else { -1.0 };
        let (p, q) = (self.at + way * out, self.at + way * back);
        FRAME.rect(if self.at_u {
            [p, a, q, b]
        } else {
            [a, p, b, q]
        })
    }

    /// The face that is `out` metres out from the wall's outer face.
    pub fn front(&self, out: f32) -> Front {
        let at = self.at + if self.ahead { out } else { -out };
        if self.at_u {
            Front::at_u(&FRAME, at, self.ahead)
        } else {
            Front::at_v(&FRAME, at, self.ahead)
        }
    }

    /// The face that the rooms see.
    pub fn inner(&self) -> Front {
        let at = self.at - if self.ahead { THICK } else { -THICK };
        if self.at_u {
            Front::at_u(&FRAME, at, !self.ahead)
        } else {
            Front::at_v(&FRAME, at, !self.ahead)
        }
    }

    pub fn point(&self, along: f32, out: f32) -> Vec2 {
        let at = self.at + if self.ahead { out } else { -out };
        if self.at_u {
            FRAME.at(at, along)
        } else {
            FRAME.at(along, at)
        }
    }
}

const fn side(
    at_u: bool,
    at: f32,
    [from, to]: [f32; 2],
    ahead: bool,
    top: f32,
    paint: Mat,
) -> Side {
    Side {
        at_u,
        at,
        from,
        to,
        ahead,
        foot: FOOT,
        top,
        paint,
        open: Some([from, to]),
        turns: [false, false],
    }
}

pub(super) const EAST: Side = side(true, -924.1, [227.0, 267.2], true, BLOCK_ROOF, Mat::Putty);
pub(super) const NORTH: Side = side(
    false,
    227.0,
    [-944.1, -924.1],
    false,
    BLOCK_ROOF,
    Mat::Putty,
);
const RECESS_SIDE: Side = Side {
    turns: [false, true],
    ..side(true, -944.1, [227.0, 230.4], false, BLOCK_ROOF, Mat::Putty)
};
const RECESS: Side = side(
    false,
    230.4,
    [-949.8, -944.1],
    false,
    BLOCK_ROOF,
    Mat::Putty,
);
/// The two walls of the block of 1979 that the older parts lean on.
const INWARD: Side = Side {
    open: None,
    turns: [false, true],
    ..side(true, -949.8, [230.4, 246.5], false, BLOCK_ROOF, Mat::Putty)
};
const STEP: Side = Side {
    open: None,
    ..side(
        false,
        246.5,
        [-957.7, -949.8],
        false,
        BLOCK_ROOF,
        Mat::Putty,
    )
};
const WEST: Side = Side {
    open: Some([251.2, 267.2]),
    ..side(true, -957.7, [246.5, 267.2], false, BLOCK_ROOF, Mat::Putty)
};
pub(super) const SOUTH: Side = side(false, 267.2, [-957.7, -924.1], true, BLOCK_ROOF, Mat::Putty);

pub(super) const COLLEGE: Side = side(true, -976.7, [225.9, 240.4], false, OLD_ROOF, Mat::Cream);
pub(super) const FLANK_WEST: Side = Side {
    turns: [false, true],
    ..side(false, 225.9, [-976.7, -969.0], false, OLD_ROOF, Mat::Cream)
};
pub(super) const FLANK_EAST: Side = Side {
    turns: [true, false],
    ..side(false, 225.9, [-956.8, -949.0], false, OLD_ROOF, Mat::Cream)
};
pub(super) const RETURN_WEST: Side =
    side(true, -969.0, [222.9, 225.9], false, OLD_ROOF, Mat::Cream);
pub(super) const RETURN_EAST: Side = side(true, -956.8, [222.9, 225.9], true, OLD_ROOF, Mat::Cream);
pub(super) const OLD_FRONT: Side =
    side(false, 222.9, [-969.0, -956.8], false, OLD_ROOF, Mat::Cream);
const OLD_END: Side = side(true, -949.0, [225.9, 230.4], true, OLD_ROOF, Mat::Cream);
pub(super) const OLD_BACK: Side = Side {
    open: None,
    ..side(false, 240.4, [-976.7, -949.8], true, OLD_ROOF, Mat::Cream)
};
/// The arches between the reading room and the alcove over the old front door.
pub(super) const ALCOVE: Side = Side {
    open: None,
    foot: SECOND - 0.4,
    ..side(false, 225.9, [-969.0, -956.8], false, OLD_ROOF, Mat::Cream)
};

pub(super) const WING_WEST: Side = side(true, -976.1, [240.4, 251.2], false, WING_ROOF, Mat::Cream);
pub(super) const WING_REAR: Side =
    side(false, 251.2, [-976.1, -957.7], true, WING_ROOF, Mat::Cream);

/// Every wall, and what is cut in it.
pub(super) fn sides() -> Vec<(Side, Vec<Hole>)> {
    let triple = |along: f32| Hole {
        along,
        wide: TRIPLE,
        low: 35.36,
        high: 37.12,
        round: false,
        kind: Kind::Triple,
    };
    let square = |along: f32| Hole {
        along,
        wide: TRIPLE,
        low: 39.1,
        high: 41.2,
        round: false,
        kind: Kind::Panes(4, 1),
    };
    let half = |along: f32| Hole {
        along,
        wide: 2.2,
        low: 43.0,
        high: 43.6,
        round: true,
        kind: Kind::Panes(2, 1),
    };
    let tall = |along: f32| Hole {
        along,
        wide: 2.2,
        low: 39.2,
        high: 41.6,
        round: true,
        kind: Kind::Fan,
    };
    let way = |along: f32, wide: f32, low: f32, high: f32| Hole {
        along,
        wide,
        low,
        high,
        round: false,
        kind: Kind::Way,
    };
    let flat = |along: f32, wide: f32| Hole {
        along,
        wide,
        low: 38.2,
        high: 41.3,
        round: false,
        kind: Kind::Panes(1, 2),
    };
    let upper = |bays: &[f32]| {
        bays.iter()
            .flat_map(|&b| [square(b), half(b)])
            .collect::<Vec<_>>()
    };
    let old = |bays: &[f32]| {
        bays.iter()
            .flat_map(|&b| [triple(b), tall(b)])
            .collect::<Vec<_>>()
    };
    let with = |mut holes: Vec<Hole>, more: Vec<Hole>| {
        holes.extend(more);
        holes
    };
    vec![
        (
            EAST,
            with(
                upper(&EAST_BAYS),
                EAST_BAYS[..4]
                    .iter()
                    .map(|&b| triple(b))
                    .chain([way(DOOR, ENTRANCE, FIRST, 37.12)])
                    .collect(),
            ),
        ),
        (
            NORTH,
            with(
                upper(&NORTH_BAYS),
                NORTH_BAYS[..2].iter().map(|&b| triple(b)).collect(),
            ),
        ),
        (RECESS_SIDE, vec![]),
        (RECESS, vec![triple(-946.6), square(-946.6)]),
        (
            INWARD,
            vec![
                way(241.8, 1.8, FIRST, FIRST + 2.4),
                way(READING_EAST, 2.2, SECOND, SECOND + 2.5),
            ],
        ),
        (
            STEP,
            vec![way(
                rooms::VESTIBULE[0],
                rooms::VESTIBULE[1],
                SECOND,
                SECOND + 2.7,
            )],
        ),
        (WEST, vec![]),
        (
            SOUTH,
            with(
                upper(&SOUTH_BAYS),
                SOUTH_BAYS.iter().map(|&b| triple(b)).collect(),
            ),
        ),
        (COLLEGE, old(&COLLEGE_BAYS)),
        (FLANK_WEST, old(&FLANK_BAYS[..2])),
        (FLANK_EAST, old(&FLANK_BAYS[2..])),
        (
            RETURN_WEST,
            vec![
                flat(224.4, 1.25),
                Hole {
                    wide: 1.2,
                    kind: Kind::Panes(2, 1),
                    ..triple(224.4)
                },
            ],
        ),
        (RETURN_EAST, vec![flat(224.4, 1.25)]),
        (
            OLD_FRONT,
            vec![
                flat(OLD_DOOR - 3.65, 1.3),
                flat(OLD_DOOR + 3.65, 1.3),
                Hole {
                    low: SECOND,
                    ..flat(OLD_DOOR, 1.7)
                },
            ],
        ),
        (OLD_END, vec![triple(228.2), tall(228.2)]),
        (
            OLD_BACK,
            vec![
                way(STACK_WAYS[0], 1.8, FIRST, FIRST + 2.3),
                way(STACK_WAYS[1], 1.8, FIRST, FIRST + 2.3),
                way(READING_BAYS[1], 1.9, SECOND, SECOND + 2.16),
                way(READING_BAYS[5], 1.9, SECOND, SECOND + 2.16),
            ],
        ),
        (
            ALCOVE,
            READING_BAYS[2..5]
                .iter()
                .map(|&along| Hole {
                    along,
                    low: SECOND,
                    kind: Kind::Way,
                    ..tall(0.0)
                })
                .collect(),
        ),
        (
            WING_WEST,
            WING_BAYS
                .iter()
                .flat_map(|&b| {
                    [
                        triple(b),
                        Hole {
                            wide: 2.1,
                            low: 39.0,
                            high: 40.7,
                            ..tall(b)
                        },
                    ]
                })
                .collect(),
        ),
        (
            WING_REAR,
            vec![
                square(-971.2),
                square(-963.4),
                way(BACK_DOORS, 1.92, FIRST, FIRST + 2.16),
            ],
        ),
    ]
}

/// The two sides of a light in a group of three: how far aside its middle is, its width, and its panes.
const LIGHTS: [(f32, f32, usize); 3] = [(-0.95, 0.42, 1), (0.0, 0.94, 2), (0.95, 0.42, 1)];

pub(super) fn build(m: &mut Model) {
    for (wall, holes) in sides() {
        let cuts = |from: f32| {
            holes
                .iter()
                .map(|h| {
                    [
                        h.along - h.wide / 2.0 - from,
                        h.along + h.wide / 2.0 - from,
                        if h.kind == Kind::Way || h.low == SECOND {
                            h.low - 0.02
                        } else {
                            h.low
                        },
                        h.crown(),
                    ]
                })
                .collect::<Vec<_>>()
        };
        let grow = |k: usize, plain: f32| if wall.turns[k] { THICK } else { plain };
        for (mat, middle, thick, plain) in [
            (Mat::Trim, STONE / 2.0, STONE, 0.0),
            (wall.paint, (STONE + THICK) / 2.0, THICK - STONE, -0.3),
        ] {
            let (from, to) = (wall.from - grow(0, plain), wall.to + grow(1, plain));
            m.wall(
                mat,
                wall.point(from, -middle),
                wall.point(to, -middle),
                thick,
                wall.foot,
                wall.top,
                &cuts(from),
            );
        }
        for h in &holes {
            let (a, b) = (h.along - h.wide / 2.0, h.along + h.wide / 2.0);
            if h.kind != Kind::Way {
                m.solid(
                    Mat::ClearGlass,
                    wall.part(a, b, -PANE - 0.01, -PANE + 0.01),
                    h.low,
                    h.crown(),
                );
            }
            if h.kind == Kind::Triple && h.wide > 2.0 {
                for x in [-0.605, 0.605] {
                    m.solid(
                        Mat::Trim,
                        wall.part(
                            h.along + x - 0.135,
                            h.along + x + 0.135,
                            -0.02,
                            0.02 - THICK,
                        ),
                        h.low,
                        h.high,
                    );
                }
            }
        }
    }
    courses(m);
}

/// A band along the outside of a wall, but not across the `gaps`.
fn band(
    m: &mut Model,
    wall: &Side,
    [from, to]: [f32; 2],
    (proud, deep): (f32, f32),
    (low, high): (f32, f32),
    gaps: &[[f32; 2]],
) {
    let mut start = from - proud;
    for gap in gaps.iter().copied().chain([[to + proud; 2]]) {
        m.show(
            Mat::Trim,
            wall.part(start, gap[0], proud, proud - deep),
            low,
            high,
        );
        start = gap[1];
    }
}

/// The bands of stone, the parapets, and the foot of the walls.
fn courses(m: &mut Model) {
    // How far each band stands out, how deep it goes from there, and from where to where it is up the wall.
    type Bands = &'static [((f32, f32), (f32, f32))];
    const BLOCK_LOW: Bands = &[
        ((0.08, 0.12), (37.14, 37.47)),
        ((0.14, 0.2), (37.47, 37.78)),
    ];
    const OLD_LOW: Bands = &[((0.1, 0.15), (37.14, 37.47)), ((0.2, 0.25), (37.47, 37.78))];
    const WING_LOW: Bands = &[((0.16, 0.2), (37.14, 37.78))];
    const BLOCK_HIGH: Bands = &[
        ((0.1, 0.15), (45.0, 45.15)),
        ((0.16, 0.2), (45.15, 45.4)),
        ((0.14, 0.2), (47.55, BLOCK_TOP)),
        ((0.06, 0.36), (46.45, BLOCK_TOP)),
    ];
    const OLD_HIGH: Bands = &[
        ((0.3, 0.35), (43.55, 43.85)),
        ((0.5, 0.55), (43.85, 44.1)),
        ((0.06, 0.36), (44.99, OLD_TOP)),
    ];
    const WING_HIGH: Bands = &[
        ((0.2, 0.25), (42.3, 42.6)),
        ((0.06, 0.36), (42.01, WING_TOP)),
    ];
    let doors: [(Side, [f32; 2]); 2] = [
        (EAST, [DOOR - ENTRANCE / 2.0, DOOR + ENTRANCE / 2.0]),
        (WING_REAR, [BACK_DOORS - 0.96, BACK_DOORS + 0.96]),
    ];
    let parts: [(&[Side], Bands, Bands, f32); 3] = [
        (
            &[EAST, NORTH, RECESS_SIDE, RECESS, INWARD, STEP, WEST, SOUTH],
            BLOCK_LOW,
            BLOCK_HIGH,
            0.08,
        ),
        (
            &[
                COLLEGE,
                FLANK_WEST,
                FLANK_EAST,
                RETURN_WEST,
                RETURN_EAST,
                OLD_FRONT,
                OLD_END,
                OLD_BACK,
            ],
            OLD_LOW,
            OLD_HIGH,
            0.12,
        ),
        (&[WING_WEST, WING_REAR], WING_LOW, WING_HIGH, 0.06),
    ];
    for (walls, low, high, base) in parts {
        for wall in walls {
            for &(depth, heights) in high {
                band(m, wall, [wall.from, wall.to], depth, heights, &[]);
            }
            let Some(open) = wall.open else { continue };
            for &(depth, heights) in low {
                band(m, wall, open, depth, heights, &[]);
            }
            let gaps: Vec<[f32; 2]> = doors
                .iter()
                .filter(|(w, _)| w.at_u == wall.at_u && w.at == wall.at)
                .map(|d| d.1)
                .collect();
            band(m, wall, open, (base, base + 0.05), (FOOT, 35.2), &gaps);
        }
    }
}

/// The wall over the curve of a round head, seen from outside, from inside and from below.
fn over_arch(s: &mut Scene, wall: &Side, h: &Hole) {
    const PARTS: usize = 20;
    let r = h.wide / 2.0;
    let (out, inner) = (wall.front(0.0), wall.inner());
    let curve = |i: usize| {
        let (sin, cos) = (i as f32 * std::f32::consts::PI / PARTS as f32).sin_cos();
        (h.along + r * cos, h.high + r * sin)
    };
    for i in 0..PARTS {
        let ((a, y), (b, z)) = (curve(i), curve(i + 1));
        for (front, mat) in [(out, Mat::Trim), (inner, wall.paint)] {
            let at = |along: f32, y: f32| front.face.at(front.aside(along), y, 0.0);
            s.mat(mat).quad(
                [at(a, y), at(b, z), at(b, h.crown()), at(a, h.crown())],
                front.face.out,
            );
        }
        let at = |along: f32, y: f32, back: f32| out.face.at(out.aside(along), y, -back);
        let down = at(h.along, h.high, 0.0) - at((a + b) / 2.0, (y + z) / 2.0, 0.0);
        s.mat(Mat::Trim).quad(
            [
                at(a, y, 0.0),
                at(b, z, 0.0),
                at(b, z, THICK),
                at(a, y, THICK),
            ],
            down.normalize(),
        );
    }
}

/// The frames, sills and arches of the windows, inside and out.
pub(super) fn draw(s: &mut Scene) {
    for (wall, holes) in sides() {
        let (out, inner, pane) = (wall.front(0.0), wall.inner(), wall.front(-PANE - 0.04));
        for h in holes.iter().filter(|h| h.round) {
            over_arch(s, &wall, h);
        }
        for h in holes.iter().filter(|h| h.kind != Kind::Way) {
            // The clear panes transmit the room lamps. They have no emission of their own.
            let p = wall.point(h.along, -PANE);
            s.gameplay.lights.push(json!({
                "kind":"window","paint":"ClearGlass","when":"room_lamps",
                "at":[p.x,(h.low+h.crown())/2.0,p.y],
                "out":wall.front(0.0).face.out.to_array(),
                "size":[h.wide,h.crown()-h.low,0.02],
                "srgb":[1.0,0.84,0.64],"strength":0.0
            }));
            let (r, high) = (h.wide / 2.0, h.high);
            s.on_front(
                Mat::Trim,
                out,
                h.along,
                (h.low - 0.14, h.low + 0.004),
                h.wide + 0.25,
                -0.15,
                0.31,
            );
            s.on_front(
                Mat::Trim,
                inner,
                h.along,
                (h.low - 0.06, h.low + 0.004),
                h.wide + 0.15,
                -0.15,
                0.21,
            );
            let bars = |s: &mut Scene, aside: f32, wide: f32, across: usize, up: usize| {
                for i in 0..=across {
                    let thick = if i == 0 || i == across { 0.07 } else { 0.045 };
                    let x = aside + (wide - 0.06) * (i as f32 / across as f32 - 0.5);
                    s.on_front(
                        Mat::Charcoal,
                        pane,
                        h.along + x,
                        (h.low, if h.round { h.head(x) } else { high }),
                        thick,
                        0.0,
                        0.08,
                    );
                }
                for i in 0..=up {
                    let y = h.low + (high - h.low - 0.06) * i as f32 / up as f32;
                    s.on_front(
                        Mat::Charcoal,
                        pane,
                        h.along + aside,
                        (y, y + 0.06),
                        wide,
                        0.0,
                        0.08,
                    );
                }
            };
            match h.kind {
                Kind::Triple => {
                    for (aside, wide, across) in LIGHTS {
                        bars(s, aside, wide, across, 1);
                        s.on_front(
                            Mat::Charcoal,
                            pane,
                            h.along + aside,
                            (36.7, 36.77),
                            wide,
                            0.0,
                            0.08,
                        );
                    }
                }
                Kind::Panes(across, up) => bars(s, 0.0, h.wide, across, up),
                Kind::Fan => {
                    bars(s, 0.0, h.wide, 1, 1);
                    let aside = pane.aside(h.along);
                    for x in [-0.4, 0.4] {
                        s.on_front(
                            Mat::Charcoal,
                            pane,
                            h.along + x,
                            (h.low, high),
                            0.05,
                            0.0,
                            0.08,
                        );
                    }
                    s.arch_band(Mat::Charcoal, pane.face, aside, high, r * 0.52, 0.05, 0.08);
                    for turn in [0.25_f32, 0.5, 0.75].map(|t| t * std::f32::consts::PI) {
                        let (sin, cos) = turn.sin_cos();
                        s.bar(
                            Mat::Charcoal,
                            pane.face,
                            (aside + cos * r * 0.52, high + sin * r * 0.52),
                            (aside + cos * r, high + sin * r),
                            0.04,
                            0.05,
                        );
                    }
                }
                Kind::Way => {}
            }
            if h.round && h.kind != Kind::Way {
                s.arch_band(
                    Mat::Charcoal,
                    pane.face,
                    pane.aside(h.along),
                    high,
                    r - 0.07,
                    0.07,
                    0.08,
                );
                s.arch_band(Mat::Trim, out.face, out.aside(h.along), high, r, 0.16, 0.12);
            }
        }
    }
}
