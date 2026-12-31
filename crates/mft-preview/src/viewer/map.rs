//! Offline, north-up parcel picker. All map coordinates are metres, positive south.
mod data;

use super::Selection;
use anyhow::Result;
use data::{Place, Street, normalize};
use std::path::Path;
use three_d::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Shape, StrokeKind, Ui, Vec2, pos2,
    vec2,
};

const INK: Color32 = Color32::from_rgb(22, 33, 44);
const MINT: Color32 = Color32::from_rgb(104, 229, 193);
const MODEL: Color32 = Color32::from_rgb(185, 70, 22);
const SITE: Color32 = Color32::from_rgb(117, 70, 152);

// Even-odd containment handles holes and disjoint polygon parts.
fn contains_site(rings: &[Vec<Pos2>], point: Pos2) -> bool {
    rings
        .iter()
        .flat_map(|ring| ring.windows(2))
        .fold(false, |inside, edge| {
            let (a, b) = (edge[0], edge[1]);
            inside
                ^ ((a.y > point.y) != (b.y > point.y)
                    && point.x < a.x + (point.y - a.y) * (b.x - a.x) / (b.y - a.y))
        })
}

const COUNTY: Color32 = Color32::from_rgb(12, 106, 76);
const ACTIVE: Color32 = Color32::from_rgb(23, 80, 198);

#[derive(Default)]
struct Camera {
    center: Pos2,
    scale: f32,
}

impl Camera {
    fn fit(&mut self, bounds: Rect, size: Vec2) {
        if bounds.is_positive() {
            self.center = bounds.center();
            let ratio = (size - Vec2::splat(56.)) / bounds.size();
            self.scale = ratio.min_elem().clamp(0.006, 5.);
        }
    }

    fn zoom(&mut self, anchor: Vec2, factor: f32) {
        let scale = (self.scale * factor).clamp(0.006, 18.);
        self.center += anchor * (1. / self.scale - 1. / scale);
        self.scale = scale;
    }

    fn screen(&self, point: Pos2, area: Rect) -> Pos2 {
        area.center() + (point - self.center) * self.scale
    }
}

pub(super) struct Picker {
    places: Vec<Place>,
    layers: [Vec<Place>; 3],
    active_layer: usize,
    streets: Vec<Street>,
    query: String,
    matches: Vec<usize>,
    selected: Option<usize>,
    camera: Camera,
    fit: Option<Rect>,
    scroll: Option<usize>,
    pub loading: bool,
    pub error: Option<String>,
}

impl Picker {
    pub fn new(root: &Path) -> Result<Self> {
        let places = data::places(&root.join("parcels"))?;
        let streets = data::streets(&root.join("tools/exteriors/rust/data/map"))?;
        let mut picker = Self {
            places,
            layers: [
                vec![],
                data::regions(root, "buildings")?,
                data::regions(root, "landcover")?,
            ],
            active_layer: 0,
            streets,
            query: String::new(),
            matches: vec![],
            selected: None,
            camera: Camera::default(),
            fit: None,
            scroll: None,
            loading: false,
            error: None,
        };
        picker.downtown();
        Ok(picker)
    }

    fn downtown(&mut self) {
        self.query.clear();
        self.filter();
        // The local map origin is at Mulberry and Second. Most models cluster
        // around the blocks west of the river.
        self.fit = Some(Rect::from_center_size(
            pos2(-220., -180.),
            vec2(2850., 2200.),
        ));
    }

