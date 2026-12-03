use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use dh_app::{LayoutTarget, ViewKind, VisualisationMode};
use dh_core::{ScanControl, ScanOptions, scan};
use dphunt::{
    tui::{self, EditorKind, Effect, Job, Task, TuiApp, TuiConfig},
    ui::Language,
};
use ratatui::{Terminal, backend::TestBackend, style::Color};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
fn press(app: &mut TuiApp, code: KeyCode) {
    app.handle_key(key(code));
    app.rebuild(60, 18).unwrap();
}
fn write(root: &Path, name: &str, data: &[u8]) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}
fn config(root: &Path) -> TuiConfig {
    TuiConfig {
        roots: vec![root.into()],
        database: "/workspace/state/tui-tests.sqlite".into(),
        workers: 2,
        max_open_files: 2,
        excluded_paths: vec![],
        min_duplicate_size: 0,
        ignore_hardlink_aliases: false,
        expected_sources: vec![],
    }
}
fn fixture() -> (tempfile::TempDir, TuiApp) {
    let dir = tempfile::tempdir().unwrap();
    for (path, data) in [
        ("left/a.txt", b"same".as_slice()),
        ("right/renamed.bin", b"same"),
        ("left/small.txt", b"x"),
        ("right/small.bin", b"x"),
        ("left/empty", b""),
        ("right/empty", b""),
    ] {
        write(dir.path(), path, data);
    }
    let result = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut app = TuiApp::new(config(dir.path()), Language::De, false);
    app.install(result).unwrap();
    app.rebuild(60, 18).unwrap();
    (dir, app)
}

#[test]
fn storage_views_search_all_files_and_preserve_duplicate_filters() {
    let (_root, mut app) = fixture();
    app.session
        .as_mut()
        .unwrap()
        .set_query(dh_app::DuplicateQuery {
            search: "original-draft".into(),
            ..dh_app::DuplicateQuery::default()
        })
        .unwrap();
    press(&mut app, KeyCode::Char('v'));
    assert!(app.storage.view.is_some());
    press(&mut app, KeyCode::Char('g'));
    assert!(!app.storage.view.as_ref().unwrap().largest.is_empty());
    press(&mut app, KeyCode::Char('u'));
    app.editor.as_mut().unwrap().values = vec![
        "a.txt".into(),
        "txt".into(),
        "*.txt".into(),
        "0".into(),
        String::new(),
        "false".into(),
        "false".into(),
    ];
    press(&mut app, KeyCode::F(2));
    assert_eq!(app.storage.view.as_ref().unwrap().match_count, 1);
    assert_eq!(
        app.storage.view.as_ref().unwrap().matches[0].node.label,
        "a.txt"
    );
    assert_eq!(
        app.session.as_ref().unwrap().query().search,
        "original-draft"
    );
    press(&mut app, KeyCode::Esc);
    assert!(app.storage.page.is_none());
}

#[test]
fn malformed_scan_form_is_rejected_without_panicking_or_mutating_configuration() {
    let (_root, mut app) = fixture();
    let roots = app.config.roots.clone();
    press(&mut app, KeyCode::Char('n'));
    app.editor.as_mut().unwrap().values = vec![String::new()];
    assert!(matches!(app.handle_key(key(KeyCode::F(2))), Effect::None));
    assert!(app.editor.as_ref().unwrap().error.is_some());
    assert_eq!(app.config.roots, roots);
}

