//! Bounded, process-local diagnostics. Never persist input events or draft text.
use log::{Level, Log, Metadata, Record};
use rmcp::schemars;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const CAPACITY: usize = 1024;
static HISTORY: Mutex<History> = Mutex::new(History {
    sequence: 0,
    entries: VecDeque::new(),
});
struct History {
    sequence: u64,
    entries: VecDeque<Value>,
}

#[derive(Default, serde::Deserialize, schemars::JsonSchema)]
pub struct Search {
    /// Case-insensitive literal substring of message or target.
    query: Option<String>,
    /// Exact severity (info, warn or error).
    level: Option<String>,
    /// Return events after this sequence number, oldest first. Omit for latest entries.
    after: Option<u64>,
    /// Maximum entries, 1..100. Default 30.
    limit: Option<usize>,
}

impl History {
    fn push(&mut self, level: Level, target: &str, message: &str) {
        self.sequence += 1;
        if self.entries.len() == CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(json!({
            "seq":self.sequence,"unix_ms":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis(),
            "level":level.as_str(),"target":target,"message":message.chars().take(2048).collect::<String>()
        }));
    }

    fn search(&self, request: &Search) -> Value {
        let query = request.query.as_deref().unwrap_or_default().to_lowercase();
        let limit = request.limit.unwrap_or(30).clamp(1, 100);
        let matches = self.entries.iter().filter(|e| {
            request
                .after
                .is_none_or(|after| e["seq"].as_u64().is_some_and(|seq| seq > after))
                && request.level.as_ref().is_none_or(|level| {
                    e["level"]
                        .as_str()
                        .is_some_and(|l| l.eq_ignore_ascii_case(level))
                })
                && ["message", "target"].iter().any(|key| {
                    e[key]
                        .as_str()
                        .is_some_and(|v| v.to_lowercase().contains(&query))
                })
        });
        let mut events: Vec<_> = if request.after.is_some() {
            matches.take(limit).collect()
        } else {
            matches.rev().take(limit).collect()
        };
        if request.after.is_none() {
            events.reverse();
        }
        json!({"oldest_seq":self.entries.front().map(|e|&e["seq"]),"latest_seq":self.sequence,"events":events})
    }
}

struct Logger;
impl Log for Logger {
    fn enabled(&self, m: &Metadata<'_>) -> bool {
        m.target().starts_with("mft_") || m.level() <= Level::Warn
    }
    fn log(&self, r: &Record<'_>) {
        if self.enabled(r.metadata()) {
            let message = r.args().to_string();
            eprintln!("{message}");
            HISTORY
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(r.level(), r.target(), &message);
        }
    }
    fn flush(&self) {}
}
pub fn init() {
    if log::set_logger(&Logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}
pub fn search(request: &Search) -> Value {
    HISTORY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .search(request)
}

#[derive(Default)]
pub struct LogPanel {
    query: String,
    focused: bool,
}

impl LogPanel {
    pub fn show(&mut self, ui: &mut three_d::egui::Ui) -> bool {
        use three_d::egui;
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new("Session logs")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .show(ui.ctx(), |ui| {
                ui.set_width(570.);
                ui.horizontal(|ui| {
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .desired_width(470.)
                            .hint_text("Search message or source")
                            .char_limit(200),
                    );
                    if !self.focused {
                        input.request_focus();
                        self.focused = true;
                    }
                    close |= ui.button("Close").clicked();
                });
                let result = search(&Search {
                    query: Some(self.query.clone()),
                    limit: Some(100),
                    ..Search::default()
                });
                ui.weak("Newest matches first · up to 100 results · Esc to close");
                egui::ScrollArea::vertical()
                    .max_height(ui.ctx().content_rect().height() * 0.48)
                    .show(ui, |ui| {
                        let events = result["events"]
                            .as_array()
                            .expect("search results are an array");
                        if events.is_empty() {
                            ui.label("No matching events");
                        }
                        for event in events.iter().rev() {
                            ui.separator();
                            ui.weak(format!(
                                "#{}   {}    {}",
                                event["seq"],
                                event["level"].as_str().unwrap_or_default(),
                                event["target"].as_str().unwrap_or_default()
                            ));
                            ui.monospace(event["message"].as_str().unwrap_or_default());
                        }
                    });
            });
        close
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_and_searchable() {
        let mut h = History {
            sequence: 0,
            entries: VecDeque::new(),
        };
        for _ in 0..CAPACITY {
            h.push(Level::Info, "viewer", "frame");
        }
        h.push(Level::Warn, "viewer", "Route stopped");
        let result = h.search(&Search {
            query: Some("ROUTE".into()),
            level: Some("warn".into()),
            after: Some(2),
            limit: Some(1),
        });
        assert_eq!(result["oldest_seq"], 2);
        assert_eq!(result["events"][0]["message"], "Route stopped");
        assert_eq!(
            h.search(&Search::default())["events"]
                .as_array()
                .unwrap()
                .len(),
            30
        );
    }
}
