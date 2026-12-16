//! SQLite adapter. A transaction migrates schemas; WAL and busy timeout support readers.
use rusqlite::{params, Connection, OptionalExtension};
use sentinel_domain::*;
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

pub struct SqliteStore {
    connection: Mutex<Connection>,
}
fn storage(error: impl std::fmt::Display) -> Error {
    Error::Storage(error.to_string())
}
impl SqliteStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        if let Some(parent) = path.as_ref().parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(storage)?;
        }
        let mut connection = Connection::open(path).map_err(storage)?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(storage)?;
        connection
            .execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .map_err(storage)?;
        let version: u32 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(storage)?;
        if version > 1 {
            return Err(Error::Storage(
                "Database was created by a newer Sentinel version".into(),
            ));
        }
        if version == 0 {
            let tx = connection.transaction().map_err(storage)?;
            tx.execute_batch("CREATE TABLE runs(id TEXT PRIMARY KEY, started_at TEXT NOT NULL, summary_json TEXT NOT NULL, report_json TEXT NOT NULL); CREATE INDEX runs_started ON runs(started_at DESC); CREATE TABLE datasets(id TEXT PRIMARY KEY, data_json TEXT NOT NULL); PRAGMA user_version=1;").map_err(storage)?;
            tx.commit().map_err(storage)?;
        }
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.connection
            .lock()
            .map_err(|_| Error::Storage("Database lock poisoned".into()))
    }
}
impl RunRepository for SqliteStore {
    fn save_run(&self, report: &RunReport) -> Result<()> {
        let report_json = serde_json::to_string(report).map_err(storage)?;
        let summary = serde_json::to_string(&RunSummary::from(report)).map_err(storage)?;
        self.lock()?
            .execute(
                "INSERT INTO runs(id,started_at,summary_json,report_json) VALUES(?1,?2,?3,?4)",
                params![
                    report.id,
                    report.started_at.to_rfc3339(),
                    summary,
                    report_json
                ],
            )
            .map_err(storage)?;
        Ok(())
    }
    fn get_run(&self, id: &str) -> Result<Option<RunReport>> {
        let json: Option<String> = self
            .lock()?
            .query_row("SELECT report_json FROM runs WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(storage)?;
        json.map(|s| serde_json::from_str(&s).map_err(storage))
            .transpose()
    }
    fn list_runs(&self, limit: usize) -> Result<Vec<RunSummary>> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT summary_json FROM runs ORDER BY started_at DESC,id DESC LIMIT ?1")
            .map_err(storage)?;
        let rows = statement
            .query_map([limit.min(1000) as i64], |r| r.get::<_, String>(0))
            .map_err(storage)?;
        rows.map(|r| serde_json::from_str(&r.map_err(storage)?).map_err(storage))
            .collect()
    }
    fn save_dataset(&self, dataset: &Dataset) -> Result<()> {
        dataset.validate()?;
        let json = serde_json::to_string(dataset).map_err(storage)?;
        self.lock()?.execute("INSERT INTO datasets(id,data_json) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET data_json=excluded.data_json",params![dataset.id,json]).map_err(storage)?;
        Ok(())
    }
    fn list_datasets(&self) -> Result<Vec<Dataset>> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT data_json FROM datasets ORDER BY id")
            .map_err(storage)?;
        let rows = statement
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(storage)?;
        rows.map(|r| serde_json::from_str(&r.map_err(storage)?).map_err(storage))
            .collect()
    }
    fn get_dataset(&self, id: &str) -> Result<Option<Dataset>> {
        let json: Option<String> = self
            .lock()?
            .query_row("SELECT data_json FROM datasets WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(storage)?;
        json.map(|s| serde_json::from_str(&s).map_err(storage))
            .transpose()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persists_and_validates_datasets() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("test.db");
        let dataset: Dataset = serde_json::from_str(
            r#"{"id":"a' OR 1=1","name":"test","cases":[{"id":"1","input":"test"}]}"#,
        )
        .expect("dataset");
        {
            let store = SqliteStore::open(&path).expect("store");
            store.save_dataset(&dataset).expect("save");
        }
        let store = SqliteStore::open(&path).expect("reopen");
        assert_eq!(store.list_datasets().expect("list").len(), 1);
        assert!(store.get_dataset("missing").expect("get").is_none());
        assert_eq!(
            store
                .get_dataset(&dataset.id)
                .expect("get")
                .expect("exists")
                .cases
                .len(),
            1
        );
    }
}
