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
