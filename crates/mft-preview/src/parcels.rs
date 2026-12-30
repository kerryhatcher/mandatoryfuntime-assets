//! Local, rebuildable scene index alongside the user's persistent feedback.
use crate::store;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

pub const FILE: &str = "parcel-index.json";

#[derive(Deserialize)]
struct Index {
    schema: u32,
    parcel: Parcel,
    bounds: [f64; 4],
    nodes: Vec<Node>,
    #[serde(default)]
    shared_models: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Parcel {
    id: String,
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    kind: String,
    asset: String,
    parent: Option<String>,
    model: Option<String>,
    xyz_m: Option<[f64; 3]>,
}

pub(crate) fn discover(path: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_file() {
        files.push(path.to_owned());
        return Ok(());
    }
    let index = path.join(FILE);
    if index.is_file() {
        files.push(index);
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            discover(&entry.path(), files)?;
        }
    }
    Ok(())
}

fn schema(db: &Connection) -> Result<()> {
    db.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS parcels (
            id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, version TEXT NOT NULL,
            index_json TEXT NOT NULL CHECK(json_valid(index_json))
        );
        CREATE TABLE IF NOT EXISTS parcel_packs (
            parcel_id TEXT PRIMARY KEY NOT NULL, directory TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS parcel_nodes (
            parcel_id TEXT NOT NULL REFERENCES parcels(id) ON DELETE CASCADE,
            id TEXT NOT NULL, kind TEXT NOT NULL, asset TEXT NOT NULL,
            parent TEXT, x_m REAL, y_m REAL, z_m REAL,
            PRIMARY KEY(parcel_id,id),
            FOREIGN KEY(parcel_id,parent) REFERENCES parcel_nodes(parcel_id,id)
                DEFERRABLE INITIALLY DEFERRED
        );
        CREATE INDEX IF NOT EXISTS parcel_parents ON parcel_nodes(parcel_id,parent);
        CREATE VIEW IF NOT EXISTS parcel_edges AS
            SELECT parcel_id,parent AS source,'contains' AS relation,id AS target
            FROM parcel_nodes WHERE parent IS NOT NULL;
        CREATE TABLE IF NOT EXISTS model_instances (
            parcel_id TEXT NOT NULL, node TEXT NOT NULL, model TEXT NOT NULL, label TEXT NOT NULL,
            PRIMARY KEY(parcel_id,node),
            FOREIGN KEY(parcel_id,node) REFERENCES parcel_nodes(parcel_id,id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS instances_by_model ON model_instances(model);
        CREATE VIRTUAL TABLE IF NOT EXISTS parcel_fts USING fts5(
            parcel_id, name, node, kind, asset, wiki, model, tokenize='porter unicode61'
        );
    ",
    )?;
    // Keep both offline search entries and existing wiki or model metadata.
    let has = |column: &str| {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('parcel_fts') WHERE name=?1)",
            [column],
            |row| row.get::<_, bool>(0),
        )
    };
    let (wiki, model) = (has("wiki")?, has("model")?);
    if !wiki || !model {
        let wiki = if wiki { "wiki" } else { "''" };
        let model = if model { "model" } else { "''" };
        let tx = db.unchecked_transaction()?;
        tx.execute_batch(&format!(
            "ALTER TABLE parcel_fts RENAME TO old_parcel_fts;
             CREATE VIRTUAL TABLE parcel_fts USING fts5(
                 parcel_id, name, node, kind, asset, wiki, model, tokenize='porter unicode61'
             );
             INSERT INTO parcel_fts SELECT parcel_id,name,node,kind,asset,{wiki},{model}
             FROM old_parcel_fts;
             INSERT INTO parcel_fts(parcel_id,name,node,kind,asset)
             SELECT n.parcel_id,p.name,n.id,n.kind,n.asset
             FROM parcel_nodes n JOIN parcels p ON n.parcel_id=p.id
             WHERE NOT EXISTS (SELECT 1 FROM old_parcel_fts);
             DROP TABLE old_parcel_fts;"
        ))?;
        tx.commit()?;
    }
    Ok(())
}

