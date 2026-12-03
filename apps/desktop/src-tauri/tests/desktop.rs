use dh_app::{ViewKind, ViewOptions};
use dh_core::ScanStatus;
use dh_runtime::locale::Language;
use duplicate_hunter_desktop::service::{Controller, Request, wire};
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

fn setup() -> (tempfile::TempDir, tempfile::TempDir, Controller) {
    fs::create_dir_all("/workspace/fixtures").unwrap();
    fs::create_dir_all("/workspace/state").unwrap();
    let root = tempfile::tempdir_in("/workspace/fixtures").unwrap();
    let state = tempfile::tempdir_in("/workspace/state").unwrap();
    fs::create_dir(root.path().join("left")).unwrap();
    fs::create_dir(root.path().join("right")).unwrap();
    fs::write(root.path().join("left/a.txt"), b"same").unwrap();
    fs::write(root.path().join("right/copy.bin"), b"same").unwrap();
    let controller = Controller::new(state.path().join("scan.sqlite"));
    (root, state, controller)
}
fn request(root: PathBuf) -> Request {
    Request {
        roots: vec![root],
        workers: 2,
        max_open_files: 2,
        language: Language::De,
        excluded_paths: vec![],
        min_duplicate_size: 0,
        ignore_hardlink_aliases: false,
        expected_sources: vec![],
    }
}