    fn filter(&mut self) {
        let terms: Vec<_> = self.query.split_whitespace().map(normalize).collect();
        self.matches = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                if self.active_layer != 0 && self.query.contains("-x") {
                    p.id == self.query.trim()
                } else {
                    terms.iter().all(|term| p.search.contains(term))
                }
            })
            .map(|(i, _)| i)
            .collect();
        self.selected = match self.matches.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        self.fit = Some(
            self.matches
                .iter()
                .fold(Rect::NOTHING, |b, &i| b.union(self.places[i].bounds)),
        );
        self.scroll = Some(0);
        self.error = None;
    }

    fn select(&mut self, index: usize) {
        self.selected = Some(index);
        self.fit = Some(self.places[index].bounds.expand(32.));
        self.error = None;
    }

    fn switch_layer(&mut self, layer: usize) {
        std::mem::swap(&mut self.places, &mut self.layers[self.active_layer]);
        std::mem::swap(&mut self.places, &mut self.layers[layer]);
        self.active_layer = layer;
        self.query.clear();
        self.filter();
        self.fit = None;
    }

    fn search(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (i, label) in ["Parcels", "Buildings", "Land cover"].iter().enumerate() {
                if ui
                    .selectable_label(self.active_layer == i, *label)
                    .clicked()
                    && self.active_layer != i
                {
                    self.switch_layer(i);
                }
            }
        });
        let input = ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .font(FontId::proportional(15.))
                .margin(9)
                .hint_text(if self.active_layer == 0 {
                    "Name, address or parcel ID"
                } else {
                    "Search by tile ID"
                })
                .desired_width(f32::INFINITY),
        );
        if self.camera.scale == 0. {
            input.request_focus();
        }
        if input.changed() {
            self.filter();
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) -> bool {
        self.search(ui);
        ui.add_space(4.);
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} of {} {}",
                self.matches.len(),
                self.places.len(),
                if self.active_layer == 0 {
                    "parcels"
                } else {
                    "tiles"
                }
            ));
            if ui.button("Show all").clicked() {
                self.query.clear();
                self.filter();
            }
        });
        ui.separator();
        let mut open = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let height = (ui.available_height() - 98.).max(42.);
        if self.matches.is_empty() {
            ui.label("No matches. Try another address or ID.");
            return false;
        }
        let row = 40.;
        let mut scroll = egui::ScrollArea::vertical()
            .max_height(height)
            .auto_shrink([false, false]);
        if let Some(i) = self.scroll.take() {
            let offset = f32::from(u16::try_from(i).unwrap_or(u16::MAX))
                * (row + ui.spacing().item_spacing.y);
            scroll = scroll.vertical_scroll_offset(offset);
        }
        scroll.show_rows(ui, row, self.matches.len(), |ui, range| {
            for i in range {
                let index = self.matches[i];
                let p = &self.places[index];
                let (r, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::click());
                let painter = ui.painter_at(r);
                let active = self.selected == Some(index);
                if active || response.hovered() {
                    painter.rect_filled(
                        r,
                        4.,
                        if active {
                            Color32::from_rgb(33, 74, 74)
                        } else {
                            Color32::from_white_alpha(22)
                        },
                    );
                }
                painter.text(
                    r.min + vec2(7., 4.),
                    Align2::LEFT_TOP,
                    &p.title,
                    FontId::proportional(14.),
                    Color32::WHITE,
                );
                painter.text(
                    r.min + vec2(7., 22.),
                    Align2::LEFT_TOP,
                    p.short(),
                    FontId::monospace(12.),
                    if active { MINT } else { Color32::LIGHT_GRAY },
                );
                if response.clicked() {
                    self.select(index);
                }
                open |= response.double_clicked();
            }
        });
        ui.separator();
        if let Some(index) = self.selected {
            let p = &self.places[index];
            ui.add(egui::Label::new(RichText::new(&p.title).strong()).truncate());
            ui.add(egui::Label::new(format!("{}  ·  {}", p.short(), p.address)).truncate());
            let button =
                egui::Button::new(RichText::new("Open preview    [Enter]").strong().color(INK))
                    .fill(MINT);
            open |= ui.add_sized([ui.available_width(), 34.], button).clicked();
        } else {
            ui.label("Select a parcel on the map or in the list.");
            ui.label("F2 returns to the map from a preview.");
        }
        open
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (label, factor) in [(" − ", 0.5), (" + ", 2.)] {
                if ui.button(label).clicked() {
                    self.camera.zoom(Vec2::ZERO, factor);
                }
            }
            if ui.button(" Downtown ").clicked() {
                self.downtown();
            }
            for (color, label) in [
                (MODEL, "Model extent"),
                (COUNTY, "County boundary"),
                (SITE, "Authored site"),
            ] {
                let (r, _) = ui.allocate_exact_size(vec2(9., 16.), Sense::hover());
                ui.painter().circle_filled(r.center(), 4., color);
                ui.colored_label(color, label);
            }
        });
    }

    fn draw_streets(&self, painter: &egui::Painter, area: Rect) {
        let scale = self.camera.scale;
        let screen = |p| self.camera.screen(p, area);
        let region = Rect::from_center_size(self.camera.center, area.size() / scale);
        for road in &self.streets {
            if !road.bounds.intersects(region)
                || (scale < 0.09 && road.width < 8.)
                || (scale < 0.32 && road.width < 6.)
            {
                continue;
            }
            painter.add(Shape::line(
                road.points.iter().copied().map(screen).collect(),
                (
                    (road.width * scale).max(1.),
                    Color32::from_rgb(255, 255, 252),
                ),
            ));
        }
    }

    fn navigate(&mut self, ui: &mut Ui) -> (Rect, egui::Response) {
        self.toolbar(ui);
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        if let Some(bounds) = self.fit.take() {
            self.camera.fit(bounds, area.size());
        }
        if response.dragged() {
            self.camera.center -= response.drag_delta() / self.camera.scale;
        }
        let mouse = response.hover_pos();
        if let Some(pointer) = mouse {
            let factor = ui.input(|i| (i.smooth_scroll_delta.y * 0.01).exp() * i.zoom_delta());
            self.camera.zoom(pointer - area.center(), factor);
        }
        (area, response)
    }

    fn canvas(&mut self, ui: &mut Ui) -> bool {
        let (area, response) = self.navigate(ui);
        let mouse = response.hover_pos();
        let painter = ui.painter_at(area);
        let scale = self.camera.scale;
        let screen = |p| self.camera.screen(p, area);
        self.draw_streets(&painter, area);
        let mut closest = None;
        let mut distance = f32::INFINITY;
        // Paint county boundaries and the selected parcel above overlapping extents.
        for i in self
            .matches
            .iter()
            .rev()
            .copied()
            .filter(|i| Some(*i) != self.selected)
            .chain(self.selected)
        {
            let p = &self.places[i];
            let r = Rect::from_min_max(screen(p.bounds.min), screen(p.bounds.max));
            if !area.intersects(r.expand(6.)) {
                continue;
            }
            let selected = self.selected == Some(i);
            let color = if selected {
                ACTIVE
            } else if p.authored {
                SITE
            } else if p.rings.is_empty() {
                MODEL
            } else {
                COUNTY
            };
            if (scale < 0.6 && self.active_layer == 0) || r.size().max_elem() < 8. {
                let radius = if p.rings.is_empty() {
                    if scale < 0.1 { 2. } else { 3. }
                } else {
                    5.
                };
                painter.circle_filled(r.center(), radius + 0.8, Color32::WHITE);
                painter.circle_filled(r.center(), radius, color);
                if selected {
                    painter.circle_stroke(r.center(), 8., (2., ACTIVE));
                }
            } else if p.rings.is_empty() {
                painter.rect_filled(r, 0., color.gamma_multiply(0.16));
                painter.rect_stroke(
                    r,
                    0.,
                    (if selected { 3. } else { 1.5 }, color),
                    StrokeKind::Inside,
                );
            } else {
                for ring in &p.rings {
                    painter.add(Shape::closed_line(
                        ring.iter().copied().map(screen).collect(),
                        (2.5, color),
                    ));
                }
            }
            if let Some(pos) = mouse {
                let d = pos.distance(r.center());
                let hit = if p.authored
                    && (scale >= 0.6 || self.active_layer != 0)
                    && r.size().max_elem() >= 8.
                {
                    r.contains(pos)
                        && contains_site(
                            &p.rings,
                            self.camera.center + (pos - area.center()) / scale,
                        )
                } else {
                    d < 9. || (scale >= 0.6 && r.contains(pos))
                };
                if d <= distance && hit {
                    distance = d;
                    closest = Some(i);
                }
            }
        }
        if let Some(i) = closest {
            let p = &self.places[i];
            response
                .clone()
                .on_hover_text(format!("{}  ·  {}", p.title, p.short()));
            if response.clicked() {
                let open = self.selected == Some(i);
                self.select(i);
                self.scroll = self.matches.iter().position(|&n| n == i);
                return open;
            }
        }
        false
    }

    pub fn draw(
        &mut self,
        frame: &mut three_d::FrameInput,
        gui: &mut three_d::GUI,
        custom: bool,
        load: &mut Option<Selection>,
    ) {
        frame.screen().clear(three_d::ClearState::color_and_depth(
            0.087, 0.119, 0.156, 1., 1.,
        ));
        gui.update(
            &mut frame.events,
            frame.accumulated_time,
            frame.viewport,
            frame.device_pixel_ratio,
            |ui| self.show(ui, custom, load),
        );
        let _ = gui.render();
    }

    fn show(&mut self, ui: &mut Ui, custom: bool, load: &mut Option<Selection>) {
        let area = ui.max_rect();
        let painter = ui.painter();
        painter.rect_filled(area, 0., INK);
        painter.text(
            pos2(20., 29.),
            Align2::LEFT_CENTER,
            "Parcel map",
            FontId::proportional(23.),
            Color32::WHITE,
        );
        painter.text(
            pos2(166., 30.),
            Align2::LEFT_CENTER,
            "MACON  /  GEORGIA",
            FontId::monospace(13.),
            MINT,
        );
        if area.width() > 810. {
            painter.text(
                pos2(area.right() - if custom { 130. } else { 20. }, 30.),
                Align2::RIGHT_CENTER,
                "Drag to pan    /    Scroll to zoom    /    Enter to open",
                FontId::proportional(14.),
                Color32::LIGHT_GRAY,
            );
        }
        if custom {
            for (x, icon) in [(34., "×"), (66., "□"), (98., "−")] {
                painter.text(
                    pos2(area.right() - x, 35.),
                    Align2::CENTER_CENTER,
                    icon,
                    FontId::proportional(19.),
                    Color32::LIGHT_GRAY,
                );
            }
        }
        ui.add_space(58.);
        if self.loading {
            ui.label(RichText::new("   Preparing parcel and loading scene…").color(MINT));
        }
        if let Some(error) = &self.error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        ui.add_enabled_ui(!self.loading, |ui| {
            let sidebar = egui::Panel::left("places")
                .exact_size(280.)
                .resizable(false)
                .frame(egui::Frame::new().fill(INK).inner_margin(12))
                .show_inside(ui, |ui| self.sidebar(ui));
            let map = egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(223, 230, 225))
                        .inner_margin(8),
                )
                .show_inside(ui, |ui| {
                    ui.set_style(egui::Style {
                        visuals: egui::Visuals::light(),
                        ..ui.style().as_ref().clone()
                    });
                    ui.visuals_mut().override_text_color = Some(INK);
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::WHITE;
                    egui::Panel::bottom("credits")
                        .resizable(false)
                        .frame(egui::Frame::NONE)
                        .show_inside(ui, |ui| {
                            ui.label(
                                "Macon-Bibb County GIS  ·  © OpenStreetMap contributors (ODbL)",
                            );
                        });
                    self.canvas(ui)
                });
            if (sidebar.inner || map.inner)
                && !self.loading
                && let Some(i) = self.selected
            {
                self.loading = true;
                self.error = None;
                *load = Some(Selection::checkout_scene(&self.places[i].id));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton};

    fn checkout() -> Result<Picker> {
        Picker::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    #[test]
    fn authored_hit_test_excludes_corners_and_holes() {
        let rings = vec![
            vec![pos2(0., 0.), pos2(10., 0.), pos2(0., 10.), pos2(0., 0.)],
            vec![pos2(1., 1.), pos2(3., 1.), pos2(1., 3.), pos2(1., 1.)],
        ];
        assert!(contains_site(&rings, pos2(4., 4.)));
        assert!(!contains_site(&rings, pos2(9., 9.)));
        assert!(!contains_site(&rings, pos2(1.5, 1.5)));
    }

    #[test]
    fn checkout_map_finds_aliases_addresses_and_boundaries() -> Result<()> {
        let mut map = checkout()?;
        assert!(!map.streets.is_empty());
        assert_eq!(map.places.len(), map.matches.len());
        for (query, id, county) in [
            ("q0730257", "Q073-0248", true),
            ("Wesleyan slide", "Q073-0648", true),
            ("1001 college", "Q073-0485", true),
            ("Third Street Fountain", "site-third-street-fountain", false),
        ] {
            map.query = query.into();
            map.filter();
            let place = &map.places[map.selected.expect("unique match")];
            assert_eq!(place.short(), id);
            assert_eq!(!place.rings.is_empty(), county, "{id}");
        }
        map.query = "unknown address not on the map".into();
        map.filter();
        assert!(map.matches.is_empty() && map.selected.is_none());
        Ok(())
    }

    #[test]
    fn regional_picker_preserves_signed_coordinates_and_returns_to_parcels() -> Result<()> {
        let mut picker = checkout()?;
        let count = picker.places.len();
        picker.switch_layer(1);
        picker.query = "buildings-x-1-z0".into();
        picker.filter();
        assert_eq!(
            picker.places[picker.selected.expect("one tile")].id,
            "buildings-x-1-z0"
        );
        picker.switch_layer(2);
        assert_eq!(picker.places.len(), 484);
        picker.switch_layer(0);
        assert_eq!(picker.places.len(), count);
        Ok(())
    }

    #[test]
    fn a_pending_surface_pick_cannot_block_loading_from_the_map() -> Result<()> {
        use super::super::{Motion, View};
        let mut view = View::new(false, serde_json::Value::Null);
        view.marks.begin(Motion::ZERO, true, false);
        view.marks.finish();
        assert!(!view.accepts_update());
        view.picker = Some(checkout()?);
        assert!(!view.accepts_update());
        view.picker.as_mut().unwrap().loading = true;
        assert!(view.accepts_update());
        Ok(())
    }

    #[test]
    fn zoom_keeps_the_location_under_the_cursor() {
        let size = vec2(700., 500.);
        let area = Rect::from_min_size(pos2(200., 100.), size);
        let target = pos2(120., -45.);
        let mut camera = Camera::default();
        camera.fit(Rect::from_center_size(Pos2::ZERO, vec2(700., 300.)), size);
        let anchor = camera.screen(target, area);
        camera.zoom(anchor - area.center(), 2.);
        assert!(camera.screen(target, area).distance(anchor) < 0.001);
    }

    fn render(
        ctx: &egui::Context,
        picker: &mut Picker,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Option<Selection>) {
        let mut load = None;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1152., 720.))),
            events,
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| picker.show(ui, true, &mut load));
        (output, load)
    }

    fn enter() -> Event {
        Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn search_and_enter_load_only_the_matching_scene_once() -> Result<()> {
        let mut picker = checkout()?;
        let ctx = egui::Context::default();
        render(&ctx, &mut picker, vec![]);
        render(&ctx, &mut picker, vec![Event::Text("Q073-0485".into())]);
        let (_, load) = render(&ctx, &mut picker, vec![enter()]);
        let request = load.expect("Enter selects the search result");
        assert_eq!(request.parcel, "us/ga/bibb/Q073-0485");
        assert_eq!(request.node, "scene");
        assert!(render(&ctx, &mut picker, vec![enter()]).1.is_none());
        Ok(())
    }

    #[test]
    fn clicking_a_rendered_marker_selects_a_parcel_before_opening() -> Result<()> {
        let mut picker = checkout()?;
        let ctx = egui::Context::default();
        let (frame, _) = render(&ctx, &mut picker, vec![]);
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Circle(c) if c.fill == COUNTY && c.radius > 4. => Some(c.center),
                _ => None,
            })
            .expect("county marker");
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        render(
            &ctx,
            &mut picker,
            vec![Event::PointerMoved(pos), button(true)],
        );
        let (_, load) = render(&ctx, &mut picker, vec![button(false)]);
        assert!(load.is_none());
        let place = &picker.places[picker.selected.expect("click selects marker")];
        assert!(place.rings.iter().any(|r| r.len() >= 3));
        let id = place.id.clone();
        let (_, load) = render(&ctx, &mut picker, vec![enter()]);
        assert_eq!(load.unwrap().parcel, id);
        Ok(())
    }
}
