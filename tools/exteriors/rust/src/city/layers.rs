use super::*;
use world::parcel::ALL_GLASS;
const THICK: f32 = 0.05;
/// The leaf, the glass and the knobs of a door, with its hinge at 0.
fn shape(wide: f32, high: f32, panes: usize) -> [Batch; 3] {
    let (mut leaf, mut glass, mut knobs) = (Batch::default(), Batch::default(), Batch::default());
    // Six level panels, one above the other, or three below the glass.
    let (panes, all) = (panes % ALL_GLASS, panes >= ALL_GLASS);
    let solid = if all {
        0.24
    } else if panes > 0 {
        high * 0.5
    } else {
        high
    };
    leaf.block(
        Vec3::new(wide / 2.0, solid / 2.0, 0.0),
        Vec3::X,
        Vec3::new(wide - 0.02, solid, THICK),
    );
    if panes > 0 {
        let (middle, tall) = ((solid + high) / 2.0, high - solid);
        for i in 0..=panes {
            let edge = i == 0 || i == panes;
            let x = 0.07 + (wide - 0.14) * i as f32 / panes as f32;
            leaf.block(
                Vec3::new(x, middle - 0.002, 0.0),
                Vec3::X,
                Vec3::new(if edge { 0.12 } else { 0.03 }, tall, THICK - 0.002),
            );
        }
        leaf.block(
            Vec3::new(wide / 2.0, high - 0.06, 0.0),
            Vec3::X,
            Vec3::new(wide - 0.022, 0.12, THICK - 0.001),
        );
        glass.block(
            Vec3::new(wide / 2.0, middle, 0.0),
            Vec3::X,
            Vec3::new(wide - 0.1, tall - 0.02, 0.01),
        );
    }
    for i in 0..if all {
        0
    } else if panes > 0 {
        3
    } else {
        6
    } {
        let y = high * (0.1 + 0.16 * i as f32);
        leaf.block(
            Vec3::new(wide / 2.0, y, 0.0),
            Vec3::X,
            Vec3::new(wide * 0.7, high * 0.11, THICK + 0.024),
        );
    }
    knobs.block(
        Vec3::new(wide - 0.08, 0.95, 0.0),
        Vec3::X,
        Vec3::new(0.05, 0.05, THICK + 0.12),
    );
    [leaf, glass, knobs]
}

impl Scene {
    /// Build a window backing from rectangles that touch, `inset` is how far the sheets are behind the edge of them, and `at` turns a place on the
    /// plan into one on the map. The sheets are seen from outside only.
    pub(in crate::city) fn dark(
        &mut self,
        plan: &[[f32; 4]],
        inset: f32,
        [low, high]: [f32; 2],
        at: impl Fn(f32, f32) -> Vec2,
    ) {
        for ([a, b], out) in inner_edges(plan, inset) {
            let [p, q, r] = [a, b, a + out].map(|p| at(p.x, p.y));
            self.dark_sheet([p, q], r - p, [low, high]);
        }
    }

    /// One such sheet, from place to place on the map, which is seen from the side that `out` points to.
    pub(in crate::city) fn dark_sheet(&mut self, [p, q]: [Vec2; 2], out: Vec2, [low, high]: [f32; 2]) {
        let up = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        let out_n = up(out, 0.0).normalize_or_zero();
        if out_n == Vec3::ZERO {
            return;
        }
        self.dark
            .quad([up(p, low), up(q, low), up(q, high), up(p, high)], out_n);
        let dir = q - p;
        let len = dir.length();
        let tall = (high - low).abs();
        if len <= 1e-4 || tall <= 1e-4 {
            return;
        }
        let idx = self.dark_count;
        self.dark_count += 1;
        let thick = 0.02;
        let dz = (idx % 13) as f32 * 0.0003;
        let dy = (idx % 7) as f32 * 0.0002;
        let mid = (p + q) * 0.5;
        let along = Vec3::new(dir.x, 0.0, dir.y) / len;
        let centre = Vec3::new(mid.x, (low + high) * 0.5 + dy, mid.y) - out_n * (thick * 0.5 + dz);
        self.dark_solid.block(centre, along, Vec3::new(len, tall, thick));
    }
}

