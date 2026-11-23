use crate::locale::{self as ui, Language, text};
use dh_core::path_without_links;
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};
pub type PolicyResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn ensure(language: Language) -> PolicyResult<()> {
    if crate::native::enabled() {
        crate::native::data_directory()?;
        return Ok(());
    }
    #[cfg(all(windows, feature = "hosted-windows-tests"))]
    {
        hosted_windows::ensure(language)
    }
    #[cfg(not(all(windows, feature = "hosted-windows-tests")))]
    {
        if std::env::var("DUPLICATE_HUNTER_SANDBOX").as_deref() != Ok("1")
            || !Path::new("/.dockerenv").exists()
        {
            return Err(text(
                language,
                "Diese Entwicklungsversion läuft ausschließlich in der Docker-Sandbox.",
                "This development version runs exclusively in the Docker sandbox.",
            )
            .into());
        }
        Ok(())
    }
}
pub fn fixture_roots() -> Vec<PathBuf> {
    #[cfg(all(windows, feature = "hosted-windows-tests"))]
    {
        vec![
            hosted_windows::root()
                .unwrap_or_else(|_| PathBuf::from(r"C:\unavailable-isolated-tests"))
                .join("fixtures"),
        ]
    }
    #[cfg(not(all(windows, feature = "hosted-windows-tests")))]
    {
        vec![
            PathBuf::from("/opt/fixtures"),
            PathBuf::from("/workspace/fixtures"),
        ]
    }
}
pub fn state_base() -> PathBuf {
    if crate::native::enabled() {
        // Entry points call ensure first; database_path independently fails closed.
        return crate::native::data_directory().unwrap_or_default();
    }
    #[cfg(all(windows, feature = "hosted-windows-tests"))]
    {
        hosted_windows::root()
            .unwrap_or_else(|_| PathBuf::from(r"C:\unavailable-isolated-tests"))
            .join("state")
    }
    #[cfg(not(all(windows, feature = "hosted-windows-tests")))]
    {
        PathBuf::from("/workspace/state")
    }
}
pub fn allowed_root(path: &Path) -> io::Result<bool> {
    if crate::native::enabled() {
        let canonical = path_without_links(path)?;
        let state = crate::native::data_directory()?;
        let state = if state.exists() {
            path_without_links(&state)?
        } else {
            normalise_absolute(&state)?
        };
        return Ok(canonical.is_dir() && !canonical.starts_with(state));
    }
    let normal = normalise_absolute(path)?;
    Ok(fixture_roots().iter().any(|base| normal.starts_with(base)))
}

pub fn default_roots() -> Vec<PathBuf> {
    if crate::native::enabled() {
        Vec::new()
    } else {
        vec![fixture_roots()[0].clone()]
    }
}

pub fn default_database() -> PathBuf {
    state_base().join("scans.sqlite")
}

pub fn scan_exclusions() -> io::Result<Vec<PathBuf>> {
    if crate::native::enabled() {
        Ok(vec![path_without_links(&crate::native::data_directory()?)?])
    } else {
        Ok(Vec::new())
    }
}
pub fn validate_roots(roots: &[PathBuf], language: Language) -> PolicyResult<()> {
    if roots.is_empty() {
        return Err(text(
            language,
            "Mindestens ein Scanverzeichnis angeben.",
            "Enter at least one scan directory.",
        )
        .into());
    }
    for root in roots {
        if !allowed_root(root)? {
            return Err(format!(
                "{}: {}",
                text(
                    language,
                    if crate::native::enabled() { "Scanquelle ist kein zulässiges Verzeichnis oder gehört zu den Anwendungsdaten" } else { "Scanquelle außerhalb der erlaubten Container-Testverzeichnisse" },
                    if crate::native::enabled() { "Scan root is not a permitted directory or belongs to application data" } else { "Scan root outside permitted container fixture directories" }
                ),
                ui::safe(&root.to_string_lossy())
            )
            .into());
        }
    }
    Ok(())
}
fn normalise_absolute(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut normal = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => {
                normal.pop();
            }
            Component::CurDir => {}
            _ => normal.push(component.as_os_str()),
        }
    }
    #[cfg(windows)]
    {
        use std::{
            ffi::OsString,
            os::windows::ffi::{OsStrExt, OsStringExt},
        };
        let wide: Vec<u16> = normal.as_os_str().encode_wide().collect();
        if wide.starts_with(&[92, 92, 63, 92]) {
            let rest = &wide[4..];
            let ordinary = if rest.starts_with(&[85, 78, 67, 92]) {
                [vec![92, 92], rest[4..].to_vec()].concat()
            } else {
                rest.to_vec()
            };
            normal = PathBuf::from(OsString::from_wide(&ordinary));
        }
    }
    Ok(normal)
}

