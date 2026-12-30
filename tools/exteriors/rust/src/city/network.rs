//! Street geometry adapted from the game. Emit flat plans before cutting to the terrain grid.
use super::*;
use crate::{
    junctions::Junctions,
    map::{Bridge, Crossing, Deck, Line},
};
use std::io::Write;
struct Plan<W>(W);
impl<W: Write> SurfacePlan for Plan<W> {
    fn paint(&mut self, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        writeln!(self.0, "[\"{mat:?}\",{layer},{outline:?}]").unwrap();
    }
}

impl SurfacePlan for Scene {
    fn paint(&mut self, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        Scene::paint(self, mat, outline, layer);
    }
}

/// Roads emit outlines for partitioning. Rail sections already have boundaries
/// and send the same outlines directly to the terrain cutter.
pub(super) trait SurfacePlan {
    fn paint(&mut self, mat: Mat, outline: &[[f32; 2]], layer: i32);
    /// A band of `width` along a line of points.
    fn strip(&mut self, mat: Mat, points: &[[f32; 2]], width: f32, layer: i32) {
        for pair in points.windows(2) {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            let middle = (a + b) / 2.0;

            // A little extra length closes the gaps at the bends.
            let length = a.distance(b) + (width * 0.2).min(1.6);
            self.paint(mat, &turned(middle.into(), heading(a, b), width, length), layer);
        }
    }

    /// Short marks of `length` every `every` metres along a line, `aside` from its middle.
    fn dashes(
        &mut self,
        mat: Mat,
        points: &[[f32; 2]],
        (length, every): (f32, f32),
        aside: f32,
        width: f32,
        layer: i32,
    ) {
        self.dashes_where(mat, points, (length, every), aside, width, layer, |from, to| {
            vec![(from, to)]
        });
    }

    /// As `dashes`, painting of each mark only the parts that `clear` gives back.
    #[allow(clippy::too_many_arguments)]
    fn dashes_where(
        &mut self,
        mat: Mat,
        points: &[[f32; 2]],
        (length, every): (f32, f32),
        aside: f32,
        width: f32,
        layer: i32,
        clear: impl Fn(Vec2, Vec2) -> Vec<(Vec2, Vec2)>,
    ) {
        for pair in points.windows(2) {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            let along = (b - a).normalize_or_zero();
            let side = along.perp() * aside;

            for i in 0..(a.distance(b) / every) as usize {
                let at = a + along * (i as f32 + 0.5) * every + side;
                for (from, to) in clear(at - along * length / 2.0, at + along * length / 2.0) {
                    self.paint(
                        mat,
                        &turned(((from + to) / 2.0).into(), heading(a, b), width, from.distance(to)),
                        layer,
                    );
                }
            }
        }
    }
}

