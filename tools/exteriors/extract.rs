// Included in city::layers in a disposable checkout of the pinned game.
pub fn extract() {
    use serde_json::json;
    use std::io::Write;
    let out = std::path::PathBuf::from(std::env::var_os("MFT_OUTPUT").unwrap());
    let fronts: Vec<_> = MAP
        .buildings()
        .filter(|b| b.kind != Kind::Tower && Vec2::from(b.outline[0]).length() < 1600.)
        .map(|b| (b, fronts::of(&b.outline)))
        .filter(|(_, f)| !f.is_empty())
        .collect();
    for (&name, &parcel) in parcels::NAMES.iter().zip(parcels::ALL) {
        if matches!(
            name,
            "washington_park" | "college_st_451" | "postal_garage" | "washington_memorial_library"
        ) {
            continue;
        }
        let path = out.join(name);
        if path.exists() {
            continue;
        }
        eprintln!("{name}");
        let tile = parcel.detail.map_or(IVec2::ZERO, |d| map::tile_of(d.at));
        let mut scene = Scene {
            layers: Some(Layers {
                keep: [true, false],
                ..default()
            }),
            ..for_tile(tile, Part::Contents)
        };
        if let Some(d) = parcel.detail {
            (d.contents)(&mut scene);
            let dark = std::mem::take(&mut scene.layers.as_mut().unwrap().dark);
            for door in (d.doors)().into_iter().filter(|door| stays(&dark, door)) {
                let place = Transform::from_translation(door.hinge)
                    .with_rotation(Quat::from_rotation_y(-door.along.to_angle()));
                let parts = crate::indoors::shape(door.width, door.height, door.panes);
                for (mat, part) in [door.mat, Mat::ClearGlass, Mat::Gold]
                    .into_iter()
                    .zip(parts)
                {
                    scene.mat(mat).append_at(part, place);
                }
            }
            scene.mat(Mat::Glass).append(dark);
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
        let tmp = out.join("writing.tmp");
        let mut file = std::io::BufWriter::new(std::fs::File::create(&tmp).unwrap());
        writeln!(
            file,
            "{}",
            json!({"module":name,"parcel_ids":parcel.numbers,"address":parcel.address})
        )
        .unwrap();
        for group in ["exterior", "grounds"] {
            if group == "grounds" {
                if let Some(d) = parcel.detail {
                    for t in map::around(tile) {
                        (d.ground)(&mut scene, t);
                    }
                }
            }
            let mut batches: Vec<_> = scene.batches.drain().collect();
            batches.sort_by_key(|((_, m), _)| format!("{m:?}"));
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
        file.flush().unwrap();
        std::fs::rename(tmp, path).unwrap();
    }
}
