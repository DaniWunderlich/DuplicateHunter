use dh_core::{DuplicateGroup, FileEntry, ScanResult};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params, types::Type};
use serde::{Serialize, de::DeserializeOwned};
use std::{error::Error, path::Path, time::Duration};

pub type DataResult<T> = Result<T, Box<dyn Error + Send + Sync>>;
const APPLICATION_ID: i64 = 0x44504831;
const VERSION: i64 = 2;

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn preference<T: DeserializeOwned>(&self, key: &str) -> DataResult<Option<T>> {
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='preferences' AND type='table')",
            [],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(None);
        }
        let value: Option<String> = self
            .connection
            .query_row(
                "SELECT value_json FROM preferences WHERE key=?1",
                [key],
                |r| r.get(0),
            )
            .optional()?;
        value
            .map(|s| serde_json::from_str(&s).map_err(Into::into))
            .transpose()
    }
    pub fn set_preference(&mut self, key: &str, value: &impl Serialize) -> DataResult<()> {
        self.connection.execute("INSERT INTO preferences(key,value_json) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json", params![key,encode(value)?])?;
        Ok(())
    }
    /// Own application data only. The caller must keep this path outside scan roots.
    pub fn open(path: &Path) -> DataResult<Self> {
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let app: i64 = connection.pragma_query_value(None, "application_id", |r| r.get(0))?;
        if version > VERSION || (app != 0 && app != APPLICATION_ID) {
            return Err("unsupported database version or application".into());
        }
        if version == 0 && app == 0 {
            let tables: i64 = connection.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )?;
            if tables != 0 {
                return Err("refusing to migrate an unrelated database".into());
            }
            let transaction = connection.transaction()?;
            transaction.execute_batch(include_str!("../migrations/0001_initial.sql"))?;
            transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
            transaction.commit()?;
        } else if !(1..=VERSION).contains(&version) || app != APPLICATION_ID {
            return Err("unsupported database version or application".into());
        }
        if version <= 1 {
            let transaction = connection.transaction()?;
            transaction.execute_batch(include_str!("../migrations/0002_storage_settings.sql"))?;
            transaction.commit()?;
        }
        Ok(Self { connection })
    }

    pub fn read_only(path: &Path) -> DataResult<Self> {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        connection.busy_timeout(Duration::from_secs(5))?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let app: i64 = connection.pragma_query_value(None, "application_id", |r| r.get(0))?;
        if !(1..=VERSION).contains(&version) || app != APPLICATION_ID {
            return Err("unsupported database version or application".into());
        }
        Ok(Self { connection })
    }

    pub fn save(&mut self, scan: &ScanResult) -> DataResult<()> {
        if !(1..=2).contains(&scan.schema_version) {
            return Err("unsupported result schema".into());
        }
        let tx = self.connection.transaction()?;
        tx.execute(
            "INSERT INTO scans VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                scan.id,
                scan.started_at,
                scan.completed_at,
                encode(&scan.status)?,
                scan.schema_version,
                signed(scan.total_files)?,
                scan.total_bytes.to_string(),
                scan.duplicate_bytes.to_string(),
                scan.potential_savings.to_string(),
                scan.savings_complete,
                encode(&scan.stats)?,
                encode(&scan.settings)?
            ],
        )?;
        for (kind, roots) in [
            ("requested", &scan.requested_roots),
            ("effective", &scan.roots),
        ] {
            for (index, root) in roots.iter().enumerate() {
                tx.execute(
                    "INSERT INTO roots VALUES (?1,?2,?3,?4)",
                    params![scan.id, kind, index as i64, encode(root)?],
                )?;
            }
        }
        for (index, directory) in scan.directories.iter().enumerate() {
            tx.execute(
                "INSERT INTO directories VALUES (?1,?2,?3)",
                params![scan.id, index as i64, encode(directory)?],
            )?;
        }
        for file in &scan.files {
            tx.execute(
                "INSERT INTO files VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    scan.id,
                    signed(file.id)?,
                    encode(&file.path)?,
                    encode(&file.name)?,
                    file.size.to_string(),
                    file.modified_at,
                    encode_option(&file.filesystem_identity)?,
                    file.partial_hash,
                    file.full_hash,
                    encode(&file.status)?,
                    encode_option(&file.error)?,
                    encode(&file.storage)?
                ],
            )?;
        }
        for group in &scan.duplicate_groups {
            tx.execute(
                "INSERT INTO duplicate_groups VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    scan.id,
                    signed(group.id)?,
                    group.size.to_string(),
                    group.full_hash,
                    group.verification,
                    signed(group.copy_count)?,
                    group.physical_copy_count.map(signed).transpose()?,
                    group.duplicate_bytes.to_string(),
                    group.potential_savings.map(|n| n.to_string())
                ],
            )?;
            for file_id in &group.file_ids {
                tx.execute(
                    "INSERT INTO group_files VALUES (?1,?2,?3)",
                    params![scan.id, signed(group.id)?, signed(*file_id)?],
                )?;
            }
        }
        for (index, error) in scan.errors.iter().enumerate() {
            tx.execute(
                "INSERT INTO scan_errors VALUES (?1,?2,?3)",
                params![scan.id, index as i64, encode(error)?],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn load(&self, id: Option<&str>) -> DataResult<Option<ScanResult>> {
        let id = match id {
            Some(id) => id.to_owned(),
            None => match self
                .connection
                .query_row(
                    "SELECT id FROM scans ORDER BY rowid DESC LIMIT 1",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .optional()?
            {
                Some(id) => id,
                None => return Ok(None),
            },
        };
        let scan = self
            .connection
            .query_row("SELECT * FROM scans WHERE id=?1", [&id], |r| {
                Ok(ScanResult {
                    schema_version: r.get("schema_version")?,
                    settings: json_or_default(r, "settings_json")?,
                    id: r.get("id")?,
                    requested_roots: Vec::new(),
                    roots: Vec::new(),
                    directories: Vec::new(),
                    started_at: r.get("started_at")?,
                    completed_at: r.get("completed_at")?,
                    status: json(r, "status")?,
                    total_files: integer(r, "total_files")?,
                    total_bytes: number(r, "total_bytes")?,
                    duplicate_bytes: number(r, "duplicate_bytes")?,
                    potential_savings: number(r, "potential_savings")?,
                    savings_complete: r.get("savings_complete")?,
                    files: Vec::new(),
                    duplicate_groups: Vec::new(),
                    errors: Vec::new(),
                    stats: json(r, "stats_json")?,
                })
            })
            .optional()?;
        let Some(mut scan) = scan else {
            return Ok(None);
        };
        for (kind, roots) in [
            ("requested", &mut scan.requested_roots),
            ("effective", &mut scan.roots),
        ] {
            let mut statement = self.connection.prepare(
                "SELECT path_json FROM roots WHERE scan_id=?1 AND kind=?2 ORDER BY ordinal",
            )?;
            *roots = statement
                .query_map(params![id, kind], |r| json(r, "path_json"))?
                .collect::<Result<_, _>>()?;
        }
        let mut statement = self
            .connection
            .prepare("SELECT path_json FROM directories WHERE scan_id=?1 ORDER BY ordinal")?;
        scan.directories = statement
            .query_map([&id], |r| json(r, "path_json"))?
            .collect::<Result<_, _>>()?;
        let mut statement = self
            .connection
            .prepare("SELECT * FROM files WHERE scan_id=?1 ORDER BY id")?;
        scan.files = statement
            .query_map([&id], |r| {
                Ok(FileEntry {
                    id: integer(r, "id")?,
                    path: json(r, "path_json")?,
                    name: json(r, "name_json")?,
                    size: number(r, "size")?,
                    storage: json_or_default(r, "storage_json")?,
                    modified_at: r.get("modified_at")?,
                    filesystem_identity: optional_json(r, "identity_json")?,
                    partial_hash: r.get("partial_hash")?,
                    full_hash: r.get("full_hash")?,
                    status: json(r, "status")?,
                    error: optional_json(r, "error_json")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        let mut statement = self
            .connection
            .prepare("SELECT * FROM duplicate_groups WHERE scan_id=?1 ORDER BY id")?;
        scan.duplicate_groups = statement
            .query_map([&id], |r| {
                Ok(DuplicateGroup {
                    id: integer(r, "id")?,
                    size: number(r, "size")?,
                    full_hash: r.get("full_hash")?,
                    verification: r.get("verification")?,
                    file_ids: Vec::new(),
                    copy_count: integer(r, "copy_count")?,
                    physical_copy_count: optional_integer(r, "physical_copy_count")?,
                    duplicate_bytes: number(r, "duplicate_bytes")?,
                    potential_savings: optional_number(r, "potential_savings")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        for group in &mut scan.duplicate_groups {
            let mut statement = self.connection.prepare(
                "SELECT file_id FROM group_files WHERE scan_id=?1 AND group_id=?2 ORDER BY file_id",
            )?;
            group.file_ids = statement
                .query_map(params![id, signed(group.id)?], |r| integer(r, "file_id"))?
                .collect::<Result<_, _>>()?;
        }
        let mut statement = self
            .connection
            .prepare("SELECT issue_json FROM scan_errors WHERE scan_id=?1 ORDER BY ordinal")?;
        scan.errors = statement
            .query_map([&id], |r| json(r, "issue_json"))?
            .collect::<Result<_, _>>()?;
        Ok(Some(scan))
    }
}

fn json_or_default<T: DeserializeOwned + Default>(
    row: &Row<'_>,
    name: &str,
) -> rusqlite::Result<T> {
    match row.as_ref().column_index(name) {
        Ok(_) => json(row, name),
        Err(rusqlite::Error::InvalidColumnName(_)) => Ok(T::default()),
        Err(error) => Err(error),
    }
}

fn encode(value: &impl Serialize) -> DataResult<String> {
    Ok(serde_json::to_string(value)?)
}
fn encode_option<T: Serialize>(value: &Option<T>) -> DataResult<Option<String>> {
    value.as_ref().map(encode).transpose()
}
fn conversion(error: impl Error + Send + Sync + 'static) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(error))
}

fn signed(value: u64) -> DataResult<i64> {
    Ok(i64::try_from(value)?)
}
fn integer(row: &Row<'_>, name: &str) -> rusqlite::Result<u64> {
    u64::try_from(row.get::<_, i64>(name)?).map_err(conversion)
}
fn optional_integer(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<u64>> {
    row.get::<_, Option<i64>>(name)?
        .map(|v| u64::try_from(v).map_err(conversion))
        .transpose()
}
fn json<T: DeserializeOwned>(row: &Row<'_>, name: &str) -> rusqlite::Result<T> {
    serde_json::from_str(&row.get::<_, String>(name)?).map_err(conversion)
}
fn optional_json<T: DeserializeOwned>(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<T>> {
    row.get::<_, Option<String>>(name)?
        .map(|s| serde_json::from_str(&s).map_err(conversion))
        .transpose()
}
fn number(row: &Row<'_>, name: &str) -> rusqlite::Result<u64> {
    row.get::<_, String>(name)?.parse().map_err(conversion)
}
fn optional_number(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<u64>> {
    row.get::<_, Option<String>>(name)?
        .map(|s| s.parse().map_err(conversion))
        .transpose()
}
