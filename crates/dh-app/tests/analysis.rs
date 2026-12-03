use dh_app::*;
use dh_core::{NativePath, ScanControl, ScanOptions, ScanResult, scan};
use std::{fs, path::Path};

fn write(root: &Path, name: &str, bytes: &[u8]) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn fixture() -> (tempfile::TempDir, ScanResult) {
    let dir = tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap();
    for (name, bytes) in [
        ("downloads/a.TXT", b"same".as_slice()),
        ("backup/renamed.bin", b"same"),
        ("downloads/nested/tiny.txt", b"x"),
        ("backup/tiny-copy.TXT", b"x"),
        ("downloads/unique.bin", b"abcdefg"),
        ("downloads/empty-a", b""),
        ("backup/empty-b", b""),
    ] {
        write(dir.path(), name, bytes);
    }
    fs::create_dir(dir.path().join("downloads/empty-directory")).unwrap();
    let result = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    (dir, result)
}
fn session(scan: &ScanResult) -> AnalysisSession {
    AnalysisSession::new(ScanIndex::new(scan).unwrap())
}
fn file_id(scan: &ScanResult, suffix: &str) -> u64 {
    scan.files
        .iter()
        .find(|f| f.path.to_path_buf().unwrap().ends_with(suffix))
        .unwrap()
        .id
}
fn open(session: &mut AnalysisSession, path: &Path) {
    let id = session.index().directory_id(path).unwrap();
    session
        .navigate(NavigationAction::OpenDirectory { id })
        .unwrap();
}

#[test]
fn directory_aggregation_is_correct_and_includes_empty_directories() {
    let (dir, scan) = fixture();
    let index = ScanIndex::new(&scan).unwrap();
    let root = index.node(ROOT_ID).unwrap();
    assert_eq!(
        (
            root.file_count,
            root.total_size,
            root.duplicate_file_count,
            root.duplicate_bytes
        ),
        (7, 17, 6, 10)
    );
    let downloads = index
        .node(&index.directory_id(&dir.path().join("downloads")).unwrap())
        .unwrap();
    assert_eq!(
        (
            downloads.file_count,
            downloads.total_size,
            downloads.duplicate_file_count,
            downloads.duplicate_bytes
        ),
        (4, 12, 3, 5)
    );
    let empty = index
        .node(
            &index
                .directory_id(&dir.path().join("downloads/empty-directory"))
                .unwrap(),
        )
        .unwrap();
    assert_eq!(empty.file_count, 0);
    assert!((downloads.duplicate_ratio(VisualisationMode::Storage) - 5.0 / 12.0).abs() < 1e-12);
    assert_eq!(downloads.duplicate_ratio(VisualisationMode::Files), 0.75);
}

#[test]
fn directory_filter_keeps_all_external_copies_and_marks_matching_locations() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    open(&mut session, &dir.path().join("downloads"));
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 3);
    assert_eq!(view.duplicate_summary.location_count, 6);
    assert_eq!(view.duplicate_summary.matching_location_count, 3);
    assert_eq!(view.duplicate_summary.duplicate_bytes, 10);
    assert_eq!(view.directory.duplicate_bytes, 5);
    assert_eq!(view.duplicate_summary.known_potential_savings, 5);
    for group in view.duplicate_groups {
        assert_eq!(group.locations.len(), 2);
        assert_eq!(
            group
                .locations
                .iter()
                .filter(|f| f.in_scope && f.matches_filter)
                .count(),
            1
        );
    }
}