impl<W: Write> Plan<W> {
    fn tile(&mut self, tile: IVec2, city: &map::Map) {
        let map = city.tile(tile);
        let junctions = Junctions::new(map::around(tile).flat_map(|near| &city.tile(near).roads));
        for road in &map.roads {
            // Not where a street has its real pavements, from data.
            for piece in road
                .points
                .windows(2)
                .filter(|w| road.sidewalks && !world::pavements::along(w[0].into(), w[1].into()))
            {
                self.strip(Mat::Concrete, piece, road.width + 4.4, -3);
            }
            self.strip(Mat::Asphalt, &road.points, road.width, -2);
            for (aside, line) in road.lanes.lines(road.width) {
                for (mat, spacing, aside) in line_marks(line, aside) {
                    self.dashes_where(mat, &road.points, spacing, aside, 0.1, -1, |from, to| {
                        junctions.clear(from, to, road.width)
                    });
                }
            }
        }
        for corner in &map.corners {
            if let Some(walk) = corner
                .walk
                .as_ref()
                .filter(|_| !world::pavements::along(corner.at.into(), corner.at.into()))
            {
                self.paint(Mat::Concrete, walk, -3);
            }
            self.paint(Mat::Asphalt, &corner.asphalt, -2);
        }

        for (style, points) in &map.crossings {
            if *style == Crossing::Brick {
                self.strip(Mat::RedPaver, points, 2.4, -1);
            }
            if *style == Crossing::Ladder {
                self.dashes(Mat::WhitePaint, points, (0.4, 1.2), 0.0, 2.4, 0);
            }
            for aside in [-1.2, 1.2] {
                self.strip(Mat::WhitePaint, &offset(points, aside), 0.2, 0);
            }
        }
        // The streets that were traced from photos cover all of that.
        for (mat, layer, outline) in &map.surfaces {
            self.paint(*mat, outline, *layer);
        }
        for (mat, width, points) in &map.stripes {
            for pair in points.windows(2) {
                let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
                self.paint(
                    *mat,
                    &turned(((a + b) / 2.0).into(), heading(a, b), *width, a.distance(b)),
                    5,
                );
            }
        }

        for &at in &map.lamps {
            let id = city.listed.get(&at.map(f32::to_bits));
            writeln!(self.0, "[\"lamp\",{},[{at:?}]]", id.map_or(-1, |v| *v as i32)).unwrap();
        }
        for &(at, h) in &map.cars {
            if !((400.0..525.0).contains(&at[0]) && (141.0..157.0).contains(&at[1])) {
                writeln!(self.0, "[\"car\",{h},[{at:?}]]").unwrap();
            }
        }
        for h in &map.hydrants {
            writeln!(self.0, "[\"hydrant\",{},[{:?}]]", h.works, h.at).unwrap();
        }
    }
}
pub fn plan() {
    let city = map::streets::build();
    let mut plan = Plan(std::io::BufWriter::new(std::io::stdout().lock()));
    let mut tiles: Vec<_> = city.tiles.keys().copied().collect();
    tiles.sort_by_key(|p| (p.x, p.y));
    for tile in tiles {
        plan.tile(tile, &city);
    }
    for b in city.bridges {
        let line: Vec<_> = b.line.iter().map(|p| p.to_array()).collect();
        let points: Vec<_> = b.line.iter().map(|p| p.xz().to_array()).collect();
        let l = b.lanes;
        writeln!(
            plan.0,
            "[\"bridge\",[{}, {}, {}, {}, {line:?}],{points:?}]",
            b.width, l.against, l.along, l.middle
        )
        .unwrap();
    }
    for (i, at) in world::pavements::centers().enumerate() {
        writeln!(plan.0, "[\"slab\",{i},[{at:?}]]").unwrap();
    }
}
/// The paint of a line between lanes: its colour, the length and spacing of its marks, and how
/// far each is from the middle of the road.
fn line_marks(line: Line, aside: f32) -> Vec<(Mat, (f32, f32), f32)> {
    const SOLID: (f32, f32) = (4.0, 4.0);
    match line {
        Line::Dashes => vec![(Mat::WhitePaint, (3.0, 12.0), aside)],
        Line::DoubleYellow => [-0.13, 0.13]
            .map(|side| (Mat::YellowPaint, SOLID, aside + side))
            .to_vec(),
        Line::TurnLane { inside } => vec![
            (Mat::YellowPaint, SOLID, aside - inside * 0.13),
            (Mat::YellowPaint, (3.0, 12.0), aside + inside * 0.13),
        ],
    }
}

