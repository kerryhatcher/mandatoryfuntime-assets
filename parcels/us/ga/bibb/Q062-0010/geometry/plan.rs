//! The walls, floors and stairs. Places are in pixels of the architect's plan, `x` to the right and `y` toward the street.

use super::{
    runs::{
        Fill::{self, Glass, Open, Shut},
        Hole, Kind, Leaf, Run, Side, member, spans,
    },
    *,
};

const fn side(wall: Ink, trim: Ink, floor: Option<f32>) -> Side {
    Side {
        wall,
        trim,
        kind: Kind::Plain,
        floor,
    }
}

const OUT: Side = side(BOARD, CASING, None);
const LIVING: Side = side(PLASTER, WHITE, Some(MAIN));
const DINING: Side = side(PAPER, WHITE, Some(MAIN));
const KITCHEN: Side = side(C(0xd9d6c8), WHITE, Some(MAIN));
const STAIR: Side = side(PLASTER, WHITE, None);
const LOW: Side = side(PLASTER, WHITE, Some(LANDING));
const CAR: Side = side(BARE, C(0x8a8170), Some(GARAGE));
const WASH: Side = side(C(0xc9cdc4), WHITE, Some(GARAGE));
const BED: Side = side(BLUSH, WHITE, Some(FRONT));
const HALL: Side = side(PLASTER, WHITE, Some(FRONT));
const BATH: Side = side(MARBLED, WHITE, Some(FRONT));
const GUEST: Side = side(C(0xc9ccb9), WHITE, Some(REAR));

/// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that
/// line. Its openings are given by where they are along the plan.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    thick: f32,
    sides: [Side; 2],
    [foot, high]: [f32; 2],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let axis = usize::from(a[0] == b[0]);
    let along = |x: f32| (x - a[axis]).abs() * SCALE;
    let holes = holes
        .iter()
        .map(|&(ends, y, fill)| {
            let [p, q] = ends.map(along);
            Hole {
                at: [p.min(q), p.max(q)],
                y,
                fill,
            }
        })
        .collect();
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes,
    }
}

/// The same with a line for its top: places along the plan and heights.
fn peaked(run: Run, from: f32, line: &[[f32; 2]]) -> Run {
    Run {
        crown: line.iter().map(|&[x, y]| [(x - from).abs() * SCALE, y]).collect(),
        ..run
    }
}

const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: false,
    open: false,
};

fn door(id: &'static str, label: &'static str, leaf: Leaf) -> Fill {
    Fill::Door(Leaf { id, label, ..leaf })
}

/// Doorways on the main floor.
const WAY: [f32; 2] = [MAIN, MAIN + 2.07];
/// Where the walls of the two levels meet.
const SEAM: f32 = 34.05;
const SILL: f32 = 32.68;
const T: f32 = 0.2;

