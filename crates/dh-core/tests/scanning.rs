use dh_core::*;
use std::{
    fs,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
use tempfile::TempDir;

fn write(root: &Path, name: &str, bytes: &[u8]) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn run(root: &Path) -> ScanResult {
    scan(
        &ScanOptions::new(vec![root.into()]),
        &ScanControl::default(),
    )
    .unwrap()
}
fn fixture() -> TempDir {
    tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap()
}

fn modify_detectably(path: &Path, bytes: &[u8]) {
    let modified = fs::metadata(path).unwrap().modified().unwrap();
    fs::write(path, bytes).unwrap();
    // Do not rely on scheduler timing or filesystem timestamp granularity.
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(modified + std::time::Duration::from_secs(2))
        .unwrap();
}

#[test]
fn application_state_subtree_is_not_scanned_or_counted() {
    let dir = fixture();
    write(dir.path(), "documents/a", b"same");
    write(dir.path(), "documents/b", b"same");
    write(dir.path(), "state/nested/db.sqlite", b"same");
    let mut options = ScanOptions::new(vec![dir.path().into()]);
    options.excluded_paths = vec![dir.path().join("state")];
    let result = scan(&options, &ScanControl::default()).unwrap();
    assert_eq!(result.total_files, 2);
    assert_eq!(result.duplicate_groups[0].copy_count, 2);
    assert!(
        result
            .files
            .iter()
            .all(|f| !f.path.display.contains("state"))
    );
    assert_eq!(
        fs::read(dir.path().join("state/nested/db.sqlite")).unwrap(),
        b"same"
    );
}

#[test]
fn groups_renamed_copies_and_separates_metrics() {
    let dir = fixture();
    write(dir.path(), "a.txt", b"same");
    write(dir.path(), "nested/b.bin", b"same");
    write(dir.path(), "unique", b"other length");
    let result = run(dir.path());
    assert_eq!(result.status, ScanStatus::Complete);
    assert_eq!(result.total_files, 3);
    assert_eq!(result.total_bytes, 20);
    assert_eq!(result.duplicate_bytes, 8);
    assert_eq!(result.potential_savings, 4);
    assert_eq!(result.duplicate_groups.len(), 1);
    assert_eq!(result.duplicate_groups[0].copy_count, 2);
    assert_eq!(result.duplicate_groups[0].physical_copy_count, Some(2));
    assert_eq!(
        result.duplicate_groups[0].full_hash,
        blake3::hash(b"same").to_hex().to_string()
    );
    assert_eq!(result.stats.partial_hashed, 2);
    assert_eq!(result.stats.full_hashed, 2);
    assert_eq!(result.stats.bytes_read, 16);
    assert!(
        result
            .files
            .iter()
            .find(|f| f.name.display == "unique")
            .unwrap()
            .full_hash
            .is_none()
    );
}

#[test]
fn equal_sizes_with_different_contents_stop_after_partial_hash() {
    let dir = fixture();
    write(dir.path(), "a", b"abcd");
    write(dir.path(), "b", b"efgh");
    let result = run(dir.path());
    assert!(result.duplicate_groups.is_empty());
    assert_eq!(result.stats.partial_hashed, 2);
    assert_eq!(result.stats.full_hashed, 0);
    assert_eq!(result.stats.bytes_read, 8);
}

#[test]
fn matching_edges_do_not_substitute_for_full_hash() {
    let dir = fixture();
    let a = vec![7; 3 * 65536];
    let mut b = a.clone();
    b[65536] = 8;
    write(dir.path(), "a", &a);
    write(dir.path(), "b", &b);
    let result = run(dir.path());
    assert!(result.duplicate_groups.is_empty());
    assert_eq!(result.files[0].partial_hash, result.files[1].partial_hash);
    assert_ne!(result.files[0].full_hash, result.files[1].full_hash);
    assert_eq!(result.stats.bytes_read, (2 * (2 * 65536 + a.len())) as u64);
}

#[test]
fn small_boundary_files_are_sampled_once_and_empty_files_save_nothing() {
    for size in [0, 1, 65536, 65537, 131072] {
        let dir = fixture();
        let bytes = vec![3; size];
        write(dir.path(), "a", &bytes);
        write(dir.path(), "b", &bytes);
        let result = run(dir.path());
        assert_eq!(result.duplicate_groups.len(), 1);
        assert_eq!(result.stats.bytes_read, (size * 4) as u64);
        assert_eq!(result.potential_savings, size as u64);
    }
}

#[test]
fn hardlink_aliases_are_visible_but_not_independent_copies() {
    let dir = fixture();
    write(dir.path(), "a", b"copy");
    fs::hard_link(dir.path().join("a"), dir.path().join("alias")).unwrap();
    write(dir.path(), "b", b"copy");
    let result = run(dir.path());
    let group = &result.duplicate_groups[0];
    assert_eq!(group.copy_count, 3);
    assert_eq!(group.physical_copy_count, Some(2));
    assert_eq!(result.duplicate_bytes, 12);
    assert_eq!(result.potential_savings, 4);
    fs::remove_file(dir.path().join("b")).unwrap();
    assert_eq!(run(dir.path()).potential_savings, 0);
}

#[test]
fn roots_are_disjoint_deduplicated_and_deterministic() {
    let dir = fixture();
    write(dir.path(), "nested/a", b"same");
    write(dir.path(), "b", b"same");
    let result = scan(
        &ScanOptions::new(vec![
            dir.path().join("nested"),
            dir.path().into(),
            dir.path().into(),
        ]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.roots.len(), 1);
    assert_eq!(result.requested_roots.len(), 3);
    assert_eq!(result.total_files, 2);
    let mut options = ScanOptions::new(vec![dir.path().into()]);
    options.workers = 1;
    let sequential = scan(&options, &ScanControl::default()).unwrap();
    assert_eq!(result.files, sequential.files);
    assert_eq!(result.duplicate_groups, sequential.duplicate_groups);
}

#[test]
fn multiple_disjoint_roots_find_cross_root_duplicates() {
    let a = fixture();
    let b = fixture();
    write(a.path(), "one", b"x");
    write(b.path(), "two", b"x");
    let result = scan(
        &ScanOptions::new(vec![a.path().into(), b.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.roots.len(), 2);
    assert_eq!(result.duplicate_groups.len(), 1);
}

#[test]
fn invalid_roots_and_options_have_explicit_failures() {
    let dir = fixture();
    assert!(matches!(
        scan(&ScanOptions::new(vec![]), &ScanControl::default()),
        Err(ScanError::InvalidOptions)
    ));
    assert!(matches!(
        scan(
            &ScanOptions::new(vec![dir.path().join("missing")]),
            &ScanControl::default()
        ),
        Err(ScanError::NoValidRoots(_))
    ));
    let mut options = ScanOptions::new(vec![dir.path().into()]);
    options.workers = 0;
    assert!(matches!(
        scan(&options, &ScanControl::default()),
        Err(ScanError::InvalidOptions)
    ));
    options.workers = 65;
    assert!(matches!(
        scan(&options, &ScanControl::default()),
        Err(ScanError::InvalidOptions)
    ));
}

#[test]
fn invalid_root_does_not_discard_valid_root() {
    let dir = fixture();
    write(dir.path(), "a", b"a");
    let result = scan(
        &ScanOptions::new(vec![dir.path().into(), dir.path().join("missing")]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.status, ScanStatus::Partial);
    assert_eq!(result.total_files, 1);
    assert_eq!(result.errors[0].kind, IssueKind::InvalidRoot);
}

#[test]
fn empty_directories_are_retained() {
    let dir = fixture();
    fs::create_dir_all(dir.path().join("empty/nested")).unwrap();
    let result = run(dir.path());
    assert_eq!(result.total_files, 0);
    assert_eq!(result.directories.len(), 3);
    assert_eq!(result.status, ScanStatus::Complete);
}

#[test]
fn readable_source_contents_and_structure_are_unchanged() {
    let dir = fixture();
    write(dir.path(), "a", b"same");
    write(dir.path(), "nested/b", b"same");
    let before_a = fs::read(dir.path().join("a")).unwrap();
    let before_b = fs::read(dir.path().join("nested/b")).unwrap();
    let before = fs::metadata(dir.path().join("a"))
        .unwrap()
        .modified()
        .unwrap();
    let result = run(dir.path());
    assert_eq!(fs::read(dir.path().join("a")).unwrap(), before_a);
    assert_eq!(fs::read(dir.path().join("nested/b")).unwrap(), before_b);
    assert_eq!(
        fs::metadata(dir.path().join("a"))
            .unwrap()
            .modified()
            .unwrap(),
        before
    );
    assert_eq!(result.total_files, 2);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[cfg(unix)]
#[test]
fn symlinks_loops_and_link_roots_are_not_followed() {
    use std::os::unix::fs::symlink;
    let dir = fixture();
    let outside = fixture();
    write(dir.path(), "a", b"same");
    write(outside.path(), "b", b"same");
    symlink(outside.path(), dir.path().join("outside")).unwrap();
    symlink(dir.path(), dir.path().join("loop")).unwrap();
    symlink(dir.path().join("a"), dir.path().join("alias")).unwrap();
    let result = run(dir.path());
    assert_eq!(result.total_files, 1);
    assert_eq!(result.stats.skipped_symlinks, 3);
    assert!(result.duplicate_groups.is_empty());
    assert!(matches!(
        scan(
            &ScanOptions::new(vec![dir.path().join("loop")]),
            &ScanControl::default()
        ),
        Err(ScanError::NoValidRoots(_))
    ));
    assert!(open_readonly(&dir.path().join("alias")).is_err());
}

#[cfg(unix)]
#[test]
fn unreadable_files_and_directories_produce_partial_results() {
    use std::os::unix::fs::PermissionsExt;
    let dir = fixture();
    write(dir.path(), "no-read", b"same");
    write(dir.path(), "good", b"same");
    write(dir.path(), "blocked/hidden", b"same");
    fs::set_permissions(
        dir.path().join("no-read"),
        fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    fs::set_permissions(
        dir.path().join("blocked"),
        fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    let result = run(dir.path());
    fs::set_permissions(
        dir.path().join("blocked"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    assert_eq!(result.status, ScanStatus::Partial);
    assert_eq!(result.errors.len(), 2);
    assert!(
        result
            .files
            .iter()
            .any(|f| f.status == FileStatus::Unreadable)
    );
    assert!(result.duplicate_groups.is_empty());
}

#[cfg(unix)]
#[test]
fn invalid_utf8_names_roundtrip_without_collisions() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let dir = fixture();
    for byte in [0xfe, 0xff] {
        fs::write(dir.path().join(OsString::from_vec(vec![byte])), b"same").unwrap();
    }
    let result = run(dir.path());
    assert_ne!(result.files[0].path.raw, result.files[1].path.raw);
    let encoded = serde_json::to_string(&result).unwrap();
    let decoded: ScanResult = serde_json::from_str(&encoded).unwrap();
    assert_eq!(result, decoded);
    for file in result.files {
        assert!(file.path.to_path_buf().unwrap().exists());
    }
}

#[test]
fn file_changes_during_full_hash_are_excluded() {
    let dir = fixture();
    write(dir.path(), "a", &vec![7; 200000]);
    write(dir.path(), "b", &vec![7; 200000]);
    let changed = Arc::new(AtomicBool::new(false));
    let marker = changed.clone();
    let target = dir.path().join("a");
    let control = ScanControl::with_observer(move |event| {
        if event.kind == EventKind::HashProgress
            && event.phase == ScanPhase::FullHash
            && event
                .path
                .as_ref()
                .is_some_and(|p| p.to_path_buf().unwrap() == target)
            && !marker.swap(true, Ordering::SeqCst)
        {
            modify_detectably(&target, &vec![9; 200000]);
        }
    });
    let result = scan(&ScanOptions::new(vec![dir.path().into()]), &control).unwrap();
    assert!(changed.load(Ordering::SeqCst));
    assert_eq!(result.status, ScanStatus::Partial);
    assert!(result.duplicate_groups.is_empty());
    assert!(
        result
            .files
            .iter()
            .any(|f| f.status == FileStatus::Changed && f.full_hash.is_none())
    );
}

#[test]
fn path_replacement_between_discovery_and_hash_is_excluded() {
    let dir = fixture();
    write(dir.path(), "a", b"same");
    write(dir.path(), "b", b"same");
    let target = dir.path().join("a");
    let marker = Arc::new(AtomicBool::new(false));
    let control = ScanControl::with_observer(move |event| {
        if event.kind == EventKind::HashStarted
            && event
                .path
                .as_ref()
                .is_some_and(|p| p.to_path_buf().unwrap() == target)
            && !marker.swap(true, Ordering::SeqCst)
        {
            fs::rename(&target, target.with_extension("old")).unwrap();
            fs::write(&target, b"same").unwrap();
        }
    });
    let result = scan(&ScanOptions::new(vec![dir.path().into()]), &control).unwrap();
    assert_eq!(result.status, ScanStatus::Partial);
    assert!(result.duplicate_groups.is_empty());
}

#[test]
fn late_changes_are_checked_before_grouping() {
    let dir = fixture();
    write(dir.path(), "a", b"same");
    write(dir.path(), "b", b"same");
    let path = dir.path().join("a");
    let control = ScanControl::with_observer(move |event| {
        if event.kind == EventKind::PhaseStarted && event.phase == ScanPhase::Finalizing {
            modify_detectably(&path, b"else");
        }
    });
    let result = scan(&ScanOptions::new(vec![dir.path().into()]), &control).unwrap();
    assert!(result.duplicate_groups.is_empty());
    assert_eq!(result.status, ScanStatus::Partial);
}

#[test]
fn cancellation_during_hashing_returns_no_unfinished_groups() {
    let dir = fixture();
    write(dir.path(), "a", &vec![1; 200000]);
    write(dir.path(), "b", &vec![1; 200000]);
    let cancellation = Arc::new(Mutex::new(None::<ScanControl>));
    let token = cancellation.clone();
    let control = ScanControl::with_observer(move |event| {
        if event.kind == EventKind::HashProgress {
            token.lock().unwrap().as_ref().unwrap().cancel();
        }
    });
    *cancellation.lock().unwrap() = Some(control.clone());
    let result = scan(&ScanOptions::new(vec![dir.path().into()]), &control).unwrap();
    assert_eq!(result.status, ScanStatus::Cancelled);
    assert!(result.duplicate_groups.is_empty());
    assert_eq!(result.potential_savings, 0);
    assert!(
        result
            .files
            .iter()
            .any(|f| f.status == FileStatus::Cancelled)
    );
}

#[test]
fn pre_cancelled_scan_is_controlled() {
    let dir = fixture();
    write(dir.path(), "a", b"sample");
    let control = ScanControl::default();
    control.cancel();
    assert_eq!(
        scan(&ScanOptions::new(vec![dir.path().into()]), &control)
            .unwrap()
            .status,
        ScanStatus::Cancelled
    );
}

#[test]
fn workers_and_open_file_operations_are_bounded() {
    let dir = fixture();
    for i in 0..24 {
        write(dir.path(), &i.to_string(), &vec![7; 200000]);
    }
    let active = Arc::new(AtomicUsize::new(0));
    let max = Arc::new(AtomicUsize::new(0));
    let current = active.clone();
    let peak = max.clone();
    let control = ScanControl::with_observer(move |event| match event.kind {
        EventKind::HashStarted => {
            let now = current.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
        }
        EventKind::HashFinished => {
            current.fetch_sub(1, Ordering::SeqCst);
        }
        _ => {}
    });
    let mut options = ScanOptions::new(vec![dir.path().into()]);
    options.workers = 8;
    options.max_open_files = 2;
    let result = scan(&options, &control).unwrap();
    assert_eq!(result.stats.workers, 2);
    assert!(max.load(Ordering::SeqCst) <= 2);
    assert_eq!(active.load(Ordering::SeqCst), 0);
    assert_eq!(result.duplicate_groups[0].physical_copy_count, Some(24));
}
