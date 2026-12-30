//! The city hall itself: the block of walls, the podium, the colonnade, the pediment and the windows.

use super::{
    shapes::{Face, grow, rectangle},
    *,
};

/// The line of the walls behind the colonnade, and of the side walls.
pub const FRONT: f32 = 358.15;
pub const WEST: f32 = -206.4;
pub const EAST: f32 = -165.1;
/// The front of the porch across the wings and across the portico, and of the columns on them.
pub const WING_EDGE: f32 = 355.7;
pub const PORTICO_EDGE: f32 = 352.2;
pub const WING_COLUMNS: f32 = 356.3;
pub const PORTICO_COLUMNS: f32 = 352.7;
pub const PORCH: f32 = 3.0;
pub const CAPITALS: f32 = 10.65;

pub const PORTICO_X: [f32; 6] = [-194.8, -191.2, -187.55, -183.95, -180.35, -176.7];
pub const EAST_X: [f32; 5] = [-176.7, -174.0, -171.3, -168.6, -165.9];
pub const WEST_X: [f32; 5] = [-194.8, -197.5, -200.2, -202.9, -205.6];

/// Where each column stands.
pub fn columns() -> impl Iterator<Item = (f32, f32)> {
    PORTICO_X
        .iter()
        .map(|&x| (x, PORTICO_COLUMNS))
        .chain(EAST_X.iter().chain(&WEST_X).map(|&x| (x, WING_COLUMNS)))
}

/// The line that the face of the entablature follows.
pub const EAVES: [[f32; 2]; 12] = [
    [WEST, 355.8],
    [-195.45, 355.8],
    [-195.45, 352.2],
    [-176.05, 352.2],
    [-176.05, 355.8],
    [EAST, 355.8],
    [EAST, 395.5],
    [-176.8, 395.5],
    [-176.8, 374.0],
    [-195.2, 374.0],
    [-195.2, 396.5],
    [WEST, 396.5],
];

/// The blocks of walls, and how high each goes: the front range, the two wings, the council chamber, the low
/// roof of the court behind it, and the link to the fire station.
pub const MASSES: [([f32; 4], f32); 8] = [
    ([WEST, FRONT, EAST, 374.0], 12.9),
    ([WEST, 374.0, -195.2, 396.5], 12.9),
    ([-176.8, 374.0, EAST, 395.5], 12.9),
    ([-195.2, 374.0, -176.8, 391.0], 8.6),
    ([-195.2, 391.0, -176.8, 395.5], 4.0),
    ([-196.0, 395.5, LINK_EAST, 401.4], 3.7),
    // On the link: the washroom and back landing, and the stair to the station's second floor.
    ([-195.2, 396.6, -188.8, 399.6], 4.75),
    ([-194.55, 399.6, -188.55, 401.4], 6.55),
];

pub const DOORS_X: [f32; 3] = [-189.35, -185.75, -182.15];
/// A face, from and to along it, its foot and top, and the holes in it.
type OuterWall<'a> = (Face, [f32; 2], [f32; 2], &'a [[f32; 4]]);
/// From and to along the wall: the door on First Street, the one on the Walton Way side, and the one under the porch.
pub const STREET_DOOR: [f32; 2] = [365.35, 367.05];
pub const LANE_DOOR: [f32; 2] = [375.65, 376.8];
/// The outside door of the old jail, on the same wall. It is 0.1 m wider than it looks in the photo.
pub const JAIL_OUT: [f32; 2] = [389.15, 390.25];
pub const LOW_DOOR: [f32; 2] = [-186.3, -185.2];
/// The old jail's booking entrance, behind its porch on the Walton Way side, and the records office's door on First Street.
pub const BOOKING_DOOR: [f32; 2] = [382.4, 383.5];
pub const RECORDS_DOOR: [f32; 2] = [386.85, 387.95];
/// The side on First Street of the link to the fire station.
pub const LINK_EAST: f32 = -175.5;
/// The covered bridge from the west wing to the fire station, a little askew, and the ways into it: from and to in x.
pub const BRIDGE: [[f32; 2]; 4] = [[-198.7, 396.45], [-196.5, 396.45], [-194.6, 401.45], [-196.75, 401.45]];
pub const BRIDGE_DOORS: [[f32; 2]; 2] = [[-197.95, -196.9], [-196.5, -195.45]];

pub const WALL: u32 = 0xd6cfbe;
pub const SHADE: u32 = 0xc4bba7;
pub const TRIM: u32 = 0xe4dfd2;
pub const WHITE: u32 = 0xeeeee8;
pub const GLASS: u32 = 0x445a72;
pub const DARK_GLASS: u32 = 0x2b3947;
pub const IRON: u32 = 0x1c1c1e;
pub const LINE: u32 = 0xb0a794;
pub const ROOF: u32 = 0x908a81;

/// The rows of windows on the side walls, from the foot to the head of each.
const ROWS: [[f32; 2]; 3] = [[0.6, 2.0], [4.0, 6.2], [7.8, 9.7]];
/// The same on the west wing, which has none below the ledge that runs round it, and that ledge.
const WEST_ROWS: [[f32; 2]; 2] = [[3.6, 5.85], [7.75, 9.85]];
const BELT: [f32; 2] = [2.6, 2.85];

impl Scene {
    /// The walls, roofs, colonnade and pediment: all that shows from afar.
    pub(super) fn ch_hall_shell(&mut self, sides: usize) {
        self.ch_outer_walls();
        for (x, z) in columns() {
            self.ch_column(x, z, sides);
        }
        self.ch_entablature();
        self.ch_pediment();
    }