/// The outer walls.
fn outer() -> Vec<Run> {
    let brick = |r: Run| Run {
        base: Some((31.02, BRICK)),
        ..r
    };
    let foot = 29.2;
    vec![
        brick(wall(
            [245.0, 640.0],
            [855.0, 640.0],
            T,
            [OUT, LIVING],
            [foot, 34.45],
            &[
                ([325.0, 385.0], [MAIN + 0.06, 33.5], Glass(1)),
                ([520.0, 580.0], [MAIN + 0.06, 33.5], Glass(1)),
                (
                    [725.0, 783.0],
                    WAY,
                    door("league_front", "Front door", Leaf { mat: Mat::Pine, ..LEAF }),
                ),
                ([725.0, 783.0], [WAY[1] + 0.1, WAY[1] + 0.34], Glass(3)),
            ],
        )),
        peaked(
            brick(wall(
                [245.0, 397.0],
                [245.0, 640.0],
                T,
                [OUT, LIVING],
                [foot, 34.45],
                &[],
            )),
            397.0,
            &[[397.0, 34.72], [517.0, 35.96], [640.0, 34.52]],
        ),
        brick(wall(
            [644.0, 397.0],
            [245.0, 397.0],
            T,
            [OUT, LIVING],
            [foot, 34.6],
            &[
                ([574.0, 522.0], WAY, door("league_terrace", "Terrace door", LEAF)),
                ([510.0, 386.0], [MAIN + 0.12, 33.6], Glass(1)),
                (
                    [376.0, 324.0],
                    WAY,
                    door("league_terrace_two", "Terrace door", Leaf { left: true, ..LEAF }),
                ),
            ],
        )),
        brick(wall(
            [640.0, 205.0],
            [640.0, 397.0],
            T,
            [OUT, DINING],
            [foot, 34.1],
            &[([338.0, 389.0], WAY, door("league_dining", "Dining room door", LEAF))],
        )),
        brick(wall(
            [855.0, 205.0],
            [640.0, 205.0],
            T,
            [OUT, DINING],
            [foot, 34.1],
            &[([835.0, 665.0], [MAIN + 0.1, 33.62], Glass(3))],
        )),
        brick(wall(
            [855.0, 270.0],
            [855.0, 205.0],
            T,
            [OUT, side(PLASTER, WHITE, Some(MAIN))],
            [foot, 34.1],
            &[],
        )),
        // The boards round the deck.
        wall([855.0, 205.0], [640.0, 205.0], 0.12, [OUT, OUT], [34.1, 35.0], &[]),
        wall([640.0, 205.0], [640.0, 412.0], 0.12, [OUT, OUT], [34.1, 35.0], &[]),
        wall([855.0, 270.0], [855.0, 205.0], 0.12, [OUT, OUT], [34.1, 35.0], &[]),
        // The kitchen, the foot of the back stair, and the bedroom over them.
        brick(wall(
            [1060.0, 270.0],
            [855.0, 270.0],
            T,
            [OUT, KITCHEN],
            [29.0, SEAM],
            &[([945.0, 900.0], [32.15, 33.6], Glass(1))],
        )),
        brick(wall(
            [1060.0, 455.0],
            [1060.0, 270.0],
            T,
            [OUT, KITCHEN],
            [29.0, SEAM],
            &[([385.0, 335.0], [32.4, 33.6], Glass(1))],
        )),
        wall(
            [1060.0, 515.0],
            [1060.0, 455.0],
            T,
            [OUT, LOW],
            [29.0, SEAM],
            &[(
                [509.0, 458.0],
                [LANDING, LANDING + 2.05],
                door("league_side", "Side door", Leaf { panes: 8, ..LEAF }),
            )],
        ),
        peaked(
            wall(
                [1060.0, 270.0],
                [855.0, 270.0],
                T,
                [OUT, GUEST],
                [SEAM, 36.5],
                &[([983.0, 937.0], [34.95, 36.2], Glass(1))],
            ),
            1060.0,
            &[[1060.0, 36.58], [957.0, 37.38], [855.0, 36.52]],
        ),
        wall(
            [1060.0, 515.0],
            [1060.0, 270.0],
            T,
            [OUT, GUEST],
            [SEAM, 36.55],
            &[([420.0, 375.0], [34.95, 36.2], Glass(1))],
        ),
        wall(
            [855.0, 270.0],
            [855.0, 515.0],
            T,
            [OUT, GUEST],
            [SEAM, 36.5],
            &[(
                [378.0, 430.0],
                [REAR, REAR + 1.98],
                door("league_deck", "Deck door", LEAF),
            )],
        ),
        wall([855.0, 515.0], [855.0, 640.0], T, [OUT, STAIR], [SEAM, 36.5], &[]),
        // The front bedroom, over the garage.
        wall([855.0, 640.0], [855.0, 850.0], T, [OUT, CAR], [28.9, SILL], &[]),
        peaked(
            wall(
                [855.0, 640.0],
                [855.0, 850.0],
                T,
                [OUT, BED],
                [SILL, 35.8],
                &[([716.0, 763.0], [33.5, 35.3], Glass(1))],
            ),
            640.0,
            &[[640.0, 36.55], [662.0, 36.55], [725.0, 37.35], [850.0, 35.85]],
        ),
        wall([855.0, 850.0], [1195.0, 850.0], T, [OUT, CAR], [28.9, SILL], &[]),
        wall(
            [855.0, 850.0],
            [1195.0, 850.0],
            T,
            [OUT, BED],
            [SILL, 35.8],
            &[
                ([917.0, 969.0], [34.74, 35.46], Glass(1)),
                ([1084.0, 1140.0], [34.74, 35.46], Glass(1)),
            ],
        ),
        wall(
            [1195.0, 850.0],
            [1195.0, 515.0],
            T,
            [OUT, CAR],
            [28.9, SILL],
            &[([834.0, 690.0], [GARAGE, 31.85], Open)],
        ),
        peaked(
            wall(
                [1195.0, 850.0],
                [1195.0, 587.0],
                T,
                [OUT, BED],
                [SILL, 35.6],
                &[
                    ([770.0, 725.0], [34.0, 35.4], Glass(1)),
                    ([632.0, 592.0], [34.1, 35.4], Glass(1)),
                ],
            ),
            850.0,
            &[[850.0, 35.85], [725.0, 37.35], [587.0, 35.7]],
        ),
        peaked(
            wall([1195.0, 587.0], [1195.0, 515.0], T, [OUT, BATH], [SILL, 34.76], &[]),
            587.0,
            &[[587.0, 35.7], [515.0, 34.82]],
        ),
        wall(
            [1195.0, 515.0],
            [1060.0, 515.0],
            T,
            [OUT, WASH],
            [28.9, SILL],
            &[(
                [1146.0, 1095.0],
                [GARAGE, GARAGE + 2.05],
                door("league_wash", "Half bath", LEAF),
            )],
        ),
        wall([1195.0, 515.0], [1060.0, 515.0], T, [OUT, BATH], [SILL, 34.76], &[]),
        // Over the bath's wall, where the back wing stands out of the roof.
        wall([1066.0, 637.0], [1066.0, 515.0], T, [OUT, STAIR], [34.82, 36.55], &[]),
    ]
}

