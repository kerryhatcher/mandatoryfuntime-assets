//! Only submitted reports are visible to the read-only MCP service.
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use three_d::{FrameInput, egui};

use crate::store;

pub enum Action {
    Cancel,
    Submit,
}
pub type Pending = std::thread::JoinHandle<(Draft, Result<String>)>;

pub struct Draft {
    stack: std::backtrace::Backtrace,
    pixels: Vec<[u8; 4]>,
    metadata: Value,
    reference: Option<std::sync::Arc<image::RgbImage>>,
    message: String,
    focus: bool,
    error: String,
}

impl Draft {
    pub fn new(
        frame: &FrameInput,
        mut metadata: Value,
        reference: Option<std::sync::Arc<image::RgbImage>>,
    ) -> Self {
        let pixels = frame.screen().read_color::<[u8; 4]>();
        metadata["resolution"] = json!([frame.viewport.width, frame.viewport.height]);
        metadata["captured_unix_ms"] = json!(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        );
        // On a slow frame, typing can start before the screenshot is read back.
        let message = frame
            .events
            .iter()
            .filter_map(|event| match event {
                three_d::Event::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .skip_while(|s| !s.eq_ignore_ascii_case("p"))
            .skip(1)
            .flat_map(str::chars)
            .take(8000)
            .collect();
        Self {
            stack: std::backtrace::Backtrace::force_capture(),
            pixels,
            metadata,
            reference,
            message,
            focus: true,
            error: String::new(),
        }
    }

    pub fn submit(self) -> Pending {
        std::thread::spawn(move || {
            let result = store::root().and_then(|root| self.save(&root));
            (self, result)
        })
    }

    pub fn failed(&mut self, err: &anyhow::Error) {
        self.error = format!("Could not save feedback. {err}");
        self.focus = true;
    }

    fn save(&self, root: &Path) -> Result<String> {
        ensure!(!self.message.trim().is_empty(), "Enter a description");
        let id = format!(
            "{:020}",
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        );

        let tmp = tempfile::tempdir_in(root)?;
        let mut report = self.metadata.clone();
        report["diagnostics"]["capture_stack"] = json!(self.stack.to_string());
        report["message"] = json!(self.message.trim());
        report["id"] = json!(id);
        let size = &report["resolution"];
        let file = fs::File::create(tmp.path().join("preview.png"))?;
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(file),
            serde_json::from_value(size[0].clone())?,
            serde_json::from_value(size[1].clone())?,
        );
        encoder.set_compression(png::Compression::Fast);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(self.pixels.as_flattened())?;
        writer.finish()?;
        if let Some(rgb) = &self.reference {
            // Re-encode pixels so the attachment has no device or other EXIF fields.
            let dest = fs::File::create(tmp.path().join("reference.jpg"))?;
            image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(dest), 92)
                .encode_image(rgb.as_ref())?;
        }
        fs::write(
            tmp.path().join("report.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        store::publish(root, &id, tmp.path())?;
        Ok(id)
    }

    // egui may need a sizing pass before the field can accept keyboard events.
    pub fn buffer_early_text(&mut self, events: &mut Vec<three_d::Event>) {
        if self.focus {
            let mut remaining = 8000_usize.saturating_sub(self.message.chars().count());
            events.retain(|event| {
                if let three_d::Event::Text(text) = event {
                    self.message.extend(text.chars().take(remaining));
                    remaining = remaining.saturating_sub(text.chars().count());
                    return false;
                }
                true
            });
        }
    }

    fn attachments(&self, ui: &mut egui::Ui, accent: egui::Color32) {
        if let Some(targets) = self.metadata["annotations"]["targets"]
            .as_array()
            .filter(|t| !t.is_empty())
        {
            let strokes = targets.iter().filter(|t| t["kind"] == "stroke").count();
            ui.colored_label(
                accent,
                format!(
                    "Attached     Objects {}    ·    Painted areas {strokes}",
                    targets.len() - strokes
                ),
            );
        }
        if let Some(file) = self.metadata["photo_reference"]["source"]["file"].as_str() {
            ui.colored_label(
                accent,
                format!("Reference attached · {file} and adjusted pose"),
            );
        }
    }

    pub fn editor(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        use egui::{Color32, RichText};
        let accent = Color32::from_rgb(104, 229, 193);
        let ink = Color32::from_rgb(10, 18, 28);
        let dim = Color32::from_rgb(183, 201, 215);
        let mut submit = false;
        let mut cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new("Preview feedback")
            .title_bar(false)
            .frame(
                egui::Frame::new()
                    .fill(ink)
                    .inner_margin(18)
                    .corner_radius(8)
                    .stroke((1., accent)),
            )
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .show(ui.ctx(), |ui| {
                ui.set_width(480.);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Preview feedback")
                            .size(19.)
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("SCREENSHOT READY").monospace().color(accent));
                    });
                });
                ui.add_space(10.);
                self.attachments(ui, accent);
                ui.colored_label(dim, "What would you like to change?");
                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(23, 37, 51);
                ui.visuals_mut().selection.stroke.color = accent;
                ui.add_space(6.);
                let id = ui.make_persistent_id("feedback-description");

