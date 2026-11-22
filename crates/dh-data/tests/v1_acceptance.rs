use dh_app::{
    AnalysisSession, DuplicateQuery, NavigationAction, ScanIndex, ViewOptions, VisualisationMode,
};
use dh_core::{ScanControl, ScanOptions, ScanStatus, scan};
use dh_data::Database;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

fn relative(base: &Path, path: &dh_core::NativePath) -> String {
    path.to_path_buf()
        .unwrap()
        .strip_prefix(base)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}
fn fingerprint(base: &Path) -> BTreeMap<String, Vec<u8>> {
    fn visit(base: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(base, &path, files);
            } else {
                files.insert(
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(base, base, &mut files);
    files
}

#[test]
fn same_synthetic_tree_has_portable_metrics_sqlite_and_linked_analysis() {
    let temp = tempfile::tempdir().unwrap();
    let base = fs::canonicalize(temp.path()).unwrap();
    for dir in ["alpha/nested", "beta/nested", "state"] {
        fs::create_dir_all(base.join(dir)).unwrap();
    }
    for (path, data) in [
        ("alpha/original.txt", b"same".as_slice()),
        ("beta/RENAMED.bin", b"same"),
        ("alpha/unique.dat", b"distinct"),
        ("alpha/same-length", b"diff"),
        ("alpha/empty", b""),
        ("beta/empty", b""),
        ("alpha/nested/grüße 東京.txt", b"u"),
        ("beta/nested/anders.txt", b"u"),
    ] {
        fs::write(base.join(path), data).unwrap();
    }
    fs::hard_link(
        base.join("alpha/original.txt"),
        base.join("alpha/hardlink.txt"),
    )
    .unwrap();
    assert_eq!(
        dh_core::file_link_count(
            &dh_core::open_readonly(&base.join("alpha/original.txt")).unwrap()
        )
        .unwrap(),
        2
    );
    let before_alpha = fingerprint(&base.join("alpha"));
    let before_beta = fingerprint(&base.join("beta"));
    let result = scan(
        &ScanOptions::new(vec![
            base.join("alpha"),
            base.join("beta"),
            base.join("alpha/nested"),
        ]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.status, ScanStatus::Complete);
    assert_eq!(
        (
            result.total_files,
            result.total_bytes,
            result.duplicate_bytes,
            result.potential_savings
        ),
        (9, 26, 14, 5)
    );
    assert_eq!(result.roots.len(), 2);
    let mut members: Vec<Vec<String>> = result
        .duplicate_groups
        .iter()
        .map(|g| {
            let mut paths: Vec<_> = g
                .file_ids
                .iter()
                .map(|id| {
                    relative(
                        &base,
                        &result.files.iter().find(|f| f.id == *id).unwrap().path,
                    )
                })
                .collect();
            paths.sort();
            paths
        })
        .collect();
    members.sort();
    let expected = json!([
        ["alpha/empty", "beta/empty"],
        [
            "alpha/hardlink.txt",
            "alpha/original.txt",
            "beta/RENAMED.bin"
        ],
        ["alpha/nested/grüße 東京.txt", "beta/nested/anders.txt"]
    ]);
    assert_eq!(serde_json::to_value(&members).unwrap(), expected);
    let path = base.join("state/scan.sqlite");
    Database::open(&path).unwrap().save(&result).unwrap();
    let saved = Database::read_only(&path)
        .unwrap()
        .load(None)
        .unwrap()
        .unwrap();
    assert_eq!(saved, result);
    let mut session = AnalysisSession::new(ScanIndex::new(&saved).unwrap());
    for mode in [
        VisualisationMode::Storage,
        VisualisationMode::Duplicates,
        VisualisationMode::Files,
    ] {
        let view = session
            .view(ViewOptions {
                mode,
                ..ViewOptions::default()
            })
            .unwrap();
        let expected = match mode {
            VisualisationMode::Storage => 26,
            VisualisationMode::Duplicates => 14,
            VisualisationMode::Files => 9,
        };
        assert_eq!(view.layout.total_weight, expected);
    }
    let directory_id = session.index().directory_id(&base.join("alpha")).unwrap();
    session
        .navigate(NavigationAction::ShowDuplicates { directory_id })
        .unwrap();
    session
        .set_query(DuplicateQuery {
            search: "original".into(),
            extension: Some("txt".into()),
            ..DuplicateQuery::default()
        })
        .unwrap();
    let view = session.view(ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(view.duplicate_groups[0].locations.len(), 3);
    let external = view.duplicate_groups[0]
        .locations
        .iter()
        .find(|l| !l.in_scope)
        .unwrap();
    session
        .navigate(NavigationAction::RevealFile {
            file_id: external.file.id,
        })
        .unwrap();
    let reveal = session.view(ViewOptions::default()).unwrap();
    assert_eq!(
        relative(&base, &reveal.selected_file.unwrap().path),
        "beta/RENAMED.bin"
    );
    assert_eq!(reveal.query.search, "original");
    assert_eq!(fingerprint(&base.join("alpha")), before_alpha);
    assert_eq!(fingerprint(&base.join("beta")), before_beta);
    if let Some(output) = std::env::var_os("DUPLICATE_HUNTER_ACCEPTANCE_OUTPUT") {
        let output = std::path::PathBuf::from(output);
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        let semantic = json!({"files":9,"bytes":26,"duplicate_bytes":14,"potential_savings":5,"roots":2,"groups":members,"sqlite_roundtrip":true,"linked_navigation":true,"source_contents_unchanged":true});
        fs::write(
            output,
            serde_json::to_vec_pretty(
                &json!({"schema_version":1,"platform":std::env::consts::OS,"semantic":semantic}),
            )
            .unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn partial_and_cancelled_results_keep_status_and_sources_in_sqlite() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("a"), b"same").unwrap();
    fs::write(source.join("b"), b"same").unwrap();
    let before = fingerprint(&source);
    let result = scan(
        &ScanOptions::new(vec![source.clone(), root.path().join("missing")]),
        &ScanControl::default(),
    )
    .unwrap();
    assert_eq!(result.status, ScanStatus::Partial);
    let path = root.path().join("state.sqlite");
    Database::open(&path).unwrap().save(&result).unwrap();
    assert_eq!(
        Database::read_only(&path)
            .unwrap()
            .load(None)
            .unwrap()
            .unwrap(),
        result
    );
    let token = ScanControl::default();
    token.cancel();
    let cancelled = scan(&ScanOptions::new(vec![source.clone()]), &token).unwrap();
    assert_eq!(cancelled.status, ScanStatus::Cancelled);
    Database::open(&path).unwrap().save(&cancelled).unwrap();
    assert_eq!(
        Database::read_only(&path)
            .unwrap()
            .load(None)
            .unwrap()
            .unwrap(),
        cancelled
    );
    assert_eq!(fingerprint(&source), before);
    let _: Value = serde_json::to_value(cancelled).unwrap();
}
