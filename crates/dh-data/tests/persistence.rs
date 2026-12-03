use dh_core::*;
use dh_data::Database;
use rusqlite::Connection;
use std::fs;

fn sample(root: &std::path::Path) -> ScanResult {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("a"), b"same").unwrap();
    fs::write(root.join("b"), b"same").unwrap();
    scan(
        &ScanOptions::new(vec![root.into()]),
        &ScanControl::default(),
    )
    .unwrap()
}

#[test]
fn legacy_database_load_is_readonly_and_migration_preserves_old_scans() {
    let dir = tempfile::tempdir().unwrap();
    let result = sample(&dir.path().join("source"));
    let path = dir.path().join("legacy.sqlite");
    Database::open(&path).unwrap().save(&result).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("ALTER TABLE scans DROP COLUMN settings_json; ALTER TABLE files DROP COLUMN storage_json; UPDATE scans SET schema_version=1; PRAGMA user_version=1;").unwrap();
    drop(connection);
    let before = fs::read(&path).unwrap();
    let legacy = Database::read_only(&path)
        .unwrap()
        .load(None)
        .unwrap()
        .unwrap();
    assert_eq!(legacy.schema_version, 1);
    assert!(
        legacy
            .files
            .iter()
            .all(|f| f.storage.allocated_size.is_none())
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    let mut store = Database::open(&path).unwrap();
    assert_eq!(store.load(None).unwrap(), Some(legacy));
    let mut next = result.clone();
    next.id.push_str("-next");
    store.save(&next).unwrap();
    assert_eq!(store.load(None).unwrap(), Some(next));
}

#[test]
fn scan_roundtrips_through_normalised_tables_and_readonly_report() {
    let dir = tempfile::tempdir().unwrap();
    let result = sample(&dir.path().join("source"));
    let path = dir.path().join("scans.sqlite");
    let mut database = Database::open(&path).unwrap();
    database.save(&result).unwrap();
    drop(database);
    let before = fs::read(&path).unwrap();
    assert_eq!(
        Database::read_only(&path).unwrap().load(None).unwrap(),
        Some(result.clone())
    );
    assert_eq!(
        Database::read_only(&path)
            .unwrap()
            .load(Some(&result.id))
            .unwrap(),
        Some(result)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM files", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM group_files", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[test]
fn latest_is_insertion_order_and_id_lookup_is_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = sample(&dir.path().join("source"));
    first.started_at = "999".into();
    let mut second = first.clone();
    second.id = "second".into();
    second.started_at = "1".into();
    let mut database = Database::open(&dir.path().join("scans.sqlite")).unwrap();
    assert!(database.load(None).unwrap().is_none());
    database.save(&first).unwrap();
    database.save(&second).unwrap();
    assert_eq!(database.load(None).unwrap(), Some(second));
    assert_eq!(database.load(Some(&first.id)).unwrap(), Some(first));
    assert!(database.load(Some("missing")).unwrap().is_none());
}

#[test]
fn failed_transaction_leaves_no_partial_scan() {
    let dir = tempfile::tempdir().unwrap();
    let good = sample(&dir.path().join("source"));
    let mut broken = good.clone();
    broken.id = "broken".into();
    broken.duplicate_groups[0].file_ids.push(999999);
    let mut database = Database::open(&dir.path().join("scans.sqlite")).unwrap();
    database.save(&good).unwrap();
    assert!(database.save(&broken).is_err());
    assert!(database.load(Some("broken")).unwrap().is_none());
    assert_eq!(database.load(None).unwrap(), Some(good));
}

#[test]
fn partial_and_cancelled_runs_roundtrip_without_becoming_complete() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    let mut result = sample(&root);
    result.status = ScanStatus::Partial;
    result.errors.push(ScanIssue {
        path: NativePath::new(&root.join("missing")),
        kind: IssueKind::Io,
        detail: "synthetic error".into(),
    });
    let mut database = Database::open(&dir.path().join("scans.sqlite")).unwrap();
    database.save(&result).unwrap();
    assert_eq!(database.load(None).unwrap(), Some(result));
    let token = ScanControl::default();
    token.cancel();
    let cancelled = scan(&ScanOptions::new(vec![root]), &token).unwrap();
    database.save(&cancelled).unwrap();
    assert_eq!(database.load(None).unwrap(), Some(cancelled));
}

#[test]
fn unsupported_versions_are_rejected_without_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("future.sqlite");
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("PRAGMA user_version=99;").unwrap();
    drop(connection);
    let before = fs::read(&path).unwrap();
    assert!(Database::open(&path).is_err());
    assert!(Database::read_only(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn unrelated_database_is_not_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.sqlite");
    let connection = Connection::open(&path).unwrap();
    connection
        .execute_batch("CREATE TABLE user_data (id INTEGER);")
        .unwrap();
    drop(connection);
    let before = fs::read(&path).unwrap();
    assert!(Database::open(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn missing_report_database_is_never_created() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.sqlite");
    assert!(Database::read_only(&path).is_err());
    assert!(!path.exists());
}

#[test]
fn unsigned_byte_metrics_are_not_truncated_to_sqlite_signed_integers() {
    let dir = tempfile::tempdir().unwrap();
    let mut result = sample(&dir.path().join("source"));
    result.total_bytes = u64::MAX;
    result.files[0].size = u64::MAX;
    let mut database = Database::open(&dir.path().join("scans.sqlite")).unwrap();
    database.save(&result).unwrap();
    assert_eq!(database.load(None).unwrap(), Some(result));
}

#[cfg(unix)]
#[test]
fn native_non_utf8_paths_survive_persistence() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    fs::create_dir(&root).unwrap();
    fs::write(root.join(OsString::from_vec(vec![0xff])), b"same").unwrap();
    fs::write(root.join("copy"), b"same").unwrap();
    let result = scan(&ScanOptions::new(vec![root]), &ScanControl::default()).unwrap();
    let mut database = Database::open(&dir.path().join("scans.sqlite")).unwrap();
    database.save(&result).unwrap();
    assert_eq!(database.load(None).unwrap(), Some(result));
}
