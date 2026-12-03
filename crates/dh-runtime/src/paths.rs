use crate::{locale::Language, native, sandbox};
use dh_core::sources::{Source, SourceKind};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceSelection {
    pub id: String,
    pub path: std::path::PathBuf,
}

pub fn explorer_columns() -> sandbox::PolicyResult<dh_app::ExplorerColumns> {
    sandbox::ensure(Language::De)?;
    let path = sandbox::database_path(
        &sandbox::state_base().join("preferences.sqlite"),
        false,
        Language::De,
    )?;
    if !path.exists() {
        return Ok(dh_app::ExplorerColumns::default());
    }
    Ok(dh_data::Database::read_only(&path)?
        .preference("explorer_columns")?
        .unwrap_or_default())
}

pub fn save_explorer_columns(columns: &dh_app::ExplorerColumns) -> sandbox::PolicyResult<()> {
    sandbox::ensure(Language::De)?;
    let path = sandbox::database_path(
        &sandbox::state_base().join("preferences.sqlite"),
        true,
        Language::De,
    )?;
    dh_data::Database::open(&path)?.set_preference("explorer_columns", columns)
}

pub fn verify_sources(
    selected: &[SourceSelection],
    roots: &[std::path::PathBuf],
) -> sandbox::PolicyResult<()> {
    let selected: Vec<_> = selected
        .iter()
        .filter(|s| roots.iter().any(|r| r.starts_with(&s.path)))
        .collect();
    if selected.is_empty() {
        return Ok(());
    }
    let current = sources()?;
    verify_current(&selected, &current)
}

fn verify_current(selected: &[&SourceSelection], current: &[Source]) -> sandbox::PolicyResult<()> {
    for selected in selected {
        if !current.iter().any(|s| {
            s.available
                && s.id == selected.id
                && s.path.to_path_buf().is_ok_and(|p| p == selected.path)
        }) {
            return Err("Selected source changed or disappeared; select it again / Gewählte Quelle geändert oder entfernt; erneut auswählen".into());
        }
    }
    Ok(())
}

pub fn sources() -> sandbox::PolicyResult<Vec<Source>> {
    sandbox::ensure(Language::De)?;
    if native::enabled() {
        return Ok(dh_core::sources::discover()?);
    }
    Ok(sandbox::default_roots()
        .into_iter()
        .map(|p| dh_core::sources::from_path(p, SourceKind::Unknown, None))
        .collect())
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathAction {
    Copy,
    ShowFile,
    ShowParent,
}

pub fn act(path: &Path, action: PathAction) -> sandbox::PolicyResult<()> {
    sandbox::ensure(Language::De)?;
    if !native::enabled() {
        return Err("Path actions require the native application / Pfadaktionen benötigen die native Anwendung".into());
    }
    if matches!(action, PathAction::Copy) {
        let value = path.to_str().ok_or(
            "Path cannot be represented as clipboard text / Pfad ist nicht als Text darstellbar",
        )?;
        let (program, args): (&str, &[&str]) = if cfg!(windows) {
            ("clip.exe", &[])
        } else if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            ("wl-copy", &[])
        } else {
            ("xclip", &["-selection", "clipboard"])
        };
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
        #[cfg(windows)]
        {
            let bytes: Vec<u8> = std::iter::once(0xfeff)
                .chain(value.encode_utf16())
                .flat_map(u16::to_le_bytes)
                .collect();
            stdin.write_all(&bytes)?;
        }
        #[cfg(not(windows))]
        stdin.write_all(value.as_bytes())?;
        drop(stdin);
        if !child.wait()?.success() {
            return Err("Clipboard command failed / Zwischenablagebefehl fehlgeschlagen".into());
        }
        return Ok(());
    }
    let path = dh_core::path_without_links(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    #[cfg(not(windows))]
    if matches!(action, PathAction::ShowFile) {
        // GVariant strings contain only a percent-encoded URI; no shell is involved.
        let items = format!("[\"{}\"]", file_uri(&path));
        if Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.freedesktop.FileManager1",
                "--object-path",
                "/org/freedesktop/FileManager1",
                "--method",
                "org.freedesktop.FileManager1.ShowItems",
                &items,
                "",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
        {
            return Ok(());
        }
    }
    #[cfg(windows)]
    let status = {
        let mut command = Command::new("explorer.exe");
        if matches!(action, PathAction::ShowFile) {
            let mut select = std::ffi::OsString::from("/select,");
            select.push(path.as_os_str());
            command.arg(select);
        } else {
            command.arg(parent);
        }
        command.status()?
    };
    // Opening the parent in the file manager never executes the selected file.
    #[cfg(not(windows))]
    let status = Command::new("xdg-open").arg(parent).status()?;
    if !status.success() {
        return Err("File manager failed / Dateimanager konnte nicht geöffnet werden".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn file_uri(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
            uri.push(*byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(unix)]
    fn file_manager_uri_encodes_quotes_spaces_and_control_characters() {
        assert_eq!(
            file_uri(Path::new("/folder/a'b\n c.txt")),
            "file:///folder/a%27b%0A%20c.txt"
        );
    }
    #[test]
    fn reused_mount_path_or_removed_source_requires_explicit_reselection() {
        let directory = std::env::temp_dir();
        let source = dh_core::sources::from_path(directory.clone(), SourceKind::Local, None);
        let selection = SourceSelection {
            id: source.id.clone(),
            path: directory,
        };
        assert!(verify_current(&[&selection], std::slice::from_ref(&source)).is_ok());
        let mut replacement = source.clone();
        replacement.id.push_str("-other-device");
        assert!(verify_current(&[&selection], &[replacement]).is_err());
        let mut offline = source;
        offline.available = false;
        assert!(verify_current(&[&selection], &[offline]).is_err());
        assert!(verify_current(&[&selection], &[]).is_err());
    }
}