#[test]
fn general_search_keeps_no_extension_and_statistic_filter_until_explicit_reset() {
    let (_root, mut app) = fixture();
    app.storage.options.query.extension = Some(String::new());
    app.storage.options.query.category = Some("no_extension".into());
    press(&mut app, KeyCode::Char('u'));
    assert_eq!(app.editor.as_ref().unwrap().values[1], "-");
    press(&mut app, KeyCode::F(2));
    assert_eq!(app.storage.options.query.extension, Some(String::new()));
    assert_eq!(
        app.storage.options.query.category.as_deref(),
        Some("no_extension")
    );
    assert!(app.storage.view.as_ref().unwrap().match_count > 0);
    press(&mut app, KeyCode::Char('R'));
    assert_eq!(app.storage.options.query, dh_app::FileQuery::default());
}
fn select(app: &mut TuiApp, label: &str) {
    if !app.list_focus {
        press(app, KeyCode::Char('l'));
    }
    press(app, KeyCode::Home);
    for _ in 0..app.choices.len() {
        if app.choices[app.cursor].label == label {
            return;
        }
        press(app, KeyCode::Down);
    }
    panic!("choice missing: {label}");
}
fn image(app: &TuiApp, width: u16, height: u16) -> (String, Terminal<TestBackend>) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| tui::draw(frame, app)).unwrap();
    let content = terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width).max(1))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    (content, terminal)
}

#[test]
fn keyboard_drilldown_list_and_external_location_reveal_share_navigation() {
    let (_dir, mut app) = fixture();
    press(&mut app, KeyCode::Enter);
    select(&mut app, "left");
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.pane(), ViewKind::Duplicates);
    assert_eq!(app.view.as_ref().unwrap().duplicate_groups.len(), 3);
    assert!(
        app.view.as_ref().unwrap().duplicate_groups[app.group]
            .locations
            .iter()
            .any(|l| !l.in_scope)
    );
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Down);
    let file_id = app.selected_file().unwrap().id;
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.pane(), ViewKind::Treemap);
    assert_eq!(
        app.view.as_ref().unwrap().navigation.selected_file_id,
        Some(file_id)
    );
    assert_eq!(app.view.as_ref().unwrap().directory.label, "right");
}

#[test]
fn group_selection_moves_without_snapping_back_to_previous_group() {
    let (_, mut app) = fixture();
    press(&mut app, KeyCode::Tab);
    let first = app.group;
    press(&mut app, KeyCode::Down);
    assert_eq!(app.group, first + 1);
    let id = app.view.as_ref().unwrap().duplicate_groups[app.group]
        .group
        .id;
    assert_eq!(
        app.session.as_ref().unwrap().navigation().selected_group_id,
        Some(id)
    );
    press(&mut app, KeyCode::Up);
    assert_eq!(app.group, first);
}

#[test]
fn search_editor_applies_real_keys_and_escape_discards_draft() {
    let (_, mut app) = fixture();
    press(&mut app, KeyCode::Char('/'));
    for c in "A.TXT".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.view.as_ref().unwrap().duplicate_groups.len(), 1);
    assert_eq!(app.session.as_ref().unwrap().query().search, "A.TXT");
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.session.as_ref().unwrap().query().search, "A.TXT");
    press(&mut app, KeyCode::Char('o'));
    press(&mut app, KeyCode::Char('a'));
    let query = app.session.as_ref().unwrap().query().clone();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.session.as_ref().unwrap().query(), &query);
}

#[test]
fn filter_form_validates_atomically_and_keeps_outside_copies() {
    let (dir, mut app) = fixture();
    press(&mut app, KeyCode::Char('f'));
    app.editor.as_mut().unwrap().values = vec![
        "a.txt".into(),
        "4".into(),
        ".TXT".into(),
        dir.path().join("left").to_string_lossy().into_owned(),
    ];
    press(&mut app, KeyCode::F(2));
    assert!(app.editor.is_none());
    let view = app.view.as_ref().unwrap();
    assert_eq!(view.duplicate_groups.len(), 1);
    assert_eq!(view.duplicate_groups[0].locations.len(), 2);
    assert_eq!(view.duplicate_summary.matching_location_count, 1);
    let before = app.session.as_ref().unwrap().query().clone();
    press(&mut app, KeyCode::Char('f'));
    app.editor.as_mut().unwrap().values[3] = "/not/a/saved/directory".into();
    press(&mut app, KeyCode::F(2));
    assert!(app.editor.as_ref().unwrap().error.is_some());
    assert_eq!(app.session.as_ref().unwrap().query(), &before);
}