fn replace(db: &Connection, file: &Path, text: &str, seen: &mut HashSet<String>) -> Result<String> {
    let index: Index = serde_json::from_str(text)?;
    ensure!(index.schema == 1, "unsupported schema {}", index.schema);
    let [west, south, east, north] = index.bounds;
    ensure!(
        -180. <= west
            && west <= east
            && east <= 180.
            && -90. <= south
            && south <= north
            && north <= 90.,
        "invalid geographic bounds"
    );
    let Parcel { id, name, version } = index.parcel;
    ensure!(
        !id.trim().is_empty() && !name.trim().is_empty() && !version.trim().is_empty(),
        "missing parcel metadata"
    );
    ensure!(seen.insert(id.clone()), "duplicate parcel {id}");
    let dir = file
        .canonicalize()?
        .parent()
        .context("index directory")?
        .to_owned();
    if dir.join("scene.json").is_file() {
        db.execute(
            "INSERT OR REPLACE INTO parcel_packs VALUES(?,?)",
            params![id, dir.to_str().context("non-UTF8 directory")?],
        )?;
    }
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM parcels WHERE id=? AND index_json=?)",
        params![id, text],
        |r| r.get::<_, bool>(0),
    )? {
        return Ok(id);
    }
    db.execute("DELETE FROM parcel_fts WHERE parcel_id=?1", [&id])?;
    db.execute("DELETE FROM parcels WHERE id=?1", [&id])?;
    db.execute(
        "INSERT INTO parcels(id,name,version,index_json) VALUES(?,?,?,?)",
        params![id, name, version, text],
    )?;
    let mut insert = db.prepare("INSERT INTO parcel_nodes(parcel_id,id,kind,asset,parent,x_m,y_m,z_m) VALUES(?,?,?,?,?,?,?,?)")?;
    let mut instance =
        db.prepare("INSERT INTO model_instances(parcel_id,node,model,label) VALUES(?,?,?,?)")?;
    for node in &index.nodes {
        ensure!(
            !node.id.trim().is_empty()
                && !node.kind.trim().is_empty()
                && !node.asset.trim().is_empty(),
            "invalid node metadata"
        );
        ensure!(
            (node.id == "scene") == node.parent.is_none(),
            "invalid parent for {}",
            node.id
        );
        let [x, y, z] = node.xyz_m.unwrap_or_default();
        insert.execute(params![
            id,
            node.id,
            node.kind,
            node.asset,
            node.parent,
            x,
            y,
            z
        ])?;
        if let Some(model) = &node.model {
            let label = index
                .shared_models
                .get(model)
                .with_context(|| format!("unknown shared model {model} for {}", node.id))?;
            ensure!(
                !model.trim().is_empty() && !label.trim().is_empty(),
                "empty model metadata"
            );
            instance.execute(params![id, node.id, model, label])?;
        }
    }
    let reachable: i64 = db.query_row(
        "WITH RECURSIVE tree(id) AS (
        SELECT id FROM parcel_nodes WHERE parcel_id=?1 AND id='scene'
        UNION ALL SELECT target FROM parcel_edges JOIN tree ON source=tree.id WHERE parcel_id=?1
    ) SELECT count(*) FROM tree",
        [&id],
        |r| r.get(0),
    )?;
    ensure!(
        reachable > 0 && reachable == i64::try_from(index.nodes.len())?,
        "missing scene, dangling parent or cycle in {id}"
    );
    db.execute(
        "INSERT INTO parcel_fts(parcel_id,name,node,kind,asset,model)
        SELECT n.parcel_id,?2,n.id,n.kind,n.asset,m.model || ' ' || m.label
        FROM parcel_nodes n LEFT JOIN model_instances m ON m.parcel_id=n.parcel_id AND m.node=n.id
        WHERE n.parcel_id=?1",
        params![id, name],
    )?;
    Ok(id)
}

pub fn import(root: &Path, path: &Path) -> Result<usize> {
    import_with_wiki(root, path, None)
}