    /// The outer walls with holes for the doors, and the flat roofs. Nothing is drawn where rooms are behind.
    fn ch_outer_walls(&mut self) {
        let foot = foot();
        let doors = DOORS_X.map(|x| [x - 0.66, x + 0.66, PORCH, 5.2]);
        let street = [STREET_DOOR, RECORDS_DOOR].map(|door| [door[0], door[1], foot, inside::LOW + 2.2]);
        let lane = [LANE_DOOR, BOOKING_DOOR, JAIL_OUT].map(|door| [door[0], door[1], foot, inside::LANE_FLOOR + 2.2]);
        let low = [[LOW_DOOR[0], LOW_DOOR[1], foot, 2.3]];
        let (x0, x1) = (-195.2, -176.8);
        let bridge = [[BRIDGE_DOORS[0][0], BRIDGE_DOORS[0][1], PORCH, PORCH + 2.2]];
        let walls: [OuterWall; 30] = [
            (Face::North(FRONT), [WEST, EAST], [2.6, 12.9], &doors),
            (Face::East(EAST), [FRONT, 395.5], [foot, 12.9], &street),
            (Face::West(WEST), [FRONT, 396.5], [foot, 12.9], &lane),
            (Face::South(395.5), [x1, EAST], [3.6, 12.9], &[]),
            (Face::South(395.5), [LINK_EAST, EAST], [foot, 3.6], &[]),
            (Face::South(396.5), [WEST, x0], [2.66, 12.9], &bridge),
            (Face::South(396.5), [WEST, -196.0], [foot, 2.66], &[]),
            // Rooms of the old jail go on below the court and the link.
            (Face::East(x0), [391.0, 396.5], [3.6, 12.9], &[]),
            (Face::West(x1), [391.0, 395.5], [3.6, 12.9], &[]),
            (Face::East(x0), [374.0, 391.0], [8.6, 12.9], &[]),
            (Face::West(x1), [374.0, 391.0], [8.6, 12.9], &[]),
            (Face::South(374.0), [x0, x1], [8.6, 12.9], &[]),
            (Face::South(391.0), [x0, x1], [4.0, 8.6], &[]),
            (Face::South(395.5), [x0, x1], [3.6, 4.0], &[]),
            (Face::North(PORTICO_EDGE), [-195.3, -176.2], [foot, PORCH], &low),
            (Face::West(-195.3), [PORTICO_EDGE, WING_EDGE], [foot, PORCH], &[]),
            (Face::East(-176.2), [PORTICO_EDGE, WING_EDGE], [foot, PORCH], &[]),
            (Face::North(WING_EDGE), [WEST, -195.3], [foot, PORCH], &[]),
            (Face::North(WING_EDGE), [-176.2, EAST], [foot, PORCH], &[]),
            (Face::West(WEST), [WING_EDGE, FRONT], [foot, PORCH], &[]),
            (Face::East(EAST), [WING_EDGE, FRONT], [foot, PORCH], &[]),
            // The link to the fire station.
            (Face::East(LINK_EAST), [395.5, 401.4], [foot, 3.7], &[]),
            (Face::North(396.6), [-195.2, -188.8], [3.7, 4.75], &[]),
            (Face::West(-195.2), [396.6, 399.6], [3.7, 4.75], &[]),
            (Face::East(-188.8), [396.6, 399.6], [3.7, 4.75], &[]),
            (Face::North(399.6), [-194.55, -188.55], [4.75, 6.55], &[]),
            (Face::East(-188.55), [399.6, 401.4], [3.7, 6.55], &[]),
            (Face::West(-194.55), [399.6, 401.4], [3.7, 6.55], &[]),
            (Face::West(-196.0), [396.5, 401.4], [foot, 2.66], &[]),
            // Above that the bridge crosses it.
            (Face::West(-196.0), [396.5, 397.7], [2.66, 3.7], &[]),
        ];
        for (face, span, heights, holes) in walls {
            self.ch_wall_with_holes(face, span, heights, holes);
        }
        let base = base();
        // The link's roof goes round the parts that stand higher and the bridge.
        let link = 5;
        let edge = [
            [-188.8, 396.6, LINK_EAST, 399.6],
            [-188.55, 399.6, LINK_EAST, 401.4],
            [-195.2, 395.5, LINK_EAST, 396.6],
        ]
        .map(rectangle);
        let by_bridge = [
            vec![
                [-196.0, 396.5],
                [-195.2, 396.5],
                [-195.2, 399.6],
                [-195.3, 399.6],
                [-196.0, 397.7],
            ],
            vec![[-195.3, 399.6], [-194.55, 399.6], [-194.55, 401.4], [-194.62, 401.4]],
        ];
        for plan in edge.iter().chain(&by_bridge) {
            self.tinted(ROOF, |b| b.sheet(plan, base + MASSES[link].1, true));
        }
        for (plan, top) in MASSES
            .into_iter()
            .enumerate()
            .filter(|(i, _)| *i != link)
            .map(|(_, mass)| mass)
        {
            self.tinted(ROOF, |b| b.sheet(&rectangle(plan), base + top, true));
        }
        for plan in podium() {
            self.tinted(WALL, |b| b.sheet(&rectangle(plan), base + PORCH, true));
        }
    }

