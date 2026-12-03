#![cfg(target_os = "linux")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

struct Fixture {
    root: TempDir,
    state: TempDir,
}

impl Fixture {
    fn new() -> Self {
        fs::create_dir_all("/workspace/fixtures").unwrap();
        fs::create_dir_all("/workspace/state").unwrap();
        let root = tempfile::tempdir_in("/workspace/fixtures").unwrap();
        let state = tempfile::tempdir_in("/workspace/state").unwrap();
        fs::write(root.path().join("a"), b"same").unwrap();
        fs::write(root.path().join("b"), b"same").unwrap();
        Self { root, state }
    }
    fn db(&self) -> PathBuf {
        self.state.path().join("scans.sqlite")
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dphunt"));
        command.arg("--database").arg(self.db());
        command
    }
    fn scan(&self, format: &str, language: &str) -> Output {
        self.command()
            .args(["--format", format, "--language", language, "scan"])
            .arg(self.root.path())
            .output()
            .unwrap()
    }
}
fn success(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn json(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn inspect_filters_all_files_offline_and_keeps_saved_database_unchanged() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("unique.TXT"), vec![3; 100]).unwrap();
    success(&fixture.scan("json", "de"));
    let before = fs::read(fixture.db()).unwrap();
    fs::remove_dir_all(fixture.root.path()).unwrap();
    let output = fixture
        .command()
        .args([
            "inspect",
            "--view",
            "search",
            "--wildcard",
            "uni?ue.*",
            "--extension",
            "txt",
            "--min-size",
            "100",
            "--max-size",
            "100",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    success(&output);
    let view = json(&output);
    assert_eq!(view["match_count"], 1);
    assert_eq!(view["matches"][0]["node"]["label"], "unique.TXT");
    assert_eq!(view["largest"][0]["node"]["total_size"], 100);
    assert_eq!(fs::read(fixture.db()).unwrap(), before);
    let invalid = fixture
        .command()
        .args(["inspect", "--min-size", "9", "--max-size", "1"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
}

#[test]
fn scan_options_reduce_hashing_and_sources_do_not_create_database() {
    let fixture = Fixture::new();
    let sources = fixture
        .command()
        .args(["sources", "--format", "json"])
        .output()
        .unwrap();
    success(&sources);
    assert!(!fixture.db().exists());
    assert!(
        json(&sources)
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["volume_identity"].is_null())
    );
    let scan = fixture
        .command()
        .arg("scan")
        .arg(fixture.root.path())
        .args([
            "--min-duplicate-size",
            "5",
            "--ignore-hardlinks",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    success(&scan);
    assert_eq!(json(&scan)["stats"]["bytes_read"], 0);
    assert_eq!(json(&scan)["total_bytes"], 8);
    assert_eq!(json(&scan)["savings_complete"], false);
}

#[test]
fn extension_statistics_never_emit_filename_control_characters() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("name.\u{1b}[31m"), b"safe").unwrap();
    success(&fixture.scan("json", "de"));
    let output = fixture
        .command()
        .args(["inspect", "--view", "extensions"])
        .output()
        .unwrap();
    success(&output);
    assert!(!output.stdout.contains(&27));
}

#[test]
fn json_scan_and_new_process_report_are_identical() {
    let fixture = Fixture::new();
    let output = fixture.scan("json", "de");
    success(&output);
    let scan = json(&output);
    assert_eq!(scan["potential_savings"], 4);
    assert_eq!(scan["total_files"], 2);
    assert!(String::from_utf8_lossy(&output.stderr).contains("Dateien erfassen"));
    let report = fixture
        .command()
        .args(["report", "--format", "json", "--language", "en"])
        .output()
        .unwrap();
    success(&report);
    assert_eq!(scan, json(&report));
    assert!(report.stderr.is_empty());
}

#[test]
fn german_is_default_and_english_is_selectable() {
    let fixture = Fixture::new();
    let german = fixture
        .command()
        .arg("scan")
        .arg(fixture.root.path())
        .output()
        .unwrap();
    success(&german);
    assert!(String::from_utf8_lossy(&german.stdout).contains("Duplikatgruppen"));
    let english = fixture.scan("text", "en");
    success(&english);
    assert!(String::from_utf8_lossy(&english.stdout).contains("Duplicate groups"));
    assert!(String::from_utf8_lossy(&english.stderr).contains("Discovering files"));
}

#[test]
fn help_is_localised_without_scanning_or_creating_state() {
    for (args, marker) in [
        (vec!["--help"], "Aufruf:"),
        (vec!["scan", "--help"], "Testverzeichnisse"),
        (vec!["--language", "en", "--help"], "Usage:"),
        (
            vec!["scan", "--language=en", "--help"],
            "Scan fixture directories",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dphunt"))
            .args(args)
            .env_remove("DUPLICATE_HUNTER_SANDBOX")
            .output()
            .unwrap();
        success(&output);
        assert!(String::from_utf8_lossy(&output.stdout).contains(marker));
    }
}

#[test]
fn unknown_flags_and_invalid_worker_limits_return_usage_error() {
    let fixture = Fixture::new();
    for argument in [
        "--unknown",
        "--workers=0",
        "--workers=65",
        "--max-open-files=0",
    ] {
        let output = fixture
            .command()
            .arg("scan")
            .arg(fixture.root.path())
            .arg(argument)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Ungültige Argumente"));
    }
    assert!(!fixture.db().exists());
}

#[test]
fn runtime_gate_and_scan_allowlist_prevent_host_style_paths() {
    let fixture = Fixture::new();
    let output = fixture
        .command()
        .env_remove("DUPLICATE_HUNTER_SANDBOX")
        .arg("scan")
        .arg(fixture.root.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert!(!fixture.db().exists());
    for path in [
        "/",
        "/etc",
        "/workspace/fixtures/../../etc",
        "C:\\Users\\harpe",
        "/workspace/state",
    ] {
        let output = fixture.command().args(["scan", path]).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(!fixture.db().exists());
    }
}

#[test]
fn state_cannot_be_written_into_scan_data() {
    let fixture = Fixture::new();
    let path = fixture.root.path().join("scans.sqlite");
    let output = Command::new(env!("CARGO_BIN_EXE_dphunt"))
        .arg("--database")
        .arg(&path)
        .arg("scan")
        .arg(fixture.root.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert!(!path.exists());
    assert_eq!(fs::read(fixture.root.path().join("a")).unwrap(), b"same");
}

#[test]
fn missing_and_invalid_reports_never_create_database() {
    let fixture = Fixture::new();
    let output = fixture.command().arg("report").output().unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert!(!fixture.db().exists());
    success(&fixture.scan("json", "de"));
    let before = fs::read(fixture.db()).unwrap();
    let output = fixture
        .command()
        .args(["report", "--id", "does-not-exist"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(fs::read(fixture.db()).unwrap(), before);
}

#[test]
fn invalid_roots_have_no_persisted_scan() {
    let fixture = Fixture::new();
    let output = fixture
        .command()
        .arg("scan")
        .arg(fixture.root.path().join("missing"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(!fixture.db().exists());
}

#[test]
fn partial_scans_have_json_and_exit_one_and_reports_preserve_status() {
    let fixture = Fixture::new();
    let output = fixture
        .command()
        .args(["scan", "--format", "json"])
        .arg(fixture.root.path())
        .arg(fixture.root.path().join("missing"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(json(&output)["status"], "partial");
    let report = fixture
        .command()
        .args(["report", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(report.status.code(), Some(1));
    assert_eq!(json(&output), json(&report));
}

#[test]
fn quiet_keeps_stdout_machine_readable_without_progress() {
    let fixture = Fixture::new();
    let output = fixture
        .command()
        .args(["--quiet", "scan", "--format", "json"])
        .arg(fixture.root.path())
        .output()
        .unwrap();
    success(&output);
    assert!(output.stderr.is_empty());
    assert_eq!(
        json(&output)["duplicate_groups"].as_array().unwrap().len(),
        1
    );
}

#[cfg(unix)]
#[test]
fn state_symlinks_and_hardlinks_are_rejected() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    symlink(fixture.root.path().join("a"), fixture.db()).unwrap();
    assert_eq!(fixture.scan("json", "de").status.code(), Some(4));
    fs::remove_file(fixture.db()).unwrap();
    fs::hard_link(fixture.root.path().join("a"), fixture.db()).unwrap();
    assert_eq!(fixture.scan("json", "de").status.code(), Some(4));
    assert_eq!(fs::read(fixture.root.path().join("a")).unwrap(), b"same");
}

#[test]
fn readonly_image_fixtures_remain_unchanged_after_real_scan() {
    let fixture = Fixture::new();
    let path = Path::new("/opt/fixtures/original.txt");
    let before = fs::read(path).unwrap();
    let output = fixture
        .command()
        .args(["scan", "/opt/fixtures", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(fs::read(path).unwrap(), before);
    let value = json(&output);
    assert_eq!(value["duplicate_groups"].as_array().unwrap().len(), 2);
    assert_eq!(value["potential_savings"], before.len() as u64);
    assert_eq!(value["stats"]["skipped_symlinks"], 1);
}

#[cfg(unix)]
#[test]
fn terminal_control_characters_in_paths_are_escaped() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("\u{1b}[2J\nname"), b"same").unwrap();
    let output = fixture.scan("text", "de");
    success(&output);
    assert!(!output.stdout.contains(&0x1b));
    assert!(String::from_utf8_lossy(&output.stdout).contains("\\u{1b}"));
}

#[cfg(unix)]
#[test]
fn sigint_saves_a_cancelled_result_and_returns_130() {
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
    };
    let fixture = Fixture::new();
    // Sparse synthetic files keep setup cheap while preventing a completed scan
    // before the parent can signal after the first progress message.
    for index in 0..16 {
        fs::File::create(fixture.root.path().join(format!("large-{index}")))
            .unwrap()
            .set_len(64 * 1024 * 1024)
            .unwrap();
    }
    let mut child = fixture
        .command()
        .args(["scan", "--format", "json"])
        .arg(fixture.root.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut first = String::new();
    stderr.read_line(&mut first).unwrap();
    assert!(first.contains("Dateien erfassen"), "{first}");
    assert!(
        Command::new("sh")
            .args(["-c", "kill -INT \"$1\"", "signal", &child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(130));
    assert_eq!(json(&output)["status"], "cancelled");
    let report = fixture
        .command()
        .args(["report", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(report.status.code(), Some(130));
    assert_eq!(json(&report), json(&output));
}

#[test]
fn subsequent_scans_rehash_files_instead_of_reusing_stored_hashes() {
    let fixture = Fixture::new();
    let first = fixture.scan("json", "de");
    let second = fixture.scan("json", "en");
    success(&first);
    success(&second);
    let first = json(&first);
    let second = json(&second);
    assert_ne!(first["id"], second["id"]);
    assert_eq!(first["stats"]["bytes_read"], 16);
    assert_eq!(second["stats"]["bytes_read"], 16);
    assert_eq!(first["duplicate_groups"], second["duplicate_groups"]);
}

#[test]
fn analysis_report_scopes_filters_but_keeps_all_group_locations() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.root.path().join("inside")).unwrap();
    fs::write(fixture.root.path().join("inside/name.TXT"), b"same").unwrap();
    success(&fixture.scan("json", "de"));
    let before = fs::read(fixture.db()).unwrap();
    let output = fixture
        .command()
        .args(["report", "--analysis", "--format", "json", "--directory"])
        .arg(fixture.root.path().join("inside"))
        .args(["--extension", ".txt", "--search", "NAME", "--min-size", "4"])
        .output()
        .unwrap();
    success(&output);
    let view = json(&output);
    assert_eq!(view["duplicate_summary"]["group_count"], 1);
    assert_eq!(view["duplicate_summary"]["matching_location_count"], 1);
    assert_eq!(view["duplicate_summary"]["location_count"], 3);
    assert_eq!(view["directory"]["total_size"], 4);
    assert_eq!(
        view["duplicate_groups"][0]["locations"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(fs::read(fixture.db()).unwrap(), before);
    assert!(output.stderr.is_empty());
}

#[test]
fn analysis_reveal_selects_file_in_treemap_and_keeps_query() {
    let fixture = Fixture::new();
    let scan = fixture.scan("json", "de");
    success(&scan);
    let file_id = json(&scan)["files"][0]["id"].as_u64().unwrap().to_string();
    let output = fixture
        .command()
        .args([
            "report",
            "--analysis",
            "--format",
            "json",
            "--reveal-file",
            &file_id,
            "--search",
            "does-not-match",
        ])
        .output()
        .unwrap();
    success(&output);
    let view = json(&output);
    assert_eq!(
        view["navigation"]["selected_file_id"]
            .as_u64()
            .unwrap()
            .to_string(),
        file_id
    );
    assert_eq!(view["navigation"]["view"], "treemap");
    assert_eq!(view["query"]["search"], "does-not-match");
    assert!(view["duplicate_groups"].as_array().unwrap().is_empty());
    assert_eq!(view["children"].as_array().unwrap().len(), 2);
}

#[test]
fn analysis_reports_are_language_independent_and_old_raw_report_is_preserved() {
    let fixture = Fixture::new();
    let scan = fixture.scan("json", "de");
    success(&scan);
    let de = fixture
        .command()
        .args(["report", "--analysis", "--format", "json"])
        .output()
        .unwrap();
    let en = fixture
        .command()
        .args([
            "report",
            "--analysis",
            "--format",
            "json",
            "--language",
            "en",
        ])
        .output()
        .unwrap();
    success(&de);
    success(&en);
    assert_eq!(json(&de), json(&en));
    let raw = fixture
        .command()
        .args(["report", "--format", "json"])
        .output()
        .unwrap();
    success(&raw);
    assert_eq!(json(&raw), json(&scan));
    let text = fixture
        .command()
        .args(["report", "--analysis", "--language", "en"])
        .output()
        .unwrap();
    success(&text);
    assert!(String::from_utf8_lossy(&text.stdout).contains("Shared analysis"));
}

#[test]
fn analysis_modes_have_valid_normalised_rectangles_and_show_zero_weight_entries() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("empty"), b"").unwrap();
    success(&fixture.scan("json", "de"));
    for mode in ["storage", "duplicates", "files"] {
        let output = fixture
            .command()
            .args(["report", "--analysis", "--format", "json", "--directory"])
            .arg(fixture.root.path())
            .args(["--mode", mode, "--width", "80", "--height", "24"])
            .output()
            .unwrap();
        success(&output);
        let view = json(&output);
        assert_eq!(view["mode"], mode);
        let expected = if mode == "files" { 3 } else { 8 };
        assert_eq!(view["layout"]["total_weight"], expected);
        if mode == "files" {
            assert!(
                view["layout"]["zero_weight_ids"]
                    .as_array()
                    .unwrap()
                    .is_empty()
            );
        } else {
            assert_eq!(
                view["layout"]["zero_weight_ids"].as_array().unwrap().len(),
                1
            );
        }
        let area: f64 = view["layout"]["rectangles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["width"].as_f64().unwrap() * r["height"].as_f64().unwrap())
            .sum();
        assert!((area - 1.0).abs() < 1e-10);
    }
}

#[test]
fn invalid_analysis_parameters_return_usage_code_without_changing_database() {
    let fixture = Fixture::new();
    success(&fixture.scan("json", "de"));
    let before = fs::read(fixture.db()).unwrap();
    for args in [
        vec!["report", "--search", "a"],
        vec!["report", "--analysis", "--width", "0"],
        vec!["report", "--analysis", "--height", "NaN"],
        vec!["report", "--analysis", "--min-area", "2"],
        vec!["report", "--analysis", "--reveal-file", "999999"],
        vec!["report", "--analysis", "--directory", "/not/in/saved/scan"],
        vec!["report", "--analysis", "--extension", "bad/ext"],
    ] {
        let output = fixture.command().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
    assert_eq!(fs::read(fixture.db()).unwrap(), before);
}

#[test]
fn saved_analysis_works_even_after_source_fixtures_are_removed() {
    let fixture = Fixture::new();
    success(&fixture.scan("json", "de"));
    fs::remove_file(fixture.root.path().join("a")).unwrap();
    fs::remove_file(fixture.root.path().join("b")).unwrap();
    let output = fixture
        .command()
        .args(["report", "--analysis", "--format", "json"])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(json(&output)["duplicate_summary"]["group_count"], 1);
}

#[test]
fn partial_scan_analysis_preserves_source_errors_and_exit_code() {
    let fixture = Fixture::new();
    let scan = fixture
        .command()
        .arg("scan")
        .arg(fixture.root.path())
        .arg(fixture.root.path().join("missing"))
        .output()
        .unwrap();
    assert_eq!(scan.status.code(), Some(1));
    let output = fixture
        .command()
        .args(["report", "--analysis", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let view = json(&output);
    assert_eq!(view["scan_status"], "partial");
    assert_eq!(view["scan_errors"].as_array().unwrap().len(), 1);
    assert!(
        !view["duplicate_summary"]["savings_complete"]
            .as_bool()
            .unwrap()
    );
    let output = fixture
        .command()
        .args(["report", "--analysis"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Teilergebnis"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Hinweis:"));
}

#[test]
fn tui_requires_a_terminal_without_creating_application_state() {
    let fixture = Fixture::new();
    let output = fixture.command().arg("tui").output().unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&output.stderr).contains("interaktives Terminal"));
    assert!(!fixture.db().exists());
    assert!(!output.stdout.contains(&0x1b));
    for args in [
        vec!["tui", "--format", "json"],
        vec!["tui", "/etc"],
        vec!["tui", "--workers", "0"],
    ] {
        let output = fixture.command().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(!fixture.db().exists());
    }
}

#[test]
fn tui_help_is_localised_and_noninteractive() {
    for (language, expected) in [
        ("de", "Interaktive Terminaloberfläche"),
        ("en", "interactive terminal interface"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dphunt"))
            .args(["tui", "--help", "--language", language])
            .output()
            .unwrap();
        success(&output);
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}
