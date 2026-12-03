use dh_core::*;
use std::fs;

#[test]
fn minimum_hash_size_retains_storage_and_exclusions_are_component_based() {
    let root = tempfile::tempdir().unwrap();
    for folder in ["skip", "skip-sibling"] {
        fs::create_dir(root.path().join(folder)).unwrap();
    }
    fs::write(root.path().join("a"), b"same").unwrap();
    fs::write(root.path().join("b"), b"same").unwrap();
    fs::write(root.path().join("skip/hidden"), b"skip").unwrap();
    fs::write(root.path().join("skip-sibling/retained"), b"same").unwrap();
    let mut options = ScanOptions::new(vec![root.path().into()]);
    options.excluded_paths.push(root.path().join("skip"));
    options.min_duplicate_size = 5;
    let scan = scan(&options, &ScanControl::default()).unwrap();
    assert_eq!(scan.total_files, 3);
    assert_eq!(scan.total_bytes, 12);
    assert_eq!(scan.stats.bytes_read, 0);
    assert!(scan.duplicate_groups.is_empty());
    assert!(
        scan.files
            .iter()
            .all(|f| f.status == FileStatus::BelowMinimum)
    );
    assert_eq!(scan.settings.min_duplicate_size, 5);
    assert_eq!(scan.settings.excluded_paths.len(), 1);
}

#[test]
fn hardlink_alias_option_preserves_locations_and_avoids_rehashing_aliases() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), b"same").unwrap();
    fs::hard_link(root.path().join("a"), root.path().join("b")).unwrap();
    fs::write(root.path().join("c"), b"same").unwrap();
    let mut options = ScanOptions::new(vec![root.path().into()]);
    options.ignore_hardlink_aliases = true;
    let result = scan(&options, &ScanControl::default()).unwrap();
    assert_eq!(result.total_files, 3);
    assert_eq!(result.total_bytes, 12);
    assert_eq!(result.duplicate_groups[0].copy_count, 2);
    assert_eq!(result.duplicate_groups[0].potential_savings, Some(4));
    assert_eq!(
        result
            .files
            .iter()
            .filter(|f| f.status == FileStatus::HardlinkAlias)
            .count(),
        1
    );
    assert_eq!(result.stats.full_hashed, 2);
}

#[test]
#[cfg(unix)]
fn sparse_allocation_is_measured_instead_of_invented_from_logical_size() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("sparse");
    fs::File::create(&path)
        .unwrap()
        .set_len(64 * 1024 * 1024)
        .unwrap();
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let file = &result.files[0];
    assert_eq!(file.size, 64 * 1024 * 1024);
    assert!(file.storage.allocated_size.unwrap() < file.size);
    assert_eq!(file.storage.compressed, None);
}

#[test]
fn legacy_json_defaults_storage_and_scan_settings_without_claiming_zero_allocation() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), b"x").unwrap();
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut value = serde_json::to_value(result).unwrap();
    value["schema_version"] = 1.into();
    value.as_object_mut().unwrap().remove("settings");
    value["files"][0].as_object_mut().unwrap().remove("storage");
    let legacy: ScanResult = serde_json::from_value(value).unwrap();
    assert_eq!(legacy.settings, ScanSettings::default());
    assert_eq!(legacy.files[0].storage.allocated_size, None);
}
