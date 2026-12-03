#![cfg(windows)]
use dh_core::*;
use std::{ffi::OsString, fs, os::windows::ffi::OsStringExt, process::Command};

#[test]
fn ordinary_file_allocation_is_not_its_unaligned_logical_length() {
    let root = tempfile::tempdir().unwrap();
    let bytes: Vec<_> = (0..65537).map(|i| (i * 37 + 13) as u8).collect();
    let path = root.path().join("unaligned.bin");
    fs::write(&path, &bytes).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .sync_all()
        .unwrap();
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let file = &result.files[0];
    assert_eq!(file.size, 65537);
    assert_eq!(file.storage.sparse, Some(false));
    assert_eq!(file.storage.compressed, Some(false));
    let allocated = file.storage.allocated_size.unwrap();
    assert!(
        allocated > file.size,
        "ordinary file allocation: {allocated}"
    );
    assert_eq!(allocated % 512, 0);
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn long_native_paths_scan_and_roundtrip_without_truncation() {
    let root = tempfile::tempdir().unwrap();
    let mut directory = fs::canonicalize(root.path()).unwrap();
    for _ in 0..12 {
        directory.push("long-synthetic-directory");
    }
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("copy.txt");
    fs::write(&path, b"same").unwrap();
    fs::write(root.path().join("original.txt"), b"same").unwrap();
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.total_files, 2);
    assert_eq!(result.duplicate_groups.len(), 1);
    let longest = result
        .files
        .iter()
        .max_by_key(|f| f.path.raw.len())
        .unwrap();
    assert!(longest.path.raw.len() > 520);
    assert_eq!(
        fs::read(longest.path.to_path_buf().unwrap()).unwrap(),
        b"same"
    );
}

#[test]
fn windows_native_utf16_names_keep_unpaired_surrogates_distinct() {
    let root = tempfile::tempdir().unwrap();
    for unit in [0xd800, 0xd801] {
        fs::write(root.path().join(OsString::from_wide(&[unit])), b"same").unwrap();
    }
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.total_files, 2);
    assert_ne!(result.files[0].path.raw, result.files[1].path.raw);
    for file in &result.files {
        assert_eq!(file.path.encoding, "windows_utf16le");
        assert_eq!(fs::read(file.path.to_path_buf().unwrap()).unwrap(), b"same");
    }
    assert_eq!(
        serde_json::from_str::<ScanResult>(&serde_json::to_string(&result).unwrap()).unwrap(),
        result
    );
}

#[test]
fn windows_junctions_and_reparse_roots_are_not_followed() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), b"same").unwrap();
    fs::write(outside.path().join("b"), b"same").unwrap();
    let junction = root.path().join("junction");
    let status = Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(&junction)
        .arg(outside.path())
        .status()
        .unwrap();
    assert!(
        status.success(),
        "The isolated Windows runner must support junctions"
    );
    assert!(path_without_links(&junction).is_err());
    assert!(path_without_links(&junction.join("b")).is_err());
    let result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.total_files, 1);
    assert_eq!(result.stats.skipped_symlinks, 1);
    assert!(scan(&ScanOptions::new(vec![junction]), &ScanControl::default()).is_err());
    assert_eq!(fs::read(outside.path().join("b")).unwrap(), b"same");
}

#[test]
fn windows_case_aliases_verbatim_and_overlapping_roots_are_deduplicated() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("nested")).unwrap();
    fs::write(root.path().join("nested/a.txt"), b"same").unwrap();
    let canonical = fs::canonicalize(root.path()).unwrap();
    let lower = canonical.to_string_lossy().to_lowercase();
    let result = scan(
        &ScanOptions::new(vec![
            root.path().into(),
            canonical,
            lower.into(),
            root.path().join("nested"),
        ]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.total_files, 1);
    assert_eq!(result.roots.len(), 1);
}
