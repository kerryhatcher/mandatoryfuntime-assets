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