#[test]
fn unicode_editing_paste_and_field_navigation_do_not_corrupt_input() {
    let mut editor = tui::Editor::new(EditorKind::Search, vec!["ä猫z".into()]);
    editor.key(key(KeyCode::Left));
    editor.key(key(KeyCode::Backspace));
    assert_eq!(editor.values[0], "äz");
    editor.insert("🙂\u{1b}\n");
    assert_eq!(editor.values[0], "ä🙂z");
    editor.key(key(KeyCode::Home));
    editor.key(key(KeyCode::Delete));
    assert_eq!(editor.values[0], "🙂z");
    let mut app = TuiApp::new(config(Path::new("/opt/fixtures")), Language::De, false);
    press(&mut app, KeyCode::Char('n'));
    app.paste("\n/workspace/fixtures/second");
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.editor.as_ref().unwrap().active, 1);
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.editor.as_ref().unwrap().active, 0);
}

#[test]
fn scan_form_multiple_roots_and_worker_limits_are_checked_before_start() {
    let mut app = TuiApp::new(config(Path::new("/opt/fixtures")), Language::De, false);
    press(&mut app, KeyCode::Char('n'));
    app.editor.as_mut().unwrap().values = vec![
        "/opt/fixtures\n/workspace/fixtures/second".into(),
        "0".into(),
        "2".into(),
        String::new(),
        "0".into(),
        "false".into(),
    ];
    assert!(matches!(app.handle_key(key(KeyCode::F(2))), Effect::None));
    assert!(app.editor.as_ref().unwrap().error.is_some());
    app.editor.as_mut().unwrap().values[1] = "2".into();
    let effect = app.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
    let Effect::StartScan(config) = effect else {
        panic!("scan not started");
    };
    assert_eq!(config.roots.len(), 2);
    assert_eq!(config.workers, 2);
    assert!(app.editor.is_none());
}

#[test]
fn all_modes_and_zero_weight_entries_remain_navigable() {
    let (_, mut app) = fixture();
    press(&mut app, KeyCode::Enter);
    select(&mut app, "left");
    press(&mut app, KeyCode::Enter);
    select(&mut app, "empty");
    assert_eq!(app.choices[app.cursor].weight, 0);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.mode, VisualisationMode::Duplicates);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.mode, VisualisationMode::Files);
    assert_eq!(app.choices[app.cursor].label, "empty");
    assert_eq!(app.choices[app.cursor].weight, 1);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.mode, VisualisationMode::Storage);
}

#[test]
fn other_scope_survives_tab_and_can_be_opened_and_closed() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "large", &[7; 10000]);
    for i in 0..4 {
        write(dir.path(), &format!("tiny-{i}"), b"x");
    }
    let result = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut app = TuiApp::new(config(dir.path()), Language::De, false);
    app.install(result).unwrap();
    app.rebuild(60, 18).unwrap();
    press(&mut app, KeyCode::Enter);
    app.cursor = app
        .choices
        .iter()
        .position(|c| matches!(c.target, LayoutTarget::Other { .. }))
        .unwrap();
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.view.as_ref().unwrap().scope.file_count, 4);
    press(&mut app, KeyCode::Tab);
    assert!(
        app.session
            .as_ref()
            .unwrap()
            .navigation()
            .other_members
            .is_some()
    );
    assert_eq!(
        app.view
            .as_ref()
            .unwrap()
            .duplicate_summary
            .matching_location_count,
        4
    );
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Backspace);
    assert!(
        app.session
            .as_ref()
            .unwrap()
            .navigation()
            .other_members
            .is_none()
    );
}

#[test]
fn busy_ui_still_accepts_help_modes_cancellation_and_quit() {
    let (_, mut app) = fixture();
    app.busy = true;
    press(&mut app, KeyCode::F(1));
    app.paste("ignored");
    assert!(app.editor.is_some());
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.mode, VisualisationMode::Duplicates);
    assert!(matches!(
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Effect::Cancel
    ));
    assert!(matches!(app.handle_key(key(KeyCode::Esc)), Effect::Cancel));
    assert!(matches!(
        app.handle_key(key(KeyCode::Char('q'))),
        Effect::Quit
    ));
    assert!(matches!(
        app.handle_key(key(KeyCode::Char('r'))),
        Effect::None
    ));
}