impl Scene {
    /// A band along a bridge, between `from` and `to` metres to one side of its middle, and
    /// between two heights above its deck. `keep` picks the stretches that have it.
    pub(super) fn band(
        &mut self,
        mat: Mat,
        bridge: &Bridge,
        (from, to): (f32, f32),
        (low, high): (f32, f32),
        keep: impl Fn(usize) -> bool,
    ) {
        let plan: Vec<[f32; 2]> = bridge.line.iter().map(|p| [p.x, p.z]).collect();
        let edge = |aside: f32| -> Vec<Vec3> {
            offset(&plan, aside)
                .iter()
                .zip(&bridge.line)
                .map(|(&[x, z], p)| Vec3::new(x, p.y, z))
                .collect()
        };
        let (near, far) = (edge(from), edge(to));
        let (low, high) = (Vec3::Y * low, Vec3::Y * high);
        for i in (0..plan.len() - 1).filter(|&i| keep(i)) {
            self.go_to(plan[i]);
            let [a, b, c, d] = [near[i], near[i + 1], far[i + 1], far[i]];
            let out = (d - a).with_y(0.0).normalize_or_zero();
            let batch = self.mat(mat);
            batch.quad([a + high, b + high, c + high, d + high], Vec3::Y);
            batch.quad([a + low, b + low, c + low, d + low], Vec3::NEG_Y);
            batch.quad([a + low, b + low, b + high, a + high], -out);
            batch.quad([d + low, c + low, c + high, d + high], out);
        }
    }

    /// Short marks across or along a bridge's deck, as `dashes` paints them on the ground.
    pub(super) fn deck_dashes(
        &mut self,
        mat: Mat,
        bridge: &Bridge,
        (length, every): (f32, f32),
        aside: f32,
        width: f32,
        lift: f32,
    ) {
        let mut left = every / 2.0;
        for pair in bridge.line.windows(2) {
            let (step, run) = (pair[1] - pair[0], pair[0].distance(pair[1]));
            let along = step / run.max(0.01);
            let side = Vec3::new(-along.z, 0.0, along.x).normalize_or_zero();
            self.go_to([pair[0].x, pair[0].z]);
            while left < run {
                let at = pair[0] + along * left + side * aside + Vec3::Y * lift;
                let (u, v) = (along * length / 2.0, side * width / 2.0);
                self.mat(mat)
                    .quad([at - u - v, at + u - v, at + u + v, at - u + v], Vec3::Y);
                left += every;
            }
            left -= run;
        }
    }

    fn road_deck(&mut self, bridge: &Bridge) {
        let half = bridge.width / 2.0;
        // Only the parts clear of the ground have sides and beams.
        let high: Vec<bool> = bridge
            .line
            .windows(2)
            .map(|p| (p[0] + p[1]).y / 2.0 - map::ground(Vec2::new(p[0].x + p[1].x, p[0].z + p[1].z) / 2.0) > 1.2)
            .collect();
        let own = bridge.line[0]
            .midpoint(*bridge.line.last().unwrap())
            .xz()
            .distance(vec2(1937.72, -1873.37))
            < 20.;
        let clear = |i: usize| high[i] && !own;
        self.band(Mat::Concrete, bridge, (-half, half), (-0.45, 0.0), |_| true);
        self.band(Mat::Asphalt, bridge, (0.7 - half, half - 0.7), (0.0, 0.02), |_| true);
        for side in [-1.0, 1.0] {
            self.band(
                Mat::Concrete,
                bridge,
                (side * half - 0.15, side * half + 0.15),
                (-0.5, 0.85),
                clear,
            );
            self.band(
                Mat::Metal,
                bridge,
                (side * half - 0.05, side * half + 0.05),
                (1.05, 1.13),
                clear,
            );
            self.band(
                Mat::Steel,
                bridge,
                (side * half * 0.6 - 0.25, side * half * 0.6 + 0.25),
                (-1.5, -0.45),
                clear,
            );
        }
        for (aside, line) in bridge.lanes.lines(bridge.width - 1.4) {
            for (mat, spacing, aside) in line_marks(line, aside) {
                self.deck_dashes(mat, bridge, spacing, aside, 0.1, 0.04);
            }
        }
    }
    pub(super) fn bridge_pier(&mut self, pier: &map::Pier) {
        let [x, z] = [pier.top.x, pier.top.z];
        self.go_to([x, z]);
        let across = Quat::from_rotation_y(pier.heading.to_radians()) * Vec3::X;
        let foot = map::ground(Vec2::new(x, z)) - 1.0;
        let top = pier.top.y - 1.3;
        let column = |scene: &mut Self, aside: f32, wide: f32, thick: f32| {
            let at = Vec3::new(x, (foot + top) / 2.0, z) + across * aside;
            scene
                .mat(Mat::Concrete)
                .block(at, across, Vec3::new(wide, top - foot, thick));
        };
        if pier.width > 6.0 {
            // A row of columns under a beam.
            self.mat(Mat::Concrete).block(
                Vec3::new(x, top - 0.4, z),
                across,
                Vec3::new(pier.width * 0.85, 0.9, 1.3),
            );
            let count = (pier.width / 5.0).round().max(2.0);
            for i in 0..count as usize {
                column(self, (i as f32 / (count - 1.0) - 0.5) * pier.width * 0.65, 1.1, 1.1);
            }
        } else {
            column(self, 0., pier.width * 0.8, 1.2);
        }
    }
}

