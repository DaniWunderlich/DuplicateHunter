use crate::*;
use dh_core::{DuplicateGroup, FileEntry, FileStatus, NativePath, ScanResult, ScanStatus};
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

pub struct ScanIndex {
    pub(crate) scan_id: String,
    pub(crate) completed_at: String,
    pub(crate) settings: dh_core::ScanSettings,
    pub(crate) status: ScanStatus,
    pub(crate) savings_complete: bool,
    pub(crate) errors: Vec<dh_core::ScanIssue>,
    pub(crate) nodes: BTreeMap<String, TreeNode>,
    pub(crate) files: BTreeMap<u64, FileEntry>,
    pub(crate) file_nodes: BTreeMap<u64, String>,
    pub(crate) groups: BTreeMap<u64, DuplicateGroup>,
    pub(crate) membership: BTreeMap<u64, u64>,
    paths: BTreeMap<PathBuf, String>,
}

impl ScanIndex {
    /// Build solely from a saved snapshot. No filesystem or database access.
    pub fn new(scan: &ScanResult) -> Result<Self, AnalysisError> {
        if !(1..=2).contains(&scan.schema_version) || scan.roots.is_empty() {
            return Err(invalid("unsupported schema or missing roots"));
        }
        let mut roots: Vec<PathBuf> = scan
            .roots
            .iter()
            .map(native_path)
            .collect::<Result<_, _>>()?;
        roots.sort();
        for (i, root) in roots.iter().enumerate() {
            if roots[..i].iter().any(|other| root.starts_with(other)) {
                return Err(invalid("overlapping effective roots"));
            }
        }
        let root_node = TreeNode {
            id: ROOT_ID.into(),
            parent_id: None,
            kind: NodeKind::Root,
            label: "Scan".into(),
            path: None,
            file_id: None,
            total_size: 0,
            file_count: 0,
            duplicate_file_count: 0,
            duplicate_bytes: 0,
            children: Vec::new(),
        };
        let mut index = Self {
            scan_id: scan.id.clone(),
            completed_at: scan.completed_at.clone(),
            settings: scan.settings.clone(),
            status: scan.status,
            savings_complete: scan.savings_complete,
            errors: scan.errors.clone(),
            nodes: BTreeMap::from([(ROOT_ID.into(), root_node)]),
            files: BTreeMap::new(),
            file_nodes: BTreeMap::new(),
            groups: BTreeMap::new(),
            membership: BTreeMap::new(),
            paths: BTreeMap::new(),
        };
        for file in &scan.files {
            let path = native_path(&file.path)?;
            let mut file = file.clone();
            file.path = NativePath::new(&path);
            file.name = NativePath::new(Path::new(path.file_name().unwrap_or_default()));
            if index.files.insert(file.id, file).is_some() {
                return Err(invalid("duplicate file ID"));
            }
        }
        for group in &scan.duplicate_groups {
            if group.file_ids.len() < 2
                || group.copy_count != group.file_ids.len() as u64
                || group.size.checked_mul(group.copy_count) != Some(group.duplicate_bytes)
                || index.groups.insert(group.id, group.clone()).is_some()
            {
                return Err(invalid("inconsistent duplicate group"));
            }
            for file_id in &group.file_ids {
                let file = index
                    .files
                    .get(file_id)
                    .ok_or_else(|| invalid("dangling group member"))?;
                if file.status != FileStatus::Verified
                    || file.error.is_some()
                    || file.size != group.size
                    || file.full_hash.as_ref() != Some(&group.full_hash)
                    || index.membership.insert(*file_id, group.id).is_some()
                {
                    return Err(invalid("invalid or repeated group membership"));
                }
            }
        }
        for root in &roots {
            index.add_directory(root, &roots)?;
        }
        for directory in &scan.directories {
            index.add_directory(&native_path(directory)?, &roots)?;
        }
        for file in &scan.files {
            let path = native_path(&file.path)?;
            if !roots
                .iter()
                .any(|root| path.starts_with(root) && path != *root)
            {
                return Err(invalid("file outside scan roots"));
            }
            let parent = path.parent().ok_or(AnalysisError::InvalidPath)?;
            let parent_id = index.add_directory(parent, &roots)?;
            let id = format!("file:{}", file.id);
            if index.paths.insert(path.clone(), id.clone()).is_some() {
                return Err(invalid("duplicate path or file/directory conflict"));
            }
            let duplicate = index.membership.contains_key(&file.id);
            let node = TreeNode {
                id: id.clone(),
                parent_id: Some(parent_id.clone()),
                kind: NodeKind::File,
                label: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                path: Some(NativePath::new(&path)),
                file_id: Some(file.id),
                total_size: file.size,
                file_count: 1,
                duplicate_file_count: u64::from(duplicate),
                duplicate_bytes: if duplicate { file.size } else { 0 },
                children: Vec::new(),
            };
            index
                .nodes
                .get_mut(&parent_id)
                .expect("inserted parent")
                .children
                .push(id.clone());
            index.nodes.insert(id.clone(), node);
            index.file_nodes.insert(file.id, id);
            let mut ancestor = Some(parent_id);
            while let Some(id) = ancestor {
                let node = index.nodes.get_mut(&id).expect("tree ancestor");
                node.total_size = add(node.total_size, file.size)?;
                node.file_count = add(node.file_count, 1)?;
                if duplicate {
                    node.duplicate_file_count = add(node.duplicate_file_count, 1)?;
                    node.duplicate_bytes = add(node.duplicate_bytes, file.size)?;
                }
                ancestor = node.parent_id.clone();
            }
        }
        if index.nodes[ROOT_ID].total_size != scan.total_bytes
            || index.nodes[ROOT_ID].file_count != scan.total_files
            || index.nodes[ROOT_ID].duplicate_bytes != scan.duplicate_bytes
        {
            return Err(invalid("inconsistent scan totals"));
        }
        for id in index.nodes.keys().cloned().collect::<Vec<_>>() {
            let mut children = index.nodes[&id].children.clone();
            children.sort_by(|a, b| {
                let a = &index.nodes[a];
                let b = &index.nodes[b];
                (a.kind == NodeKind::File)
                    .cmp(&(b.kind == NodeKind::File))
                    .then_with(|| {
                        let a = a.path.as_ref().expect("child path");
                        let b = b.path.as_ref().expect("child path");
                        a.encoding.cmp(&b.encoding).then(a.raw.cmp(&b.raw))
                    })
            });
            index.nodes.get_mut(&id).expect("known node").children = children;
        }
        Ok(index)
    }