    /// One face of a wall. Each hole is from and to along it, then its foot and head, in order along the wall.
    pub(super) fn ch_wall_with_holes(
        &mut self,
        face: Face,
        [from, to]: [f32; 2],
        [low, high]: [f32; 2],
        holes: &[[f32; 4]],
    ) {
        let mut sheets = Vec::new();
        let mut start = from;
        let mut holes = holes.to_vec();
        holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
        for [a, b, h0, h1] in holes {
            sheets.extend([[start, a, low, high], [a, b, low, h0], [a, b, h1, high]]);
            start = b;
        }
        sheets.push([start, to, low, high]);
        for [a, b, h0, h1] in sheets.into_iter().filter(|s| s[1] - s[0] > 0.01 && s[3] - s[2] > 0.01) {
            let corners = [(a, h0), (b, h0), (b, h1), (a, h1)].map(|(along, h)| face.point(along, h, 0.0));
            self.tinted(WALL, |batch| batch.quad(corners, face.out()));
        }
    }

    fn ch_column(&mut self, x: f32, z: f32, sides: usize) {
        self.ch_round(TRIM, x, z, [PORCH, 10.05], [0.55, 0.45], sides);
        self.ch_round(TRIM, x, z, [10.05, 10.15], [0.48, 0.48], sides);
        self.ch_round(TRIM, x, z, [10.15, 10.4], [0.48, 0.63], sides);
        self.ch_cuboid(TRIM, [x - 0.665, x + 0.665], [z - 0.665, z + 0.665], [10.4, CAPITALS]);
    }

    fn ch_entablature(&mut self) {
        // Just proud of the walls below it.
        self.ch_prism(TRIM, &grow(&EAVES, 0.008), [CAPITALS, 12.2], false, true);
        self.ch_prism(TRIM, &grow(&EAVES, 0.07), [11.25, 11.33], true, true);
        self.ch_prism(TRIM, &grow(&EAVES, 0.4), [12.2, 12.38], true, true);
        self.ch_prism(TRIM, &grow(&EAVES, 0.95), [12.38, 12.75], true, true);
        let base = base();
        self.tinted(ROOF, |b| b.sheet(&EAVES, base + 12.9, true));
        // The low parapet, set back from the face.
        let rim = grow(&EAVES, -0.05);
        for i in 0..rim.len() {
            let [a, b] = [rim[i], rim[(i + 1) % rim.len()]].map(Vec2::from);
            let (from, to) = (at(a.x, a.y, 13.02), at(b.x, b.y, 13.02));
            let along = (to - from).normalize();
            self.tinted(TRIM, |batch| {
                batch.block((from + to) / 2.0, along, Vec3::new(from.distance(to) + 0.3, 0.56, 0.3))
            });
        }
    }

    /// The gable over the six front columns, with the roof that runs back from it.
    fn ch_pediment(&mut self) {
        const MIDDLE: f32 = -185.75;
        const HALF: f32 = 10.2;
        let (low, high) = (12.75, 15.3);
        let corners = |z: f32| {
            [
                at(MIDDLE - HALF, z, low),
                at(MIDDLE + HALF, z, low),
                at(MIDDLE, z, high),
            ]
        };
        self.tinted(TRIM, |b| b.triangle(corners(PORTICO_EDGE + 0.15), Vec3::NEG_Z));
        self.tinted(TRIM, |b| b.triangle(corners(359.0), Vec3::Z));
        for side in [-1.0, 1.0] {
            let (end, apex) = (MIDDLE + side * HALF, MIDDLE);
            let up = Vec3::new(side * (high - low), HALF, 0.0).normalize();
            let slope = [
                at(end, 351.6, low),
                at(apex, 351.6, high),
                at(apex, 359.0, high),
                at(end, 359.0, low),
            ];
            self.tinted(ROOF, |b| b.quad(slope, up));
            // The raking cornice, in two steps.
            for (z, deep, thick, drop) in [(351.75, 1.1, 0.22, 0.0), (352.0, 0.6, 0.16, 0.19)] {
                let (from, to) = (at(end, z, low - drop + 0.02), at(apex, z, high - drop));
                let along = (to - from).normalize();
                let square = Vec3::Z.cross(along).normalize();
                let square = if square.y < 0.0 { -square } else { square };
                self.tinted(TRIM, |b| {
                    b.tilted_block(
                        (from + to) / 2.0 - square * thick / 2.0,
                        along,
                        square,
                        Vec3::new(from.distance(to), thick, deep),
                    )
                });
            }
        }
    }

    pub(super) fn ch_hall_details(&mut self) {
        self.ch_lettering_and_wreaths();
        self.ch_acroteria();
        self.ch_podium_front();
        self.ch_porch_wall();
        self.ch_railings();
        self.ch_side_walls();
        self.ch_back_walls();
        self.ch_roof_things();
    }

    fn ch_lettering_and_wreaths(&mut self) {
        let front = Face::North(PORTICO_EDGE);
        self.ch_carve(0x735244, front, -185.75, 11.76, 0.48, 7.5, "· MACON · CITY · HALL ·");
        for i in [0, 1, 4, 5] {
            self.ch_wreath(front, PORTICO_X[i]);
        }
        let wings = Face::North(355.8);
        for x in EAST_X[1..].iter().chain(&WEST_X[1..]) {
            self.ch_wreath(wings, *x);
        }
        for face in [Face::East(EAST), Face::West(WEST)] {
            for z in [356.5, 358.6, 395.0] {
                if z < 390.0 || matches!(face, Face::East(_)) {
                    self.ch_wreath(face, z);
                }
            }
        }
        for z in [365.3, 384.7, 390.1, 395.7] {
            self.ch_wreath(Face::West(WEST), z);
        }
        for x in [-205.9, -196.1] {
            self.ch_wreath(Face::South(396.5), x);
        }
        for face in [Face::West(-195.45), Face::East(-176.05)] {
            self.ch_wreath(face, 353.0);
        }
        // Small vents under the cornice of the portico.
        for i in 0..13 {
            let x = -194.6 + i as f32 * 1.475;
            self.ch_slab(LINE, front, [x - 0.2, x + 0.2], [12.1, 12.16], [0.0, 0.02]);
        }
    }

