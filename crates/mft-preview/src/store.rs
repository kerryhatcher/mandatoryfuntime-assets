//! SQLite is the query source. Each report also keeps a recoverable JSON/PNG pair.
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const DATABASE: &str = "feedback.sqlite3";

fn resolve(data: Option<PathBuf>, home: Option<PathBuf>) -> Result<PathBuf> {
    let base = data
        .filter(|p| p.is_absolute())
        .or_else(|| {
            home.filter(|p| p.is_absolute())
                .map(|p| p.join(".local/share"))
        })
        .context("Set XDG_DATA_HOME or HOME to an absolute directory")?;
    Ok(base.join("mft-preview"))
}

pub fn root() -> Result<PathBuf> {
    resolve(
        env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        env::var_os("HOME").map(PathBuf::from),
    )
}

fn valid(id: &str) -> bool {
    id.len() == 20 && id.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn connect(root: &Path) -> Result<Connection> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(root.join("reports"))?;
    let db = Connection::open(root.join(DATABASE))?;
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS feedback (
          id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=20 AND id NOT GLOB '*[^0-9]*'),
          report_json TEXT NOT NULL CHECK(json_valid(report_json) AND json_extract(report_json,'$.id')=id),
          message TEXT GENERATED ALWAYS AS (json_extract(report_json,'$.message')) NOT NULL,
          captured_unix_ms INTEGER GENERATED ALWAYS AS (json_extract(report_json,'$.captured_unix_ms')),
          parcel TEXT GENERATED ALWAYS AS (json_extract(report_json,'$.parcel')),
          node TEXT GENERATED ALWAYS AS (json_extract(report_json,'$.node')),
          screenshot_path TEXT GENERATED ALWAYS AS ('reports/' || id || '/preview.png') UNIQUE,
          width INTEGER GENERATED ALWAYS AS (json_extract(report_json,'$.resolution[0]')),
          height INTEGER GENERATED ALWAYS AS (json_extract(report_json,'$.resolution[1]')),
          screenshot_bytes INTEGER NOT NULL CHECK(screenshot_bytes>0)
        );
        CREATE INDEX IF NOT EXISTS feedback_captured ON feedback(captured_unix_ms DESC, id DESC);
        CREATE INDEX IF NOT EXISTS feedback_parcel ON feedback(parcel, node);
        CREATE VIEW IF NOT EXISTS feedback_targets AS
          SELECT f.id AS report_id, f.parcel, t.key AS ordinal,
            json_extract(t.value,'$.kind') AS kind,
            json_extract(t.value,'$.asset') AS asset,
            json_extract(t.value,'$.asset_index') AS asset_index,
            json_extract(t.value,'$.node') AS node,
            json_extract(t.value,'$.object') AS object_id,
            json_extract(t.value,'$.hit_m') AS hit_m,
            json_extract(t.value,'$.radius_m') AS radius_m,
            json_extract(t.value,'$.points_m') AS points_m
          FROM feedback f, json_each(f.report_json,'$.annotations.targets') t
          WHERE t.type='object';
        CREATE VIEW IF NOT EXISTS camera AS SELECT id,
          json_extract(report_json,'$.camera.space') AS space,
          json_extract(report_json,'$.camera.mode') AS mode,
          json_extract(report_json,'$.camera.eye_m[0]') AS eye_x_m,
          json_extract(report_json,'$.camera.eye_m[1]') AS eye_y_m,
          json_extract(report_json,'$.camera.eye_m[2]') AS eye_z_m,
          json_extract(report_json,'$.camera.feet_m[0]') AS feet_x_m,
          json_extract(report_json,'$.camera.feet_m[1]') AS feet_y_m,
          json_extract(report_json,'$.camera.feet_m[2]') AS feet_z_m,
          json_extract(report_json,'$.camera.eye_height_m') AS eye_height_m,
          json_extract(report_json,'$.camera.height_above_floor_m') AS height_above_floor_m,
          json_extract(report_json,'$.camera.floor_y_m') AS floor_y_m,
          json_extract(report_json,'$.camera.yaw_deg') AS yaw_deg,
          json_extract(report_json,'$.camera.pitch_deg') AS pitch_deg,
          json_extract(report_json,'$.camera.roll_deg') AS roll_deg,
          json_extract(report_json,'$.camera.vertical_fov_deg') AS vertical_fov_deg,
          json_extract(report_json,'$.camera.near_m') AS near_m,
          json_extract(report_json,'$.camera.far_m') AS far_m,
          json_extract(report_json,'$.camera.direction') AS direction,
          json_extract(report_json,'$.camera.projection') AS projection
        FROM feedback;
    ")?;
    Ok(db)
}

fn indexed(db: &Connection, id: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM feedback WHERE id=?1)",
        [id],
        |r| r.get(0),
    )?)
}

fn index(db: &Connection, dir: &Path, id: &str) -> Result<()> {
    let image = dir.join("preview.png").symlink_metadata()?;
    let meta = dir.join("report.json");
    ensure!(
        image.is_file() && meta.symlink_metadata()?.is_file(),
        "Invalid report files"
    );
    let text = fs::read_to_string(meta)?;
    let report: Value = serde_json::from_str(&text)?;
    ensure!(
        report["id"] == id && report["message"].is_string(),
        "Invalid report {id}"
    );
    db.execute(
        "INSERT INTO feedback(id,report_json,screenshot_bytes) VALUES(?1,?2,?3)",
        params![id, text, i64::try_from(image.len())?],
    )?;
    Ok(())
}