fn inner() -> Vec<Run> {
    let thin = 0.1;
    let shut = |ends: [f32; 2], y: f32, count: usize| (ends, [y + 0.02, y + 2.02], Shut(count));
    vec![
        wall([643.0, 397.0], [643.0, 450.0], T, [LIVING, DINING], [31.2, SEAM], &[]),
        wall(
            [643.0, 450.0],
            [643.0, 630.0],
            T,
            [LIVING, LIVING],
            [31.2, SEAM],
            &[([488.0, 552.0], WAY, Open)],
        ),
        wall(
            [654.0, 455.0],
            [844.0, 455.0],
            T,
            [LIVING, DINING],
            [31.2, SEAM],
            &[([722.0, 780.0], WAY, Open)],
        ),
        wall(
            [844.5, 268.0],
            [844.5, 444.0],
            T,
            [side(PLASTER, WHITE, Some(MAIN)), KITCHEN],
            [31.2, SEAM],
            &[(
                [388.0, 440.0],
                WAY,
                door("league_kitchen", "Kitchen", Leaf { open: true, ..LEAF }),
            )],
        ),
        // The foyer is open to the stairs.
        wall(
            [844.5, 455.0],
            [844.5, 630.0],
            T,
            [LIVING, STAIR],
            [31.2, SEAM],
            &[([461.0, 578.0], [MAIN, 33.55], Open)],
        ),
        wall(
            [855.0, 455.0],
            [912.0, 455.0],
            T,
            [LIVING, KITCHEN],
            [31.2, SEAM],
            &[([858.0, 908.5], WAY, Open)],
        ),
        wall([912.0, 455.0], [1050.0, 455.0], T, [LOW, KITCHEN], [29.2, SEAM], &[]),
        wall(
            [1060.0, 515.0],
            [922.0, 515.0],
            T,
            [LOW, CAR],
            [29.2, 33.8],
            &[(
                [1048.0, 998.0],
                [LANDING, LANDING + 2.03],
                door("league_garage", "Garage", LEAF),
            )],
        ),
        // Beside the stair, and under it.
        wall(
            [922.0, 507.0],
            [922.0, 588.0],
            T,
            [STAIR, CAR],
            [29.2, SLEEP + 0.03],
            &[],
        ),
        wall([922.0, 588.0], [922.0, 651.0], thin, [STAIR, CAR], [29.2, 32.66], &[]),
        wall([866.0, 645.0], [922.0, 645.0], thin, [CAR, STAIR], [29.2, 32.66], &[]),
        // The hall, the closets, the bath and the front bedroom.
        wall(
            [1055.0, 637.0],
            [866.0, 637.0],
            T,
            [HALL, BED],
            [SILL, SLEEP + 0.03],
            &[([1052.0, 1002.0], [FRONT, FRONT + 2.03], Open)],
        ),
        wall(
            [1184.0, 637.0],
            [1055.0, 637.0],
            T,
            [BATH, BED],
            [SILL, SLEEP + 0.03],
            &[],
        ),
        wall(
            [1055.0, 515.0],
            [1055.0, 637.0],
            T,
            [HALL, BATH],
            [SILL, 34.82],
            &[([579.0, 629.0], [FRONT, FRONT + 1.85], Open)],
        ),
        wall(
            [931.0, 580.0],
            [997.0, 580.0],
            thin,
            [HALL, HALL],
            [SILL, SLEEP + 0.03],
            &[shut([936.0, 991.0], FRONT, 2)],
        ),
        wall(
            [997.0, 580.0],
            [997.0, 526.0],
            thin,
            [HALL, HALL],
            [SILL, REST + 0.03],
            &[],
        ),
        wall(
            [915.0, 839.0],
            [915.0, 770.0],
            thin,
            [BED, BED],
            [SILL, SLEEP + 0.03],
            &[shut([832.0, 778.0], FRONT, 2)],
        ),
        wall(
            [915.0, 770.0],
            [866.0, 770.0],
            thin,
            [BED, BED],
            [SILL, SLEEP + 0.03],
            &[],
        ),
        // The front wall of the back bedroom.
        wall(
            [866.0, 515.0],
            [1050.0, 515.0],
            T,
            [STAIR, GUEST],
            [33.95, REST + 0.05],
            &[
                ([999.0, 1050.0], [33.95, REAR + 2.0], Open),
                shut([936.0, 991.0], REAR, 2),
            ],
        ),
        // The coat closets at each side of the front door.
        wall(
            [712.0, 592.0],
            [654.0, 592.0],
            thin,
            [LIVING, LIVING],
            [31.2, SEAM],
            &[shut([706.0, 661.0], MAIN, 1)],
        ),
        wall(
            [844.0, 592.0],
            [796.0, 592.0],
            thin,
            [LIVING, LIVING],
            [31.2, SEAM],
            &[shut([839.0, 801.0], MAIN, 1)],
        ),
        wall(
            [712.0, 629.0],
            [712.0, 592.0],
            thin,
            [LIVING, LIVING],
            [31.2, SEAM],
            &[],
        ),
        wall(
            [796.0, 592.0],
            [796.0, 629.0],
            thin,
            [LIVING, LIVING],
            [31.2, SEAM],
            &[],
        ),
        // The half bath in the garage.
        wall(
            [1075.0, 526.0],
            [1075.0, 605.0],
            thin,
            [CAR, WASH],
            [29.3, 32.66],
            &[([540.0, 591.0], [GARAGE, GARAGE + 2.03], Open)],
        ),
        wall([1075.0, 605.0], [1184.0, 605.0], thin, [CAR, WASH], [29.3, 32.66], &[]),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// Where the ground is cut away: the garage and the foot of the back stair.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([857.0, 517.0, 1193.0, 848.0]), GARAGE),
        (area([912.0, 453.0, 1058.0, 519.0]), LANDING - 0.06),
    ]
}