    pub(super) fn ch_wreath(&mut self, face: Face, along: f32) {
        self.ch_ring(0xc9c3b4, face, along, 11.76, 0.24, 0.09, 0.015);
        self.ch_ring(TRIM, face, along, 11.76, 0.24, 0.035, 0.03);
        self.ch_stroke(
            0xc9c3b4,
            face,
            Vec2::new(along - 0.13, 12.04),
            Vec2::new(along + 0.13, 12.04),
            0.05,
            0.02,
        );
    }

    /// The stone leaves at the top and the corners of the pediment.
    fn ch_acroteria(&mut self) {
        let face = Face::North(351.7);
        self.ch_palmette(face, -185.75, 15.3, 1.0, 0.85, 0.0);
        self.ch_palmette(face, -195.55, 12.85, 0.75, 0.85, 1.0);
        self.ch_palmette(face, -175.95, 12.85, 0.75, 0.85, -1.0);
    }

    /// A fan of stone leaves. `lean` of -1 or 1 keeps only the half that rises at the east or west corner.
    pub(super) fn ch_palmette(&mut self, face: Face, along: f32, height: f32, wide: f32, tall: f32, lean: f32) {
        let middle = face.point(along, height, 0.0);
        self.tinted(WHITE, |b| {
            b.block(middle + Vec3::Y * 0.07, face.right(), Vec3::new(wide * 0.8, 0.16, 0.3))
        });
        for i in -3i32..=3 {
            if lean != 0.0 && (i as f32) * lean > 0.5 {
                continue;
            }
            let turn = i as f32 * 0.4;
            let way = face.right() * turn.sin() + Vec3::Y * turn.cos();
            let long = tall * (1.0 - 0.09 * (i.abs() as f32));
            let from = middle + Vec3::Y * 0.12 + face.right() * (i as f32) * wide * 0.04;
            let to = from + way * long * 0.8;
            self.ch_bar(WHITE, from, to, 0.08);
            self.ch_bar(WHITE, to - way * 0.12, to, 0.13);
        }
        for side in [-1.0, 1.0] {
            let at_face = Vec2::new(face.aside(along, side * wide * 0.28), height + 0.24);
            self.ch_ring(WHITE, face, at_face.x, at_face.y, 0.09, 0.07, 0.16);
        }
    }

    /// The basement under the porch, with its grooves, door and windows.
    fn ch_podium_front(&mut self) {
        // The cap of the porch, and the grooves below it.
        let faces = [
            (Face::North(PORTICO_EDGE), [-195.3, -176.2]),
            (Face::North(WING_EDGE), [WEST, -195.3]),
            (Face::North(WING_EDGE), [-176.2, EAST]),
            (Face::West(-195.3), [PORTICO_EDGE, WING_EDGE]),
            (Face::East(-176.2), [PORTICO_EDGE, WING_EDGE]),
            (Face::West(WEST), [WING_EDGE, FRONT]),
            (Face::East(EAST), [WING_EDGE, FRONT]),
        ];
        for (face, span) in faces {
            self.ch_slab(TRIM, face, span, [2.84, 3.01], [0.0, 0.09]);
            for i in -3..7 {
                let h = 0.32 + i as f32 * 0.36;
                // The grooves stop at the sides of the door.
                let spans = if matches!(face, Face::North(PORTICO_EDGE)) && h < 2.42 {
                    [[span[0], LOW_DOOR[0]], [LOW_DOOR[1], span[1]]].to_vec()
                } else {
                    vec![span]
                };
                for span in spans {
                    self.ch_slab(LINE, face, span, [h, h + 0.025], [0.0, 0.006]);
                }
            }
        }
        let front = Face::North(PORTICO_EDGE);
        // The door at the foot, below its number.
        for x in [LOW_DOOR[0] - 0.05, LOW_DOOR[1] + 0.05] {
            self.ch_slab(WHITE, front, [x - 0.06, x + 0.06], [-0.3, 2.42], [-0.02, 0.05]);
        }
        self.ch_slab(
            WHITE,
            front,
            [LOW_DOOR[0] - 0.1, LOW_DOOR[1] + 0.1],
            [2.3, 2.42],
            [-0.02, 0.05],
        );
        let plate = [
            Shape::rect(0x141414, [0.0, 0.0, 30.0, 12.0]),
            Shape::Text(0xf0f0f0, "700", [15.0, 6.0], 1.3),
        ];
        let corner = front.point(-185.33, 2.78, 0.1);
        self.picture(
            Place {
                corner,
                right: front.right(),
                down: Vec3::NEG_Y,
                out: front.out(),
            },
            [30.0, 12.0],
            0.028,
            0.65,
            &plate,
        );
        for x in [-193.0, -189.4, -182.1, -178.5] {
            self.ch_window(front, x, 1.3, [1.25, 2.32], 1);
        }
        let wings = Face::North(WING_EDGE);
        for x in [-175.35, -172.65, -169.95, -167.25, -196.15, -198.85, -201.55, -204.25] {
            // The ground buries the ones at the western end.
            if ground_at(x, WING_EDGE - 0.4) < 0.95 {
                self.ch_window(wings, x, 1.1, [1.15, 2.2], 1);
            }
        }
    }

