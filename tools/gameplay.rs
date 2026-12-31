//! Capture recipe semantics before drawing merges parts into material batches.
use crate::{GameplayModel, GameplaySlab};
use glam::Vec2;
use serde_json::json;
type Plan = Vec<[f32; 2]>;
use serde_json::Value;

#[derive(Default)]
pub struct Gameplay {
    pub solids: Vec<Plan>,
    pub walls: Vec<Value>,
    pub floors: Vec<Value>,
    pub surfaces: Vec<Value>,
    pub lamps: Vec<Value>,
    pub lights: Vec<Value>,
    pub motions: Vec<Value>,
    pub doors: Vec<Value>,
    pub paths: Vec<Value>,
}

impl Gameplay {
    pub fn wall(&mut self, plan: &Plan, low: f32, high: f32) {
        self.walls.push(json!({"plan":plan,"low":low,"high":high}));
    }

    pub fn slab(&mut self, slab: &GameplaySlab, kind: &str) {
        self.surfaces
            .push(json!({"kind":kind,"first":self.floors.len(),"count":1}));
        self.floors
            .push(json!({"plan":slab.plan,"at":slab.at.to_array(),
            "slope":slab.slope.to_array(),"thick":slab.thick}));
    }

    pub fn window(&mut self, at: glam::Vec3, out: glam::Vec3, size: [f32; 3]) {
        // city::Mat::LitWindow follows day::Lit.windows.
        self.lights.push(json!({"kind":"window","at":at.to_array(),"out":out.to_array(),
            "size":size,"srgb":[1.0,0.72,0.40],"strength":1.3,"when":"windows","paint":"LitWindow"}));
    }

    pub fn model(&mut self, model: &GameplayModel) {
        for p in model.parts.iter().filter(|p| p.solid) {
            self.wall(&p.plan, p.low, p.high);
        }
        for (plan, low, high) in &model.felt {
            self.wall(plan, *low, *high);
        }
        for (i, slab) in model.slabs.iter().enumerate() {
            let kind = if model.stairs.contains(&i) {
                "stairs"
            } else if slab.slope == Vec2::ZERO {
                "walk"
            } else {
                "ramp"
            };
            self.slab(slab, kind);
        }
        for (at, lumens, reach) in &model.lights {
            // indoors::hang_lamps and near_lamps. The renderer owns its light budget.
            self.lights
                .push(json!({"kind":"lamp","lamp":self.lamps.len(),
                "srgb":[1.0,0.84,0.64],"when":"near","within":90.0}));
            self.lamps.push(json!([at.to_array(), lumens, reach]));
        }
    }

    pub fn data(&self) -> Value {
        json!({"walls":self.walls,"solids":self.solids,"floors":self.floors,"surfaces":self.surfaces,
            "doors":self.doors,"lamps":self.lamps,"lights":self.lights,"motions":self.motions,"paths":self.paths})
    }
}
