use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
};

/// Lossless native paths; `display` is for presentation, never a path identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativePath {
    pub display: String,
    pub encoding: String,
    pub raw: Vec<u8>,
}

impl NativePath {
    pub fn new(path: &Path) -> Self {
        #[cfg(unix)]
        let (encoding, raw) = {
            use std::os::unix::ffi::OsStrExt;
            ("unix_bytes", path.as_os_str().as_bytes().to_vec())
        };
        #[cfg(windows)]
        let (encoding, raw) = {
            use std::os::windows::ffi::OsStrExt;
            (
                "windows_utf16le",
                path.as_os_str()
                    .encode_wide()
                    .flat_map(u16::to_le_bytes)
                    .collect(),
            )
        };
        Self {
            display: path.to_string_lossy().into_owned(),
            encoding: encoding.into(),
            raw,
        }
    }

    pub fn to_path_buf(&self) -> io::Result<PathBuf> {
        #[cfg(unix)]
        if self.encoding == "unix_bytes" {
            use std::os::unix::ffi::OsStringExt;
            return Ok(PathBuf::from(OsString::from_vec(self.raw.clone())));
        }
        #[cfg(windows)]
        if self.encoding == "windows_utf16le" && self.raw.len().is_multiple_of(2) {
            use std::os::windows::ffi::OsStringExt;
            let wide: Vec<u16> = self
                .raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b))
                .collect();
            return Ok(PathBuf::from(OsString::from_wide(&wide)));
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incompatible native path encoding",
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FileIdentity {
    pub volume: u64,
    pub index: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Discovered,
    UniqueSize,
    PartialOnly,
    Verified,
    Unreadable,
    Changed,
    Cancelled,
    BelowMinimum,
    HardlinkAlias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueKind {
    InvalidRoot,
    Io,
    Changed,
    UnsupportedFile,
    IdentityUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanIssue {
    pub path: NativePath,
    pub kind: IssueKind,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub id: u64,
    pub path: NativePath,
    pub name: NativePath,
    pub size: u64,
    #[serde(default)]
    pub storage: StorageInfo,
    /// Nanoseconds since Unix epoch, signed decimal, preserving full precision.
    pub modified_at: Option<String>,
    pub filesystem_identity: Option<FileIdentity>,
    pub partial_hash: Option<String>,
    pub full_hash: Option<String>,
    pub status: FileStatus,
    pub error: Option<ScanIssue>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageInfo {
    pub allocated_size: Option<u64>,
    pub sparse: Option<bool>,
    pub compressed: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanSettings {
    pub excluded_paths: Vec<NativePath>,
    pub min_duplicate_size: u64,
    pub ignore_hardlink_aliases: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub id: u64,
    pub size: u64,
    pub full_hash: String,
    pub verification: String,
    pub file_ids: Vec<u64>,
    /// Number of paths. Hardlink aliases remain visible.
    pub copy_count: u64,
    pub physical_copy_count: Option<u64>,
    pub duplicate_bytes: u64,
    /// Unknown if a platform cannot supply a stable filesystem identity.
    pub potential_savings: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Complete,
    Partial,
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanStats {
    pub skipped_symlinks: u64,
    pub partial_hashed: u64,
    pub full_hashed: u64,
    pub bytes_read: u64,
    pub workers: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanResult {
    pub schema_version: u32,
    #[serde(default)]
    pub settings: ScanSettings,
    pub id: String,
    pub requested_roots: Vec<NativePath>,
    pub roots: Vec<NativePath>,
    pub directories: Vec<NativePath>,
    pub started_at: String,
    pub completed_at: String,
    pub status: ScanStatus,
    pub total_files: u64,
    pub total_bytes: u64,
    pub duplicate_bytes: u64,
    /// Sum of known group savings, never a physical allocation measurement.
    pub potential_savings: u64,
    pub savings_complete: bool,
    pub files: Vec<FileEntry>,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub errors: Vec<ScanIssue>,
    pub stats: ScanStats,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanPhase {
    Discovering,
    PartialHash,
    FullHash,
    Finalizing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    PhaseStarted,
    FileDiscovered,
    HashStarted,
    HashProgress,
    HashFinished,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScanEvent {
    pub kind: EventKind,
    pub phase: ScanPhase,
    pub path: Option<NativePath>,
    pub files_seen: u64,
    pub bytes_read: u64,
}

#[derive(Debug)]
pub enum ScanError {
    InvalidOptions,
    NoValidRoots(Vec<ScanIssue>),
    WorkerPool(String),
    MetricOverflow,
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ScanError {}

pub(crate) fn timestamp(time: std::time::SystemTime) -> String {
    match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos().to_string(),
        Err(e) => format!("-{}", e.duration().as_nanos()),
    }
}