    /// A white double-hung window with a sill: `bars` is how many cross its glass.
    pub(super) fn ch_window(&mut self, face: Face, along: f32, wide: f32, [h0, h1]: [f32; 2], bars: usize) {
        let [a0, a1] = [along - wide / 2.0, along + wide / 2.0];
        self.ch_slab(WHITE, face, [a0 - 0.07, a1 + 0.07], [h0 - 0.05, h1 + 0.08], [0.0, 0.05]);
        let dark = if self.random() < 0.45 { DARK_GLASS } else { GLASS };
        self.ch_slab(dark, face, [a0, a1], [h0, h1], [0.045, 0.062]);
        for i in 1..=bars {
            let h = h0 + (h1 - h0) * i as f32 / (bars + 1) as f32;
            self.ch_slab(WHITE, face, [a0, a1], [h - 0.028, h + 0.028], [0.06, 0.08]);
        }
        self.ch_slab(TRIM, face, [a0 - 0.16, a1 + 0.16], [h0 - 0.17, h0 - 0.05], [0.0, 0.14]);
    }

    /// The wall behind the columns: pilasters, doors, tablets, lanterns and windows.
    fn ch_porch_wall(&mut self) {
        let wall = Face::North(FRONT);
        // The plaster, with gaps for the doors.
        self.ch_slab(SHADE, wall, [WEST, EAST], [5.2, CAPITALS], [0.0, 0.02]);
        let [a, b, c] = DOORS_X;
        for span in [
            [WEST, a - 0.66],
            [a + 0.66, b - 0.66],
            [b + 0.66, c - 0.66],
            [c + 0.66, EAST],
        ] {
            self.ch_slab(SHADE, wall, span, [PORCH, 5.2], [0.0, 0.02]);
        }
        for x in PORTICO_X.iter().chain(&EAST_X[1..]).chain(&WEST_X[1..]) {
            self.ch_slab(SHADE, wall, [x - 0.42, x + 0.42], [PORCH, 10.3], [0.0, 0.12]);
            self.ch_slab(SHADE, wall, [x - 0.5, x + 0.5], [10.3, 10.5], [0.0, 0.18]);
        }
        for x in DOORS_X {
            self.ch_front_door(wall, x);
        }
        for x in DOORS_X.into_iter().chain([-192.95, -178.55]) {
            self.ch_window(wall, x, 1.0, [7.85, 9.65], 2);
        }
        // Tablets in arched niches.
        for x in [-192.9, -178.6] {
            self.ch_slab(TRIM, wall, [x - 0.62, x + 0.62], [PORCH, 5.65], [0.0, 0.07]);
            self.ch_arch(TRIM, wall, x, 5.65, 0.62, 0.07);
            self.ch_slab(0x3a3d40, wall, [x - 0.45, x + 0.45], [3.15, 5.65], [0.0, 0.09]);
            self.ch_arch(0x3a3d40, wall, x, 5.65, 0.45, 0.09);
            for i in 0..11 {
                let h = 5.5 - i as f32 * 0.18;
                let half = 0.33 - if i % 4 == 3 { 0.14 } else { 0.0 };
                self.ch_stroke(
                    0xb8b4a6,
                    wall,
                    Vec2::new(x - half, h),
                    Vec2::new(x + half, h),
                    0.035,
                    0.095,
                );
            }
        }
        for x in [-190.95, -180.55] {
            self.ch_wall_lantern(wall, x, 5.35);
        }
        // A window on each floor in each bay of the wings.
        for x in [-175.35, -172.65, -169.95, -167.25, -196.15, -198.85, -201.55, -204.25] {
            self.ch_window(wall, x, 1.0, [3.6, 6.0], 3);
            self.ch_window(wall, x, 1.0, [7.85, 9.65], 2);
        }
    }

    fn ch_front_door(&mut self, wall: Face, x: f32) {
        // Fluted jambs, and a carved lintel with a medallion.
        for side in [-0.85, 0.85] {
            self.ch_slab(
                SHADE,
                wall,
                [x + side - 0.16, x + side + 0.16],
                [PORCH, 6.0],
                [0.0, 0.1],
            );
            for groove in [-0.08, 0.0, 0.08] {
                self.ch_slab(
                    LINE,
                    wall,
                    [x + side + groove - 0.012, x + side + groove + 0.012],
                    [3.2, 5.9],
                    [0.1, 0.108],
                );
            }
        }
        self.ch_slab(TRIM, wall, [x - 1.03, x + 1.03], [6.0, 6.6], [0.0, 0.13]);
        for h in [6.15, 6.3, 6.45] {
            self.ch_slab(LINE, wall, [x - 0.66, x + 0.66], [h, h + 0.02], [0.13, 0.137]);
        }
        self.ch_ring(SHADE, wall, x, 6.3, 0.19, 0.08, 0.16);
        for side in [-0.85, 0.85] {
            self.ch_slab(
                SHADE,
                wall,
                [x + side - 0.15, x + side + 0.15],
                [6.08, 6.52],
                [0.13, 0.17],
            );
            self.ch_ring(LINE, wall, x + side, 6.3, 0.09, 0.04, 0.18);
        }
        // The frame of the doors, and the tall light over them. The leaves are doors that open.
        self.ch_slab(WHITE, wall, [x - 0.7, x + 0.7], [5.18, 6.0], [0.0, 0.06]);
        self.ch_slab(GLASS, wall, [x - 0.62, x + 0.62], [5.3, 5.92], [0.0, 0.075]);
        self.ch_slab(WHITE, wall, [x - 0.7, x + 0.7], [5.18, 5.3], [-0.3, 0.0]);
        for side in [-0.67, 0.67] {
            self.ch_slab(
                WHITE,
                wall,
                [x + side - 0.03, x + side + 0.03],
                [PORCH, 5.2],
                [-0.3, 0.06],
            );
        }
    }

