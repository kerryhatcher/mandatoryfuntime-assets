//! Search the local index and resolve selections to a pack or the active catalog.
use crate::{Args, Source, store};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};
use three_d::egui;

#[derive(Clone)]
pub struct Selection {
    pub parcel: String,
    name: String,
    pub node: String,
    asset: String,
    directory: Option<PathBuf>,
    checkout: bool,
    excerpt: Option<String>,
}

impl Selection {
    pub fn checkout_scene(id: &str) -> Self {
        Self {
            parcel: id.to_owned(),
            name: String::new(),
            node: "scene".into(),
            asset: "scene.json".into(),
            directory: None,
            checkout: true,
            excerpt: None,
        }
    }

    pub fn resolve(&self, args: &Args) -> Result<(Source, Option<String>)> {
        let label = self
            .asset
            .strip_suffix(".glb")
            .or_else(|| self.asset.strip_suffix(".json"))
            .ok_or_else(|| anyhow::anyhow!("Expected a GLB or group manifest"))?;
        ensure!(
            !label.is_empty() && !label.contains(['/', '\\']),
            "Invalid asset name"
        );
        let filter = (label != self.node).then(|| self.node.clone());
        // Map selections have no output directory until the first export.
        if args.catalog.is_some() || self.checkout {
            let mut request = args.clone();
            request.parcel = Some(self.parcel.clone());
            request.targets = vec![label.to_owned()];
            request.list = None;
            request.node.clone_from(&filter);
            return Ok((crate::sources(&request, None)?.remove(0), filter));
        }
        let Some(dir) = &self.directory else {
            anyhow::bail!(
                "No game pack for {}. Export or import the game pack.",
                self.parcel
            );
        };
        let mut file = Source {
            label: label.to_owned(),
            path: dir.join(&self.asset),
            _handle: None,
            parcel: None,
            catalog_exteriors: vec![],
            layout: crate::groups::Layout::default(),
            layers: vec![],
        };
        crate::groups::prepare(&mut file, filter.as_deref(), None)?;
        Ok((file, filter))
    }
}