/// Whether a door stays when the rooms go. Only a door between two rooms goes with them. The dark glass is seen from outside only, so
/// from such a door the first sheet shows its back, whichever way one goes. From a door in an outer wall, one way leads outside. It is
/// seen from the street, also when it is shut, and so is a door in a hall that has no glass and is always there.
fn stays(dark: &Batch, door: &world::parcel::Door) -> bool {
    let middle = door.hinge + Vec3::new(door.along.x * door.width, door.height, door.along.y * door.width) / 2.0;
    let into = Vec3::new(door.into.x, 0.0, door.into.y);
    let has_a_back_before_it = |way: Vec3| {
        let sheets = dark.faces().filter_map(|([a, b, c], _)| {
            let normal = (b - a).cross(c - a).normalize_or_zero();
            let towards = way.dot(normal);
            let far = (a - middle).dot(normal) / towards;
            let (on, low, high) = (middle + way * far, a.min(b).min(c) - 0.1, a.max(b).max(c) + 0.1);
            (towards.abs() > 0.01 && far >= 0.0 && on.cmpge(low).all() && on.cmple(high).all())
                .then_some((far, towards > 0.0))
        });
        sheets
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .is_some_and(|(_, is_its_back)| is_its_back)
    };
    !(has_a_back_before_it(into) && has_a_back_before_it(-into))
}

