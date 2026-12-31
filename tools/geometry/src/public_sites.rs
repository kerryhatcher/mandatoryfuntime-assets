use super::*;
use serde_json::Value;
impl gameplay::Gameplay {
    pub fn civic(&mut self, model: &civic::Model, doors: Vec<civic::Door>) {
        self.model(model);
        for d in doors {
            self.doors
                .push(json!({"id":d.id,"label":d.label,"hinge":d.hinge.to_array(),
                "along":d.along.to_array(),"into":d.into.to_array(),"width":d.width,
                "height":d.height,"paint":format!("{:?}",d.mat),"panes":d.panes,"open":d.open,
                "motion":"hinge","swing_rad":1.6,"ease_per_s":5.0,"thickness":0.05,
                "closed_blocks":"passage","feet_tolerance":1.9}));
        }
    }
}

impl Scene {
    pub fn gameplay_data(&self) -> Value {
        let mut data = self.gameplay.data();
        data["walls"].as_array_mut().unwrap().extend(
            self.felt
                .iter()
                .map(|(plan, low, high)| json!({"plan":plan,"low":low,"high":high})),
        );
        data["cellars"] = json!(self.cuts);
        data["tops"] = json!(self.tops);
        data["grades"] = json!(self.grades);
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipe_fields_survive_a_json_round_trip() {
        let mut model = civic::Model::default();
        let plan = outdoors::rect([1., 2., 4., 5.]);
        model.solid(Mat::Trim, plan.clone(), 0., 3.);
        model.show(Mat::Glass, plan.clone(), 0., 3.);
        model.edge(Vec2::ZERO, Vec2::X, 0.1, 0., 2.);
        model.floor(plan, 3., 0.25, Mat::Trim, Mat::Trim);
        civic::steps(
            &mut model,
            Vec2::ZERO,
            Vec2::X * 4.,
            1.2,
            [1., 3.],
            Mat::Concrete,
        );
        model.light(Vec2::new(1., 2.), 4., 1200., 8.);
        let door = civic::Door {
            id: "entry",
            label: "Entry",
            hinge: Vec3::new(1., 2., 3.),
            along: Vec2::X,
            into: Vec2::Y,
            width: 0.89,
            height: 2.1,
            mat: Mat::Trim,
            panes: 2,
            open: false,
        };
        let mut scene = Scene::default();
        scene.gameplay.civic(&model, vec![door]);
        let bytes = serde_json::to_vec(&scene.gameplay_data()).unwrap();
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        let unpack = |v: &Value| serde_json::from_value::<Plan>(v.clone()).unwrap();
        assert_eq!(data["walls"].as_array().unwrap().len(), 2);
        assert_eq!(unpack(&data["walls"][0]["plan"]), model.parts[0].plan);
        assert_eq!(unpack(&data["walls"][1]["plan"]), model.felt[0].0);
        assert_eq!(data["floors"].as_array().unwrap().len(), model.slabs.len());
        for (i, slab) in model.slabs.iter().enumerate() {
            let f = &data["floors"][i];
            assert_eq!(unpack(&f["plan"]), slab.plan);
            assert_eq!(
                serde_json::from_value::<[f32; 3]>(f["at"].clone()).unwrap(),
                slab.at.to_array()
            );
            assert_eq!(
                serde_json::from_value::<[f32; 2]>(f["slope"].clone()).unwrap(),
                slab.slope.to_array()
            );
            assert_eq!(
                serde_json::from_value::<f32>(f["thick"].clone()).unwrap(),
                slab.thick
            );
        }
        assert_eq!(data["surfaces"][1]["kind"], "stairs");
        assert_eq!(data["lamps"][0], json!([[1., 4., 2.], 1200., 8.]));
        let d = &data["doors"][0];
        assert_eq!(d["id"], door.id);
        assert_eq!(d["hinge"], json!(door.hinge.to_array()));
        assert_eq!(d["along"], json!(door.along.to_array()));
        assert_eq!(d["into"], json!(door.into.to_array()));
        assert_eq!(d["open"], door.open);
        assert_eq!(d["paint"], "Trim");
        assert_eq!(d["panes"], door.panes);
        assert_eq!(
            serde_json::from_value::<f32>(d["width"].clone()).unwrap(),
            door.width
        );
    }
}
