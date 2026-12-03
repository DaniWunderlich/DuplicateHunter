use crate::{AnalysisError, NodeKind, ROOT_ID, ScanIndex, TreeNode};
use dh_core::FileIdentity;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExplorerColumns {
    pub allocated: bool,
    pub files: bool,
    pub directories: bool,
    pub share: bool,
}
impl Default for ExplorerColumns {
    fn default() -> Self {
        Self {
            allocated: true,
            files: true,
            directories: true,
            share: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExplorerSort {
    Name,
    #[default]
    Size,
    Allocated,
    Files,
    Directories,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileQuery {
    pub search: String,
    pub extension: Option<String>,
    /// Full filename glob: * = zero or more characters, ? = one, backslash escapes.
    pub wildcard: Option<String>,
    pub min_size: u64,
    pub max_size: Option<u64>,
    pub empty_files: bool,
    pub empty_directories: bool,
    /// Optional statistics segment, using the stable keys returned by statistics.
    pub category: Option<String>,
    pub age: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExplorerOptions {
    pub directory_id: String,
    pub sort: ExplorerSort,
    pub ascending: bool,
    pub limit: usize,
    pub query: FileQuery,
    /// Unix nanoseconds. Defaults to the snapshot completion time in ScanIndex.
    pub as_of: Option<String>,
}
impl Default for ExplorerOptions {
    fn default() -> Self {
        Self {
            directory_id: ROOT_ID.into(),
            sort: ExplorerSort::Size,
            ascending: false,
            limit: 20,
            query: FileQuery::default(),
            as_of: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocation {
    pub known_bytes: u64,
    pub complete: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExplorerEntry {
    pub node: TreeNode,
    pub directory_count: u64,
    /// Deduplicated within this node only; sibling totals need not be additive.
    pub allocation: Allocation,
    pub share: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statistic {
    pub key: String,
    pub file_count: u64,
    pub logical_bytes: u64,
    pub allocation: Allocation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExplorerView {
    pub schema_version: u32,
    pub scan_id: String,
    pub scan_status: dh_core::ScanStatus,
    pub settings: dh_core::ScanSettings,
    pub as_of: String,
    pub options: ExplorerOptions,
    pub directory: ExplorerEntry,
    pub tree: Vec<ExplorerEntry>,
    pub children: Vec<ExplorerEntry>,
    pub largest: Vec<ExplorerEntry>,
    pub matches: Vec<ExplorerEntry>,
    pub match_count: u64,
    pub by_type: Vec<Statistic>,
    pub by_extension: Vec<Statistic>,
    pub by_age: Vec<Statistic>,
}

#[derive(Default)]
struct Aggregate {
    dirs: u64,
    bytes: u64,
    unknown: bool,
    identities: HashSet<FileIdentity>,
}
impl Aggregate {
    fn file(&mut self, file: &dh_core::FileEntry) -> Result<(), AnalysisError> {
        match (&file.filesystem_identity, file.storage.allocated_size) {
            (Some(id), Some(size)) => {
                if self.identities.insert(id.clone()) {
                    self.bytes = add(self.bytes, size)?;
                }
            }
            _ => self.unknown = true,
        }
        Ok(())
    }
    fn allocation(&self) -> Allocation {
        Allocation {
            known_bytes: self.bytes,
            complete: !self.unknown,
        }
    }
}

impl ScanIndex {
    pub fn explorer(&self, options: ExplorerOptions) -> Result<ExplorerView, AnalysisError> {
        let directory = self.require_directory(&options.directory_id)?;
        if options.limit == 0
            || options.limit > 100_000
            || options
                .query
                .max_size
                .is_some_and(|max| max < options.query.min_size)
            || (options.query.empty_files && options.query.empty_directories)
        {
            return Err(AnalysisError::InvalidFilter);
        }
        let pattern = options
            .query
            .wildcard
            .as_deref()
            .map(parse_glob)
            .transpose()?;
        if options.query.category.as_deref().is_some_and(|s| {
            ![
                "videos",
                "archives",
                "images",
                "audio",
                "documents",
                "disk_images",
                "other",
                "no_extension",
            ]
            .contains(&s)
        }) || options
            .query
            .age
            .as_deref()
            .is_some_and(|s| !AGE_KEYS.contains(&s))
        {
            return Err(AnalysisError::InvalidFilter);
        }
        let as_of = options
            .as_of
            .as_deref()
            .unwrap_or(&self.completed_at)
            .parse::<i128>()
            .map_err(|_| AnalysisError::InvalidFilter)?;
        let mut totals: BTreeMap<String, Aggregate> = self
            .nodes
            .keys()
            .map(|id| (id.clone(), Aggregate::default()))
            .collect();
        for node in self.nodes.values() {
            if node.kind == NodeKind::Directory {
                let mut parent = node.parent_id.as_ref();
                while let Some(id) = parent {
                    let total = totals.get_mut(id).expect("index parent");
                    total.dirs = add(total.dirs, 1)?;
                    parent = self.nodes[id].parent_id.as_ref();
                }
            }
        }
        for (file_id, node_id) in &self.file_nodes {
            let file = &self.files[file_id];
            let mut cursor = Some(node_id);
            while let Some(id) = cursor {
                totals.get_mut(id).expect("index node").file(file)?;
                cursor = self.nodes[id].parent_id.as_ref();
            }
        }
        let entry = |node: &TreeNode| ExplorerEntry {
            node: node.clone(),
            directory_count: totals[&node.id].dirs,
            allocation: node.file_id.map_or_else(
                || totals[&node.id].allocation(),
                |id| {
                    let size = self.files[&id].storage.allocated_size;
                    Allocation {
                        known_bytes: size.unwrap_or(0),
                        complete: size.is_some(),
                    }
                },
            ),
            share: if directory.total_size == 0 {
                0.0
            } else {
                node.total_size as f64 / directory.total_size as f64
            },
        };
        let in_scope = |node: &&TreeNode| {
            node.file_id
                .is_some_and(|id| self.contains_file(&directory.id, id))
                || (node.kind == NodeKind::Directory
                    && is_descendant(self, &node.id, &directory.id))
        };
        let mut children: Vec<_> = directory
            .children
            .iter()
            .map(|id| entry(&self.nodes[id]))
            .collect();
        sort_entries(&mut children, options.sort, options.ascending);
        let mut largest: Vec<_> = self
            .nodes
            .values()
            .filter(in_scope)
            .filter(|n| n.kind == NodeKind::File)
            .map(entry)
            .collect();
        sort_entries(&mut largest, ExplorerSort::Size, false);
        largest.truncate(options.limit);
        let mut matches = Vec::new();
        for node in self.nodes.values().filter(in_scope) {
            let q = &options.query;
            if q.empty_directories {
                if node.kind != NodeKind::Directory || !node.children.is_empty() {
                    continue;
                }
            } else if node.kind != NodeKind::File {
                continue;
            }
            let path = node
                .path
                .as_ref()
                .map(|p| p.display.to_lowercase())
                .unwrap_or_default();
            if !path.contains(&q.search.to_lowercase()) {
                continue;
            }
            if pattern
                .as_ref()
                .is_some_and(|p| !matches_glob(p, &node.label.to_lowercase()))
            {
                continue;
            }
            if node.total_size < q.min_size
                || q.max_size.is_some_and(|max| node.total_size > max)
                || (q.empty_files && node.total_size != 0)
            {
                continue;
            }
            let ext = extension(&node.label);
            if q.extension
                .as_ref()
                .is_some_and(|q| ext != q.trim().trim_start_matches('.').to_lowercase())
            {
                continue;
            }
            if q.category.as_ref().is_some_and(|q| q != category(&ext)) {
                continue;
            }
            if q.age.as_ref().is_some_and(|q| {
                node.file_id
                    .map(|id| age_key(self.files[&id].modified_at.as_deref(), as_of))
                    != Some(q.as_str())
            }) {
                continue;
            }
            matches.push(entry(node));
        }
        let match_count = matches.len() as u64;
        sort_entries(&mut matches, options.sort, options.ascending);
        matches.truncate(options.limit);
        let mut by_type = BTreeMap::new();
        let mut by_extension = BTreeMap::new();
        let mut by_age = BTreeMap::new();
        for file in self
            .files
            .values()
            .filter(|file| self.contains_file(&directory.id, file.id))
        {
            let ext = extension(&file.name.display);
            bucket(&mut by_type, category(&ext), file)?;
            bucket(
                &mut by_extension,
                if ext.is_empty() {
                    "no_extension".into()
                } else {
                    format!(".{ext}")
                }
                .as_str(),
                file,
            )?;
            bucket(
                &mut by_age,
                age_key(file.modified_at.as_deref(), as_of),
                file,
            )?;
        }
        let mut tree = Vec::new();
        let mut pending = vec![ROOT_ID.to_owned()];
        while let Some(id) = pending.pop() {
            let node = &self.nodes[&id];
            let mut item = entry(node);
            let parent_size = node
                .parent_id
                .as_ref()
                .map_or(node.total_size, |id| self.nodes[id].total_size);
            item.share = if parent_size == 0 {
                0.0
            } else {
                node.total_size as f64 / parent_size as f64
            };
            let mut directories: Vec<_> = node
                .children
                .iter()
                .map(|id| &self.nodes[id])
                .filter(|node| node.kind != NodeKind::File)
                .map(entry)
                .collect();
            sort_entries(&mut directories, options.sort, options.ascending);
            pending.extend(directories.into_iter().rev().map(|e| e.node.id));
            tree.push(item);
        }
        let mut age = finish(by_age);
        age.sort_by_key(|s| {
            AGE_KEYS
                .iter()
                .position(|key| *key == s.key)
                .unwrap_or(usize::MAX)
        });
        Ok(ExplorerView {
            schema_version: 1,
            scan_id: self.scan_id.clone(),
            scan_status: self.status,
            settings: self.settings.clone(),
            as_of: as_of.to_string(),
            options,
            directory: entry(directory),
            tree,
            children,
            largest,
            matches,
            match_count,
            by_type: finish(by_type),
            by_extension: finish(by_extension),
            by_age: age,
        })
    }
}

fn is_descendant(index: &ScanIndex, id: &str, parent: &str) -> bool {
    let mut cursor = index.nodes[id].parent_id.as_deref();
    while let Some(id) = cursor {
        if id == parent {
            return true;
        }
        cursor = index.nodes[id].parent_id.as_deref();
    }
    false
}
fn add(a: u64, b: u64) -> Result<u64, AnalysisError> {
    a.checked_add(b).ok_or(AnalysisError::MetricOverflow)
}
fn sort_entries(entries: &mut [ExplorerEntry], sort: ExplorerSort, ascending: bool) {
    entries.sort_by(|a, b| {
        if sort == ExplorerSort::Allocated && a.allocation.complete != b.allocation.complete {
            return b.allocation.complete.cmp(&a.allocation.complete);
        }
        let key = match sort {
            ExplorerSort::Name => a
                .node
                .label
                .to_lowercase()
                .cmp(&b.node.label.to_lowercase()),
            ExplorerSort::Size => a.node.total_size.cmp(&b.node.total_size),
            ExplorerSort::Allocated => a.allocation.known_bytes.cmp(&b.allocation.known_bytes),
            ExplorerSort::Files => a.node.file_count.cmp(&b.node.file_count),
            ExplorerSort::Directories => a.directory_count.cmp(&b.directory_count),
        };
        (if ascending { key } else { key.reverse() }).then(a.node.id.cmp(&b.node.id))
    });
}
fn extension(name: &str) -> String {
    std::path::Path::new(name)
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}
fn category(ext: &str) -> &'static str {
    match ext {
        "" => "no_extension",
        "mp4" | "mkv" | "avi" | "mov" | "webm" => "videos",
        "zip" | "rar" | "7z" | "gz" | "tar" | "bz2" | "xz" => "archives",
        "iso" | "img" | "vhd" | "vhdx" | "qcow2" => "disk_images",
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "heic" | "raw" => "images",
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" => "audio",
        "pdf" | "doc" | "docx" | "odt" | "txt" | "md" | "csv" | "xlsx" | "pptx" => "documents",
        _ => "other",
    }
}
const AGE_KEYS: &[&str] = &[
    "future",
    "days_0_30",
    "days_30_365",
    "years_1_3",
    "years_3_plus",
    "unknown",
];
fn age_key(modified: Option<&str>, as_of: i128) -> &'static str {
    let Some(age) = modified
        .and_then(|m| m.parse::<i128>().ok())
        .and_then(|m| as_of.checked_sub(m))
    else {
        return "unknown";
    };
    let day = 86_400_000_000_000_i128;
    if age < 0 {
        "future"
    } else if age < 30 * day {
        "days_0_30"
    } else if age < 365 * day {
        "days_30_365"
    } else if age < 1095 * day {
        "years_1_3"
    } else {
        "years_3_plus"
    }
}
type Buckets = BTreeMap<String, (Statistic, Aggregate)>;
fn bucket(
    buckets: &mut Buckets,
    key: &str,
    file: &dh_core::FileEntry,
) -> Result<(), AnalysisError> {
    let (stat, total) = buckets.entry(key.into()).or_insert_with(|| {
        (
            Statistic {
                key: key.into(),
                ..Statistic::default()
            },
            Aggregate::default(),
        )
    });
    stat.file_count = add(stat.file_count, 1)?;
    stat.logical_bytes = add(stat.logical_bytes, file.size)?;
    total.file(file)
}
fn finish(buckets: Buckets) -> Vec<Statistic> {
    buckets
        .into_values()
        .map(|(mut stat, total)| {
            stat.allocation = total.allocation();
            stat
        })
        .collect()
}

#[derive(Clone)]
enum Token {
    Star,
    Any,
    Literal(char),
}
fn parse_glob(pattern: &str) -> Result<Vec<Token>, AnalysisError> {
    if pattern.chars().count() > 1024 {
        return Err(AnalysisError::InvalidFilter);
    }
    let mut chars = pattern
        .to_lowercase()
        .chars()
        .collect::<Vec<_>>()
        .into_iter();
    let mut tokens = Vec::new();
    while let Some(ch) = chars.next() {
        tokens.push(match ch {
            '*' => Token::Star,
            '?' => Token::Any,
            '\\' => Token::Literal(chars.next().ok_or(AnalysisError::InvalidFilter)?),
            ch => Token::Literal(ch),
        });
    }
    Ok(tokens)
}
fn matches_glob(tokens: &[Token], value: &str) -> bool {
    // Bounded wildcard matching with backtracking only to the last star; no regex engine.
    let chars: Vec<_> = value.chars().collect();
    let (mut t, mut c, mut star, mut retry) = (0, 0, None, 0);
    while c < chars.len() {
        match tokens.get(t) {
            Some(Token::Any) => {
                t += 1;
                c += 1;
            }
            Some(Token::Literal(ch)) if *ch == chars[c] => {
                t += 1;
                c += 1;
            }
            Some(Token::Star) => {
                star = Some(t);
                t += 1;
                retry = c;
            }
            _ => {
                if let Some(s) = star {
                    retry += 1;
                    c = retry;
                    t = s + 1;
                } else {
                    return false;
                }
            }
        }
    }
    while matches!(tokens.get(t), Some(Token::Star)) {
        t += 1;
    }
    t == tokens.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glob_escaping_unicode_and_invalid_trailing_escape() {
        assert!(matches_glob(&parse_glob("*Ü?.txt").unwrap(), "abüx.txt"));
        assert!(matches_glob(
            &parse_glob(r"literal\*\?.txt").unwrap(),
            "literal*?.txt"
        ));
        assert!(!matches_glob(&parse_glob("a?b").unwrap(), "ab"));
        assert!(parse_glob("a\\").is_err());
        assert!(!matches_glob(&parse_glob("*x").unwrap(), "abc"));
    }
}