                let field = egui::TextEdit::multiline(&mut self.message)
                    .id(id)
                    .desired_width(f32::INFINITY)
                    .text_color(Color32::WHITE)
                    .margin(10)
                    .desired_rows(5)
                    .char_limit(8000)
                    .hint_text("Describe the object, what looks wrong and the result you want.");
                let response = egui::ScrollArea::vertical()
                    .max_height(120.)
                    .show(ui, |ui| ui.add(field))
                    .inner;
                if self.focus {
                    response.request_focus();
                    self.focus = false;
                }
                if !self.error.is_empty() {
                    ui.colored_label(egui::Color32::LIGHT_RED, &self.error);
                }
                ui.add_space(6.);
                ui.horizontal(|ui| {
                    submit = ui
                        .add_enabled(
                            !self.message.trim().is_empty(),
                            egui::Button::new(RichText::new("Submit").color(ink).strong())
                                .fill(accent)
                                .min_size(egui::vec2(86., 30.)),
                        )
                        .clicked();
                    cancel |= ui
                        .add(
                            egui::Button::new(RichText::new("Cancel").color(dim))
                                .frame(false)
                                .min_size(egui::vec2(72., 30.)),
                        )
                        .clicked();
                    ui.colored_label(dim, "Saved locally on submit");
                });
            });
        if cancel {
            Some(Action::Cancel)
        } else if submit {
            Some(Action::Submit)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queued_only_after_submission() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path();
        store::initialize(dir)?;
        let mut draft = Draft {
            stack: std::backtrace::Backtrace::disabled(),
            pixels: vec![[5, 8, 10, 255]],
            reference: None,
            metadata: json!({"resolution":[1,1],"annotations":{"space":"GLB","targets":[
                {"kind":"object","asset":"scene","object":"bench-01","node":"bench-01"},
                {"kind":"stroke","asset":"scene","object":"terrain","radius_m":0.35,"points_m":[[1,2,3],[2,3,4]]}
            ]}}),
            message: " ".into(),
            focus: true,
            error: String::new(),
        };
        assert!(draft.save(dir).is_err());
        assert_eq!(store::list(dir)?.len(), 0);
        draft.message = "  Move bench\nup  ".into();
        let id = draft.save(dir)?;
        let (record, image) = store::read(dir, &id)?;
        assert_eq!(record["message"], "Move bench\nup");
        assert_eq!(record["annotations"], draft.metadata["annotations"]);
        let db = store::reader(dir)?;
        let points:String=db.query_row("SELECT points_m FROM feedback_targets WHERE report_id=? AND ordinal=1 AND kind='stroke'",[&id],|row|row.get(0))?;
        assert_eq!(
            serde_json::from_str::<Value>(&points)?,
            json!([[1, 2, 3], [2, 3, 4]])
        );
        assert!(fs::read(image)?.starts_with(b"\x89PNG"));
        assert_eq!(store::list(dir)?[0]["id"], id);
        assert!(store::read(dir, "../report").is_err());
        assert_eq!(record["handed_off"], false);
        fs::write(dir.join("reports").join(&id).join("handoff.json"), "{}")?;
        assert_eq!(store::list(dir)?[0]["handed_off"], true);
        Ok(())
    }
}