/// Repair any complete report left between directory rename and SQLite commit.
pub fn initialize(root: &Path) -> Result<()> {
    let mut db = connect(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    for entry in fs::read_dir(root.join("reports"))? {
        let entry = entry?;
        let id = entry.file_name().to_string_lossy().into_owned();
        if valid(&id)
            && entry.file_type()?.is_dir()
            && !indexed(&tx, &id)?
            && let Err(err) = index(&tx, &entry.path(), &id)
        {
            log::warn!("Unable to recover {id}: {err}");
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn publish(root: &Path, id: &str, stage: &Path) -> Result<()> {
    ensure!(valid(id), "Invalid report ID");
    let mut db = connect(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    index(&tx, stage, id)?;
    let dest = root.join("reports").join(id);
    ensure!(!dest.try_exists()?, "Report {id} already exists");
    fs::rename(stage, dest)?;
    tx.commit()?;
    Ok(())
}

pub fn import(root: &Path, legacy: &Path) -> Result<usize> {
    initialize(root)?;
    let db = connect(root)?;
    let mut count = 0;
    for entry in fs::read_dir(legacy)? {
        let entry = entry?;
        let id = entry.file_name().to_string_lossy().into_owned();
        if !valid(&id) || !entry.file_type()?.is_dir() {
            continue;
        }
        let stage = tempfile::tempdir_in(root)?;
        for name in [
            "report.json",
            "preview.png",
            "reference.jpg",
            "plan.md",
            "handoff.json",
        ] {
            let source = entry.path().join(name);
            if !source.try_exists()? && matches!(name, "reference.jpg" | "plan.md" | "handoff.json")
            {
                continue;
            }
            ensure!(
                source.symlink_metadata()?.is_file(),
                "Invalid file {name} in {id}"
            );
            fs::copy(source, stage.path().join(name))?;
        }
        if indexed(&db, &id)? {
            for name in ["report.json", "preview.png"] {
                ensure!(
                    fs::read(stage.path().join(name))?
                        == fs::read(root.join("reports").join(&id).join(name))?,
                    "Conflicting existing report {id}"
                );
            }
            continue;
        }
        publish(root, &id, stage.path())?;
        count += 1;
    }
    Ok(count)
}

pub(crate) fn reader(root: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        root.join(DATABASE),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}

pub fn read(root: &Path, id: &str) -> Result<(Value, PathBuf)> {
    ensure!(valid(id), "Invalid report ID");
    let text: String = reader(root)?.query_row(
        "SELECT report_json FROM feedback WHERE id=?1",
        [id],
        |row| row.get(0),
    )?;
    let dir = root.join("reports").join(id);
    let image = dir.join("preview.png");
    ensure!(
        dir.symlink_metadata()?.is_dir() && image.symlink_metadata()?.is_file(),
        "Invalid screenshot"
    );
    let mut report: Value = serde_json::from_str(&text)?;
    report["handed_off"] = json!(dir.join("handoff.json").is_file());
    Ok((report, image))
}

pub fn list(root: &Path) -> Result<Vec<Value>> {
    let db = reader(root)?;
    let mut stmt = db.prepare(
        "SELECT id,substr(message,1,160),parcel,node,captured_unix_ms,screenshot_path
        FROM feedback ORDER BY captured_unix_ms DESC,id DESC",
    )?;
    let rows=stmt.query_map([],|row|{
        let id:String=row.get(0)?;
        let handed_off=root.join("reports").join(&id).join("handoff.json").is_file();
        Ok(json!({"id":id,"summary":row.get::<_,String>(1)?,
            "parcel":row.get::<_,Option<String>>(2)?,"node":row.get::<_,Option<String>>(3)?,
            "captured_unix_ms":row.get::<_,Option<i64>>(4)?,"screenshot_path":row.get::<_,String>(5)?,
            "handed_off":handed_off}))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_and_recover() -> Result<()> {
        let data = tempfile::tempdir()?;
        let old = tempfile::tempdir()?;
        let id = "01234567890123456789";
        let source = old.path().join(id);
        fs::create_dir(&source)?;
        let report = json!({"id":id,"message":"Bench","resolution":[640,480],
            "camera":{"eye_m":[2,5,7],"yaw_deg":35,"mode":"Flying"}});
        fs::write(source.join("report.json"), report.to_string())?;
        fs::write(source.join("preview.png"), b"image")?;
        fs::write(source.join("plan.md"), "Review")?;
        let root = data.path();
        assert_eq!(import(root, old.path())?, 1);
        assert_eq!(import(root, old.path())?, 0);
        assert_eq!(list(root)?.len(), 1);
        let (_, png) = read(root, id)?;
        assert_eq!(fs::read(png.with_file_name("plan.md"))?, b"Review");
        assert_eq!(fs::read(&png)?, fs::read(source.join("preview.png"))?);
        fs::remove_file(root.join(DATABASE))?;
        initialize(root)?;
        let db = reader(root)?;
        let path: String = db.query_row(
            "SELECT screenshot_path FROM feedback JOIN camera USING(id)
            WHERE eye_y_m=5 AND yaw_deg=35 AND mode='Flying' AND height_above_floor_m IS NULL
            AND screenshot_bytes=5 AND width=640",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(root.join(path), png);
        fs::remove_file(png.with_file_name("report.json"))?;
        assert_eq!(read(root, id)?.0["message"], "Bench");
        Ok(())
    }

    #[test]
    fn data_home() -> Result<()> {
        let home = env::current_dir()?;
        assert_eq!(resolve(Some(home.clone()), None)?, home.join("mft-preview"));
        assert_eq!(
            resolve(Some("relative".into()), Some(home.clone()))?,
            home.join(".local/share/mft-preview")
        );
        assert!(resolve(None, None).is_err());
        Ok(())
    }
}