pub fn database_path(path: &Path, create: bool, language: Language) -> PolicyResult<PathBuf> {
    if crate::native::enabled() {
        crate::native::data_directory()?;
    }
    let normal = normalise_absolute(path)?;
    let base_path = state_base();
    let base = base_path.as_path();
    let denied = text(
        language,
        if crate::native::enabled() {
            "Die Datenbank muss im lokalen Anwendungsdatenverzeichnis liegen; Links sind unzulässig."
        } else {
            "Die Datenbank muss im isolierten Zustandsverzeichnis außerhalb der Scanquellen liegen; Links sind unzulässig."
        },
        if crate::native::enabled() {
            "The database must be in the local application data directory; links are forbidden."
        } else {
            "The database must be in the isolated state directory outside scan sources; links are forbidden."
        },
    );
    if !normal.starts_with(base) || normal == base {
        return Err(denied.into());
    }
    if create {
        // Check existing ancestors before create_dir_all can follow a link.
        let mut ancestor = base;
        while !ancestor.exists() {
            ancestor = ancestor.parent().ok_or(denied)?;
        }
        path_without_links(ancestor).map_err(|_| denied)?;
        fs::create_dir_all(base)?;
    }
    let canonical_base = if base.exists() {
        Some(path_without_links(base).map_err(|_| denied)?)
    } else {
        None
    };
    let parent = normal.parent().ok_or(denied)?;
    // Allow only existing subdirectories, avoiding unexpected directory creation.
    if parent.exists() {
        let canonical = path_without_links(parent).map_err(|_| denied)?;
        if !canonical_base
            .as_ref()
            .is_some_and(|base| canonical.starts_with(base))
        {
            return Err(denied.into());
        }
    } else if create {
        return Err(denied.into());
    }
    if normal.symlink_metadata().is_ok() {
        path_without_links(&normal).map_err(|_| denied)?;
        let file = dh_core::open_readonly(&normal)?;
        // A state file hardlinked to scan data must never be opened for writing.
        if dh_core::file_link_count(&file)? > 1 {
            return Err(denied.into());
        }
    }
    Ok(normal)
}

#[cfg(all(windows, feature = "hosted-windows-tests"))]
mod hosted_windows {
    use super::*;
    fn env(name: &str) -> PolicyResult<String> {
        Ok(std::env::var(name)?)
    }
    pub fn root() -> PolicyResult<PathBuf> {
        let run = env("GITHUB_RUN_ID")?;
        let attempt = env("GITHUB_RUN_ATTEMPT")?;
        if ![&run, &attempt]
            .iter()
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err("Invalid hosted run identity".into());
        }
        Ok(PathBuf::from(env("RUNNER_TEMP")?).join(format!("duplicate-hunter-{run}-{attempt}")))
    }
    pub fn ensure(language: Language) -> PolicyResult<()> {
        let denied = text(
            language,
            "Windows-Tests sind nur auf einem isolierten GitHub-Hosted-Runner freigegeben.",
            "Windows tests are permitted only on an isolated GitHub-hosted runner.",
        );
        if !matches!(env("GITHUB_ACTIONS").as_deref(), Ok("true"))
            || !matches!(env("RUNNER_ENVIRONMENT").as_deref(), Ok("github-hosted"))
            || !matches!(env("RUNNER_OS").as_deref(), Ok("Windows"))
            || !matches!(env("DUPLICATE_HUNTER_SANDBOX").as_deref(), Ok("1"))
        {
            return Err(denied.into());
        }
        let root = root().map_err(|_| denied)?;
        if !root.is_absolute() {
            return Err(denied.into());
        }
        let canonical = path_without_links(&root).map_err(|_| denied)?;
        let temp = path_without_links(Path::new(&env("RUNNER_TEMP")?)).map_err(|_| denied)?;
        if canonical.parent() != Some(temp.as_path()) {
            return Err(denied.into());
        }
        let marker = fs::read_to_string(root.join("isolated-run.txt")).map_err(|_| denied)?;
        if marker != format!("{}:{}", env("GITHUB_RUN_ID")?, env("GITHUB_RUN_ATTEMPT")?) {
            return Err(denied.into());
        }
        for path in [root.join("fixtures"), root.join("state")] {
            let checked = path_without_links(&path).map_err(|_| denied)?;
            if !checked.starts_with(&canonical) {
                return Err(denied.into());
            }
        }
        Ok(())
    }
}