    pub(super) fn ch_wall_lantern(&mut self, face: Face, along: f32, height: f32) {
        self.ch_slab(
            IRON,
            face,
            [along - 0.03, along + 0.03],
            [height - 0.55, height - 0.1],
            [0.0, 0.06],
        );
        self.ch_bar(
            IRON,
            face.point(along, height - 0.3, 0.04),
            face.point(along, height - 0.3, 0.28),
            0.05,
        );
        let p = face.plan(along, 0.28);
        self.ch_round(0xcfd4c8, p.x, p.y, [height - 0.25, height + 0.2], [0.09, 0.16], 6);
        self.ch_round(IRON, p.x, p.y, [height - 0.3, height - 0.25], [0.11, 0.11], 6);
        self.ch_round(IRON, p.x, p.y, [height + 0.2, height + 0.36], [0.2, 0.02], 6);
    }

    /// The iron railings between the columns, each panel crossed, with a rosette.
    fn ch_railings(&mut self) {
        let between = |xs: &[f32]| {
            xs.windows(2)
                .map(|w| (w[0].min(w[1]) + 0.55, w[0].max(w[1]) - 0.55))
                .collect::<Vec<_>>()
        };
        for (x0, x1) in between(&PORTICO_X) {
            self.ch_railing(PORTICO_COLUMNS - 0.25, x0, x1);
        }
        for (x0, x1) in between(&EAST_X).into_iter().chain(between(&WEST_X)) {
            // The wheelchair ramp comes in between two of the western columns.
            if (x0 + x1) / 2.0 != (WEST_X[1] + WEST_X[2]) / 2.0 {
                self.ch_railing(WING_COLUMNS - 0.25, x0, x1);
            }
        }
        for face in [Face::West(WEST + 0.2), Face::East(EAST - 0.2)] {
            let x = face.plan(0.0, 0.0).x;
            let (from, to) = (at(x, 356.3, 3.95), at(x, FRONT, 3.95));
            self.ch_bar(IRON, from, to, 0.06);
            self.ch_bar(IRON, from - Vec3::Y * 0.85, to - Vec3::Y * 0.85, 0.05);
            for i in 0..8 {
                let p = from.lerp(to, i as f32 / 7.0);
                self.ch_bar(IRON, p, p - Vec3::Y * 0.95, 0.03);
            }
        }
    }

    fn ch_railing(&mut self, z: f32, x0: f32, x1: f32) {
        let (low, high) = (PORCH + 0.1, PORCH + 0.95);
        for h in [low, high] {
            self.ch_bar(IRON, at(x0, z, h), at(x1, z, h), 0.055);
        }
        let middle = (x0 + x1) / 2.0;
        for x in [x0 + 0.03, middle, x1 - 0.03] {
            self.ch_bar(IRON, at(x, z, PORCH), at(x, z, high), 0.045);
        }
        for (a, b) in [(x0, middle), (middle, x1)] {
            self.ch_bar(IRON, at(a, z, low), at(b, z, high), 0.03);
            self.ch_bar(IRON, at(a, z, high), at(b, z, low), 0.03);
            self.ch_ring(
                IRON,
                Face::North(z),
                (a + b) / 2.0,
                (low + high) / 2.0,
                0.055,
                0.05,
                0.02,
            );
        }
    }

    /// The east and west walls, on 1st Street and on D. T. Walton Sr. Way.
    fn ch_side_walls(&mut self) {
        let east = Face::East(EAST);
        for z in [395.0, 389.3, 384.1, 378.8, 373.3, 368.0, 362.9, 358.6] {
            self.ch_pilaster(east, z, 0.95, foot());
        }
        let windows = [
            393.1, 391.4, 387.3, 385.8, 382.4, 380.9, 377.1, 375.3, 371.6, 370.0, 366.2, 364.7, 361.3, 359.8,
        ];
        for z in windows {
            for (row, h) in ROWS.into_iter().enumerate() {
                // The two ground doors take the places of basement windows.
                if row == 0 && ((364.0..=367.5).contains(&z) || (387.0..=388.0).contains(&z)) {
                    continue;
                }
                self.ch_side_window(east, z, h);
            }
        }
        self.ch_door_frame(east, STREET_DOOR, inside::LOW);
        self.ch_door_frame(east, RECORDS_DOOR, inside::LOW);
        // South of the low court, the wall carries on as the back of the wings.
        let west = Face::West(WEST);
        for z in [358.6, 365.3, 384.7, 390.1, 396.0] {
            self.ch_pilaster(west, z, 0.95, BELT[1]);
        }
        self.ch_slab(TRIM, west, [FRONT, 396.5], BELT, [0.0, 0.05]);
        let row = (0..7).map(|i| 367.3 + i as f32 * 2.6);
        for z in row.chain([360.8, 363.3, 387.0, 388.9, 392.4, 394.4]) {
            for h in WEST_ROWS {
                self.ch_side_window(west, z, h);
            }
        }
        for z in [360.0, 363.0] {
            let low = ground_at(WEST - 0.5, z);
            self.ch_slab(TRIM, west, [z - 0.68, z + 0.68], [low, low + 1.65], [0.0, 0.06]);
            self.ch_arch(TRIM, west, z, low + 1.65, 0.68, 0.06);
            self.ch_slab(0x4a463e, west, [z - 0.55, z + 0.55], [low, low + 1.65], [0.0, 0.08]);
            self.ch_arch(0x4a463e, west, z, low + 1.65, 0.55, 0.08);
        }
        // The side door stands in a plain deep opening, with no hood.
        let low = inside::LANE_FLOOR;
        for edge in [[LANE_DOOR[0], LANE_DOOR[0] + 0.05], [LANE_DOOR[1] - 0.05, LANE_DOOR[1]]] {
            self.ch_slab(WALL, west, edge, [low, low + 2.2], [-0.14, -0.03]);
        }
    }

