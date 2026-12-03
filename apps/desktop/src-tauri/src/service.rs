use dh_app::{
    AnalysisSession, AnalysisView, DuplicateQuery, NavigationAction, NodeKind, TreeNode,
    ViewOptions,
};
use dh_runtime::{
    job::{Job, Progress, Task, TaskConfig},
    locale::{Language, text},
    sandbox,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub roots: Vec<PathBuf>,
    pub workers: usize,
    pub max_open_files: usize,
    pub language: Language,
    #[serde(default)]
    pub excluded_paths: Vec<PathBuf>,
    #[serde(default, deserialize_with = "decimal_u64")]
    pub min_duplicate_size: u64,
    #[serde(default)]
    pub ignore_hardlink_aliases: bool,
    #[serde(default)]
    pub expected_sources: Vec<dh_runtime::paths::SourceSelection>,
}

#[derive(Clone, Serialize)]
pub struct Status {
    pub busy: bool,
    pub revision: u64,
    pub has_scan: bool,
    pub progress: Option<Progress>,
    pub error: Option<String>,
}

pub struct Controller {
    database: PathBuf,
    session: Option<AnalysisSession>,
    job: Option<Job>,
    revision: u64,
    error: Option<String>,
    closing: bool,
}
impl Controller {
    pub fn new(database: PathBuf) -> Self {
        Self {
            database,
            session: None,
            job: None,
            revision: 0,
            error: None,
            closing: false,
        }
    }
    pub fn status(&self) -> Status {
        Status {
            busy: self.job.is_some(),
            revision: self.revision,
            has_scan: self.session.is_some(),
            progress: self.job.as_ref().map(Job::progress),
            error: self.error.clone(),
        }
    }
    fn available(&self, language: Language) -> Result<(), String> {
        sandbox::ensure(language).map_err(|e| e.to_string())?;
        if self.job.is_some() {
            return Err(text(
                language,
                "Ein Vorgang läuft bereits.",
                "An operation is already running.",
            )
            .into());
        }
        Ok(())
    }
    pub fn start(&mut self, request: Request) -> Result<(), String> {
        self.available(request.language)?;
        sandbox::validate_roots(&request.roots, request.language).map_err(|e| e.to_string())?;
        if !request.excluded_paths.is_empty() {
            sandbox::validate_roots(&request.excluded_paths, request.language)
                .map_err(|e| e.to_string())?;
        }
        if !(1..=64).contains(&request.workers) || !(1..=256).contains(&request.max_open_files) {
            return Err(text(
                request.language,
                "Ungültige Worker-/Dateigrenze.",
                "Invalid worker/file limit.",
            )
            .into());
        }
        self.job = Some(
            Job::start(
                Task::Scan(TaskConfig {
                    roots: request.roots,
                    database: self.database.clone(),
                    workers: request.workers,
                    max_open_files: request.max_open_files,
                    excluded_paths: request.excluded_paths,
                    min_duplicate_size: request.min_duplicate_size,
                    ignore_hardlink_aliases: request.ignore_hardlink_aliases,
                    expected_sources: request.expected_sources,
                }),
                request.language,
            )
            .map_err(|e| e.to_string())?,
        );
        self.error = None;
        Ok(())
    }
    pub fn load(&mut self, language: Language) -> Result<(), String> {
        self.available(language)?;
        self.job = Some(
            Job::start(
                Task::Load {
                    database: self.database.clone(),
                    id: None,
                },
                language,
            )
            .map_err(|e| e.to_string())?,
        );
        self.error = None;
        Ok(())
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
    }
    pub fn request_close(&mut self) -> bool {
        if self.job.is_some() {
            self.closing = true;
            self.cancel();
            false
        } else {
            true
        }
    }
    pub fn ready_to_close(&self) -> bool {
        self.closing && self.job.is_none()
    }
    /// Called outside the webview event loop; progress is coalesced by Job.
    pub fn poll(&mut self) -> bool {
        let Some(job) = &mut self.job else {
            return false;
        };
        if let Some(result) = job.poll() {
            match result {
                Ok(Some(_scan)) => {
                    if let Some(index) = job.take_index() {
                        let mut next = AnalysisSession::new(index);
                        if let Some(old) = &self.session {
                            let _ = next.set_query(old.query().clone());
                            if let Some(path) = old
                                .index()
                                .node(&old.navigation().directory_id)
                                .and_then(|n| n.path.as_ref())
                                .and_then(|p| p.to_path_buf().ok())
                                && let Ok(id) = next.index().directory_id(&path)
                            {
                                let _ = next.navigate(NavigationAction::OpenDirectory { id });
                            }
                            let selected = old
                                .navigation()
                                .selected_file_id
                                .and_then(|id| old.index().file(id))
                                .map(|f| &f.path)
                                .and_then(|path| {
                                    next.index()
                                        .nodes()
                                        .find(|n| {
                                            n.kind == NodeKind::File
                                                && n.path.as_ref() == Some(path)
                                        })
                                        .and_then(|n| n.file_id)
                                });
                            if let Some(id) = selected {
                                let _ = next.navigate(NavigationAction::RevealFile { file_id: id });
                            }
                            let _ = next.navigate(NavigationAction::SwitchView {
                                view: old.navigation().view,
                            });
                        }
                        self.session = Some(next);
                    } else {
                        self.error = Some("Background analysis unavailable".into());
                    }
                }
                Ok(None) => {}
                Err(error) => self.error = Some(error),
            }
            self.job = None;
            self.revision = self.revision.saturating_add(1);
        }
        true
    }
    pub fn view(&self, options: ViewOptions) -> Result<AnalysisView, String> {
        self.session
            .as_ref()
            .ok_or("No scan loaded")?
            .view(options)
            .map_err(|e| e.to_string())
    }
    pub fn directories(&self) -> Result<Vec<TreeNode>, String> {
        Ok(self
            .session
            .as_ref()
            .ok_or("No scan loaded")?
            .index()
            .nodes()
            .filter(|n| n.kind != NodeKind::File)
            .cloned()
            .collect())
    }
    pub fn explorer(&self, mut options: Value) -> Result<dh_app::ExplorerView, String> {
        // The wire represents u64 values as decimal strings; small UI limits stay numbers.
        if let Some(query) = options.get_mut("query") {
            parse_integer(query, "min_size")?;
            if !query.get("max_size").is_none_or(Value::is_null) {
                parse_integer(query, "max_size")?;
            }
        }
        let options: dh_app::ExplorerOptions =
            serde_json::from_value(options).map_err(|e| e.to_string())?;
        self.session
            .as_ref()
            .ok_or("No scan loaded")?
            .index()
            .explorer(options)
            .map_err(|e| e.to_string())
    }
    pub fn file_path(&self, id: u64) -> Result<std::path::PathBuf, String> {
        self.session
            .as_ref()
            .ok_or("No scan loaded")?
            .index()
            .file(id)
            .ok_or("Unknown file")?
            .path
            .to_path_buf()
            .map_err(|e| e.to_string())
    }
    pub fn update(
        &mut self,
        mut change: Value,
        options: ViewOptions,
    ) -> Result<AnalysisView, String> {
        let session = self.session.as_mut().ok_or("No scan loaded")?;
        if !change.as_object().is_some_and(|fields| fields.len() == 1) {
            return Err("Expected one analysis change".into());
        }
        // Validate the viewport before committing filters or navigation.
        session.view(options).map_err(|e| e.to_string())?;
        if let Some(query) = change.get_mut("query") {
            parse_integer(query, "min_size")?;
            let query: DuplicateQuery =
                serde_json::from_value(query.clone()).map_err(|e| e.to_string())?;
            session.set_query(query).map_err(|e| e.to_string())?;
        } else if let Some(action) = change.get_mut("navigation") {
            for field in ["file_id", "group_id"] {
                parse_integer(action, field)?;
            }
            let action: NavigationAction =
                serde_json::from_value(action.clone()).map_err(|e| e.to_string())?;
            session.navigate(action).map_err(|e| e.to_string())?;
        } else {
            return Err("Unknown analysis change".into());
        }
        session.view(options).map_err(|e| e.to_string())
    }
}

fn parse_integer(value: &mut Value, field: &str) -> Result<(), String> {
    if let Some(number) = value.get_mut(field) {
        let parsed = number
            .as_str()
            .ok_or("Expected decimal string")?
            .parse::<u64>()
            .map_err(|_| "Invalid unsigned integer")?;
        *number = Value::from(parsed);
    }
    Ok(())
}

fn decimal_u64<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    let value = Value::deserialize(deserializer)?;
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .ok_or_else(|| serde::de::Error::custom("Expected unsigned decimal integer"))
}

/// JavaScript must never round native u64 identifiers or byte counts.
pub fn wire(value: &impl Serialize) -> Result<Value, String> {
    fn convert(value: &mut Value) {
        match value {
            Value::Number(n) if n.is_u64() || n.is_i64() => *value = Value::String(n.to_string()),
            Value::Array(values) => values.iter_mut().for_each(convert),
            Value::Object(values) => values.values_mut().for_each(convert),
            _ => {}
        }
    }
    let mut value = serde_json::to_value(value).map_err(|e| e.to_string())?;
    convert(&mut value);
    Ok(value)
}