/// The edges of what is left of touching rectangles when a strip is taken off all round, each with the way out.
fn inner_edges(plan: &[[f32; 4]], inset: f32) -> Vec<([Vec2; 2], Vec2)> {
    /// Edges nearer than this are one.
    const SAME: f32 = 0.05;
    let lines = |k: usize| {
        let mut lines: Vec<f32> = plan.iter().flat_map(|r| [r[k], r[k + 2]]).collect();
        lines.sort_by(f32::total_cmp);
        lines.dedup_by(|a, b| *a - *b < SAME);
        lines
    };
    let (us, vs) = (lines(0), lines(1));
    let covered = |i: i32, j: i32| {
        let middle = |lines: &[f32], i: i32| {
            (i >= 0)
                .then(|| Some((lines.get(i as usize)? + lines.get(i as usize + 1)?) / 2.0))
                .flatten()
        };
        let (Some(u), Some(v)) = (middle(&us, i), middle(&vs, j)) else {
            return false;
        };
        plan.iter().any(|r| r[0] < u && u < r[2] && r[1] < v && v < r[3])
    };
    let mut edges = Vec::new();
    for (i, j) in (0..us.len() as i32 - 1)
        .flat_map(|i| (0..vs.len() as i32 - 1).map(move |j| (i, j)))
        .filter(|&(i, j)| covered(i, j))
    {
        let (low, high) = (
            Vec2::new(us[i as usize], vs[j as usize]),
            Vec2::new(us[i as usize + 1], vs[j as usize + 1]),
        );
        for out in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            if covered(i + out.x, j + out.y) {
                continue;
            }
            let along = out.perp().abs();
            let (o, t) = (out.as_vec2(), along.as_vec2());
            let line = (if out.x + out.y > 0 { high } else { low }) * o.abs() - o * inset;
            let end = |way: i32, corner: Vec2| {
                let next = IVec2::new(i, j) + along * way;
                let (within, beyond) = (covered(next.x, next.y), covered(next.x + out.x, next.y + out.y));
                // Shorter at a corner of the house, and longer where the wall turns outwards.
                let more = if !within {
                    -inset
                } else if beyond {
                    inset
                } else {
                    0.0
                };
                line + corner * t + t * way as f32 * more
            };
            let ends = [end(-1, low), end(1, high)];
            if (ends[1] - ends[0]).dot(t) > 0.01 {
                edges.push((ends, o));
            }
        }
    }
    edges
}
/// Write one material batch at a time. The export process supplies a fresh output directory.
pub fn extract() {
    use serde_json::json;
    use std::io::Write;
    let out = std::path::PathBuf::from(std::env::var_os("MFT_OUTPUT").unwrap());
    let equipment: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("equipment.json")).unwrap()).unwrap();
    let selected: Vec<_> = std::env::args().skip(1).collect();
    let fronts: Vec<_> = MAP
        .buildings()
        .filter(|b| b.kind != Kind::Tower && Vec2::from(b.outline[0]).length() < 1600.)
        .map(|b| (b, fronts::of(&b.outline)))
        .filter(|(_, f)| !f.is_empty())
        .collect();
    for (&name, &parcel) in parcels::NAMES.iter().zip(parcels::ALL) {
        if !selected.is_empty() && !selected.iter().any(|id| id == name) {
            continue;
        }
        let path = out.join(name);

        eprintln!("{name}");
        let tile = parcel.detail.map_or(IVec2::ZERO, |d| map::tile_of(d.at));
        let mut scene = for_tile(tile, Part::Contents);
        scene.appearance = Some(Box::default());
        if let Some(d) = parcel.detail {
            (d.contents)(&mut scene);
            let dark = std::mem::take(&mut scene.dark);
            let dark_solid = std::mem::take(&mut scene.dark_solid);
            for door in (d.doors)().into_iter().filter(|door| stays(&dark, door)) {
                let place = Transform::from_translation(door.hinge)
                    .with_rotation(Quat::from_rotation_y(-door.along.to_angle()));
                let parts = shape(door.width, door.height, door.panes);
                for (mat, part) in [door.mat, Mat::ClearGlass, Mat::Gold].into_iter().zip(parts) {
                    scene.mat(mat).append_at(part, place);
                }
            }
            scene.mat(Mat::Glass).append(dark_solid);
        }
        for b in parcel.buildings {
            scene.building(b);
        }
        if let Some(extra) = parcel.extras {
            extra(&mut scene);
        }
        for (b, known) in &fronts {
            if known
                .iter()
                .any(|f| parcel.fronts.iter().any(|own| std::ptr::eq(*f, own)))
            {
                scene.map_building(b, known[0].wall);
            }
        }
        let exterior = std::mem::take(&mut scene.batches);
        if let Some(d) = parcel.detail {
            for t in map::around(tile) {
                (d.ground)(&mut scene, t);
            }
        }
        for row in equipment[name].as_array().expect("missing parcel survey selection") {
            world::survey_equipment::place(&mut scene, &exterior, row);
        }
        let shared_models: std::collections::BTreeMap<_, _> =
            scene.instances.iter().map(|(id, model, _)| (id, model)).collect();
        let tmp = out.join("writing.tmp");
        let mut file = std::io::BufWriter::new(std::fs::File::create(&tmp).unwrap());
        writeln!(
            file,
            "{}",
            json!({"module":name,"parcel_ids":parcel.numbers,"address":parcel.address,"shared_models":shared_models,"gameplay":scene.gameplay.data()})
        )
        .unwrap();
        let layers = scene.appearance.unwrap();
        let groups = [
            ("artwork".to_string(), layers.artwork),
            ("signage".to_string(), layers.signage),
            ("exterior".to_string(), exterior),
            ("grounds".to_string(), scene.batches),
        ]
        .into_iter()
        .chain(scene.instances.into_iter().map(|(id, _, batches)| (id, batches)));
        write_groups(&mut file, groups);
        file.flush().unwrap();
        std::fs::rename(tmp, path).unwrap();
    }
}