/// The floors: outline, height and boards.
fn floors() -> Vec<([f32; 4], f32, Mat)> {
    vec![
        ([247.0, 399.0, 648.0, 638.0], MAIN, Mat::Pine),
        ([648.0, 450.0, 858.0, 638.0], MAIN, Mat::Pine),
        ([642.0, 207.0, 850.0, 450.0], MAIN, Mat::Pine),
        ([850.0, 272.0, 1058.0, 450.0], MAIN, Mat::Pine),
        ([858.0, 450.0, 912.0, 514.0], MAIN, Mat::Pine),
        ([1000.0, 452.0, 1058.0, 518.0], LANDING, Mat::RedBrick),
        ([857.0, 518.0, 1193.0, 848.0], GARAGE, Mat::Concrete),
        ([857.0, 590.0, 922.0, 638.0], TURN, Mat::Pine),
        ([926.0, 517.0, 1193.0, 588.0], FRONT, Mat::Pine),
        ([922.0, 588.0, 1193.0, 638.0], FRONT, Mat::Pine),
        ([857.0, 638.0, 1193.0, 848.0], FRONT, Mat::Pine),
        ([857.0, 272.0, 1058.0, 505.0], REAR, Mat::Pine),
        ([642.0, 207.0, 857.0, 446.0], REAR + 0.01, Mat::Bark),
    ]
}

