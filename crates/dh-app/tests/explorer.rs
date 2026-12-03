use dh_app::*;
use dh_core::*;
use std::fs;

fn fixture() -> (tempfile::TempDir, ScanResult) {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("folder")).unwrap();
    fs::create_dir(root.path().join("empty")).unwrap();
    fs::write(root.path().join("unique.TXT"), vec![3; 100]).unwrap();
    fs::write(root.path().join("folder/a.zip"), b"same").unwrap();
    fs::hard_link(
        root.path().join("folder/a.zip"),
        root.path().join("alias.zip"),
    )
    .unwrap();
    fs::write(root.path().join("copy.zip"), b"same").unwrap();
    fs::write(root.path().join("zero"), b"").unwrap();
    let mut result = scan(
        &ScanOptions::new(vec![root.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    for file in &mut result.files {
        file.storage.allocated_size = Some(if file.size == 0 { 0 } else { 4096 });
    }
    (root, result)
}

#[test]
fn explorer_ranks_unique_files_counts_directories_and_deduplicates_physical_scope() {
    let (_root, scan) = fixture();
    let view = ScanIndex::new(&scan)
        .unwrap()
        .explorer(ExplorerOptions::default())
        .unwrap();
    assert_eq!(view.largest[0].node.label, "unique.TXT");
    assert_eq!(view.directory.node.total_size, 112);
    assert_eq!(view.directory.node.file_count, 5);
    assert_eq!(view.directory.directory_count, 3); // scanned root, folder, empty
    assert_eq!(view.directory.allocation.known_bytes, 3 * 4096);
    assert!(view.directory.allocation.complete);
    let root = &view.children[0];
    assert_eq!(root.share, 1.0);
    let sub = ScanIndex::new(&scan)
        .unwrap()
        .explorer(ExplorerOptions {
            directory_id: root.node.id.clone(),
            ..ExplorerOptions::default()
        })
        .unwrap();
    assert_eq!(sub.directory.directory_count, 2);
    assert_eq!(
        sub.children
            .iter()
            .find(|e| e.node.label == "folder")
            .unwrap()
            .share,
        4.0 / 112.0
    );
}

#[test]
fn general_queries_find_unique_empty_and_wildcard_matches_without_source_access() {
    let (root, scan) = fixture();
    root.close().unwrap();
    let index = ScanIndex::new(&scan).unwrap();
    let query = FileQuery {
        wildcard: Some("uni?ue.*".into()),
        extension: Some(".txt".into()),
        min_size: 100,
        max_size: Some(100),
        ..FileQuery::default()
    };
    let view = index
        .explorer(ExplorerOptions {
            query,
            ..ExplorerOptions::default()
        })
        .unwrap();
    assert_eq!(view.match_count, 1);
    assert_eq!(view.matches[0].node.label, "unique.TXT");
    let view = index
        .explorer(ExplorerOptions {
            query: FileQuery {
                empty_directories: true,
                ..FileQuery::default()
            },
            ..ExplorerOptions::default()
        })
        .unwrap();
    assert_eq!(view.match_count, 1);
    assert_eq!(view.matches[0].node.label, "empty");
    let view = index
        .explorer(ExplorerOptions {
            query: FileQuery {
                empty_files: true,
                ..FileQuery::default()
            },
            ..ExplorerOptions::default()
        })
        .unwrap();
    assert_eq!(view.match_count, 1);
    assert_eq!(view.matches[0].node.label, "zero");
    assert!(
        index
            .explorer(ExplorerOptions {
                query: FileQuery {
                    min_size: 10,
                    max_size: Some(9),
                    ..FileQuery::default()
                },
                ..ExplorerOptions::default()
            })
            .is_err()
    );
}

#[test]
fn categories_partition_logical_bytes_and_age_boundaries_use_a_fixed_reference() {
    let (_root, mut scan) = fixture();
    let day = 86_400_000_000_000_i128;
    for (file, time) in scan.files.iter_mut().zip([
        Some(1),
        Some(-30 * day),
        Some(-365 * day),
        Some(-1095 * day),
        None,
    ]) {
        file.modified_at = time.map(|n| n.to_string());
    }
    let view = ScanIndex::new(&scan)
        .unwrap()
        .explorer(ExplorerOptions {
            as_of: Some("0".into()),
            ..ExplorerOptions::default()
        })
        .unwrap();
    for stats in [&view.by_type, &view.by_extension, &view.by_age] {
        assert_eq!(
            stats.iter().map(|s| s.logical_bytes).sum::<u64>(),
            scan.total_bytes
        );
        assert_eq!(stats.iter().map(|s| s.file_count).sum::<u64>(), 5);
    }
    for key in [
        "future",
        "days_30_365",
        "years_1_3",
        "years_3_plus",
        "unknown",
    ] {
        assert_eq!(
            view.by_age
                .iter()
                .find(|s| s.key == key)
                .unwrap()
                .file_count,
            1
        );
    }
    assert_eq!(view.as_of, "0");
}

#[test]
fn unknown_allocation_is_a_subtotal_and_always_sorts_last() {
    let (_root, mut scan) = fixture();
    scan.files
        .iter_mut()
        .find(|f| f.name.display == "unique.TXT")
        .unwrap()
        .storage
        .allocated_size = None;
    let index = ScanIndex::new(&scan).unwrap();
    for ascending in [false, true] {
        let view = index
            .explorer(ExplorerOptions {
                sort: ExplorerSort::Allocated,
                ascending,
                ..ExplorerOptions::default()
            })
            .unwrap();
        assert!(!view.directory.allocation.complete);
        assert_eq!(view.directory.allocation.known_bytes, 8192);
        assert_eq!(view.matches.last().unwrap().node.label, "unique.TXT");
    }
}

#[test]
fn file_allocation_remains_known_when_scope_cannot_deduplicate_an_unknown_identity() {
    let (_root, mut scan) = fixture();
    scan.files
        .iter_mut()
        .find(|f| f.name.display == "unique.TXT")
        .unwrap()
        .filesystem_identity = None;
    let view = ScanIndex::new(&scan)
        .unwrap()
        .explorer(ExplorerOptions::default())
        .unwrap();
    assert!(!view.directory.allocation.complete);
    let unique = view
        .matches
        .iter()
        .find(|e| e.node.label == "unique.TXT")
        .unwrap();
    assert!(unique.allocation.complete);
    assert_eq!(unique.allocation.known_bytes, 4096);
    for (i, node) in view.tree.iter().enumerate().skip(1) {
        assert!(
            view.tree[..i]
                .iter()
                .any(|parent| Some(&parent.node.id) == node.node.parent_id.as_ref())
        );
        assert!((0.0..=1.0).contains(&node.share));
    }
}