#[test]
fn rescan_preserves_filters_directory_and_selected_file_by_native_path() {
    let (dir, mut app) = fixture();
    press(&mut app, KeyCode::Enter);
    select(&mut app, "left");
    press(&mut app, KeyCode::Enter);
    select(&mut app, "a.txt");
    let path = app.selected_file().unwrap().path.clone();
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Enter);
    let query = app.session.as_ref().unwrap().query().clone();
    write(dir.path(), "00-new", b"new data");
    let result = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    app.install(result).unwrap();
    app.rebuild(60, 18).unwrap();
    assert_eq!(app.session.as_ref().unwrap().query(), &query);
    assert_eq!(app.view.as_ref().unwrap().directory.label, "left");
    assert_eq!(app.selected_file().unwrap().path, path);
}

#[test]
fn rendering_is_bounded_for_tiny_narrow_and_large_terminals() {
    let (_, mut app) = fixture();
    for (width, height) in [
        (0, 0),
        (1, 1),
        (12, 4),
        (24, 8),
        (40, 12),
        (80, 24),
        (140, 45),
    ] {
        app.rebuild(width, height).unwrap();
        let (text, terminal) = image(&app, width, height);
        assert_eq!(
            terminal.backend().buffer().content.len(),
            usize::from(width) * usize::from(height)
        );
        assert!(!text.contains('\u{1b}'));
        press(&mut app, KeyCode::Tab);
        image(&app, width, height);
        press(&mut app, KeyCode::Tab);
    }
}

#[test]
fn monochrome_and_localised_views_keep_data_and_selection_readable() {
    let (_, mut app) = fixture();
    app.no_color = true;
    app.language = Language::En;
    app.rebuild(60, 18).unwrap();
    let (text, terminal) = image(&app, 120, 36);
    assert!(text.contains("no colour"));
    assert!(text.contains("Complete"));
    for cell in &terminal.backend().buffer().content {
        assert_eq!(cell.fg, Color::Reset);
        assert_eq!(cell.bg, Color::Reset);
    }
    press(&mut app, KeyCode::F(1));
    let (help, _) = image(&app, 120, 36);
    assert!(help.contains("Arrows"));
    assert!(help.contains("Scan sources are read only"));
}

#[test]
fn full_details_are_available_on_narrow_terminals_and_scroll() {
    let (_dir, mut app) = fixture();
    press(&mut app, KeyCode::Enter);
    select(&mut app, "left");
    press(&mut app, KeyCode::Enter);
    select(&mut app, "a.txt");
    press(&mut app, KeyCode::Char('i'));
    let (before, _) = image(&app, 50, 18);
    assert!(before.contains("Details"));
    assert!(before.contains("Vollhash verifiziert"));
    press(&mut app, KeyCode::PageDown);
    let (after, _) = image(&app, 50, 18);
    assert_ne!(before, after);
    press(&mut app, KeyCode::Char('i'));
    assert!(!app.show_details);
}

#[test]
fn terminal_control_characters_from_sources_are_not_emitted_as_commands() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "\u{1b}[2J\nname", b"same");
    write(dir.path(), "copy", b"same");
    let result = scan(
        &ScanOptions::new(vec![dir.path().into()]),
        &ScanControl::default(),
    )
    .unwrap();
    let mut app = TuiApp::new(config(dir.path()), Language::De, false);
    app.install(result).unwrap();
    app.rebuild(60, 18).unwrap();
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Tab);
    let (text, _) = image(&app, 140, 40);
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("\\u{1b}"));
}