    pub fn node(&self, id: &str) -> Option<&TreeNode> {
        self.nodes.get(id)
    }
    pub fn file(&self, id: u64) -> Option<&FileEntry> {
        self.files.get(&id)
    }
    pub fn nodes(&self) -> impl Iterator<Item = &TreeNode> {
        self.nodes.values()
    }
    pub fn directory_id(&self, path: &Path) -> Result<String, AnalysisError> {
        let id = self.paths.get(path).ok_or(AnalysisError::UnknownNode)?;
        self.require_directory(id)?;
        Ok(id.clone())
    }
    pub fn file_node(&self, file_id: u64) -> Option<&TreeNode> {
        self.file_nodes
            .get(&file_id)
            .and_then(|id| self.nodes.get(id))
    }

    pub(crate) fn require_directory(&self, id: &str) -> Result<&TreeNode, AnalysisError> {
        let node = self.nodes.get(id).ok_or(AnalysisError::UnknownNode)?;
        if node.kind == NodeKind::File {
            Err(AnalysisError::NotDirectory)
        } else {
            Ok(node)
        }
    }

    pub(crate) fn contains_file(&self, node_id: &str, file_id: u64) -> bool {
        let Some(mut node) = self.file_node(file_id) else {
            return false;
        };
        loop {
            if node.id == node_id {
                return true;
            }
            let Some(parent) = &node.parent_id else {
                return false;
            };
            node = &self.nodes[parent];
        }
    }

    fn add_directory(&mut self, path: &Path, roots: &[PathBuf]) -> Result<String, AnalysisError> {
        if !roots.iter().any(|root| path.starts_with(root)) {
            return Err(invalid("directory outside scan roots"));
        }
        if let Some(id) = self.paths.get(path) {
            self.require_directory(id)?;
            return Ok(id.clone());
        }
        let mut pending = Vec::new();
        let mut current = path;
        let mut parent_id;
        loop {
            if let Some(id) = self.paths.get(current) {
                self.require_directory(id)?;
                parent_id = id.clone();
                break;
            }
            pending.push(current.to_path_buf());
            if roots.iter().any(|root| current == root) {
                parent_id = ROOT_ID.into();
                break;
            }
            current = current.parent().ok_or(AnalysisError::InvalidPath)?;
        }
        for path in pending.into_iter().rev() {
            let native = NativePath::new(&path);
            let mut hash = blake3::Hasher::new();
            hash.update(native.encoding.as_bytes());
            hash.update(&[0]);
            hash.update(&native.raw);
            let id = format!("directory:{}", hash.finalize().to_hex());
            let label = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned());
            let node = TreeNode {
                id: id.clone(),
                parent_id: Some(parent_id.clone()),
                kind: NodeKind::Directory,
                label,
                path: Some(native),
                file_id: None,
                total_size: 0,
                file_count: 0,
                duplicate_file_count: 0,
                duplicate_bytes: 0,
                children: Vec::new(),
            };
            if self.nodes.insert(id.clone(), node).is_some() {
                return Err(invalid("directory ID collision"));
            }
            self.nodes
                .get_mut(&parent_id)
                .expect("directory parent")
                .children
                .push(id.clone());
            self.paths.insert(path, id.clone());
            parent_id = id;
        }
        Ok(parent_id)
    }
}

fn native_path(path: &NativePath) -> Result<PathBuf, AnalysisError> {
    let path = path.to_path_buf().map_err(|_| AnalysisError::InvalidPath)?;
    if !path.is_absolute()
        || path.as_os_str().as_encoded_bytes().contains(&0)
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(AnalysisError::InvalidPath);
    }
    Ok(path)
}
fn invalid(message: &str) -> AnalysisError {
    AnalysisError::InvalidScan(message.into())
}
pub(crate) fn add(a: u64, b: u64) -> Result<u64, AnalysisError> {
    a.checked_add(b).ok_or(AnalysisError::MetricOverflow)
}