    /// A window on a side wall, unless the ground has buried it.
    fn ch_side_window(&mut self, face: Face, z: f32, h: [f32; 2]) {
        let p = face.plan(z, 0.4);
        if h[0] - 0.17 > ground_at(p.x, p.y) {
            self.ch_window(face, z, 0.95, h, if h[0] < 1.0 { 1 } else { 2 });
        }
    }

    fn ch_pilaster(&mut self, face: Face, along: f32, wide: f32, foot: f32) {
        let half = wide / 2.0;
        self.ch_slab(WALL, face, [along - half, along + half], [foot, 10.35], [0.0, 0.15]);
        self.ch_slab(
            TRIM,
            face,
            [along - half - 0.085, along + half + 0.085],
            [10.35, 10.65],
            [0.0, 0.24],
        );
    }

    /// The frame and hood of a door that opens.
    fn ch_door_frame(&mut self, face: Face, [from, to]: [f32; 2], low: f32) {
        for edge in [[from - 0.12, from + 0.02], [to - 0.02, to + 0.12]] {
            self.ch_slab(WHITE, face, edge, [low - 0.3, low + 2.5], [-0.3, 0.06]);
        }
        self.ch_slab(WHITE, face, [from, to], [low + 2.17, low + 2.5], [-0.3, 0.06]);
        self.ch_slab(TRIM, face, [from - 0.3, to + 0.3], [low + 2.5, low + 2.66], [0.0, 0.45]);
    }

    fn ch_ground_door(&mut self, face: Face, along: f32, wide: f32) {
        let p = face.plan(along, 0.3);
        let low = ground_at(p.x, p.y);
        self.ch_slab(
            WHITE,
            face,
            [along - wide / 2.0 - 0.08, along + wide / 2.0 + 0.08],
            [low - 0.3, low + 2.5],
            [0.0, 0.06],
        );
        self.ch_slab(
            DARK_GLASS,
            face,
            [along - wide / 2.0, along + wide / 2.0],
            [low + 0.1, low + 2.4],
            [0.0, 0.08],
        );
        self.ch_slab(
            WHITE,
            face,
            [along - 0.035, along + 0.035],
            [low, low + 2.4],
            [0.0, 0.1],
        );
        self.ch_slab(
            TRIM,
            face,
            [along - wide / 2.0 - 0.3, along + wide / 2.0 + 0.3],
            [low + 2.5, low + 2.66],
            [0.0, 0.45],
        );
    }