fn results(root: &Path, query: &str) -> Result<Vec<Selection>> {
    let db = store::reader(root)?;
    let words = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\"*"))
        .collect::<Vec<_>>()
        .join(" ");
    let sql = if words.is_empty() {
        "SELECT p.id,p.name,n.id,n.asset,d.directory,NULL FROM parcels p
         JOIN parcel_nodes n ON p.id=n.parcel_id LEFT JOIN parcel_packs d ON d.parcel_id=p.id
         ORDER BY n.id!='scene',p.name,n.id"
    } else {
        "SELECT f.parcel_id,f.name,f.node,f.asset,d.directory,
         snippet(parcel_fts,5,'[',']','…',22) FROM parcel_fts f
         LEFT JOIN parcel_packs d ON d.parcel_id=f.parcel_id WHERE parcel_fts MATCH ?1
         ORDER BY f.node!='scene',rank,f.name,f.node"
    };
    let mut stmt = db.prepare(sql)?;
    let params = (!words.is_empty()).then_some(words);
    let rows = stmt.query_map(rusqlite::params_from_iter(params), |r| {
        Ok(Selection {
            parcel: r.get(0)?,
            name: r.get(1)?,
            node: r.get(2)?,
            asset: r.get(3)?,
            excerpt: r.get(5)?,
            checkout: false,
            directory: r.get::<_, Option<String>>(4)?.map(PathBuf::from),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[derive(Default)]
pub struct Panel {
    query: String,
    rows: Vec<Selection>,
    selected: usize,
    initialized: bool,
    error: Option<String>,
}

impl Panel {
    pub fn show(&mut self, ui: &mut egui::Ui, load: &mut Option<Selection>) -> bool {
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new("Parcels and assets")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .show(ui.ctx(), |ui| {
                ui.set_width(570.);
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(560.)
                        .hint_text("Search places, history, parcels and assets")
                        .char_limit(120),
                );
                let reset = !self.initialized || input.changed();
                if reset {
                    if !self.initialized {
                        input.request_focus();
                    }
                    self.initialized = true;
                    self.selected = 0;
                    self.error = None;
                    self.rows = store::root()
                        .and_then(|root| results(&root, &self.query))
                        .unwrap_or_else(|err| {
                            self.error = Some(err.to_string());
                            vec![]
                        });
                }
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                }
                if self.rows.is_empty() {
                    ui.label("No matching parcels or assets");
                }
                let mut open = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let height = ui.ctx().content_rect().height() * 0.46;
                let mut scroll = egui::ScrollArea::vertical().max_height(height);
                if reset {
                    scroll = scroll.vertical_scroll_offset(0.);
                }
                scroll.show_rows(
                    ui,
                    ui.spacing().interact_size.y,
                    self.rows.len(),
                    |ui, range| {
                        for i in range {
                            let row = &self.rows[i];
                            let title = if row.node == "scene" {
                                "Whole parcel"
                            } else {
                                &row.node
                            };
                            let response = ui.selectable_label(
                                i == self.selected,
                                format!("{title}    ·    {}    ·    {}", row.name, row.parcel),
                            );
                            if response.clicked() {
                                self.selected = i;
                            }
                            open |= response.double_clicked();
                        }
                    },
                );
                ui.separator();
                if let Some(text) = self
                    .rows
                    .get(self.selected)
                    .and_then(|row| row.excerpt.as_deref())
                    .filter(|s| !s.is_empty())
                {
                    ui.weak(text.replace('\n', " "));
                }
                ui.horizontal(|ui| {
                    open |= ui
                        .add_enabled(!self.rows.is_empty(), egui::Button::new("Load"))
                        .clicked();
                    close |= ui.button("Cancel").clicked();
                    ui.weak(format!(
                        "{} results   ·   Double-click or press Enter to load",
                        self.rows.len()
                    ));
                });
                if open && !close {
                    *load = self.rows.get(self.selected).cloned();
                }
            });
        close || load.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn browse_and_resolve_pack() -> Result<()> {
        let data = tempfile::tempdir()?;
        let root = data.path();
        let pack = tempfile::tempdir()?;
        let index = pack.path().join(crate::parcels::FILE);
        std::fs::write(
            &index,
            include_str!("../../../parcels/us/ga/bibb/Q073-0648/parcel-index.json"),
        )?;
        std::fs::write(
            pack.path().join("scene.json"),
            r#"{"schema":"mft-group/1","kind":"parcel","parcel":"test","game_xz_origin":[0,0],"members":[{"node":"bench","asset":"bench","parcel":"test","matrix":[[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]]}]}"#,
        )?;
        std::fs::write(
            pack.path().join("wiki.md"),
            include_str!("../../../parcels/us/ga/bibb/Q073-0648/wiki.md"),
        )?;
        crate::parcels::import(root, &index)?;
        let entry = results(root, "Wesleyan Slide")?.remove(0);
        assert_eq!(entry.node, "scene");
        assert!(entry.excerpt.unwrap().contains("Wesleyan"));
        let args = Args::parse_from(["preview", "bench-01"]);
        for query in ["", "washingt", "Q073-0648"] {
            let row = results(root, query)?.remove(0);
            assert_eq!(row.node, "scene");
            let (file, node) = row.resolve(&args)?;
            assert_eq!(file.path, pack.path().canonicalize()?.join("scene.json"));
            assert!(node.is_none());
        }
        let rows = results(root, "Macon stream.water")?;
        // The scene article may also mention stream and water.
        let row = rows.iter().find(|r| r.node == "stream.water").unwrap();
        let (file, node) = row.resolve(&args)?;
        assert_eq!(file.label, "stream");
        assert_eq!(node.as_deref(), Some("stream.water"));
        Ok(())
    }
}