pub fn build(m: &mut Model) {
    for (r, y, mat) in floors() {
        m.floor(area(r), y, 0.2, mat, Mat::Bark);
    }
    let flight = |m: &mut Model, foot: [f32; 2], head: [f32; 2], wide: f32, y: [f32; 2]| {
        outdoors::steps(m, at(foot[0], foot[1]), at(head[0], head[1]), wide, y, Mat::Pine)
    };
    flight(m, [889.0, 512.0], [889.0, 590.0], 1.2, [MAIN, TURN]);
    flight(m, [1000.0, 485.0], [912.0, 485.0], 1.05, [LANDING, MAIN]);
    flight(m, [1026.0, 582.0], [1026.0, 505.0], 0.98, [FRONT, REAR]);
    for run in runs() {
        run.build(m);
    }
}

pub fn draw(s: &mut Scene) {
    for run in outer() {
        run.draw(s);
        siding(s, &run, 0);
        if matches!(run.sides[1].wall, C(0x6a564a)) {
            siding(s, &run, 1);
        }
        for h in run.holes.iter().filter(|h| matches!(h.fill, Glass(_))) {
            sashes(s, &run, h);
        }
    }
    for run in inner() {
        run.draw(s);
    }
    paper(s);
    // The skirting of the landing, a step under the hall.
    cube_on(s, WHITE, [866.0, 634.8, 922.0, 638.0], [TURN, FRONT + 0.03]);
    cube_on(
        s,
        C(0x8a6040),
        [920.6, 588.5, 923.0, 634.8],
        [TURN - 0.02, FRONT - 0.006],
    );
    // The rail at the wall of the stair, the low rail at the foyer's side, and the garage's door, which is up.
    let up = |x: f32, y: f32, high: f32| {
        let p = at(x, y);
        Vec3::new(p.x, high, p.y)
    };
    beam(
        s,
        OAK,
        up(919.0, 520.0, MAIN + 1.08),
        up(919.0, 576.0, TURN + 0.7),
        [0.045, 0.045],
    );
    cube_on(s, WHITE, [851.5, 536.0, 857.0, 541.0], [MAIN, MAIN + 1.3]);
    beam(
        s,
        OAK,
        up(854.0, 541.0, MAIN + 1.25),
        up(854.0, 578.0, MAIN + 1.95),
        [0.05, 0.05],
    );
    for y in [548.0, 556.0, 564.0, 572.0] {
        let t = (y - 512.0) / 78.0;
        cube_on(
            s,
            WHITE,
            [853.0, y - 1.0, 855.0, y + 1.0],
            [MAIN + 1.4 * t - 0.1, MAIN + 1.4 * t + 0.71],
        );
    }
    for i in 0..4 {
        cube_on(
            s,
            C(0x5f4c40),
            [1050.0 + 34.0 * i as f32, 692.0, 1083.0 + 34.0 * i as f32, 832.0],
            [32.3, 32.35],
        );
    }
    for y in [689.0, 835.0] {
        cube_on(s, M(Mat::Metal), [1046.0, y - 1.5, 1186.0, y + 1.5], [32.27, 32.31]);
    }
}

/// How high a wall reaches along its front.
fn top(run: &Run, u: f32) -> f32 {
    run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
        w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
    })
}

/// The lower edges of the redwood boards, which are eight inches wide and not quite straight.
fn siding(s: &mut Scene, run: &Run, i: usize) {
    let (f, long) = (if i == 0 { run.front() } else { run.back() }, run.length());
    let crest = run.crown.iter().map(|p| p[1]).fold(run.high, f32::max);
    let mut dice = Dice((f.at.x * 13.0 + f.at.z * 7.0 + run.foot).abs() as u32 + 3);
    let mut y = (run.foot.max(run.base.map_or(0.0, |b| b.0)) / 0.2).ceil() * 0.2 + 0.03;
    while y < crest - 0.04 {
        // Where the top of the wall is over this board.
        let places: Vec<f32> = (0..=60)
            .map(|k| long * k as f32 / 60.0)
            .filter(|&u| y + 0.03 < top(run, u).max(run.high))
            .collect();
        if let (Some(a), Some(b)) = (places.first(), places.last()) {
            let taken = run
                .holes
                .iter()
                .filter(|h| h.y[0] - 0.08 < y && h.y[1] + 0.1 > y)
                .map(|h| {
                    if i == 0 {
                        [h.at[0] - 0.1, h.at[1] + 0.1]
                    } else {
                        [long - h.at[1] - 0.1, long - h.at[0] + 0.1]
                    }
                });
            for [a, b] in spans([a.max(0.01), b.min(long - 0.01)], taken) {
                let mut u = a;
                while u < b - 0.01 {
                    let end = if b - u < 1.6 { b } else { u + 0.9 + 1.2 * dice.roll() }.min(b);
                    let ink = [C(0x3d3029), C(0x46382f), C(0x382c26)][(dice.roll() * 3.0) as usize % 3];
                    slab(s, ink, f, [u, end], [y, y + 0.02 + 0.012 * dice.roll()], [-0.01, 0.015]);
                    u = end;
                }
            }
        }
        y += 0.2;
    }
}