    /// The backs of the wings, the walls round the court, and the fire stair and bridge there.
    fn ch_back_walls(&mut self) {
        let east = Face::South(395.5);
        for x in [-174.6, -173.0, -169.2, -167.6] {
            for h in ROWS {
                if h[0] - 0.17 > ground_at(x, 395.9) {
                    self.ch_window(east, x, 0.95, h, 2);
                }
            }
        }
        let west = Face::South(396.5);
        for (x, wide) in [(-205.8, 1.2), (-200.85, 1.3), (-195.85, 1.3)] {
            self.ch_pilaster(west, x, wide, BELT[1]);
        }
        self.ch_slab(TRIM, west, [WEST, -195.2], BELT, [0.0, 0.05]);
        for x in [-204.2, -202.6, -199.3, -197.9] {
            for h in WEST_ROWS {
                // The covered bridge starts where the last of the lower ones would be.
                if h[0] > 6.0 || x < -198.0 {
                    self.ch_window(west, x, 0.95, h, 2);
                }
            }
        }
        // The walls of the court and the back of the front range, over the lower roofs.
        for z in [378.0, 382.5, 387.0, 393.0] {
            self.ch_window(
                Face::East(-195.2),
                z,
                0.9,
                if z < 391.0 { [9.6, 11.0] } else { [7.6, 9.4] },
                1,
            );
            self.ch_window(
                Face::West(-176.8),
                z,
                0.9,
                if z < 391.0 { [9.6, 11.0] } else { [7.6, 9.4] },
                1,
            );
        }
        self.ch_window(Face::South(374.0), -185.75, 0.9, [9.5, 11.0], 1);
        // The eight-sided windows over the landings of the two stairs.
        for x in upstairs::WINDOWS_X {
            let [h, radius] = upstairs::WINDOW;
            for (tint, r, out) in [(WHITE, radius + 0.13, 0.05), (GLASS, radius, 0.06)] {
                let spot = |i: usize| {
                    let (sin, cos) = ((i as f32 + 0.5) / 8.0 * std::f32::consts::TAU).sin_cos();
                    at(x + sin * r, 374.0 + out, h + cos * r)
                };
                self.tinted(tint, |b| {
                    for i in 0..8 {
                        b.triangle([at(x, 374.0 + out, h), spot(i), spot(i + 1)], Vec3::Z);
                    }
                });
            }
        }
        for x in inside::CHAMBER_WINDOWS {
            self.ch_window(Face::South(391.0), x, 1.05, [4.15, 6.9], 3);
        }
        // The high door and its iron stair down to the low roof.
        let court = Face::East(-195.2);
        self.ch_slab(TRIM, court, [394.0, 395.3], [6.95, 7.1], [0.0, 0.5]);
        self.ch_slab(0x333333, court, [394.15, 395.15], [4.7, 6.9], [0.0, 0.07]);
        self.ch_cuboid(IRON, [-195.2, -194.1], [393.9, 395.4], [4.62, 4.7]);
        for i in 0..5 {
            let (z, h) = (393.75 - i as f32 * 0.3, 4.55 - i as f32 * 0.13);
            self.ch_cuboid(IRON, [-195.2, -194.1], [z - 0.15, z + 0.15], [h - 0.05, h]);
        }
        self.ch_bar(IRON, at(-194.1, 392.4, 4.95), at(-194.1, 393.9, 5.7), 0.05);
        self.ch_bar(IRON, at(-194.1, 393.9, 5.7), at(-194.1, 395.4, 5.7), 0.05);
        for (z, h) in [(392.4, 4.0), (393.9, 4.7), (395.4, 4.7)] {
            self.ch_bar(IRON, at(-194.1, z, h), at(-194.1, z, h + 1.0), 0.05);
        }
        // The bridge has no ends, as players walk through it.
        let plan = BRIDGE;
        let base = base();
        for (a, b, out) in [(plan[3], plan[0], -1.0), (plan[1], plan[2], 1.0)] {
            let corners = [
                at(a[0], a[1], 2.66),
                at(b[0], b[1], 2.66),
                at(b[0], b[1], 5.97),
                at(a[0], a[1], 5.97),
            ];
            self.tinted(WALL, |s| {
                s.quad(corners, Vec3::new(out * 5.0, 0.0, -1.9 * out).normalize())
            });
        }
        self.tinted(WALL, |b| b.sheet(&plan, base + 2.66, false));
        self.tinted(ROOF, |b| b.sheet(&plan, base + 5.96, true));
        let (from, to) = (Vec2::from(plan[0]), Vec2::from(plan[3]));
        let out = Vec2::new(from.y - to.y, to.x - from.x).normalize() * 0.02;
        for ([t0, t1], [h0, h1]) in [([0.43, 0.6], [4.4, 4.76]), ([0.79, 0.95], [2.95, 3.13])] {
            let [a, b] = [t0, t1].map(|t| from.lerp(to, t) + out);
            let corners = [at(a.x, a.y, h0), at(b.x, b.y, h0), at(b.x, b.y, h1), at(a.x, a.y, h1)];
            self.tinted(DARK_GLASS, |s| {
                s.quad(corners, Vec3::new(out.x, 0.0, out.y).normalize())
            });
        }
        // The link's face on 1st Street.
        let link = Face::East(LINK_EAST);
        self.ch_slab(TRIM, link, [395.5, 401.4], [3.5, 3.72], [0.0, 0.1]);
        for z in [396.4, 400.4] {
            self.ch_slab(IRON, link, [z - 0.11, z + 0.11], [2.95, 3.17], [0.0, 0.02]);
        }
        self.ch_ground_door(link, 396.4, 0.95);
        let low = ground_at(LINK_EAST + 0.5, 399.0);
        for z in [398.6, 400.1] {
            self.ch_cuboid(
                0x6e6e6c,
                [LINK_EAST + 0.3, LINK_EAST + 1.0],
                [z - 0.45, z + 0.45],
                [low - 0.3, low + 0.85],
            );
            self.ch_cuboid(
                IRON,
                [LINK_EAST + 0.4, LINK_EAST + 0.9],
                [z - 0.3, z + 0.3],
                [low + 0.85, low + 0.88],
            );
        }
        for z in [399.2, 399.45] {
            self.ch_cuboid(0x3c3c3c, [LINK_EAST, LINK_EAST + 0.08], [z, z + 0.08], [low, low + 2.9]);
        }
    }

    fn ch_roof_things(&mut self) {
        // The white patch on the east wing's roof, the penthouse, a hatch and air conditioners.
        self.ch_cuboid(0xdfd8c9, [-176.6, -165.6], [373.0, 395.0], [12.88, 12.92]);
        self.ch_cuboid(0x55524c, [-193.5, -188.0], [367.0, 371.0], [12.9, 14.4]);
        // The chimney at the inner corner of the east wing.
        self.ch_cuboid(WALL, [-178.3, -176.2], [390.1, 392.3], [8.4, 17.85]);
        self.ch_cuboid(0x8a857a, [-197.0, -195.0], [368.0, 370.0], [12.9, 13.5]);
        for (x, z) in [(-191.5, 365.8), (-189.8, 365.8), (-172.0, 369.0), (-170.0, 372.5)] {
            self.ch_cuboid(0x9a9890, [x - 0.5, x + 0.5], [z - 0.4, z + 0.4], [12.9, 13.6]);
        }
    }
}

/// The plans of the porch: under the portico, and along each wing.
pub fn podium() -> [[f32; 4]; 3] {
    [
        [-195.3, PORTICO_EDGE, -176.2, FRONT],
        [WEST, WING_EDGE, -195.3, FRONT],
        [-176.2, WING_EDGE, EAST, FRONT],
    ]
}
