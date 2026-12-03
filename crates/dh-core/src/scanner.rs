use crate::{
    hashing,
    models::timestamp,
    platform::{self, Snapshot},
    *,
};
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, HashSet},
    fs, io,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::SystemTime,
};
use walkdir::WalkDir;

#[derive(Clone, Debug)]
pub struct ScanOptions {
    pub roots: Vec<PathBuf>,
    pub workers: usize,
    pub max_open_files: usize,
    /// Application-owned directories omitted from traversal (not user content).
    pub excluded_paths: Vec<PathBuf>,
    pub min_duplicate_size: u64,
    pub ignore_hardlink_aliases: bool,
}

impl ScanOptions {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            roots,
            workers: 4,
            max_open_files: 4,
            excluded_paths: Vec::new(),
            min_duplicate_size: 0,
            ignore_hardlink_aliases: false,
        }
    }
}

#[derive(Clone)]
pub struct ScanControl {
    cancelled: Arc<AtomicBool>,
    bytes: Arc<AtomicU64>,
    seen: Arc<AtomicU64>,
    observer: Arc<dyn Fn(ScanEvent) + Send + Sync>,
}

impl Default for ScanControl {
    fn default() -> Self {
        Self::with_observer(|_| {})
    }
}

impl ScanControl {
    pub fn with_observer(observer: impl Fn(ScanEvent) + Send + Sync + 'static) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            bytes: Arc::new(AtomicU64::new(0)),
            seen: Arc::new(AtomicU64::new(0)),
            observer: Arc::new(observer),
        }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    pub(crate) fn add_bytes(&self, amount: u64) {
        self.bytes.fetch_add(amount, Ordering::Relaxed);
    }
    pub(crate) fn emit(&self, kind: EventKind, phase: ScanPhase, path: Option<NativePath>) {
        (self.observer)(ScanEvent {
            kind,
            phase,
            path,
            files_seen: self.seen.load(Ordering::Relaxed),
            bytes_read: self.bytes.load(Ordering::Relaxed),
        });
    }
}

struct Candidate {
    path: PathBuf,
    snapshot: Snapshot,
    entry: FileEntry,
}