#[test]
fn combined_filters_must_match_the_same_copy() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    open(&mut session, &dir.path().join("downloads"));
    session
        .set_query(DuplicateQuery {
            search: "renamed".into(),
            extension: Some(".TXT".into()),
            ..DuplicateQuery::default()
        })
        .unwrap();
    assert!(
        session
            .view(ViewOptions::default())
            .unwrap()
            .duplicate_groups
            .is_empty()
    );
    session
        .set_query(DuplicateQuery {
            search: "A.TXT".into(),
            min_size: 2,
            extension: Some(" .TXT ".into()),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(view.duplicate_groups[0].group.size, 4);
    assert_eq!(view.duplicate_groups[0].locations.len(), 2);
    assert_eq!(view.query.extension.as_deref(), Some("txt"));
}

#[test]
fn search_matches_paths_case_insensitively_and_directory_matching_is_component_based() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    session
        .set_query(DuplicateQuery {
            search: format!("DOWNLOADS{}NESTED", std::path::MAIN_SEPARATOR),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(view.duplicate_groups[0].group.size, 1);
    assert!(
        session
            .index()
            .directory_id(&dir.path().join("download"))
            .is_err()
    );
}

#[test]
fn no_extension_filter_keeps_empty_file_groups_with_no_savings() {
    let (_, scan) = fixture();
    let mut session = session(&scan);
    session
        .set_query(DuplicateQuery {
            extension: Some(String::new()),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(view.duplicate_groups[0].group.size, 0);
    assert_eq!(view.duplicate_summary.known_potential_savings, 0);
}

#[test]
fn sorting_supports_all_keys_directions_and_stable_ties() {
    let (dir, _) = fixture();
    write(dir.path(), "extra/another-x", b"x");
    let scan = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut session = session(&scan);
    for sort in [GroupSort::Size, GroupSort::Copies, GroupSort::Savings] {
        for ascending in [false, true] {
            session
                .set_query(DuplicateQuery {
                    sort,
                    ascending,
                    ..DuplicateQuery::default()
                })
                .unwrap();
            let view = session.view(ViewOptions::default()).unwrap();
            let keys: Vec<_> = view
                .duplicate_groups
                .iter()
                .map(|g| match sort {
                    GroupSort::Size => g.group.size,
                    GroupSort::Copies => g.group.copy_count,
                    GroupSort::Savings => g.group.potential_savings.unwrap(),
                })
                .collect();
            assert!(keys.windows(2).all(|w| if ascending {
                w[0] <= w[1]
            } else {
                w[0] >= w[1]
            }));
            for pair in view.duplicate_groups.windows(2) {
                if pair[0].group.copy_count == pair[1].group.copy_count && sort == GroupSort::Copies
                {
                    assert!(pair[0].group.id < pair[1].group.id);
                }
            }
        }
    }
}

#[test]
fn unknown_savings_sort_last_in_both_directions() {
    let (_, mut scan) = fixture();
    scan.duplicate_groups[0].potential_savings = None;
    scan.savings_complete = false;
    let mut session = session(&scan);
    for ascending in [false, true] {
        session
            .set_query(DuplicateQuery {
                ascending,
                ..DuplicateQuery::default()
            })
            .unwrap();
        let view = session.view(ViewOptions::default()).unwrap();
        assert!(
            view.duplicate_groups
                .last()
                .unwrap()
                .group
                .potential_savings
                .is_none()
        );
        assert!(!view.duplicate_summary.savings_complete);
    }
}

#[test]
fn navigation_links_directory_list_file_reveal_and_breadcrumbs_without_resetting_filters() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    let id = session
        .index()
        .directory_id(&dir.path().join("downloads"))
        .unwrap();
    session
        .navigate(NavigationAction::ShowDuplicates {
            directory_id: id.clone(),
        })
        .unwrap();
    session
        .set_query(DuplicateQuery {
            extension: Some("txt".into()),
            sort: GroupSort::Copies,
            ..DuplicateQuery::default()
        })
        .unwrap();
    let query = session.query().clone();
    let outside_id = file_id(&scan, "backup/renamed.bin");
    session
        .navigate(NavigationAction::RevealFile {
            file_id: outside_id,
        })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.navigation.view, ViewKind::Treemap);
    assert_eq!(view.navigation.selected_file_id, Some(outside_id));
    assert!(view.navigation.selected_group_id.is_some());
    assert_eq!(
        view.directory.path.unwrap().to_path_buf().unwrap(),
        dir.path().join("backup")
    );
    assert_eq!(session.query(), &query);
    assert_eq!(view.breadcrumbs.first().unwrap().id, ROOT_ID);
    assert_eq!(view.breadcrumbs.last().unwrap().label, "backup");
    session.navigate(NavigationAction::Up).unwrap();
    assert_eq!(
        session
            .view(ViewOptions::default())
            .unwrap()
            .directory
            .path
            .unwrap()
            .to_path_buf()
            .unwrap(),
        dir.path()
    );
    session
        .navigate(NavigationAction::OpenDirectory { id })
        .unwrap();
    assert_eq!(session.navigation().view, ViewKind::Treemap);
}

#[test]
fn selecting_group_reveals_a_matching_scope_but_never_discards_filters() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    open(&mut session, &dir.path().join("downloads/empty-directory"));
    let group = scan
        .duplicate_groups
        .iter()
        .find(|g| g.size == 4)
        .unwrap()
        .id;
    session
        .set_query(DuplicateQuery {
            search: "renamed".into(),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let query = session.query().clone();
    session
        .navigate(NavigationAction::SelectGroup { group_id: group })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.navigation.view, ViewKind::Duplicates);
    assert_eq!(view.navigation.selected_group_id, Some(group));
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(session.query(), &query);
    session
        .set_query(DuplicateQuery {
            search: "nothing-matches".into(),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let before = session.navigation().clone();
    assert_eq!(
        session.navigate(NavigationAction::SelectGroup { group_id: group }),
        Err(AnalysisError::InvalidFilter)
    );
    assert_eq!(session.navigation(), &before);
}

#[test]
fn changing_list_filter_clears_only_a_now_hidden_selection() {
    let (_, scan) = fixture();
    let mut session = session(&scan);
    let group = scan
        .duplicate_groups
        .iter()
        .find(|g| g.size == 4)
        .unwrap()
        .id;
    session
        .navigate(NavigationAction::SelectGroup { group_id: group })
        .unwrap();
    session
        .set_query(DuplicateQuery {
            min_size: 100,
            ..DuplicateQuery::default()
        })
        .unwrap();
    assert_eq!(session.navigation().selected_group_id, None);
}

#[test]
fn invalid_navigation_and_filter_changes_leave_state_unchanged() {
    let (_, scan) = fixture();
    let mut session = session(&scan);
    let file_node = session
        .index()
        .file_node(scan.files[0].id)
        .unwrap()
        .id
        .clone();
    for action in [
        NavigationAction::OpenDirectory {
            id: "missing".into(),
        },
        NavigationAction::OpenDirectory { id: file_node },
        NavigationAction::RevealFile { file_id: u64::MAX },
        NavigationAction::SelectGroup { group_id: u64::MAX },
        NavigationAction::OpenOther { member_ids: vec![] },
        NavigationAction::OpenOther {
            member_ids: vec![ROOT_ID.into()],
        },
    ] {
        let before = session.navigation().clone();
        let query = session.query().clone();
        assert!(session.navigate(action).is_err());
        assert_eq!(session.navigation(), &before);
        assert_eq!(session.query(), &query);
    }
    let query = session.query().clone();
    assert_eq!(
        session.set_query(DuplicateQuery {
            extension: Some("bad/ext".into()),
            ..query.clone()
        }),
        Err(AnalysisError::InvalidFilter)
    );
    assert_eq!(session.query(), &query);
    session.navigate(NavigationAction::Up).unwrap();
    assert_eq!(session.navigation().directory_id, ROOT_ID);
}

#[test]
fn all_three_modes_use_the_same_hierarchy_and_correct_weights_and_colours() {
    let (dir, scan) = fixture();
    let mut session = session(&scan);
    open(&mut session, &dir.path().join("downloads"));
    for (mode, total) in [
        (VisualisationMode::Storage, 12),
        (VisualisationMode::Duplicates, 5),
        (VisualisationMode::Files, 4),
    ] {
        let view = session
            .view(ViewOptions {
                mode,
                ..ViewOptions::default()
            })
            .unwrap();
        assert_eq!(view.layout.total_weight, total);
        let unique = view
            .children
            .iter()
            .find(|n| n.label == "unique.bin")
            .unwrap();
        assert_eq!(unique.duplicate_ratio(mode), 0.0);
        let empty = view.children.iter().find(|n| n.label == "empty-a").unwrap();
        if mode == VisualisationMode::Files {
            assert!(view.layout.rectangles.iter().any(|r| r.target
                == LayoutTarget::Node {
                    id: empty.id.clone()
                }));
        } else {
            assert!(view.layout.zero_weight_ids.contains(&empty.id));
        }
    }
}

#[test]
fn other_is_a_real_navigable_scope_that_preserves_every_child() {
    let dir = tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap();
    write(dir.path(), "large", &[8; 1000]);
    for i in 0..5 {
        write(dir.path(), &format!("small-{i}"), b"x");
    }
    let scan = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut session = session(&scan);
    open(&mut session, dir.path());
    let options = ViewOptions {
        layout: LayoutOptions {
            min_area: 0.01,
            ..LayoutOptions::default()
        },
        ..ViewOptions::default()
    };
    let view = session.view(options).unwrap();
    let members = view
        .layout
        .rectangles
        .iter()
        .find_map(|r| {
            if let LayoutTarget::Other { member_ids } = &r.target {
                Some(member_ids.clone())
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(members.len(), 5);
    session
        .navigate(NavigationAction::OpenOther {
            member_ids: members.clone(),
        })
        .unwrap();
    let other = session.view(options).unwrap();
    assert_eq!(other.children.len(), 5);
    assert_eq!(other.scope.file_count, 5);
    assert_eq!(other.scope.total_size, 5);
    assert_eq!(other.directory.total_size, 1005);
    assert_eq!(other.layout.rectangles.len(), 5);
    assert!(other.breadcrumbs.last().unwrap().is_other);
    assert_eq!(other.duplicate_summary.matching_location_count, 5);
    let before = session.navigation().clone();
    assert!(
        session
            .navigate(NavigationAction::OpenOther {
                member_ids: members
            })
            .is_err()
    );
    assert_eq!(session.navigation(), &before);
    session.navigate(NavigationAction::Up).unwrap();
    assert!(session.navigation().other_members.is_none());
    assert_eq!(session.view(options).unwrap(), view);
}

#[test]
fn hardlinks_keep_logical_tree_weights_and_engine_savings_separate() {
    let (dir, _) = fixture();
    fs::hard_link(
        dir.path().join("downloads/a.TXT"),
        dir.path().join("downloads/alias.txt"),
    )
    .unwrap();
    let scan = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let view = session(&scan).view(ViewOptions::default()).unwrap();
    assert_eq!(view.directory.total_size, 21);
    assert_eq!(view.directory.duplicate_bytes, 14);
    assert_eq!(view.duplicate_summary.known_potential_savings, 5);
}

#[test]
fn snapshot_analysis_never_reopens_source_files() {
    let (dir, scan) = fixture();
    dir.close().unwrap();
    let view = session(&scan).view(ViewOptions::default()).unwrap();
    assert_eq!(view.directory.file_count, 7);
    assert_eq!(view.duplicate_groups.len(), 3);
}

#[test]
fn shuffled_saved_rows_produce_identical_views() {
    let (_, scan) = fixture();
    let mut reversed = scan.clone();
    reversed.files.reverse();
    reversed.directories.reverse();
    reversed.duplicate_groups.reverse();
    assert_eq!(
        session(&scan).view(ViewOptions::default()).unwrap(),
        session(&reversed).view(ViewOptions::default()).unwrap()
    );
}

#[test]
fn malformed_snapshots_are_rejected_instead_of_panicking() {
    let (dir, scan) = fixture();
    let mut cases = Vec::new();
    let mut invalid = scan.clone();
    invalid.files[0].id = invalid.files[1].id;
    cases.push(invalid);
    let mut invalid = scan.clone();
    invalid.duplicate_groups[0].file_ids[0] = u64::MAX;
    cases.push(invalid);
    let mut invalid = scan.clone();
    invalid
        .directories
        .push(NativePath::new(Path::new("/outside")));
    cases.push(invalid);
    let mut invalid = scan.clone();
    invalid.total_bytes += 1;
    cases.push(invalid);
    let mut invalid = scan.clone();
    invalid
        .roots
        .push(NativePath::new(&dir.path().join("downloads")));
    cases.push(invalid);
    let mut invalid = scan.clone();
    invalid.files[0].path = NativePath::new(dir.path());
    cases.push(invalid);
    for scan in cases {
        assert!(ScanIndex::new(&scan).is_err());
    }
}

#[test]
fn aggregate_overflow_is_an_error_not_a_wrapped_display_value() {
    let (_, mut scan) = fixture();
    scan.duplicate_groups.clear();
    scan.duplicate_bytes = 0;
    scan.files[0].size = u64::MAX;
    assert!(matches!(
        ScanIndex::new(&scan),
        Err(AnalysisError::MetricOverflow)
    ));
}

#[cfg(unix)]
#[test]
fn native_non_utf8_paths_keep_distinct_ids_and_roundtrip_view_json() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let dir = tempfile::tempdir().unwrap();
    for byte in [0xfe, 0xff] {
        let folder = dir.path().join(OsString::from_vec(vec![byte]));
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("copy"), b"same").unwrap();
    }
    let scan = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut session = session(&scan);
    open(&mut session, dir.path());
    let view = session.view(ViewOptions::default()).unwrap();
    assert_ne!(view.children[0].id, view.children[1].id);
    assert_ne!(
        view.children[0].path.as_ref().unwrap().raw,
        view.children[1].path.as_ref().unwrap().raw
    );
    let encoded = serde_json::to_string(&view).unwrap();
    assert_eq!(
        serde_json::from_str::<AnalysisView>(&encoded).unwrap(),
        view
    );
}

#[test]
fn untrusted_display_fields_do_not_replace_native_path_identity_or_filter_text() {
    let (_, mut scan) = fixture();
    for file in &mut scan.files {
        file.path.display = "injected-path".into();
        file.name.display = "injected-name".into();
    }
    let mut session = session(&scan);
    session
        .set_query(DuplicateQuery {
            search: "injected".into(),
            ..DuplicateQuery::default()
        })
        .unwrap();
    assert!(
        session
            .view(ViewOptions::default())
            .unwrap()
            .duplicate_groups
            .is_empty()
    );
}

#[test]
fn source_errors_and_selected_unique_file_details_survive_analysis() {
    let (_, mut scan) = fixture();
    scan.status = dh_core::ScanStatus::Partial;
    scan.savings_complete = false;
    scan.errors.push(dh_core::ScanIssue {
        path: scan.roots[0].clone(),
        kind: dh_core::IssueKind::Io,
        detail: "synthetic scan error".into(),
    });
    let mut session = session(&scan);
    let id = file_id(&scan, "downloads/unique.bin");
    session
        .navigate(NavigationAction::RevealFile { file_id: id })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.scan_status, dh_core::ScanStatus::Partial);
    assert_eq!(view.scan_errors, scan.errors);
    assert_eq!(view.selected_file.as_ref().unwrap().id, id);
    assert_eq!(view.navigation.selected_group_id, None);
    assert!(!view.duplicate_summary.savings_complete);
}
