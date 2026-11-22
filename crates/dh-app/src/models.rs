use dh_core::{DuplicateGroup, FileEntry, NativePath, ScanIssue, ScanStatus};
pub use dh_treemap::{Layout, LayoutOptions, LayoutTarget};
use serde::{Deserialize, Serialize};

pub const ROOT_ID: &str = "root";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Root,
    Directory,
    File,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: NodeKind,
    pub label: String,
    pub path: Option<NativePath>,
    pub file_id: Option<u64>,
    pub total_size: u64,
    pub file_count: u64,
    pub duplicate_file_count: u64,
    pub duplicate_bytes: u64,
    pub children: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisualisationMode {
    #[default]
    Storage,
    Duplicates,
    Files,
}

impl TreeNode {
    pub fn weight(&self, mode: VisualisationMode) -> u64 {
        match mode {
            VisualisationMode::Storage => self.total_size,
            VisualisationMode::Duplicates => self.duplicate_bytes,
            VisualisationMode::Files => self.file_count,
        }
    }
    pub fn duplicate_ratio(&self, mode: VisualisationMode) -> f64 {
        let (numerator, denominator) = if mode == VisualisationMode::Files {
            (self.duplicate_file_count, self.file_count)
        } else {
            (self.duplicate_bytes, self.total_size)
        };
        if denominator == 0 {
            0.0
        } else {
            numerator as f64 / denominator as f64
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupSort {
    Size,
    Copies,
    #[default]
    Savings,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateQuery {
    pub search: String,
    pub min_size: u64,
    /// Last filename extension, case-insensitive; an empty value matches no extension.
    pub extension: Option<String>,
    pub sort: GroupSort,
    pub ascending: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewKind {
    #[default]
    Treemap,
    Duplicates,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationState {
    pub directory_id: String,
    pub other_members: Option<Vec<String>>,
    pub selected_file_id: Option<u64>,
    pub selected_group_id: Option<u64>,
    pub view: ViewKind,
}
impl Default for NavigationState {
    fn default() -> Self {
        Self {
            directory_id: ROOT_ID.into(),
            other_members: None,
            selected_file_id: None,
            selected_group_id: None,
            view: ViewKind::Treemap,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum NavigationAction {
    SwitchView { view: ViewKind },
    OpenDirectory { id: String },
    Up,
    ShowDuplicates { directory_id: String },
    RevealFile { file_id: u64 },
    SelectGroup { group_id: u64 },
    OpenOther { member_ids: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breadcrumb {
    pub id: String,
    pub label: String,
    pub is_other: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileLocation {
    pub file: FileEntry,
    pub in_scope: bool,
    pub matches_filter: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupView {
    pub group: DuplicateGroup,
    pub representative_name: String,
    pub locations: Vec<FileLocation>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateSummary {
    pub group_count: u64,
    pub location_count: u64,
    pub matching_location_count: u64,
    pub duplicate_bytes: u64,
    pub known_potential_savings: u64,
    pub savings_complete: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewOptions {
    pub mode: VisualisationMode,
    pub layout: LayoutOptions,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnalysisView {
    pub schema_version: u32,
    pub scan_id: String,
    pub scan_status: ScanStatus,
    pub scan_errors: Vec<ScanIssue>,
    pub navigation: NavigationState,
    pub selected_file: Option<FileEntry>,
    pub query: DuplicateQuery,
    pub mode: VisualisationMode,
    pub breadcrumbs: Vec<Breadcrumb>,
    pub directory: TreeNode,
    /// The visible scope. Inside Other this is a subset of the directory totals.
    pub scope: ScopeSummary,
    pub children: Vec<TreeNode>,
    pub duplicate_groups: Vec<GroupView>,
    pub duplicate_summary: DuplicateSummary,
    pub layout: Layout,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeSummary {
    pub total_size: u64,
    pub file_count: u64,
    pub duplicate_file_count: u64,
    pub duplicate_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnalysisError {
    InvalidScan(String),
    InvalidPath,
    UnknownNode,
    NotDirectory,
    UnknownFile,
    UnknownGroup,
    InvalidOther,
    InvalidFilter,
    MetricOverflow,
    Layout(dh_treemap::LayoutError),
}
impl std::fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for AnalysisError {}
impl From<dh_treemap::LayoutError> for AnalysisError {
    fn from(error: dh_treemap::LayoutError) -> Self {
        Self::Layout(error)
    }
}