pub fn scan(options: &ScanOptions, control: &ScanControl) -> Result<ScanResult, ScanError> {
    if options.roots.is_empty()
        || !(1..=64).contains(&options.workers)
        || !(1..=256).contains(&options.max_open_files)
    {
        return Err(ScanError::InvalidOptions);
    }
    control.bytes.store(0, Ordering::Relaxed);
    control.seen.store(0, Ordering::Relaxed);
    let started = SystemTime::now();
    let mut errors = Vec::new();
    let mut roots = Vec::new();
    for root in &options.roots {
        match platform::path_without_links(root).and_then(|p| {
            if p.is_dir() {
                Ok(p)
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "scan root must be a directory",
                ))
            }
        }) {
            Ok(path) => roots.push(path),
            Err(error) => errors.push(issue(root, IssueKind::InvalidRoot, error)),
        }
    }
    roots.sort();
    roots.dedup();
    let mut disjoint = Vec::<PathBuf>::new();
    for root in roots {
        if !disjoint.iter().any(|parent| root.starts_with(parent)) {
            disjoint.push(root);
        }
    }
    if disjoint.is_empty() {
        return Err(ScanError::NoValidRoots(errors));
    }
    let workers = options.workers.min(options.max_open_files);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build()
        .map_err(|e| ScanError::WorkerPool(e.to_string()))?;
    let mut directories = Vec::new();
    let excluded: Vec<_> = options
        .excluded_paths
        .iter()
        .map(|path| {
            platform::path_without_links(path)
                .map_err(|error| ScanError::WorkerPool(format!("invalid exclusion: {error}")))
        })
        .collect::<Result<_, _>>()?;
    let mut candidates = Vec::new();
    let mut skipped_symlinks = 0;
    control.emit(EventKind::PhaseStarted, ScanPhase::Discovering, None);
    'roots: for root in &disjoint {
        let mut walker = WalkDir::new(root)
            .follow_links(false)
            .follow_root_links(false)
            .max_open(1)
            .sort_by_file_name()
            .into_iter();
        while let Some(entry) = walker.next() {
            if control.is_cancelled() {
                break 'roots;
            }
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    errors.push(issue(error.path().unwrap_or(root), IssueKind::Io, &error));
                    continue;
                }
            };
            let path = entry.path();
            if excluded.iter().any(|base| path.starts_with(base)) {
                if entry.file_type().is_dir() {
                    walker.skip_current_dir();
                }
                continue;
            }
            let metadata = match fs::symlink_metadata(path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    errors.push(issue(path, IssueKind::Io, error));
                    continue;
                }
            };
            if platform::is_link(&metadata) {
                skipped_symlinks += 1;
                if entry.file_type().is_dir() {
                    walker.skip_current_dir();
                }
                continue;
            }
            if let Err(error) = platform::path_without_links(path) {
                errors.push(issue(path, IssueKind::Changed, error));
                if entry.file_type().is_dir() {
                    walker.skip_current_dir();
                }
                continue;
            }
            if metadata.is_dir() {
                directories.push(NativePath::new(path));
                continue;
            }
            if !metadata.is_file() {
                continue;
            }
            let opened = platform::open_readonly(path)
                .and_then(|file| Ok((Snapshot::from_file(&file)?, platform::storage(&file))));
            let (snapshot, storage, error) = match opened {
                Ok((snapshot, storage)) => (snapshot, storage, None),
                Err(error) => (
                    Snapshot::from_metadata(&metadata, None)
                        .map_err(|e| ScanError::WorkerPool(e.to_string()))?,
                    StorageInfo::default(),
                    Some(issue(path, IssueKind::Io, error)),
                ),
            };
            let native = NativePath::new(path);
            let status = if error.is_some() {
                FileStatus::Unreadable
            } else {
                FileStatus::Discovered
            };
            let file = FileEntry {
                id: 0,
                path: native.clone(),
                name: NativePath::new(std::path::Path::new(path.file_name().unwrap_or_default())),
                size: snapshot.size,
                storage,
                modified_at: snapshot.modified.map(timestamp),
                filesystem_identity: snapshot.identity.clone(),
                partial_hash: None,
                full_hash: None,
                status,
                error,
            };
            candidates.push(Candidate {
                path: path.into(),
                snapshot,
                entry: file,
            });
            control.seen.fetch_add(1, Ordering::Relaxed);
            control.emit(
                EventKind::FileDiscovered,
                ScanPhase::Discovering,
                Some(native),
            );
        }
    }
    candidates.sort_by(|a, b| a.path.cmp(&b.path));
    for (index, candidate) in candidates.iter_mut().enumerate() {
        candidate.entry.id = index as u64 + 1;
    }
    let mut identities = HashSet::new();
    for candidate in &mut candidates {
        if candidate.entry.error.is_some() {
            continue;
        }
        if candidate.entry.size < options.min_duplicate_size {
            candidate.entry.status = FileStatus::BelowMinimum;
        } else if options.ignore_hardlink_aliases
            && candidate
                .entry
                .filesystem_identity
                .as_ref()
                .is_some_and(|id| !identities.insert(id.clone()))
        {
            candidate.entry.status = FileStatus::HardlinkAlias;
        }
    }
    let mut sizes = BTreeMap::<u64, usize>::new();
    for candidate in &candidates {
        if candidate.entry.status == FileStatus::Discovered {
            *sizes.entry(candidate.entry.size).or_default() += 1;
        }
    }
    for candidate in &mut candidates {
        if candidate.entry.status == FileStatus::Discovered && sizes[&candidate.entry.size] == 1 {
            candidate.entry.status = FileStatus::UniqueSize;
        }
    }
    control.emit(EventKind::PhaseStarted, ScanPhase::PartialHash, None);
    pool.install(|| {
        candidates
            .par_iter_mut()
            .filter(|c| c.entry.status == FileStatus::Discovered)
            .for_each(|c| hash_candidate(c, ScanPhase::PartialHash, control))
    });
    let partial_hashed = candidates
        .iter()
        .filter(|c| c.entry.partial_hash.is_some())
        .count() as u64;
    let mut partials = BTreeMap::<(u64, String), usize>::new();
    for candidate in &candidates {
        if let Some(hash) = &candidate.entry.partial_hash {
            *partials
                .entry((candidate.entry.size, hash.clone()))
                .or_default() += 1;
        }
    }
    control.emit(EventKind::PhaseStarted, ScanPhase::FullHash, None);
    pool.install(|| {
        candidates
            .par_iter_mut()
            .filter(|c| {
                c.entry
                    .partial_hash
                    .as_ref()
                    .is_some_and(|h| partials[&(c.entry.size, h.clone())] > 1)
            })
            .for_each(|c| hash_candidate(c, ScanPhase::FullHash, control))
    });
    let full_hashed = candidates
        .iter()
        .filter(|c| c.entry.full_hash.is_some())
        .count() as u64;
    control.emit(EventKind::PhaseStarted, ScanPhase::Finalizing, None);
    for candidate in &mut candidates {
        if control.is_cancelled() {
            if matches!(
                candidate.entry.status,
                FileStatus::Discovered | FileStatus::PartialOnly
            ) {
                candidate.entry.status = FileStatus::Cancelled;
            }
            continue;
        }
        if candidate.entry.error.is_none()
            && let Err(error) = hashing::validate(&candidate.path, &candidate.snapshot)
        {
            fail_candidate(candidate, error);
        }
    }
    let mut groups = BTreeMap::<(u64, String), Vec<&FileEntry>>::new();
    if !control.is_cancelled() {
        for candidate in &candidates {
            if candidate.entry.status == FileStatus::Verified
                && let Some(hash) = &candidate.entry.full_hash
            {
                groups
                    .entry((candidate.entry.size, hash.clone()))
                    .or_default()
                    .push(&candidate.entry);
            }
        }
    }
    let mut duplicate_groups = Vec::new();
    for ((size, full_hash), files) in groups {
        if files.len() < 2 {
            continue;
        }
        let identities: Option<HashSet<FileIdentity>> = files
            .iter()
            .map(|f| f.filesystem_identity.clone())
            .collect();
        let physical_copy_count = identities.map(|identities| identities.len() as u64);
        let potential_savings = physical_copy_count
            .map(|count| checked_multiply(size, count.saturating_sub(1)))
            .transpose()?;
        let copy_count = files.len() as u64;
        duplicate_groups.push(DuplicateGroup {
            id: duplicate_groups.len() as u64 + 1,
            size,
            full_hash,
            verification: "blake3_full_hash".into(),
            file_ids: files.iter().map(|file| file.id).collect(),
            copy_count,
            physical_copy_count,
            duplicate_bytes: checked_multiply(size, copy_count)?,
            potential_savings,
        });
    }
    for candidate in &candidates {
        if let Some(error) = &candidate.entry.error {
            errors.push(error.clone());
        } else if candidate.snapshot.identity.is_none() {
            errors.push(issue(
                &candidate.path,
                IssueKind::IdentityUnavailable,
                "filesystem identity unavailable; savings may be unknown",
            ));
        }
    }
    errors.sort_by(|a, b| a.path.raw.cmp(&b.path.raw).then(a.detail.cmp(&b.detail)));
    directories.sort_by(|a, b| a.raw.cmp(&b.raw));
    if control.is_cancelled() {
        duplicate_groups.clear();
    }
    let total_bytes = checked_sum(candidates.iter().map(|c| c.entry.size))?;
    let duplicate_bytes = checked_sum(duplicate_groups.iter().map(|g| g.duplicate_bytes))?;
    let potential_savings =
        checked_sum(duplicate_groups.iter().filter_map(|g| g.potential_savings))?;
    let savings_complete = errors.is_empty()
        && !control.is_cancelled()
        && !candidates
            .iter()
            .any(|c| c.entry.status == FileStatus::BelowMinimum)
        && duplicate_groups
            .iter()
            .all(|g| g.potential_savings.is_some());
    let status = if control.is_cancelled() {
        ScanStatus::Cancelled
    } else if errors.is_empty() {
        ScanStatus::Complete
    } else {
        ScanStatus::Partial
    };
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = format!(
        "{}-{}-{}",
        timestamp(started),
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    );
    tracing::info!(
        files = candidates.len(),
        groups = duplicate_groups.len(),
        ?status,
        "scan finished"
    );
    Ok(ScanResult {
        schema_version: 2,
        settings: ScanSettings {
            excluded_paths: excluded.iter().map(|p| NativePath::new(p)).collect(),
            min_duplicate_size: options.min_duplicate_size,
            ignore_hardlink_aliases: options.ignore_hardlink_aliases,
        },
        id,
        requested_roots: options.roots.iter().map(|p| NativePath::new(p)).collect(),
        roots: disjoint.iter().map(|p| NativePath::new(p)).collect(),
        directories,
        started_at: timestamp(started),
        completed_at: timestamp(SystemTime::now()),
        status,
        total_files: candidates.len() as u64,
        total_bytes,
        duplicate_bytes,
        potential_savings,
        savings_complete,
        files: candidates.into_iter().map(|c| c.entry).collect(),
        duplicate_groups,
        errors,
        stats: ScanStats {
            skipped_symlinks,
            partial_hashed,
            full_hashed,
            bytes_read: control.bytes.load(Ordering::Relaxed),
            workers,
        },
    })
}

