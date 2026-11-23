//! Native application paths. These functions never inspect scan sources or create files.
use std::{ffi::OsString, io, path::PathBuf};

pub fn enabled() -> bool {
    cfg!(feature = "native-app") && !cfg!(all(windows, feature = "hosted-windows-tests"))
}

pub fn data_directory() -> io::Result<PathBuf> {
    resolve_data_directory(cfg!(windows), |key| std::env::var_os(key))
}

fn resolve_data_directory(
    windows: bool,
    env: impl Fn(&str) -> Option<OsString>,
) -> io::Result<PathBuf> {
    let base = if windows {
        env("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| env("HOME").map(|v| PathBuf::from(v).join(".local/share")))
    };
    let base = base.filter(|p| p.is_absolute()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "No absolute local application data directory available",
        )
    })?;
    Ok(base.join("DuplicateHunter"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(unix)]
    fn linux_data_paths_use_xdg_then_home_and_reject_relative_bases() {
        assert_eq!(
            resolve_data_directory(false, |key| match key {
                "XDG_DATA_HOME" => Some("/local/data".into()),
                "HOME" => Some("/home/person".into()),
                _ => None,
            })
            .unwrap(),
            PathBuf::from("/local/data/DuplicateHunter")
        );
        assert_eq!(
            resolve_data_directory(false, |key| (key == "HOME").then(|| "/home/person".into()))
                .unwrap(),
            PathBuf::from("/home/person/.local/share/DuplicateHunter")
        );
        assert!(resolve_data_directory(false, |_| None).is_err());
        assert!(resolve_data_directory(false, |_| Some("relative".into())).is_err());
    }
    #[test]
    fn windows_data_paths_require_local_app_data() {
        // Use the executing platform's absolute path syntax, without changing process environment.
        let absolute = std::env::temp_dir();
        assert_eq!(
            resolve_data_directory(true, |key| (key == "LOCALAPPDATA")
                .then(|| absolute.clone().into_os_string()))
            .unwrap(),
            absolute.join("DuplicateHunter")
        );
        assert!(resolve_data_directory(true, |_| None).is_err());
    }
}