pub(super) fn write_groups(mut file: impl std::io::Write, groups: impl IntoIterator<Item = (String, Batches)>) {
    use serde_json::json;
    for (group, batches) in groups {
        let mut batches: Vec<_> = batches.into_iter().collect();
        batches.sort_by_key(|((tile, m), _)| (format!("{m:?}"), tile.x, tile.y));
        for ((_, mat), batch) in batches {
            if batch.is_empty() {
                continue;
            }
            let (rgb, _, _) = mat.look();
            writeln!(
                file,
                "{}",
                json!([
                    group,
                    format!("{mat:?}"),
                    rgb,
                    batch.positions.len(),
                    batch.indices.len(),
                    batch.colours.len()
                ])
            )
            .unwrap();
            for n in batch
                .positions
                .iter()
                .flatten()
                .chain(batch.normals.iter().flatten())
                .chain(batch.colours.iter().flatten())
            {
                file.write_all(&n.to_le_bytes()).unwrap();
            }
            for n in batch.indices {
                file.write_all(&n.to_le_bytes()).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors_between_rooms_are_excluded() {
        let mut scene = Scene::default();
        scene.dark(&[[0., 0., 8., 8.]], 0.2, [0., 3.], Vec2::new);
        let mut door = world::parcel::Door {
            id: "test",
            label: "Test",
            hinge: Vec3::new(3., 0., 4.),
            along: Vec2::X,
            into: Vec2::Y,
            width: 1.,
            height: 2.,
            mat: Mat::Trim,
            panes: 0,
            open: false,
        };
        assert!(!stays(&scene.dark, &door));
        door.hinge.z = 0.;
        assert!(stays(&scene.dark, &door));
    }

    #[test]
    fn shared_placements_keep_distinct_nodes() {
        let mut scene = Scene::default();
        for x in [0., 8.] {
            world::outdoors::bench(&mut scene, Vec2::new(x, 0.), Vec2::Y, Mat::Bark);
        }
        assert_eq!(scene.instances.len(), 2);
        assert_ne!(scene.instances[0].0, scene.instances[1].0);
        for (_, model, batches) in scene.instances {
            assert_eq!(model, "furniture/benches/slatted");
            assert!(!batches.is_empty());
        }
        assert!(scene.batches.is_empty());
    }

    #[test]
    fn mixed_families_keep_bench_ids_and_car_paint_sequence() {
        let mut s = Scene::default();
        let mut reference = Scene::default();
        let up = vec3(0.1, 1., 0.2).normalize();
        for i in 0..3 {
            let at = vec2(i as f32 * 6., 0.);
            world::outdoors::bench(&mut s, at, Vec2::Y, Mat::Metal);
            world::outdoors::shrub(&mut s, at, 0.6, Mat::DarkLeaf);
            let base = vec3(at.x, 10., at.y);
            s.car_on(base, up, 30.);
            reference.random();
            assert_eq!(s.seed, reference.seed);
            assert_eq!(s.instances[i * 3].0, format!("bench-{:02}", i + 1));
            let (id, model, batches) = &s.instances[i * 3 + 2];
            assert_eq!(id, &format!("car-{:02}", i + 1));
            assert_eq!(*model, "transport/cars/passenger");
            assert_eq!(batches.values().map(|b| b.indices.len()).sum::<usize>(), 132 * 3);
            let low = batches
                .values()
                .flat_map(|b| &b.positions)
                .map(|p| (Vec3::from(*p) - base).dot(up))
                .fold(f32::MAX, f32::min);
            assert!((low - 0.01).abs() < 0.0001);
        }
        assert!(s.batches.is_empty());
    }
}

#[test]
fn nested_lettering_stays_with_art_and_never_reaches_the_shell() {
    let mut scene = Scene {
        appearance: Some(Box::default()),
        ..Scene::default()
    };
    let word = |s: &mut Scene| s.text("A", Vec3::ZERO, Vec3::X, Vec3::Z, 0.01);
    scene.artwork(word);
    word(&mut scene);
    assert!(scene.batches.is_empty());
    let layers = scene.appearance.unwrap();
    assert_eq!(layers.artwork.len(), 1);
    assert_eq!(layers.signage.len(), 1);
}