fn hash_candidate(candidate: &mut Candidate, phase: ScanPhase, control: &ScanControl) {
    if control.is_cancelled() {
        candidate.entry.status = FileStatus::Cancelled;
        return;
    }
    control.emit(
        EventKind::HashStarted,
        phase,
        Some(candidate.entry.path.clone()),
    );
    match hashing::hash(&candidate.path, &candidate.snapshot, phase, control) {
        Ok(hash) if phase == ScanPhase::PartialHash => {
            candidate.entry.partial_hash = Some(hash);
            candidate.entry.status = FileStatus::PartialOnly;
        }
        Ok(hash) => {
            candidate.entry.full_hash = Some(hash);
            candidate.entry.status = FileStatus::Verified;
        }
        Err(error) if error.kind() == io::ErrorKind::Interrupted => {
            candidate.entry.status = FileStatus::Cancelled;
            candidate.entry.full_hash = None;
        }
        Err(error) => fail_candidate(candidate, error),
    }
    control.emit(
        EventKind::HashFinished,
        phase,
        Some(candidate.entry.path.clone()),
    );
}

fn fail_candidate(candidate: &mut Candidate, error: io::Error) {
    let unreadable = error.kind() == io::ErrorKind::PermissionDenied;
    candidate.entry.status = if unreadable {
        FileStatus::Unreadable
    } else {
        FileStatus::Changed
    };
    candidate.entry.partial_hash = None;
    candidate.entry.full_hash = None;
    candidate.entry.error = Some(issue(
        &candidate.path,
        if unreadable {
            IssueKind::Io
        } else {
            IssueKind::Changed
        },
        error,
    ));
}

fn issue(path: &std::path::Path, kind: IssueKind, error: impl std::fmt::Display) -> ScanIssue {
    ScanIssue {
        path: NativePath::new(path),
        kind,
        detail: error.to_string(),
    }
}

fn checked_multiply(a: u64, b: u64) -> Result<u64, ScanError> {
    a.checked_mul(b).ok_or(ScanError::MetricOverflow)
}
fn checked_sum(mut values: impl Iterator<Item = u64>) -> Result<u64, ScanError> {
    values.try_fold(0_u64, |sum, value| {
        sum.checked_add(value).ok_or(ScanError::MetricOverflow)
    })
}
