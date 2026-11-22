use crate::locale::{self as ui, Language, text};
use dh_core::path_without_links;
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};
pub type PolicyResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn ensure(language: Language) -> PolicyResult<()> {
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
pub fn allowed_root(path: &Path) -> io::Result<bool> {
    let normal = normalise_absolute(path)?;
    Ok(
        [Path::new("/opt/fixtures"), Path::new("/workspace/fixtures")]
            .iter()
            .any(|base| normal.starts_with(base)),
    )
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
                    "Scanquelle außerhalb der erlaubten Container-Testverzeichnisse",
                    "Scan root outside permitted container fixture directories"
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
    Ok(normal)
}

pub fn database_path(path: &Path, create: bool, language: Language) -> PolicyResult<PathBuf> {
    let normal = normalise_absolute(path)?;
    let base = Path::new("/workspace/state");
    let denied = text(
        language,
        "Die Datenbank muss außerhalb der Scandaten unter /workspace/state liegen; Links sind unzulässig.",
        "The database must be outside scan data under /workspace/state; links are forbidden.",
    );
    if !normal.starts_with(base) || normal == base {
        return Err(denied.into());
    }
    if create {
        fs::create_dir_all(base)?;
    }
    if base.exists() {
        path_without_links(base).map_err(|_| denied)?;
    }
    let parent = normal.parent().ok_or(denied)?;
    // Allow only existing subdirectories, avoiding unexpected directory creation.
    if parent.exists() {
        let canonical = path_without_links(parent).map_err(|_| denied)?;
        if !canonical.starts_with(base) {
            return Err(denied.into());
        }
    } else if create {
        return Err(denied.into());
    }
    if normal.symlink_metadata().is_ok() {
        path_without_links(&normal).map_err(|_| denied)?;
        let file = dh_core::open_readonly(&normal)?;
        // A state file hardlinked to scan data must never be opened for writing.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if file.metadata()?.nlink() > 1 {
                return Err(denied.into());
            }
        }
    }
    Ok(normal)
}
