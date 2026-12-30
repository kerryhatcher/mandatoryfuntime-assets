//! Pick the visible surface once per gesture. Paint lives in GLB coordinates.
use super::{Motion, Visibility, World};
use serde_json::{Value, json};
use std::collections::VecDeque;
use three_d::{
    Blend, Camera, ClearState, DepthTest, DepthTexture2D, EffectMaterialId, FrameInput, InnerSpace,
    Interpolation, Light, Material, MaterialType, Program, RenderStates, RenderTarget,
    RendererError, Texture2D, Vec3, Viewer, Wrapping, WriteMask, render_with_material, vec3,
};

const RADIUS: f32 = 0.35;
const SLOP: f32 = 4.;

enum Ink<'a> {
    Pick(i32),
    Overlay(&'a [Vec3]),
}

impl Material for Ink<'_> {
    fn id(&self) -> EffectMaterialId {
        EffectMaterialId(match self {
            Self::Pick(_) => 1,
            Self::Overlay(_) => 2,
        })
    }
    fn fragment_shader_source(&self, _: &[&dyn Light]) -> String {
        match self {
            Self::Pick(_) => {
                "in vec3 pos;
                uniform int objectId;
                layout(location=0) out vec4 result;
                void main(){ result=vec4(pos,float(objectId)); }"
            }
            Self::Overlay(_) => {
                "in vec3 pos;
                uniform vec3 centers[64];
                uniform float radius;
                uniform int count;
                layout(location=0) out vec4 result;
                void main(){
                    if(count==0){result=vec4(0.04,0.93,0.83,0.53);return;}
                    for(int i=0;i<count;i++){
                        if(distance(pos,centers[i])<=radius){
                            result=vec4(1.0,0.30,0.08,0.73);return;
                        }
                    }
                    discard;
                }"
            }
        }
        .into()
    }
    fn use_uniforms(&self, p: &Program, _: &dyn Viewer, _: &[&dyn Light]) {
        match self {
            Self::Pick(id) => p.use_uniform("objectId", *id),
            Self::Overlay(points) => {
                p.use_uniform("radius", RADIUS);
                p.use_uniform("count", i32::try_from(points.len()).unwrap());
                if !points.is_empty() {
                    p.use_uniform_array("centers", points);
                }
            }
        }
    }
    fn render_states(&self) -> RenderStates {
        match self {
            Self::Pick(_) => RenderStates::default(),
            Self::Overlay(_) => RenderStates {
                depth_test: DepthTest::LessOrEqual,
                write_mask: WriteMask::COLOR,
                blend: Blend::TRANSPARENCY,
                ..Default::default()
            },
        }
    }
    fn material_type(&self) -> MaterialType {
        MaterialType::Opaque
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Target {
    item: usize,
    name: String,
    object: String,
}

struct Mark {
    target: Target,
    anchor: Vec3,
    // Empty for a whole object. Each drag creates a separate stroke.
    points: Vec<Vec3>,
}

struct Map {
    width: usize,
    pixels: Vec<[f32; 4]>,
    ids: Vec<Target>,
}

impl Map {
    fn read(
        world: &World,
        frame: &FrameInput,
        cam: &Camera,
        only: Option<usize>,
        visibility: Visibility,
    ) -> Result<Self, RendererError> {
        let gl = &frame.context;
        let (w, h) = (frame.viewport.width, frame.viewport.height);
        let tex = Texture2D::new_empty::<[f32; 4]>(
            gl,
            w,
            h,
            Interpolation::Nearest,
            Interpolation::Nearest,
            None,
            Wrapping::ClampToEdge,
            Wrapping::ClampToEdge,
        );
        let depth =
            DepthTexture2D::new::<f32>(gl, w, h, Wrapping::ClampToEdge, Wrapping::ClampToEdge);
        let mut ids = vec![];
        let pixels = RenderTarget::new(tex.as_color_target(None), depth.as_depth_target())
            .clear(ClearState::color_and_depth(0., 0., 0., 0., 1.))
            .write::<RendererError>(|| {
                for (item, model) in world.models.iter().enumerate() {
                    if only.is_some_and(|i| i != item) {
                        continue;
                    }
                    for (mesh, part) in model.iter().zip(&world.parts[item]) {
                        if !visibility.shows(&part.role) {
                            continue;
                        }
                        ids.push(Target {
                            item,
                            name: part.role.name.clone(),
                            object: if part.role.name == "geometry_0" {
                                world.items[item].label.clone()
                            } else {
                                part.role.name.clone()
                            },
                        });
                        render_with_material(
                            gl,
                            cam,
                            mesh,
                            Ink::Pick(i32::try_from(ids.len()).unwrap()),
                            &[],
                        )?;
                    }
                }
                Ok(())
            })?
            .read_color::<[f32; 4]>();
        Ok(Self {
            width: w as usize,
            pixels,
            ids,
        })
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn hit(&self, pos: Motion) -> Option<(&Target, Vec3)> {
        if !pos.is_finite()
            || pos.x < 0.
            || pos.y < 0.
            || pos.x as usize >= self.width
            || pos.y as usize >= self.pixels.len() / self.width
        {
            return None;
        }
        let [x, y, z, id] = *self
            .pixels
            .get(pos.y as usize * self.width + pos.x as usize)?;
        let target = self.ids.get((id as usize).checked_sub(1)?)?;
        Some((target, vec3(x, y, z)))
    }
}

struct Gesture {
    start: Motion,
    path: Vec<Motion>,
    additive: bool,
    any_mesh: bool,
    map: Option<Map>,
    stroke: Option<usize>,
    finished: bool,
}

#[derive(Default)]
pub(super) struct Marks {
    marks: Vec<Mark>,
    gestures: VecDeque<Gesture>,
}

impl Marks {
    pub fn begin(&mut self, pos: Motion, additive: bool, any_mesh: bool) {
        self.finish();
        self.gestures.push_back(Gesture {
            start: pos,
            path: vec![pos],
            additive,
            any_mesh,
            map: None,
            stroke: None,
            finished: !additive,
        });
    }

    pub fn moving(&mut self, pos: Motion) {
        if let Some(g) = self.gestures.back_mut()
            && !g.finished
        {
            g.path.push(pos);
        }
    }
    pub fn finish(&mut self) {
        if let Some(g) = self.gestures.back_mut() {
            g.finished = true;
        }
    }
    pub fn busy(&self) -> bool {
        !self.gestures.is_empty()
    }
    pub fn undo(&mut self) {
        self.gestures.clear();
        self.marks.pop();
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn last_hit(&self) -> Option<Vec3> {
        self.marks.last().map(|m| m.anchor)
    }
    pub fn summary(&self) -> String {
        let Some(last) = self.marks.last() else {
            return String::new();
        };
        let strokes = self.marks.iter().filter(|m| !m.points.is_empty()).count();
        format!(
            "Objects {} · Strokes {strokes} · {}",
            self.marks.len() - strokes,
            last.target.object
        )
    }

    pub fn update(
        &mut self,
        world: &World,
        frame: &FrameInput,
        cam: &Camera,
        only: Option<usize>,
        visibility: Visibility,
    ) -> Result<(), RendererError> {
        while let Some(mut g) = self.gestures.pop_front() {
            if g.map.is_none() {
                g.map = Some(Map::read(world, frame, cam, only, visibility)?);
            }
            self.apply(&mut g);
            if !g.finished {
                self.gestures.push_front(g);
                break;
            }
        }
        Ok(())
    }

    fn apply(&mut self, g: &mut Gesture) {
        let map = g.map.as_ref().unwrap();
        if !g.additive {
            self.marks.clear();
        }
        let Some((target, anchor)) = map.hit(g.start) else {
            return;
        };
        let name = &target.object;
        let surface = g.any_mesh
            || name == "terrain"
            || name.ends_with("-paths")
            || name.strip_suffix(".water").is_some()
            || name == "stream";
        if g.additive
            && surface
            && (g.stroke.is_some() || g.path.iter().any(|p| p.distance(g.start) > SLOP))
        {
            let index = *g.stroke.get_or_insert_with(|| {
                let id = self.marks.len();
                self.marks.push(Mark {
                    target: target.clone(),
                    anchor,
                    points: vec![anchor],
                });
                id
            });
            let points = &mut self.marks[index].points;
            for pair in g.path.windows(2) {
                let mut p = pair[0];
                let to = pair[1];
                loop {
                    p = p.move_towards(to, 1.);
                    if let Some((hit, point)) = map.hit(p)
                        && hit == target
                        && (point - *points.last().unwrap()).magnitude() > RADIUS * 0.25
                    {
                        points.push(point);
                    }
                    if p == to {
                        break;
                    }
                }
            }
            let last = *g.path.last().unwrap();
            g.path.clear();
            g.path.push(last);
        } else if g.finished {
            if let Some(i) = self
                .marks
                .iter()
                .position(|m| &m.target == target && m.points.is_empty())
            {
                self.marks.remove(i);
            } else {
                self.marks.push(Mark {
                    target: target.clone(),
                    anchor,
                    points: vec![],
                });
            }
        }
    }

    pub fn draw(
        &self,
        world: &World,
        frame: &FrameInput,
        cam: &Camera,
        only: Option<usize>,
        visibility: Visibility,
    ) {
        let screen = frame.screen();
        for mark in &self.marks {
            let i = mark.target.item;
            if only.is_some_and(|j| j != i) {
                continue;
            }
            for (mesh, part) in world.models[i].iter().zip(&world.parts[i]) {
                if part.role.name != mark.target.name || !visibility.shows(&part.role) {
                    continue;
                }
                if mark.points.is_empty() {
                    screen.render_with_material(&Ink::Overlay(&[]), cam, [mesh], &[]);
                }
                for points in mark.points.chunks(64) {
                    screen.render_with_material(&Ink::Overlay(points), cam, [mesh], &[]);
                }
            }
        }
    }

    pub fn report(&self, world: &World, context: &Value) -> Value {
        let mut entries = vec![];
        for mark in &self.marks {
            let i = mark.target.item;
            let shift = world.items[i].shift;
            let local = |p: Vec3| super::point(p - shift).to_array();
            let mut entry = json!({"asset_index":i,"asset":context["assets"][i]["id"],
                "node":mark.target.name,"object":mark.target.object,"hit_m":local(mark.anchor),"kind":"object"});
            if !mark.points.is_empty() {
                entry["kind"] = json!("stroke");
                entry["radius_m"] = json!(RADIUS);
                entry["points_m"] =
                    json!(mark.points.iter().copied().map(local).collect::<Vec<_>>());
            }
            entries.push(entry);
        }
        json!({"space":"GLB","targets":entries})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gesture(marks: &mut Marks, name: &str, additive: bool, drag: bool) {
        let target = Target {
            item: 0,
            name: name.into(),
            object: name.into(),
        };
        let mut pixels = vec![[0., 1., 2., 1.]; 10];
        pixels[3] = [99., 99., 99., 0.]; // Gap in the mesh
        pixels[5] = [99., 99., 99., 2.]; // Another object occludes the brush
        pixels[8] = [1., 1., 2., 1.];
        let other = Target {
            item: 1,
            name: "rock".into(),
            object: "rock".into(),
        };
        marks.begin(Motion::ZERO, additive, false);
        if drag {
            marks.moving(Motion::new(8., 0.));
        }
        marks.finish();
        let mut g = marks.gestures.pop_front().unwrap();
        g.map = Some(Map {
            width: 10,
            pixels,
            ids: vec![target, other],
        });
        marks.apply(&mut g);
    }

    #[test]
    fn toggle_solids_and_accumulate_separate_surface_strokes() {
        let mut marks = Marks::default();
        gesture(&mut marks, "bench-01", false, false);
        gesture(&mut marks, "rock", true, true);
        assert_eq!(marks.marks.len(), 2);
        assert_eq!(marks.marks[1].points, Vec::<Vec3>::new());
        gesture(&mut marks, "rock", true, false);
        assert_eq!(marks.marks.len(), 1);
        for _ in 0..2 {
            gesture(&mut marks, "terrain", true, true);
        }
        assert_eq!(marks.marks.len(), 3);
        for stroke in &marks.marks[1..] {
            assert_eq!(stroke.points, [vec3(0., 1., 2.), vec3(1., 1., 2.)]);
        }
        marks.undo();
        assert_eq!(marks.marks.len(), 2);
        gesture(&mut marks, "bench-02", false, false);
        assert_eq!(marks.marks.len(), 1);
        assert_eq!(marks.marks[0].target.name, "bench-02");
        marks.clear();
        assert!(marks.marks.is_empty());
    }
}