/// The white sashes of a window with their panes: large ones in the window of the living room.
fn sashes(s: &mut Scene, run: &Run, h: &Hole) {
    let (f, d, inks) = (run.front(), -run.thick[0], [WHITE, WHITE]);
    let Glass(parts) = h.fill else { return };
    let part = (h.at[1] - h.at[0]) / parts as f32;
    let tall = h.y[1] - h.y[0];
    let large = parts == 1 && part > 1.8;
    let [cols, rows] = if large {
        [3, 3]
    } else if tall < 0.4 {
        [1, 1]
    } else if parts == 3 {
        [3, 4]
    } else {
        [
            (part / 0.27).round() as usize,
            ((tall / 0.7).round() as usize).max(1) * 2,
        ]
    };
    for i in 0..parts {
        let (a, b) = (
            h.at[0] + part * i as f32 + 0.056,
            h.at[0] + part * (i + 1) as f32 - 0.056,
        );
        let (low, high) = (h.y[0] + 0.056, h.y[1] - 0.056);
        for u in [[a, a + 0.035], [b - 0.035, b]] {
            member(s, f, u, [low, high], d, 0.03, inks);
        }
        for y in [[low, low + 0.05], [high - 0.035, high]] {
            member(s, f, [a + 0.035, b - 0.035], y, d, 0.03, inks);
        }
        let thick = if large { 0.022 } else { 0.011 };
        for k in 1..cols {
            let u = a + (b - a) * k as f32 / cols as f32;
            member(s, f, [u - thick, u + thick], [low + 0.05, high - 0.035], d, 0.022, inks);
        }
        for k in 1..rows {
            let y = low + (high - low) * k as f32 / rows as f32;
            let half = if !large && k * 2 == rows { 0.024 } else { thick };
            member(
                s,
                f,
                [a + 0.035, b - 0.035],
                [y - half, y + half],
                d,
                if half > 0.022 { 0.028 } else { 0.018 },
                inks,
            );
        }
    }
}

/// Leaves and tendrils on the wallpaper of the dining room.
fn paper(s: &mut Scene) {
    let mut dice = Dice(31);
    let (left, back) = (SITE.right(right_of(640.0) + T), SITE.facing(in_from(205.0) - T));
    for (f, from, to, holes) in [
        (
            left,
            in_from(444.0) + 0.03,
            in_from(205.0) - T - 0.02,
            vec![[in_from(389.0) - 0.12, in_from(338.0) + 0.12]],
        ),
        (
            back,
            right_of(640.0) + T + 0.02,
            right_of(844.0) - 0.03,
            vec![[right_of(665.0) - 0.14, right_of(835.0) + 0.14]],
        ),
    ] {
        let mut y = MAIN + 0.2;
        while y < HIGH - 0.25 {
            let mut u = from + 0.12 * dice.roll();
            while u < to - 0.1 {
                if !holes.iter().any(|h| u + 0.1 > h[0] && u < h[1]) {
                    let (r, turn) = (0.045 + 0.02 * dice.roll(), dice.roll() * 3.0);
                    let leaf = [[0.0, -r], [r * 0.6, 0.0], [0.0, r], [-r * 0.6, 0.0]].map(|[a, b]| {
                        [
                            u + 0.05 + a * turn.cos() - b * turn.sin(),
                            y + a * turn.sin() + b * turn.cos(),
                        ]
                    });
                    poly(
                        s,
                        C(0x7d8464),
                        f,
                        &leaf,
                        if f.at == left.at && u < in_from(397.0) {
                            0.061
                        } else {
                            0.005
                        },
                    );
                }
                u += 0.17;
            }
            y += 0.15;
        }
    }
}