pub fn catalog(
    root: &Path,
    catalog: &[u8],
    client: &mft_assets::AssetClient,
    rt: &tokio::runtime::Runtime,
) -> Result<()> {
    let meta: Value = serde_json::from_slice(catalog)?;
    for (key, site) in meta["parcels"].as_object().context("missing parcels")? {
        match rt.block_on(client.fetch(key, "parcel-index")) {
            Ok(index) => {
                let wiki = site["assets"].get("wiki").and_then(|_| {
                    rt.block_on(client.fetch(key, "wiki"))
                        .map_err(|err| log::warn!("Cannot fetch wiki for {key}: {err}"))
                        .ok()
                });
                if let Err(err) = import_with_wiki(
                    root,
                    index.path(),
                    wiki.as_ref().map(mft_assets::Asset::path),
                ) {
                    log::warn!("Cannot import {key}: {err:#}");
                }
            }
            Err(mft_assets::Error::Missing(_)) => (),
            Err(err) => log::warn!("Unable to fetch parcel index for {key}: {err}"),
        }
    }
    Ok(())
}

fn import_with_wiki(root: &Path, path: &Path, wiki: Option<&Path>) -> Result<usize> {
    let mut files = Vec::new();
    discover(path, &mut files)?;
    ensure!(
        !files.is_empty(),
        "no {FILE} found under {}",
        path.display()
    );
    let mut db = store::connect(root)?;
    schema(&db)?;
    let tx = db.transaction()?;
    let mut seen = HashSet::new();
    for file in files {
        let id = replace(
            &tx,
            &file,
            &fs::read_to_string(&file).with_context(|| file.display().to_string())?,
            &mut seen,
        )
        .with_context(|| format!("Invalid parcel index {}", file.display()))?;
        let prefix = file
            .file_name()
            .and_then(|f| f.to_str())
            .and_then(|f| f.strip_suffix(FILE))
            .unwrap_or_default();
        let sibling = file.with_file_name(format!("{prefix}wiki.md"));
        let article = wiki.unwrap_or(&sibling);
        // Old packs and digest-named catalog files may have no accompanying wiki.
        if article.is_file() || file.with_file_name("manifest.json").is_file() {
            let body = if article.is_file() {
                crate::wiki::read(article, &id)
                    .with_context(|| format!("Invalid wiki {}", article.display()))?
            } else {
                String::new()
            };
            // Use the FTS index to avoid scanning every node for each parcel.
            let query = format!(r#"parcel_id:"{}" AND node:scene"#, id.replace('"', r#""""#));
            tx.execute(
                "UPDATE parcel_fts SET wiki=?2 WHERE rowid IN
                 (SELECT rowid FROM parcel_fts WHERE parcel_fts MATCH ?3)
                 AND parcel_id=?1 AND node='scene' AND wiki IS NOT ?2",
                params![id, body, query],
            )?;
        }
    }
    tx.commit()?;
    Ok(seen.len())
}

pub fn search(root: &Path, query: &str) -> Result<Value> {
    let db = store::reader(root)?;
    let mut stmt = db.prepare(
        "SELECT f.parcel_id,f.name,f.node,f.kind,f.asset,n.parent,n.x_m,n.y_m,n.z_m,
         snippet(parcel_fts,5,'[',']','…',22),m.model
        FROM parcel_fts f JOIN parcel_nodes n ON n.parcel_id=f.parcel_id AND n.id=f.node
        LEFT JOIN model_instances m ON m.parcel_id=n.parcel_id AND m.node=n.id
        WHERE parcel_fts MATCH ?1 ORDER BY rank, f.parcel_id, f.node LIMIT 50",
    )?;
    let rows = stmt.query_map([query],|r| Ok(json!({
        "parcel":r.get::<_,String>(0)?, "name":r.get::<_,String>(1)?,
        "node":r.get::<_,String>(2)?, "kind":r.get::<_,String>(3)?, "asset":r.get::<_,String>(4)?,
        "model":r.get::<_,Option<String>>(10)?, "wiki_excerpt":r.get::<_,Option<String>>(9)?,"parent":r.get::<_,Option<String>>(5)?, "xyz_m":[r.get::<_,f64>(6)?,r.get::<_,f64>(7)?,r.get::<_,f64>(8)?]
    })))?;
    Ok(Value::Array(rows.collect::<rusqlite::Result<_>>()?))
}

pub fn try_import(root: &Path, path: &Path) {
    if let Err(err) = import(root, path) {
        log::warn!("Cannot index {}: {err:#}", path.display());
    }
}

pub fn initialize(root: &Path) -> Result<()> {
    schema(&store::connect(root)?)?;
    Ok(())
}

pub fn local(root: &Path) {
    for dir in ["dist", "target/game"] {
        let file = Path::new(dir).join(FILE);
        if file.is_file() {
            try_import(root, &file);
        }
    }
    let path = Path::new("parcels");
    if path.is_dir() {
        try_import(root, path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_indexes_match_manifests() -> Result<()> {
        let root = tempfile::tempdir()?;
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../parcels");
        let count = import(root.path(), &source)?;
        let mut manifests = 0;
        for dir in fs::read_dir(&source)? {
            check_manifests(&dir?.path(), &mut manifests)?;
        }
        assert_eq!(count, manifests);
        let indexed: i64 = store::reader(root.path())?.query_row(
            "SELECT count(*) FROM parcel_fts WHERE wiki != ''",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(indexed, i64::try_from(count)?);
        let library = search(root.path(), "wiki:Bellamy")?;
        assert_eq!(library[0]["parcel"], "us/ga/bibb/Q073-0248");
        assert_eq!(library[0]["node"], "scene");
        assert!(
            library[0]["wiki_excerpt"]
                .as_str()
                .unwrap()
                .contains("[Bellamy]")
        );
        let matches = search(root.path(), "Washington AND node:\"stream.water\"")?;
        assert_eq!(matches[0]["parent"], "stream");
        let lamps = search(root.path(), "Washington AND model:acorn")?;
        let lamps = lamps.as_array().unwrap();
        assert_eq!(
            lamps
                .iter()
                .filter(|item| item["model"] == "lighting/posts/acorn")
                .count(),
            2
        );
        assert_eq!(
            lamps
                .iter()
                .filter(|item| item["model"] == "lighting/posts/tall-acorn")
                .count(),
            5
        );
        let vans = search(root.path(), "model:postal AND model:van")?;
        let vans = vans.as_array().unwrap();
        assert_eq!(vans.len(), 8);
        assert!(
            vans.iter()
                .all(|item| item["parcel"] == "us/ga/bibb/Q073-0606"
                    && item["model"] == "transport/postal/van"
                    && item["parent"] == "scene")
        );
        assert_eq!(
            search(root.path(), "Washington AND utility AND boxes")?[0]["node"],
            "utility-pole"
        );
        Ok(())
    }

    fn check_manifests(path: &Path, count: &mut usize) -> Result<()> {
        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                check_manifests(&entry?.path(), count)?;
            }
        } else if path.ends_with("manifest.json") {
            let index: Value = serde_json::from_slice(&fs::read(path.with_file_name(FILE))?)?;
            let manifest: Value = serde_json::from_slice(&fs::read(path)?)?;
            assert_eq!(index["parcel"], manifest);
            *count += 1;
        }
        Ok(())
    }

    #[test]
    fn upgrade_and_refresh_wiki_without_geometry_changes() -> Result<()> {
        let data = tempfile::tempdir()?;
        let root = data.path();
        store::connect(root)?.execute_batch(
            "
            CREATE VIRTUAL TABLE parcel_fts USING fts5(parcel_id,name,node,kind,asset);
            INSERT INTO parcel_fts VALUES('offline','Archive','scene','scene','scene.json');",
        )?;
        initialize(root)?;
        let db = store::reader(root)?;
        assert_eq!(
            db.query_row(
                "SELECT name FROM parcel_fts WHERE parcel_fts MATCH 'offline'",
                [],
                |r| r.get::<_, String>(0)
            )?,
            "Archive"
        );
        let pack = tempfile::tempdir()?;
        fs::write(
            pack.path().join(FILE),
            include_str!("../../../parcels/us/ga/bibb/Q073-0248/parcel-index.json"),
        )?;
        let wiki = pack.path().join("wiki.md");
        let original = include_str!("../../../parcels/us/ga/bibb/Q073-0248/wiki.md");
        for (text, count) in [
            (original.to_owned(), 1),
            (original.replace("Bellamy", "Example"), 0),
        ] {
            fs::write(&wiki, text)?;
            import(root, pack.path())?;
            assert_eq!(
                search(root, "wiki:Bellamy")?.as_array().unwrap().len(),
                count
            );
        }
        fs::write(&wiki, original.replace("Q073-0248", "wrong"))?;
        assert!(import(root, pack.path()).is_err());
        assert_eq!(search(root, "wiki:Example")?.as_array().unwrap().len(), 1);
        Ok(())
    }

    #[test]
    fn upgrade_preserves_offline_search_results() -> Result<()> {
        let root = tempfile::tempdir()?;
        let db = store::connect(root.path())?;
        db.execute_batch(
            "CREATE VIRTUAL TABLE parcel_fts USING fts5(parcel_id,name,node,kind,asset);",
        )?;
        // Simulate an old installation with no source file available for reimport.
        db.execute_batch(
            "CREATE TABLE parcels(id TEXT PRIMARY KEY, name TEXT, version TEXT, index_json TEXT);
            INSERT INTO parcels VALUES('offline','Old Park','1','{}');
            CREATE TABLE parcel_nodes(parcel_id TEXT,id TEXT,kind TEXT,asset TEXT,parent TEXT,
                x_m REAL,y_m REAL,z_m REAL,PRIMARY KEY(parcel_id,id));
            INSERT INTO parcel_nodes VALUES('offline','scene','scene','scene.json',NULL,0,0,0);",
        )?;
        schema(&db)?;
        assert_eq!(search(root.path(), "old")?[0]["parcel"], "offline");
        Ok(())
    }

    #[test]
    fn scoped_refresh_and_rollback() -> Result<()> {
        let data = tempfile::tempdir()?;
        let root = data.path();
        let source = tempfile::tempdir()?;
        let mut doc = json!({"schema":1,"bounds":[0,0,1,1],
            "parcel":{"id":"a","name":"Park","version":"1"},
            "shared_models":{"furniture/benches/slatted":"Iron bench"},
            "nodes":[{"id":"bench","kind":"seat","parent":"scene","asset":"bench.glb",
                      "model":"furniture/benches/slatted","xyz_m":[1,2,3]},
                     {"id":"scene","kind":"scene","asset":"scene.json"}]});
        for id in ["a", "b"] {
            let dir = source.path().join(id);
            fs::create_dir(&dir)?;
            doc["parcel"]["id"] = json!(id);
            fs::write(dir.join(FILE), doc.to_string())?;
        }
        assert_eq!(import(root, source.path())?, 2);
        assert_eq!(import(root, source.path())?, 2);
        assert_eq!(search(root, "seat")?.as_array().unwrap().len(), 2);
        assert_eq!(search(root, "model:slatted")?.as_array().unwrap().len(), 2);
        let file = source.path().join("b").join(FILE);
        doc["nodes"][0]["model"] = json!("unknown");
        fs::write(&file, doc.to_string())?;
        assert!(import(root, &file).is_err());
        assert_eq!(search(root, "model:iron")?.as_array().unwrap().len(), 2);
        doc["nodes"][0]["model"] = json!("furniture/benches/slatted");
        for parent in ["bench", "missing"] {
            doc["nodes"][0]["parent"] = json!(parent);
            fs::write(&file, doc.to_string())?;
            assert!(import(root, source.path()).is_err());
            assert_eq!(search(root, "seat")?.as_array().unwrap().len(), 2);
        }
        doc["nodes"].as_array_mut().unwrap().remove(0);
        fs::write(&file, doc.to_string())?;
        import(root, &file)?;
        let matches = search(root, "seat AND model:slatted")?;
        assert_eq!(matches.as_array().unwrap().len(), 1);
        assert_eq!(matches[0]["parcel"], "a");
        assert_eq!(matches[0]["xyz_m"], json!([1.0, 2.0, 3.0]));
        Ok(())
    }
}