static DEVICES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    include_str!("../../data/street-devices.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            line.split_whitespace()
                .find_map(|w| w.strip_prefix("id="))
                .map(|id| (id, line))
        })
        .collect()
});

/// Each recipe line is [module, [operation, argument, points], ...].
/// The importer only partitions flat plans. Heights, lighting, raised slabs,
/// decks, furniture, cars and all mesh generation stay here in Rust.
fn draw(s: &mut Scene, cmd: &serde_json::Value) {
    let arg = &cmd[1];
    let points: Vec<[f32; 2]> = serde_json::from_value(cmd[2].clone()).expect("XZ points");
    let at = points[0];
    let number = |i: usize| arg[i].as_f64().unwrap() as f32;
    match cmd[0].as_str().unwrap() {
        "device" => s.device(DEVICES[arg.as_str().unwrap()]),
        "lamp" => match arg.as_i64().unwrap() {
            -1 => s.lamp(at),
            i => street_lights::get(i as usize).draw(s, at),
        },
        "hydrant" => s.hydrant(map::Hydrant {
            at,
            works: arg.as_bool().unwrap(),
        }),
        "car" => s.car(at, arg.as_f64().unwrap() as f32),
        "slab" => {
            let i = arg.as_u64().unwrap() as usize;
            world::pavements::draw_section(s, i, i + 1);
        }
        "bridge" => {
            let xyz: Vec<[f32; 3]> = serde_json::from_value(arg[4].clone()).unwrap();
            let line: Vec<Vec3> = xyz.into_iter().map(Vec3::from).collect();
            let width = number(0);
            let (lo, hi) = line
                .iter()
                .fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.xz()), b.max(p.xz())));
            s.road_deck(&Bridge {
                deck: Deck::Road,
                width,
                line,
                bounds: [lo - width, hi + width],
                lanes: map::Lanes {
                    against: number(1) as u8,
                    along: number(2) as u8,
                    middle: arg[3].as_bool().unwrap(),
                },
            });
        }
        "pier" => s.bridge_pier(&map::Pier {
            width: number(0),
            heading: number(1),
            top: vec3(at[0], number(2) + GROUND_Y, at[1]),
        }),
        mat => s.paint(
            Mat::paving(mat).expect("street material"),
            &points,
            arg.as_i64().unwrap() as i32,
        ),
    }
}

pub fn extract() {
    extract_with(draw);
}

pub(super) fn extract_with(draw: impl Fn(&mut Scene, &serde_json::Value)) {
    let output = std::path::PathBuf::from(std::env::var_os("MFT_OUTPUT").unwrap());
    for line in std::io::stdin().lines() {
        let recipe: Vec<serde_json::Value> = serde_json::from_str(&line.unwrap()).expect("section recipe");
        let key = recipe[0].as_str().unwrap();
        assert!(key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'));
        let mut scene = Scene {
            one_tile: true,
            fine: true,
            ..Scene::default()
        };
        for cmd in &recipe[1..] {
            draw(&mut scene, cmd);
        }
        roads::write(&output, key, scene);
    }
}
