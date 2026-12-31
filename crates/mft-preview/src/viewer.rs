mod map;
mod marks;
mod photos;
#[cfg(target_os = "linux")]
mod software;
use crate::navigation::{Command, Request, Route};
use crate::{
    Source,
    browser::{Panel, Selection},
    models::{Item, Surface},
    watch::{self, Update},
};
use mft_movement::{Controller, FlightDirection, Input, Mode, Vec2 as Motion, Vec3 as Point};
use std::{
    collections::HashSet,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use three_d::{
    AmbientLight, AxisAlignedBoundingBox as Bounds, Camera, ClearState, ColorMaterial, Context,
    CpuMesh, DirectionalLight, FrameInput, FrameInputGenerator, GUI, Gm, InnerSpace, InstancedMesh,
    Instances, Mat4, Model, PhysicalMaterial, Srgba, SurfaceSettings, Vec3, WindowedContext,
    degrees, egui, vec3,
};
use winit::{
    event::{
        ElementState as State, Event, MouseButton, MouseScrollDelta, VirtualKeyCode as Key,
        WindowEvent,
    },
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

const VERTICAL_FOV: f32 = 55.;
const NEAR: f32 = 0.01;
const FAR: f32 = 5000.;

// Opposing keys still count as manual input and cancel an active route.
fn flight_axis(keys: &HashSet<Key>, mode: Mode) -> Option<i8> {
    let flying = mode == Mode::Flying;
    let rise = keys.contains(&Key::Space) || (flying && keys.contains(&Key::E));
    let descend = keys.contains(&Key::C) || (flying && keys.contains(&Key::Q));
    (rise || descend).then_some(i8::from(rise) - i8::from(descend))
}

#[derive(Clone, Copy)]
struct Visibility {
    water: bool,
    exteriors: bool,
}

impl Visibility {
    fn shows(self, role: &Surface) -> bool {
        (self.water || !role.water) && (self.exteriors || !role.exterior)
    }
}

struct Part {
    shader: Option<crate::surfaces::Buffers>,
    role: Surface,
    alternate: PhysicalMaterial,
}
struct World {
    renderer: Option<crate::surfaces::Renderer>,
    water_motion: bool,
    parts: Vec<Vec<Part>>,
    textures: bool,
    items: Vec<Item>,
    models: Vec<Model<PhysicalMaterial>>,
    bounds: Bounds,
    grid: Gm<InstancedMesh, ColorMaterial>,
}

impl World {
    fn has_shells(&self) -> bool {
        self.parts.iter().flatten().any(|p| p.role.exterior)
    }

    fn interiors_loaded(&self) -> bool {
        self.items
            .iter()
            .any(|i| i.surfaces.iter().any(|s| s.name.ends_with("-interior")))
    }

    fn new(gl: &Context, mut items: Vec<Item>) -> anyhow::Result<Self> {
        let renderer = crate::surfaces::Renderer::new(
            gl,
            items.iter().flat_map(|i| i.shader_inputs.iter().flatten()),
        )
        .unwrap_or_else(|err| {
            log::warn!("Using glTF fallback materials: {err:#}");
            None
        });
        // The picker opens before any mesh exists. Keep the idle grid origin finite.
        let mut bounds = if items.is_empty() {
            Bounds::new_with_positions(&[vec3(0., 0., 0.)])
        } else {
            Bounds::EMPTY
        };
        let mut models = Vec::new();
        let mut parts: Vec<Vec<Part>> = Vec::new();
        for item in &mut items {
            if renderer.is_some() {
                crate::surfaces::solid_colors(item)?;
            }
            bounds.expand_with_aabb(item.bounds);
            let model = Model::<PhysicalMaterial>::new(gl, &item.cpu)?;
            // Model::new uploads triangle primitives in CPU order.
            parts.push(
                item.cpu
                    .geometries
                    .iter()
                    .zip(&item.surfaces)
                    .zip(&item.shader_inputs)
                    .filter(|((p, _), _)| matches!(p.geometry, three_d::CpuGeometry::Triangles(_)))
                    .zip(model.iter())
                    .map(|(((_, role), input), gpu)| Part {
                        shader: input.as_ref().map(|batch| batch.upload(gl)),
                        role: role.clone(),
                        alternate: PhysicalMaterial {
                            albedo_texture: None,
                            normal_texture: None,
                            emissive_texture: None,
                            occlusion_texture: None,
                            metallic_roughness_texture: None,
                            ..gpu.material.clone()
                        },
                    })
                    .collect(),
            );
            models.push(model);
        }
        let spacing = if bounds.size().magnitude() > 35. {
            5.
        } else {
            1.
        };
        let mut lines = Instances::default();
        for i in -32_i16..=32 {
            let d = spacing * f32::from(i);
            for (p, size) in [
                (vec3(d, -0.012, 0.), vec3(0.004, 0.002, 32.)),
                (vec3(0., -0.012, d), vec3(32., 0.002, 0.004)),
            ] {
                lines.transformations.push(
                    Mat4::from_translation(p + vec3(bounds.center().x, 0., bounds.center().z))
                        * Mat4::from_nonuniform_scale(size.x * spacing, size.y, size.z * spacing),
                );
            }
        }
        let grid = Gm::new(
            InstancedMesh::new(gl, &lines, &CpuMesh::cube()),
            ColorMaterial {
                color: Srgba::new_opaque(62, 76, 90),
                ..Default::default()
            },
        );
        let water_motion =
            renderer.is_some() && parts.iter().flatten().any(|p: &Part| p.role.water);
        Ok(Self {
            renderer,
            water_motion,
            items,
            models,
            parts,
            textures: true,
            bounds,
            grid,
        })
    }

    fn textures(&mut self, enabled: bool) {
        if enabled != self.textures {
            for (model, parts) in self.models.iter_mut().zip(&mut self.parts) {
                for (gpu, part) in model.iter_mut().zip(parts) {
                    std::mem::swap(&mut gpu.material, &mut part.alternate);
                }
            }
            self.textures = enabled;
        }
    }

    fn floor(&self, x: f32, z: f32, only: Option<usize>) -> f32 {
        self.items
            .iter()
            .enumerate()
            .filter(|(i, _)| only.is_none_or(|index| index == *i))
            .map(|(_, item)| item.floor(x, z))
            .fold(0., f32::max)
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent grid, HUD, visibility and pointer switches"
)]
struct View {
    player: Controller,
    route: Option<Route>,
    context: serde_json::Value,
    pending: bool,
    textures: bool,
    visibility: Visibility,
    saving: Option<crate::feedback::Pending>,
    diagnostics: crate::diagnostics::Recorder,
    draft: Option<crate::feedback::Draft>,
    picker: Option<map::Picker>,
    browser: Option<Panel>,
    load: Option<Selection>,
    logs: Option<crate::session::LogPanel>,
    scroll: f32,
    selected: Option<usize>,
    isolated: bool,
    grid: bool,
    hud: bool,
    custom_frame: bool,
    resize_offset: Option<Motion>,
    keys: HashSet<Key>,
    dragging: bool,
    press_at: Option<Motion>,
    marks: marks::Marks,
    photos: photos::Photos,
    delta: Motion,
    cursor: Option<Motion>,
}

fn point(v: Vec3) -> Point {
    Point::new(v.x, v.y, v.z)
}
fn vector(v: Point) -> Vec3 {
    vec3(v.x, v.y, v.z)
}

impl View {
    fn new(custom_frame: bool, context: serde_json::Value) -> Self {
        Self {
            route: None,
            player: Controller::new(Point::ZERO),
            context,
            pending: false,
            textures: true,
            visibility: Visibility {
                water: true,
                exteriors: true,
            },
            saving: None,
            diagnostics: crate::diagnostics::Recorder::new(),
            draft: None,
            picker: None,
            browser: None,
            load: None,
            logs: None,
            scroll: 0.,
            selected: None,
            isolated: false,
            grid: false,
            hud: true,
            custom_frame,
            resize_offset: None,
            keys: HashSet::new(),
            dragging: false,
            press_at: None,
            marks: marks::Marks::default(),
            photos: photos::Photos::default(),
            delta: Motion::ZERO,
            cursor: None,
        }
    }

    fn open_panel(&mut self, key: Key, world: &World) {
        self.marks.finish();
        self.press_at = None;
        self.cancel_route("opened panel");
        self.delta = Motion::ZERO;
        self.keys.clear();
        self.dragging = false;
        self.scroll = 0.;
        if key == Key::P {
            self.pending = self.saving.is_none();
        } else if key == Key::F4 {
            self.photos.start(&self.context, world);
        } else if key == Key::F2 {
            match map::Picker::new(std::path::Path::new(".")) {
                Ok(picker) => self.picker = Some(picker),
                Err(e) => log::warn!("Cannot open parcel map: {e:#}"),
            }
        } else if key == Key::F3 {
            self.browser = Some(Panel::default());
        } else {
            self.logs = Some(crate::session::LogPanel::default());
        }
    }

    fn panel_event(&mut self, event: &WindowEvent, control: &mut ControlFlow) -> bool {
        if !self.pending
            && self.draft.is_none()
            && self.logs.is_none()
            && self.browser.is_none()
            && !self.photos.open
        {
            return false;
        }
        if matches!(event, WindowEvent::CloseRequested) {
            *control = ControlFlow::Exit;
        }
        if self.photos.open
            && let WindowEvent::KeyboardInput { input, .. } = event
            && input.state == State::Pressed
        {
            match input.virtual_keycode {
                Some(Key::F4) => self.photos.open = false,
                Some(Key::P) if self.photos.editing() && self.saving.is_none() => {
                    self.photos.open = false;
                    self.pending = true;
                }
                _ => {}
            }
        }
        true
    }

    fn left_button(&mut self, state: State, window: &Window, control: &mut ControlFlow) {
        self.resize_offset = None;
        if state == State::Pressed && self.handle_frame(window, control) {
            return;
        }
        if state == State::Pressed {
            self.cancel_route("mouse press");
            if let Some(pos) = self.cursor {
                if self.keys.contains(&Key::LShift) || self.keys.contains(&Key::RShift) {
                    let any_mesh = self.keys.contains(&Key::LAlt) || self.keys.contains(&Key::RAlt);
                    self.marks.begin(pos, true, any_mesh);
                } else {
                    self.press_at = Some(pos);
                }
            }
        } else {
            self.release_left();
        }
    }

    fn release_left(&mut self) {
        self.marks.finish();
        if let Some(pos) = self.press_at.take() {
            self.marks.begin(pos, false, false);
        }
        self.dragging = false;
    }

    fn cursor_moved(&mut self, pos: Motion) {
        self.marks.moving(pos);
        let last = self.cursor.replace(pos);
        if let Some(start) = self.press_at
            && start.distance(pos) > 4.
        {
            self.press_at = None;
            self.dragging = true;
            self.delta += pos - start;
        } else if let Some(last) = last
            && self.dragging
        {
            self.delta += pos - last;
        }
    }

    fn accepts_update(&self) -> bool {
        // Picking a new scene replaces pending surface picks. The map suspends
        // 3D drawing, so an unfinished stroke cannot drain while it is open.
        if let Some(picker) = &self.picker {
            return picker.loading;
        }
        !self.pending && !self.photos.open && !self.marks.busy() && self.draft.is_none()
    }

    fn update_world(
        &mut self,
        update: Update,
        gl: &Context,
        world: &mut World,
        status: &mut String,
    ) {
        let result = match update {
            Update::Building => {
                *status = "Rebuilding parcel…".into();
                return;
            }
            Update::Failed(err) => Err(err),
            Update::Ready(items, context) => World::new(gl, items).map(|next| (next, context)),
        };
        match result {
            Ok((next, context)) => {
                self.cancel_route("reload");
                self.marks.clear();
                self.press_at = None;
                *world = next;
                if let Some(context) = context {
                    self.picker = None;
                    self.photos = photos::Photos::default();
                    self.visibility.exteriors = true;
                    self.context = context;
                    self.frame(world, None);
                }
                log::info!("Loaded {}", self.context["assets"]);
                *status = "Loaded · Watching files".into();
            }
            Err(err) => {
                log::error!("Load failed: {err:#}");
                if let Some(picker) = &mut self.picker {
                    picker.loading = false;
                    picker.error = Some(format!(
                        "Could not open parcel. See the terminal for details. {}",
                        err.to_string()
                            .lines()
                            .next()
                            .unwrap_or_default()
                            .chars()
                            .take(96)
                            .collect::<String>()
                    ));
                }
                *status = "Load failed · keeping previous model · L for logs".into();
            }
        }
    }

    fn frame(&mut self, world: &World, index: Option<usize>) {
        self.selected = index;
        if index.is_none() {
            self.isolated = false;
        }
        let bounds = index.map_or(world.bounds, |i| world.items[i].bounds);
        self.player = Controller::new(Point::ZERO);
        self.player.toggle_flight();
        self.player.yaw = std::f32::consts::FRAC_PI_4;
        self.player.pitch = -(1_f32 / 3_f32.sqrt()).asin();
        let target = point(bounds.center());
        let distance = (bounds.size().magnitude() * 0.92).max(0.05);
        self.player.feet = target
            - self.player.direction() * distance
            - Point::Y * self.player.settings.eye_height;
        self.scroll = 0.;
        self.delta = Motion::ZERO;
    }

    fn only(&self) -> Option<usize> {
        self.selected.filter(|_| self.isolated)
    }

    fn press(&mut self, key: Key, world: &World, now: Duration) {
        match key {
            Key::Home | Key::Tab | Key::I => {
                self.cancel_route("reframe");
                let index = match key {
                    Key::Home => None,
                    Key::Tab => Some(self.selected.map_or(0, |i| (i + 1) % world.items.len())),
                    _ => {
                        self.isolated = !self.isolated;
                        Some(self.selected.unwrap_or(0))
                    }
                };
                self.frame(world, index);
            }
            Key::F => {
                self.cancel_route("flight key");
                if self.player.tap_flight(now) {
                    log::info!("Travel mode {:?}", self.player.mode());
                }
            }
            Key::Key1 | Key::Numpad1 => self.textures = !self.textures,
            Key::Key2 | Key::Numpad2 => self.visibility.water = !self.visibility.water,
            Key::Key4 | Key::Numpad4 if world.has_shells() => {
                self.visibility.exteriors = !self.visibility.exteriors;
            }
            Key::G => self.grid = !self.grid,
            Key::H => self.hud = !self.hud,
            _ => {}
        }
    }

    fn cancel_route(&mut self, reason: &str) {
        if self.route.take().is_some() {
            log::info!("Path stopped ({reason})");
        }
    }

    fn agent_request(&mut self, world: &World, cmd: Command) -> anyhow::Result<serde_json::Value> {
        anyhow::ensure!(self.picker.is_none(), "Pick a parcel first");
        let offset = match world.items.as_slice() {
            [item] => point(item.shift),
            _ => Point::ZERO,
        };
        let only = self.only();
        let floor = |x, z| world.floor(x, z, only);
        let editing = self.pending || self.draft.is_some();
        if matches!(cmd, Command::Teleport(_) | Command::Follow(_)) {
            anyhow::ensure!(
                self.logs.is_none() && self.browser.is_none() && !self.photos.open,
                "Search is open"
            );
            anyhow::ensure!(!editing, "Feedback editor is active");
            anyhow::ensure!(!self.manual_input(), "Manual input is active");
        }
        match cmd {
            Command::State => {}
            Command::Stop => self.cancel_route("MCP"),
            Command::Teleport(target) => {
                target.apply(&mut self.player, offset, &floor)?;
                self.cancel_route("teleport");
                log::info!("Teleported to {}", self.pose(world));
            }
            Command::Follow(path) => {
                let route = Route::start(path, &mut self.player, offset, &floor)?;
                self.cancel_route("replacement");
                self.route = Some(route);
            }
        }
        Ok(serde_json::json!({
            "photo_reference":self.photos.report(),
            "annotations":self.marks.report(world,&self.context),
            "scene": self.context, "camera": self.camera_record(world),
            "selected_index": self.selected,"isolated":self.isolated,
            "display":self.display(world),"saving":self.saving.is_some(),"logs_open":self.logs.is_some(),"feedback_open":editing,"path": self.route.as_ref().map(Route::status),
            "bounds_m": [ (point(world.bounds.min())-offset).to_array(), (point(world.bounds.max())-offset).to_array() ]
        }))
    }

    fn manual_input(&self) -> bool {
        self.dragging
            || self.marks.busy()
            || self.scroll != 0.
            || self.delta != Motion::ZERO
            || flight_axis(&self.keys, self.player.mode()).is_some()
            || self.keys.iter().any(|k| {
                matches!(
                    k,
                    Key::W
                        | Key::A
                        | Key::S
                        | Key::D
                        | Key::Left
                        | Key::Right
                        | Key::Up
                        | Key::Down
                )
            })
    }

    fn advance_route(&mut self, world: &World, dt: f32) -> bool {
        if self.manual_input() {
            self.cancel_route("manual input");
        }
        let only = self.only();
        let Some(route) = &mut self.route else {
            return false;
        };
        if route.advance(&mut self.player, dt, &|x, z| world.floor(x, z, only)) {
            self.route = None;
            log::info!("Path completed at {}", self.pose(world));
        }
        true
    }

    fn movement_input(&mut self) -> (Input, FlightDirection) {
        let down = |key| f32::from(u8::from(self.keys.contains(&key)));
        let input = Input {
            forward: down(Key::W) - down(Key::S),
            right: down(Key::D) - down(Key::A),
            up: f32::from(flight_axis(&self.keys, self.player.mode()).unwrap_or_default()),
            fast: self.keys.contains(&Key::LShift) || self.keys.contains(&Key::RShift),
            turn: Motion::new(
                down(Key::Left) - down(Key::Right),
                down(Key::Up) - down(Key::Down),
            ),
            mouse: std::mem::take(&mut self.delta),
        };
        // Holding the button to steer with W/S is a grab even before
        // crossing the drag threshold. Releasing it must not select a mesh.
        if self.player.mode() == Mode::Flying
            && input.forward != 0.
            && self.press_at.take().is_some()
        {
            self.dragging = true;
        }
        let flight = if self.dragging {
            FlightDirection::Aim
        } else {
            FlightDirection::Level
        };
        (input, flight)
    }

    fn update(&mut self, world: &World, dt: f32) -> (Vec3, Vec3) {
        if self.advance_route(world, dt) {
            let eye = self.player.eye();
            return (vector(eye), vector(eye + self.player.direction()));
        }
        let (input, flight) = self.movement_input();
        let only = self.only();
        let clearance = if self.player.mode() == Mode::Flying {
            self.player.settings.eye_height - 0.04
        } else {
            0.
        };
        let ground = |x, z| world.floor(x, z, only) - clearance;
        self.player
            .step_with_flight_direction(input, dt, flight, ground);
        let dir = self.player.direction();
        if self.scroll != 0. {
            let stride = if self.player.mode() == Mode::Flying {
                dir
            } else {
                (dir * Point::new(1., 0., 1.)).normalize_or_zero()
            };
            self.player.feet += stride * std::mem::take(&mut self.scroll);
            self.player.step(Input::default(), 0., ground);
        }
        let eye = self.player.eye();
        (vector(eye), vector(eye + dir))
    }

    fn display(&self, world: &World) -> serde_json::Value {
        serde_json::json!({"textures":self.textures,"water":self.visibility.water,"interiors":world.interiors_loaded(),"exteriors":self.visibility.exteriors && world.has_shells(),"surface_shader":self.textures && world.renderer.is_some(),"water_parts":world.parts.iter().flatten().filter(|p|p.role.water).count()})
    }

    fn finish_save(&mut self, status: &mut String) {
        let Some(job) = self.saving.take() else {
            return;
        };
        match job.join() {
            Ok((_, Ok(id))) => {
                self.marks.clear();
                log::info!("Saved feedback {id}");
                *status = format!("Saved {id} · $mft-feedback");
            }
            Ok((mut draft, Err(err))) => {
                log::error!("Feedback save failed: {err:#}");
                draft.failed(&err);
                self.draft = Some(draft);
                self.logs = None;
                self.browser = None;
                self.photos.open = false;
                self.keys.clear();
                self.dragging = false;
                self.cancel_route("save error");
                *status = "Save failed".into();
            }
            Err(_) => {
                log::error!("Feedback worker panicked");
                *status = "Save failed".into();
            }
        }
    }

    fn draw(
        &mut self,
        world: &mut World,
        frame: &mut FrameInput,
        gui: &mut GUI,
        status: &mut String,
    ) {
        let start = Instant::now();
        if self
            .saving
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            self.finish_save(status);
        }
        if let Some(picker) = &mut self.picker {
            picker.draw(frame, gui, self.custom_frame, &mut self.load);
            return;
        }
        world.textures(self.textures);
        let (eye, target) = if self.pending
            || self.draft.is_some()
            || self.browser.is_some()
            || self.photos.open
            || self.marks.busy()
        {
            let eye = self.player.eye();
            (vector(eye), vector(eye + self.player.direction()))
        } else {
            self.update(
                world,
                Duration::from_secs_f64(frame.elapsed_time.max(0.) / 1000.)
                    .as_secs_f32()
                    .min(0.1),
            )
        };
        let scene = Instant::now();
        let cam = Camera::new_perspective(
            frame.viewport,
            eye,
            target,
            Vec3::unit_y(),
            degrees(VERTICAL_FOV),
            self.near_plane(world),
            FAR,
        );
        let only = self.only();
        if let Err(err) = self.marks.update(world, frame, &cam, only, self.visibility) {
            log::error!("Picking failed: {err}");
            *status = "Could not select surface".into();
        }
        let sky = AmbientLight::new(&frame.context, 0.48, Srgba::new_opaque(222, 232, 246));
        let sun = DirectionalLight::new(
            &frame.context,
            2.35,
            Srgba::new_opaque(255, 244, 221),
            vec3(-0.6, -1., -0.4),
        );
        let fill = DirectionalLight::new(
            &frame.context,
            0.46,
            Srgba::new_opaque(188, 214, 245),
            vec3(0.55, -0.75, 0.45),
        );
        let screen = frame.screen();
        screen.clear(ClearState::color_and_depth(0.087, 0.119, 0.156, 1., 1.));
        if self.grid {
            screen.render(&cam, &world.grid, &[]);
        }
        for (i, model) in world.models.iter().enumerate() {
            if self.only().is_none_or(|only| only == i) {
                let visible = model
                    .iter()
                    .zip(&world.parts[i])
                    .filter(|(_, p)| {
                        self.visibility.shows(&p.role)
                            && (!self.textures || p.shader.is_none() || world.renderer.is_none())
                    })
                    .map(|(part, _)| part);
                screen.render(&cam, visible, &[&sky, &sun, &fill]);
                if self.textures
                    && let Some(renderer) = &world.renderer
                {
                    let seconds = Duration::from_secs_f64(frame.accumulated_time.max(0.) / 1000.)
                        .as_secs_f32();
                    let _ = screen.write(|| {
                        for (part, state) in model.iter().zip(&world.parts[i]) {
                            if self.visibility.shows(&state.role)
                                && let Some(batch) = &state.shader
                            {
                                renderer.draw(&cam, &part.geometry, batch, seconds);
                            }
                        }
                        Ok::<_, std::convert::Infallible>(())
                    });
                }
            }
        }
        drop(screen);
        self.photos.draw(frame, &cam, world.items[0].shift);
        self.marks.draw(world, frame, &cam, only, self.visibility);
        let overlay = Instant::now();
        self.panels(world, frame, gui, status);
        self.diagnostics.frame(start, scene, overlay, self.pending);
        if std::mem::take(&mut self.pending) {
            self.capture(world, frame);
        }
    }
    fn panels(
        &mut self,
        world: &World,
        frame: &mut FrameInput,
        gui: &mut GUI,
        status: &mut String,
    ) {
        if self.hud
            || self.draft.is_some()
            || self.logs.is_some()
            || self.browser.is_some()
            || self.photos.open
        {
            let mut result = None;
            if let Some(draft) = &mut self.draft {
                draft.buffer_early_text(&mut frame.events);
            }
            gui.update(
                &mut frame.events,
                frame.accumulated_time,
                frame.viewport,
                frame.device_pixel_ratio,
                |ui| {
                    if self.hud && !self.photos.open {
                        self.overlay(world, ui, status);
                    }
                    if self.photos.open {
                        self.photos.panel(
                            ui,
                            &frame.context,
                            world,
                            &mut self.player,
                            self.marks.last_hit(),
                        );
                    }
                    if let Some(draft) = &mut self.draft {
                        result = draft.editor(ui);
                    }
                    if self
                        .browser
                        .as_mut()
                        .is_some_and(|panel| panel.show(ui, &mut self.load))
                    {
                        self.browser = None;
                    }
                    if self.logs.as_mut().is_some_and(|logs| logs.show(ui)) {
                        self.logs = None;
                    }
                },
            );
            let _ = gui.render();
            if let Some(action) = result
                && let Some(draft) = self.draft.take()
            {
                match action {
                    crate::feedback::Action::Submit => {
                        self.saving = Some(draft.submit());
                        *status = "Saving feedback…".into();
                    }
                    crate::feedback::Action::Cancel => *status = "Feedback cancelled".into(),
                }
            }
        }
    }
    fn capture(&mut self, world: &World, frame: &FrameInput) {
        let mut meta = self.context.clone();
        meta["annotations"] = self.marks.report(world, &meta);
        meta["camera"] = self.camera_record(world);
        meta["hud"] = self.hud.into();
        meta["selected_index"] = serde_json::json!(self.selected);
        meta["isolated"] = self.isolated.into();
        meta["grid"] = self.grid.into();
        meta["display"] = self.display(world);
        meta["diagnostics"] = self.diagnostics.snapshot();
        let settings = &self.player.settings;
        meta["diagnostics"]["state"] = serde_json::json!({
            "models":world.items.len(),
            "triangles":world.items.iter().map(|i|i.count).sum::<usize>(),
            "device_pixel_ratio":frame.device_pixel_ratio,
            "walk_m_s":settings.walk,"run_m_s":settings.run,
            "fly_m_s":settings.fly,"fast_fly_m_s":settings.fly_fast,
            "mouse_sensitivity":settings.mouse_sensitivity
        });
        if let Some(photo) = self.photos.report() {
            meta["photo_reference"] = photo;
        }
        self.draft = Some(crate::feedback::Draft::new(
            frame,
            meta,
            self.photos.attachment(),
        ));
    }

    // Preserve depth precision for centimetre-thick paving from an aerial view.
    fn near_plane(&self, world: &World) -> f32 {
        (world.bounds.distance(vector(self.player.eye())) * 0.1).clamp(NEAR, 5.)
    }

    fn frame_interval(&self, world: &World) -> Duration {
        let active = self.route.is_some()
            || self.dragging
            || self.marks.busy()
            || self.draft.is_some()
            || self.logs.is_some()
            || self.browser.is_some()
            || self.photos.open
            || !self.keys.is_empty()
            || self.player.mode() == Mode::Landing;
        Duration::from_millis(if active {
            12
        } else if world.water_motion && self.textures && self.visibility.water {
            33
        } else {
            190
        })
    }

    fn camera_record(&self, world: &World) -> serde_json::Value {
        let (space, eye) = self.coordinates(world);
        let feet = self.player.feet;
        let floor = world.floor(feet.x, feet.z, self.only());
        let clearance = self.player.eye().y - floor;
        let height = self.player.settings.eye_height;
        serde_json::json!({
            "space": space,
            "mode": format!("{:?}", self.player.mode()),
            "eye_m": [eye.x, eye.y, eye.z],
            "feet_m": [eye.x, eye.y-height, eye.z],
            "eye_height_m": height,
            "height_above_floor_m": clearance,
            "floor_y_m": eye.y-clearance,
            "direction": self.player.direction().to_array(),
            "yaw_deg": self.player.yaw.to_degrees().rem_euclid(360.),
            "pitch_deg": self.player.pitch.to_degrees(),
            "roll_deg": 0,
            "projection": "perspective",
            "vertical_fov_deg": VERTICAL_FOV,
            "near_m": self.near_plane(world),
            "far_m": FAR
        })
    }

    fn coordinates(&self, world: &World) -> (&'static str, Vec3) {
        let mut eye = vector(self.player.eye());
        let space = if let [item] = world.items.as_slice() {
            eye -= item.shift;
            "GLB"
        } else {
            "Preview"
        };
        (space, eye)
    }

    fn pose(&self, world: &World) -> String {
        let (space, eye) = self.coordinates(world);
        format!(
            "{space} eye   X {:.2}   Y {:.2}   Z {:.2} m     Yaw {:.1}°   Pitch {:+.1}°",
            eye.x,
            eye.y,
            eye.z,
            self.player.yaw.to_degrees().rem_euclid(360.),
            self.player.pitch.to_degrees()
        )
    }

    fn window_controls(&self, painter: &egui::Painter, top: egui::Rect, status: &str) {
        use egui::{Align2, Color32, FontId, pos2};
        let mode = format!("{:?}", self.player.mode()).to_uppercase();
        let dim = Color32::from_rgb(183, 201, 215);
        let accent = Color32::from_rgb(104, 229, 193);
        let mut right = top.right() - 16.;
        if self.custom_frame {
            for icon in ["×", "□", "−"] {
                painter.text(
                    pos2(right, 35.),
                    Align2::CENTER_CENTER,
                    icon,
                    FontId::proportional(19.),
                    dim,
                );
                right -= 32.;
            }
        }
        let tag = if self.isolated {
            format!("SOLO   /   {mode}")
        } else {
            mode
        };
        painter.text(
            pos2(right, 35.),
            Align2::RIGHT_CENTER,
            tag,
            FontId::monospace(15.),
            accent,
        );
        painter.text(
            pos2(top.right() - 16., 62.),
            Align2::RIGHT_CENTER,
            status,
            FontId::proportional(13.),
            dim,
        );
    }

    #[allow(clippy::cast_possible_truncation)]
    fn handle_frame(&mut self, window: &Window, control: &mut ControlFlow) -> bool {
        let Some(pos) = self.cursor else { return false };
        if !self.custom_frame {
            return false;
        }
        let scale = window.scale_factor() as f32;
        let size = window.inner_size().to_logical::<f32>(window.scale_factor());
        let Motion { x, y } = pos / scale;
        let right = size.width - x;
        // winit 0.28 cannot initiate a compositor resize on Wayland. Keep
        // the top-left corner fixed and resize in whole logical pixels.
        let bottom = size.height - y;
        if (right < 8. || bottom < 8.) && !window.is_maximized() {
            self.resize_offset = Some(Motion::new(right, bottom));
            return true;
        }
        if self
            .picker
            .as_ref()
            .map_or(!self.hud || y > 108., |_| y > 58.)
        {
            return false;
        }
        match right {
            18.0..50.0 if (19.0..51.0).contains(&y) => *control = ControlFlow::Exit,
            50.0..82.0 if (19.0..51.0).contains(&y) => {
                window.set_maximized(!window.is_maximized());
            }
            82.0..114.0 if (19.0..51.0).contains(&y) => window.set_minimized(true),
            _ => {
                let _ = window.drag_window();
            }
        }
        true
    }

    #[allow(clippy::cast_possible_truncation)]
    fn resize_to_cursor(window: &Window, pos: Motion, offset: Motion) {
        let scale = window.scale_factor();
        let mut size = window.inner_size().to_logical::<f32>(scale);
        let corner = pos / scale as f32 + offset;
        if offset.x < 8. {
            size.width = corner.x.round().max(680.);
        }
        if offset.y < 8. {
            size.height = corner.y.round().max(360.);
        }
        window.set_inner_size(size);
    }

    fn controls(&self, world: &World) -> String {
        let on = |b: bool| if b { "on" } else { "off" };
        let layers = if world.has_shells() {
            format!(
                "3 Interiors {}   4 Exteriors {}   ",
                on(world.interiors_loaded()),
                on(self.visibility.exteriors)
            )
        } else {
            String::new()
        };
        format!(
            "1 Textures {}   2 Water {}   {}F2 Map   F3 Search   F4 Photos   Tab Next   I Solo   Home Frame   G Grid   R Reload   H HUD   L Logs",
            on(self.textures),
            on(self.visibility.water),
            layers
        )
    }

    fn overlay(&self, world: &World, ui: &egui::Ui, status: &str) {
        use egui::{Align2, Color32, FontId, Rect, pos2, vec2};
        let painter = ui.painter();
        let area = ui.max_rect();
        let accent = Color32::from_rgb(104, 229, 193);
        let dim = Color32::from_rgb(183, 201, 215);
        let bg = Color32::from_rgba_unmultiplied(10, 18, 28, 232);
        let selected = self
            .selected
            .or_else(|| (world.items.len() == 1).then_some(0));
        let (name, bounds, count) = selected.map_or_else(
            || {
                (
                    format!("{} models", world.items.len()),
                    world.bounds,
                    world.items.iter().map(|i| i.count).sum(),
                )
            },
            |i| {
                let item = &world.items[i];
                (item.label.clone(), item.bounds, item.count)
            },
        );
        let size = bounds.size();
        let top = Rect::from_min_max(pos2(18., 16.), pos2(area.right() - 18., 108.));
        painter.rect_filled(top, 8., bg);
        painter.text(
            pos2(35., 34.),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(19.),
            Color32::WHITE,
        );
        painter.text(
            pos2(35., 62.),
            Align2::LEFT_CENTER,
            format!(
                "{:.2} × {:.2} × {:.2} m    /    {count} triangles",
                size.x, size.y, size.z
            ),
            FontId::monospace(13.),
            dim,
        );
        painter.text(
            pos2(35., 87.),
            Align2::LEFT_CENTER,
            self.pose(world),
            FontId::monospace(13.),
            accent,
        );
        self.window_controls(painter, top, status);
        let bottom = area.bottom() - 16.;
        let summary = self.marks.summary();
        let hint = if summary.is_empty() {
            "Click select   Shift+click add   Shift+drag paint".to_owned()
        } else {
            format!("{summary}   ·   Backspace undo   Esc clear")
        };
        painter.rect_filled(
            Rect::from_min_max(
                pos2(18., bottom - 87.),
                pos2(area.right() - 18., bottom - 60.),
            ),
            6.,
            bg,
        );
        painter.text(
            pos2(35., bottom - 73.),
            Align2::LEFT_CENTER,
            hint,
            FontId::proportional(14.),
            accent,
        );
        painter.rect_filled(
            Rect::from_min_max(pos2(18., bottom - 58.), pos2(area.right() - 18., bottom)),
            8.,
            bg,
        );
        let hint = "W/S level · Hold left to aim    A/D strafe    Shift faster    F twice land / fly    E/Space rise    Q/C descend    Esc cancel    P Feedback";
        painter.text(
            pos2(35., bottom - 40.),
            Align2::LEFT_CENTER,
            hint,
            FontId::proportional(14.),
            Color32::WHITE,
        );
        painter.text(
            pos2(35., bottom - 18.),
            Align2::LEFT_CENTER,
            self.controls(world),
            FontId::proportional(13.),
            dim,
        );
        {
            let c = area.center();
            for d in [vec2(5., 0.), vec2(0., 5.)] {
                painter.line_segment([c - d, c + d], (1.5, Color32::WHITE));
            }
        }
    }
}

#[allow(clippy::cast_possible_truncation)]
fn picker_event(
    view: &mut View,
    world: &World,
    window: &Window,
    key_event: &WindowEvent,
    control: &mut ControlFlow,
) {
    if let Some(picker) = &view.picker {
        match key_event {
            WindowEvent::CloseRequested => *control = ControlFlow::Exit,
            WindowEvent::KeyboardInput { input, .. }
                if input.state == State::Pressed
                    && input.virtual_keycode == Some(Key::Escape)
                    && !picker.loading =>
            {
                if world.items.is_empty() {
                    *control = ControlFlow::Exit;
                } else {
                    view.picker = None;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let pos = Motion::new(position.x as f32, position.y as f32);
                if let Some(offset) = view.resize_offset {
                    View::resize_to_cursor(window, pos, offset);
                }
                view.cursor = Some(pos);
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: State::Pressed,
                ..
            } => {
                view.handle_frame(window, control);
            }
            WindowEvent::MouseInput {
                state: State::Released,
                ..
            }
            | WindowEvent::Focused(false) => view.resize_offset = None,
            _ => {}
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "winit supplies mouse distances as f64 while the movement controller uses f32"
)]
fn event(
    view: &mut View,
    world: &World,
    window: &Window,
    key_event: &WindowEvent,
    now: Duration,
    control: &mut ControlFlow,
    reload: &mpsc::Sender<watch::Request>,
) {
    if view.panel_event(key_event, control) {
        return;
    }
    if view.picker.is_some() {
        picker_event(view, world, window, key_event, control);
        return;
    }
    match key_event {
        WindowEvent::CloseRequested => *control = ControlFlow::Exit,
        WindowEvent::CursorLeft { .. } => {
            view.marks.finish();
            view.press_at = None;
            view.cursor = None;
            view.dragging = false;
        }
        WindowEvent::Focused(false) => {
            view.marks.finish();
            view.press_at = None;
            view.cursor = None;
            view.delta = Motion::ZERO;
            view.keys.clear();
            view.dragging = false;
            view.resize_offset = None;
        }
        WindowEvent::KeyboardInput { input, .. } => {
            if let Some(key) = input.virtual_keycode {
                if input.state == State::Released {
                    view.keys.remove(&key);
                } else if view.keys.insert(key) {
                    if view.manual_input() {
                        view.cancel_route("manual input");
                    }
                    match key {
                        Key::C
                            if view.keys.contains(&Key::LControl)
                                || view.keys.contains(&Key::RControl) =>
                        {
                            *control = ControlFlow::Exit;
                        }
                        Key::Back => view.marks.undo(),
                        Key::Escape => {
                            view.marks.clear();
                            view.press_at = None;
                            view.cancel_route("Escape");
                            view.dragging = false;
                            view.resize_offset = None;
                            view.delta = Motion::ZERO;
                        }
                        Key::P | Key::L | Key::F2 | Key::F3 | Key::F4 => {
                            view.open_panel(key, world);
                        }
                        Key::Key3 | Key::Numpad3 => {
                            let _ = reload.send(watch::Request::Interiors);
                        }
                        Key::R => {
                            let _ = reload.send(watch::Request::Reload);
                        }
                        _ => view.press(key, world, now),
                    }
                }
            }
        }
        WindowEvent::MouseInput {
            state,
            button: MouseButton::Left,
            ..
        } => {
            view.left_button(*state, window, control);
        }
        WindowEvent::CursorMoved { position, .. } => {
            let pos = Motion::new(position.x as f32, position.y as f32);
            if let Some(offset) = view.resize_offset {
                View::resize_to_cursor(window, pos, offset);
            }
            view.cursor_moved(pos);
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let ticks = match delta {
                MouseScrollDelta::LineDelta(_, y) => *y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.,
            };
            view.scroll += ticks * 0.35;
        }
        _ => {}
    }
}

fn resize(
    view: &mut View,
    window: &Window,
    gl: &WindowedContext,
    frames: &mut FrameInputGenerator,
    input: &WindowEvent,
) {
    let size = match input {
        WindowEvent::Resized(size) => Some(*size),
        // A client-driven Wayland resize updates inner_size without emitting Resized.
        WindowEvent::CursorMoved { .. } if view.resize_offset.is_some() => {
            let physical = window.inner_size();
            frames.handle_winit_window_event(&WindowEvent::Resized(physical));
            Some(physical)
        }
        WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
            view.resize_offset = None;
            view.marks.finish();
            view.press_at = None;
            view.cursor = None;
            view.delta = Motion::ZERO;
            Some(**new_inner_size)
        }
        _ => None,
    };
    if let Some(size) = size.filter(|s| s.width > 0 && s.height > 0) {
        gl.resize(size);
        window.request_redraw();
    }
}

fn graphics(window: &Window) -> anyhow::Result<WindowedContext> {
    let result =
        WindowedContext::from_winit_window(window, SurfaceSettings::default()).or_else(|_| {
            WindowedContext::from_winit_window(
                window,
                SurfaceSettings {
                    multisamples: 0,
                    ..Default::default()
                },
            )
        });
    #[cfg(target_os = "linux")]
    if let Err(error) = &result {
        software::retry_on_oom(error)?;
    }
    Ok(result?)
}

pub fn run(
    items: Vec<Item>,
    files: Vec<Source>,
    args: crate::Args,
    context: serde_json::Value,
    commands: mpsc::Receiver<Request>,
) -> anyhow::Result<()> {
    let picker = args
        .pick_parcel()
        .then(|| map::Picker::new(std::path::Path::new(".")))
        .transpose()?;
    let events = EventLoop::new();
    // winit 0.28's Wayland title bar commits the old buffer at the new scale.
    // Use the HUD as the drag handle on Wayland to avoid that protocol error.
    #[cfg(target_os = "linux")]
    let native_frame =
        !winit::platform::wayland::EventLoopWindowTargetExtWayland::is_wayland(&*events);
    #[cfg(not(target_os = "linux"))]
    let native_frame = true;
    let window = WindowBuilder::new()
        .with_decorations(native_frame)
        .with_title(
            files
                .first()
                .and_then(|f| f.layout.display_name.as_deref())
                .unwrap_or("MFT  /  Asset preview"),
        )
        .with_min_inner_size(winit::dpi::LogicalSize::new(680, 360))
        .with_inner_size(winit::dpi::LogicalSize::new(1152, 720))
        .build(&events)?;
    let gl = graphics(&window)?;
    let mut frames = FrameInputGenerator::from_winit_window(&window);
    let mut gui = GUI::new(&gl);
    let mut world = World::new(&gl, items)?;
    let mut view = View::new(!native_frame, context);
    view.picker = picker;
    if view.picker.is_none() {
        view.frame(&world, None);
    }
    let (reload, updates) = watch::start(files, args);
    let start = Instant::now();

    let mut status = String::from("Watching files");
    events.run(move |ev, _, control| {
        *control = ControlFlow::WaitUntil(Instant::now() + view.frame_interval(&world));
        if matches!(ev, Event::LoopDestroyed) {
            crate::shutdown();
            view.finish_save(&mut status);
            view.diagnostics.finish();
            return;
        }
        if crate::stopping() {
            *control = ControlFlow::Exit;
            return;
        }
        match ev {
            Event::MainEventsCleared => window.request_redraw(),
            Event::RedrawRequested(_) => {
                if view.accepts_update()
                    && let Ok(update) = updates.try_recv()
                {
                    view.update_world(update, &gl, &mut world, &mut status);
                }
                if let Ok((cmd, reply)) = commands.try_recv()
                    && !reply.is_closed()
                {
                    let result = view.agent_request(&world, cmd);
                    if let Err(err) = &result {
                        log::warn!("Rejected preview command: {err}");
                    }
                    let _ = reply.send(result);
                }
                let mut frame = frames.generate(&gl);
                if frame.viewport.width > 0 && frame.viewport.height > 0 {
                    view.draw(&mut world, &mut frame, &mut gui, &mut status);
                    if let Some(load) = view.load.take() {
                        status = format!("Loading {}…", load.node);
                        let _ = reload.send(watch::Request::Select(load));
                    }
                    if let Err(err) = gl.swap_buffers() {
                        log::error!("Display error: {err}");
                        *control = ControlFlow::Exit;
                    }
                }
            }
            Event::WindowEvent {
                event: ref input, ..
            } => {
                frames.handle_winit_window_event(input);
                event(
                    &mut view,
                    &world,
                    &window,
                    input,
                    start.elapsed(),
                    control,
                    &reload,
                );
                resize(&mut view, &window, &gl, &mut frames, input);
            }
            _ => {}
        }
    })
}

#[cfg(test)]
mod flight_tests {
    use super::{FlightDirection, HashSet, Key, Mode, Motion, Point, View, flight_axis};

    fn fly(view: &mut View) -> Point {
        let start = view.player.feet;
        let (input, flight) = view.movement_input();
        view.player
            .step_with_flight_direction(input, 0.1, flight, |_, _| 0.);
        view.player.feet - start
    }

    #[test]
    fn holding_and_releasing_changes_travel_without_resetting_the_view() {
        for (key, sign) in [(Key::W, 1.), (Key::S, -1.)] {
            let mut view = View::new(false, serde_json::Value::Null);
            view.player.set_flying(true);
            view.player.feet = Point::Y * 100.;
            view.player.yaw = 0.7;
            view.player.pitch = -1.2;
            view.keys.insert(key);

            let aim = view.player.direction();
            let heading = (aim * Point::new(1., 0., 1.)).normalize();
            let level = fly(&mut view);
            assert!(level.distance(heading * sign * 3.6) < 0.001);

            view.press_at = Some(Motion::ZERO);
            assert!(fly(&mut view).normalize().distance(aim * sign) < 0.001);
            view.release_left();
            assert!(!view.marks.busy());
            let released = fly(&mut view);
            assert!(released.y.abs() < 0.001);
            assert!(released.normalize().distance(heading * sign) < 0.001);
            assert_eq!(view.player.direction(), aim);
        }
    }

    #[test]
    fn drag_uses_updated_aim_and_level_flight_allows_explicit_climb() {
        let mut view = View::new(false, serde_json::Value::Null);
        view.player.set_flying(true);
        view.player.feet = Point::Y * 30.;
        view.keys.insert(Key::W);
        view.press_at = Some(Motion::ZERO);
        view.cursor_moved(Motion::new(100., -200.));
        let motion = fly(&mut view);
        assert!(motion.y > 0.);
        assert!(motion.normalize().distance(view.player.direction()) < 0.001);
        view.release_left();
        assert!(fly(&mut view).y.abs() < 0.001);
        view.keys.insert(Key::E);
        assert!(fly(&mut view).y > 0.);
    }

    #[test]
    fn ordinary_click_still_selects() {
        let mut view = View::new(false, serde_json::Value::Null);
        view.player.set_flying(true);
        view.press_at = Some(Motion::ZERO);
        assert_eq!(view.movement_input().1, FlightDirection::Level);
        view.release_left();
        assert!(view.marks.busy());
    }

    #[test]
    fn flight_aliases_do_not_stack_and_opposites_cancel() {
        let axis = |keys: &[Key]| flight_axis(&keys.iter().copied().collect(), Mode::Flying);
        assert_eq!(axis(&[]), None);
        for key in [Key::E, Key::Space] {
            assert_eq!(axis(&[key]), Some(1));
            for opposite in [Key::Q, Key::C] {
                assert_eq!(axis(&[opposite]), Some(-1));
                assert_eq!(axis(&[key, opposite]), Some(0));
            }
        }
        assert_eq!(axis(&[Key::E, Key::Space]), Some(1));
        assert_eq!(axis(&[Key::Q, Key::C]), Some(-1));
    }

    #[test]
    fn q_and_e_leave_walking_and_landing_alone() {
        for mode in [Mode::Walking, Mode::Landing] {
            for key in [Key::Q, Key::E] {
                assert_eq!(flight_axis(&HashSet::from([key]), mode), None);
            }
        }
    }
}

#[cfg(test)]
mod visibility_tests {
    use super::{Surface, Visibility};
    use clap::Parser;

    #[test]
    fn shell_and_water_filters_are_independent() {
        let ordinary = Surface::default();
        let shell = Surface {
            exterior: true,
            ..Surface::default()
        };
        let pool = Surface {
            water: true,
            ..Surface::default()
        };
        for exteriors in [false, true] {
            for water in [false, true] {
                let visibility = Visibility { water, exteriors };
                assert!(visibility.shows(&ordinary));
                assert_eq!(visibility.shows(&shell), exteriors);
                assert_eq!(visibility.shows(&pool), water);
            }
        }
    }

    #[test]
    #[ignore = "requires just export"]
    fn exported_building_layers() -> anyhow::Result<()> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/game");
        let hidden = Visibility {
            water: true,
            exteriors: false,
        };
        for (path, buildings) in [
            ("Q073-0248/library.glb", 1),
            ("Q073-0606/scene.json", 1),
            ("intersection.json", 2),
        ] {
            let args =
                crate::Args::parse_from([std::path::PathBuf::from("preview"), dir.join(path)]);
            let mut files = crate::sources(&args, None)?;
            for loaded in [false, true] {
                if loaded {
                    crate::interiors::enable(&mut files, &args, None)?;
                }
                let items = crate::models::load(&files, None)?;
                let roles = &items[0].surfaces;
                let names = |visible: bool| {
                    roles
                        .iter()
                        .filter(|r| hidden.shows(r) == visible)
                        .map(|r| r.name.as_str())
                        .collect::<std::collections::HashSet<_>>()
                };
                let visible = names(true);
                assert_eq!(names(false).len(), buildings, "{path}");
                assert_eq!(
                    visible.iter().filter(|n| n.ends_with("-interior")).count(),
                    if loaded { buildings } else { 0 }
                );
                if path.ends_with("library.glb") {
                    assert_eq!(visible.is_empty(), !loaded);
                } else {
                    assert!(visible.contains("terrain"));
                }
            }
        }
        Ok(())
    }
}