#[test]
fn changed_source_selection_does_not_replace_previous_analysis() {
    let (root, _state, mut controller) = setup();
    controller.start(request(root.path().into())).unwrap();
    finish(&mut controller);
    let previous = controller.view(ViewOptions::default()).unwrap().scan_id;
    let mut next = request(root.path().into());
    next.expected_sources
        .push(dh_runtime::paths::SourceSelection {
            id: "replaced-source".into(),
            path: root.path().into(),
        });
    controller.start(next).unwrap();
    finish(&mut controller);
    assert!(
        controller
            .status()
            .error
            .unwrap()
            .contains("Selected source changed")
    );
    assert_eq!(
        controller.view(ViewOptions::default()).unwrap().scan_id,
        previous
    );
}
fn finish(controller: &mut Controller) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while controller.status().busy {
        assert!(Instant::now() < deadline);
        controller.poll();
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn desktop_scan_persists_and_loads_without_sources() {
    let (root, state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let first = c.view(ViewOptions::default()).unwrap();
    assert_eq!(first.scan_status, ScanStatus::Complete);
    assert_eq!(first.duplicate_groups.len(), 1);
    assert_eq!(c.status().revision, 1);
    root.close().unwrap();
    let mut loaded = Controller::new(state.path().join("scan.sqlite"));
    loaded.load(Language::En).unwrap();
    finish(&mut loaded);
    assert_eq!(first, loaded.view(ViewOptions::default()).unwrap());
}

#[test]
fn desktop_filters_keep_external_locations_and_reveal_links() {
    let (root, _state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let left = c
        .directories()
        .unwrap()
        .into_iter()
        .find(|n| n.label == "left")
        .unwrap();
    let view = c
        .update(
            json!({"navigation": {"action": "show_duplicates", "directory_id": left.id}}),
            ViewOptions::default(),
        )
        .unwrap();
    assert_eq!(view.navigation.view, ViewKind::Duplicates);
    let view = c.update(json!({"query": {"search":"a.txt", "min_size":"0", "extension":"txt", "sort":"copies", "ascending":true}}), ViewOptions::default()).unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    let external = view.duplicate_groups[0]
        .locations
        .iter()
        .find(|l| !l.in_scope)
        .unwrap();
    let view = c
        .update(
            json!({"navigation":{"action":"reveal_file","file_id":external.file.id.to_string()}}),
            ViewOptions::default(),
        )
        .unwrap();
    assert_eq!(view.navigation.view, ViewKind::Treemap);
    assert_eq!(view.selected_file.unwrap().name.display, "copy.bin");
    assert_eq!(view.query.search, "a.txt");
}

#[test]
fn desktop_rejects_invalid_integer_without_mutating_filters() {
    let (root, _state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let original = c.view(ViewOptions::default()).unwrap();
    for size in ["-1", "18446744073709551616", "1.5"] {
        assert!(c.update(json!({"query":{"search":"bad", "min_size":size,"extension":null,"sort":"size","ascending":false}}), ViewOptions::default()).is_err());
    }
    assert_eq!(c.view(ViewOptions::default()).unwrap(), original);
    let mut invalid_options = ViewOptions::default();
    invalid_options.layout.width = 0.0;
    assert!(
        c.update(
            json!({"navigation":{"action":"show_duplicates","directory_id":"root"}}),
            invalid_options
        )
        .is_err()
    );
    assert_eq!(c.view(ViewOptions::default()).unwrap(), original);
}

#[test]
fn desktop_rescan_preserves_query_directory_and_native_file_selection() {
    let (root, _state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let view = c.view(ViewOptions::default()).unwrap();
    let file_id = view.duplicate_groups[0].locations[0].file.id;
    c.update(
        json!({"navigation":{"action":"reveal_file","file_id":file_id.to_string()}}),
        ViewOptions::default(),
    )
    .unwrap();
    let before = c.view(ViewOptions::default()).unwrap();
    fs::write(root.path().join("left/000-new-file.txt"), b"new-file").unwrap();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let after = c.view(ViewOptions::default()).unwrap();
    assert_eq!(
        before.selected_file.unwrap().path,
        after.selected_file.unwrap().path
    );
    assert_eq!(before.query, after.query);
    assert_eq!(before.directory.path, after.directory.path);
}

#[test]
fn desktop_close_waits_for_cancelled_result() {
    let (root, _state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    assert!(!c.request_close());
    assert!(!c.ready_to_close());
    finish(&mut c);
    assert!(c.ready_to_close());
    assert!(c.request_close());
    assert_eq!(
        c.view(ViewOptions::default()).unwrap().scan_status,
        ScanStatus::Cancelled
    );
}

#[test]
fn desktop_rejects_host_roots_limits_and_concurrent_jobs() {
    let (root, state, mut c) = setup();
    assert!(c.start(request("/home".into())).is_err());
    let mut invalid = request(root.path().into());
    invalid.workers = 0;
    assert!(c.start(invalid).is_err());
    assert!(!state.path().join("scan.sqlite").exists());
    c.start(request(root.path().into())).unwrap();
    assert!(c.start(request(root.path().into())).is_err());
    assert!(c.load(Language::En).is_err());
    finish(&mut c);
}

#[test]
fn desktop_worker_failure_preserves_existing_analysis() {
    let (root, _state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    finish(&mut c);
    let original = c.view(ViewOptions::default()).unwrap();
    c.start(request(root.path().join("missing"))).unwrap();
    finish(&mut c);
    assert!(c.status().error.is_some());
    assert_eq!(c.view(ViewOptions::default()).unwrap(), original);
}

#[test]
fn desktop_cancel_is_persisted_and_can_be_loaded() {
    let (root, state, mut c) = setup();
    c.start(request(root.path().into())).unwrap();
    c.cancel();
    finish(&mut c);
    assert_eq!(
        c.view(ViewOptions::default()).unwrap().scan_status,
        ScanStatus::Cancelled
    );
    let mut loaded = Controller::new(state.path().join("scan.sqlite"));
    loaded.load(Language::De).unwrap();
    finish(&mut loaded);
    assert_eq!(
        loaded.view(ViewOptions::default()).unwrap().scan_status,
        ScanStatus::Cancelled
    );
}

#[test]
fn desktop_empty_load_creates_no_database() {
    let (_root, state, mut c) = setup();
    c.load(Language::De).unwrap();
    finish(&mut c);
    assert!(!c.status().has_scan);
    assert!(!state.path().join("scan.sqlite").exists());
}

#[test]
fn wire_preserves_all_u64_digits_and_float_coordinates() {
    let value = wire(
        &json!({"bytes":u64::MAX,"id":9_007_199_254_740_993_u64,"x":0.25,"flag":true,"null":null}),
    )
    .unwrap();
    assert_eq!(value["bytes"], "18446744073709551615");
    assert_eq!(value["id"], "9007199254740993");
    assert_eq!(value["x"], 0.25);
    assert_eq!(value["flag"], true);
    assert!(value["null"].is_null());
}