#[test]
fn render_preview_shows_real_treemap_and_duplicate_frames() {
    let (_, mut app) = fixture();
    press(&mut app, KeyCode::Enter);
    let (treemap, _) = image(&app, 100, 30);
    assert!(treemap.contains("Speicherverbrauch"));
    println!("TREEMAP\n{treemap}");
    press(&mut app, KeyCode::Tab);
    let (groups, _) = image(&app, 100, 30);
    assert!(groups.contains("Duplikatgruppen"));
    assert!(groups.contains("Fundorte"));
    println!("DUPLICATES\n{groups}");
}

fn wait(job: &mut Job) -> Result<Option<dh_core::ScanResult>, String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(result) = job.poll() {
            return result;
        }
        assert!(Instant::now() < deadline, "worker timed out");
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn worker_fixture() -> (tempfile::TempDir, tempfile::TempDir, TuiConfig) {
    fs::create_dir_all("/workspace/fixtures").unwrap();
    fs::create_dir_all("/workspace/state").unwrap();
    let root = tempfile::tempdir_in("/workspace/fixtures").unwrap();
    let state = tempfile::tempdir_in("/workspace/state").unwrap();
    write(root.path(), "one", b"same");
    write(root.path(), "two", b"same");
    let mut config = config(root.path());
    config.database = state.path().join("scans.sqlite");
    (root, state, config)
}

#[test]
fn background_scan_persists_and_reloads_same_result() {
    let (_root, _state, config) = worker_fixture();
    let mut job = Job::start(Task::Scan(config.clone()), Language::De).unwrap();
    let scan = wait(&mut job).unwrap().unwrap();
    let mut load = Job::start(
        Task::Load {
            database: config.database,
            id: Some(scan.id.clone()),
        },
        Language::De,
    )
    .unwrap();
    assert_eq!(wait(&mut load).unwrap().unwrap(), scan);
}

#[test]
fn background_cancellation_persists_a_cancelled_run() {
    let (root, _state, config) = worker_fixture();
    for i in 0..4 {
        fs::File::create(root.path().join(format!("large-{i}")))
            .unwrap()
            .set_len(64 * 1024 * 1024)
            .unwrap();
    }
    let mut job = Job::start(Task::Scan(config.clone()), Language::De).unwrap();
    job.cancel();
    let result = wait(&mut job).unwrap().unwrap();
    assert_eq!(result.status, dh_core::ScanStatus::Cancelled);
    let mut load = Job::start(
        Task::Load {
            database: config.database,
            id: None,
        },
        Language::De,
    )
    .unwrap();
    assert_eq!(wait(&mut load).unwrap().unwrap(), result);
}

#[test]
fn background_policy_and_missing_reports_never_create_a_database() {
    let (_root, _state, mut config) = worker_fixture();
    config.roots = vec!["/etc".into()];
    let mut job = Job::start(Task::Scan(config.clone()), Language::De).unwrap();
    assert!(wait(&mut job).is_err());
    assert!(!config.database.exists());
    let mut job = Job::start(
        Task::Load {
            database: config.database.clone(),
            id: None,
        },
        Language::De,
    )
    .unwrap();
    assert!(wait(&mut job).unwrap().is_none());
    assert!(!config.database.exists());
}

#[test]
fn error_panel_keeps_partial_scan_diagnostics_visible() {
    let (_dir, mut app) = fixture();
    let mut result = scan(
        &ScanOptions::new(app.config.roots.clone()),
        &ScanControl::default(),
    )
    .unwrap();
    result.status = dh_core::ScanStatus::Partial;
    result.errors.push(dh_core::ScanIssue {
        path: result.roots[0].clone(),
        kind: dh_core::IssueKind::Io,
        detail: "synthetic read error".into(),
    });
    app.install(result).unwrap();
    app.rebuild(60, 18).unwrap();
    press(&mut app, KeyCode::Char('e'));
    let (text, _) = image(&app, 120, 40);
    assert!(text.contains("Teilergebnis"));
    assert!(text.contains("Scanfehler"));
    assert!(text.contains("synthetic read error"));
}
