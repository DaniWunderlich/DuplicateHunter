use super::{EditorKind, TuiApp};
use crate::ui::{safe, storage_label as label, text};
use crossterm::event::{KeyCode, KeyEvent};
use dh_app::{
    ExplorerEntry, ExplorerOptions, ExplorerSort, ExplorerView, NavigationAction, NodeKind,
};
use dh_core::sources::Source;
use ratatui::{Frame, layout::Rect};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoragePage {
    Explorer,
    Tree,
    Largest,
    Search,
    Types,
    Ages,
    Sources,
}

pub struct StorageState {
    pub page: Option<StoragePage>,
    pub options: ExplorerOptions,
    pub view: Option<ExplorerView>,
    pub cursor: usize,
    pub sources: Vec<Source>,
    pub selected: HashSet<String>,
    pub expanded: HashSet<String>,
    pub columns: dh_app::ExplorerColumns,
}
impl Default for StorageState {
    fn default() -> Self {
        Self {
            page: None,
            options: ExplorerOptions::default(),
            view: None,
            cursor: 0,
            sources: vec![],
            selected: HashSet::new(),
            expanded: HashSet::from(["root".into()]),
            columns: dh_runtime::paths::explorer_columns().unwrap_or_default(),
        }
    }
}

impl TuiApp {
    pub(super) fn rebuild_storage(&mut self) -> Result<(), dh_app::AnalysisError> {
        if self.storage.page.is_some()
            && self.storage.page != Some(StoragePage::Sources)
            && let Some(session) = &self.session
        {
            if session
                .index()
                .node(&self.storage.options.directory_id)
                .is_none()
            {
                self.storage.options.directory_id = "root".into();
            }
            self.storage.view = Some(session.index().explorer(self.storage.options.clone())?);
        }
        Ok(())
    }
    pub(super) fn storage_key(&mut self, key: KeyEvent) -> bool {
        let next = match key.code {
            KeyCode::Char('v') => Some(StoragePage::Explorer),
            KeyCode::Char('b') => Some(StoragePage::Tree),
            KeyCode::Char('g') => Some(StoragePage::Largest),
            KeyCode::Char('t') => Some(StoragePage::Types),
            KeyCode::Char('y') => Some(StoragePage::Ages),
            _ => None,
        };
        if let Some(page) = next {
            self.storage.page = Some(page);
            self.storage.cursor = 0;
            return true;
        }
        if key.code == KeyCode::Char('u') && self.session.is_some() {
            self.open_editor(EditorKind::Files);
            return true;
        }
        if key.code == KeyCode::Char('s') && !self.busy {
            match dh_runtime::paths::sources() {
                Ok(sources) => {
                    self.storage.sources = sources;
                    self.storage.page = Some(StoragePage::Sources);
                    self.storage.cursor = 0;
                }
                Err(e) => self.notice = e.to_string(),
            }
            return true;
        }
        if matches!(
            key.code,
            KeyCode::Char('c') | KeyCode::Char('x') | KeyCode::Char('X')
        ) {
            let file = selected_entry(&self.storage)
                .and_then(|e| e.node.file_id)
                .and_then(|id| self.session.as_ref()?.index().file(id))
                .or_else(|| self.selected_file());
            if let Some(file) = file {
                let result = file
                    .path
                    .to_path_buf()
                    .map_err(|e| e.to_string())
                    .and_then(|path| {
                        dh_runtime::paths::act(
                            &path,
                            match key.code {
                                KeyCode::Char('c') => dh_runtime::paths::PathAction::Copy,
                                KeyCode::Char('X') => dh_runtime::paths::PathAction::ShowParent,
                                _ => dh_runtime::paths::PathAction::ShowFile,
                            },
                        )
                        .map_err(|e| e.to_string())
                    });
                self.notice = result.err().unwrap_or_else(|| {
                    text(
                        self.language,
                        "Pfadaktion ausgeführt",
                        "Path action completed",
                    )
                    .into()
                });
            }
            return true;
        }
        let Some(page) = self.storage.page else {
            return false;
        };
        match key.code {
            KeyCode::Char('R') => {
                self.storage.options.query = dh_app::FileQuery::default();
                self.storage.cursor = 0;
            }
            KeyCode::Esc | KeyCode::Tab if !self.busy => self.storage.page = None,
            KeyCode::Up => self.storage.cursor = self.storage.cursor.saturating_sub(1),
            KeyCode::Down => {
                self.storage.cursor =
                    (self.storage.cursor + 1).min(row_count(&self.storage).saturating_sub(1))
            }
            KeyCode::Home => self.storage.cursor = 0,
            KeyCode::End => self.storage.cursor = row_count(&self.storage).saturating_sub(1),
            KeyCode::Char('+') => {
                self.storage.options.limit = (self.storage.options.limit * 2).min(100_000)
            }
            KeyCode::Char('p') => {
                let show = !self.storage.columns.allocated;
                let next = dh_app::ExplorerColumns {
                    allocated: show,
                    files: show,
                    directories: show,
                    share: show,
                };
                if let Err(error) = dh_runtime::paths::save_explorer_columns(&next) {
                    self.notice = error.to_string();
                }
                self.storage.columns = next;
            }
            KeyCode::Char('o') => {
                self.storage.options.sort = match self.storage.options.sort {
                    ExplorerSort::Size => ExplorerSort::Allocated,
                    ExplorerSort::Allocated => ExplorerSort::Files,
                    ExplorerSort::Files => ExplorerSort::Directories,
                    ExplorerSort::Directories => ExplorerSort::Name,
                    ExplorerSort::Name => ExplorerSort::Size,
                }
            }
            KeyCode::Char('a') => self.storage.options.ascending = !self.storage.options.ascending,
            KeyCode::Backspace => {
                if let Some(view) = &self.storage.view {
                    self.storage.options.directory_id = view
                        .directory
                        .node
                        .parent_id
                        .clone()
                        .unwrap_or_else(|| "root".into());
                    self.storage.cursor = 0;
                }
            }
            KeyCode::Char(' ') | KeyCode::Enter if page == StoragePage::Sources => {
                if let Some(source) = self.storage.sources.get(self.storage.cursor)
                    && !self.storage.selected.remove(&source.id)
                {
                    self.storage.selected.insert(source.id.clone());
                }
            }
            KeyCode::F(2) if page == StoragePage::Sources => {
                let roots: Vec<_> = self
                    .storage
                    .sources
                    .iter()
                    .filter(|s| self.storage.selected.contains(&s.id))
                    .filter_map(|s| s.path.to_path_buf().ok())
                    .collect();
                if !roots.is_empty() {
                    self.config.expected_sources = self
                        .storage
                        .sources
                        .iter()
                        .filter(|s| self.storage.selected.contains(&s.id))
                        .filter_map(|s| {
                            Some(dh_runtime::paths::SourceSelection {
                                id: s.id.clone(),
                                path: s.path.to_path_buf().ok()?,
                            })
                        })
                        .collect();
                    self.config.roots = roots;
                    self.storage.page = None;
                    self.open_editor(EditorKind::Scan);
                }
            }
            KeyCode::Enter => {
                if let Some(entry) = selected_entry(&self.storage).cloned() {
                    if entry.node.kind != NodeKind::File {
                        if page == StoragePage::Tree {
                            if !self.storage.expanded.remove(&entry.node.id) {
                                self.storage.expanded.insert(entry.node.id);
                            }
                        } else {
                            self.storage.options.directory_id = entry.node.id;
                            self.storage.cursor = 0;
                        }
                    } else if let Some(id) = entry.node.file_id {
                        if let Some(session) = &mut self.session {
                            let _ = session.navigate(NavigationAction::RevealFile { file_id: id });
                        }
                        self.storage.page = None;
                    }
                } else if let Some(view) = &self.storage.view {
                    let key = if page == StoragePage::Types {
                        view.by_type.get(self.storage.cursor).map(|s| s.key.clone())
                    } else if page == StoragePage::Ages {
                        view.by_age.get(self.storage.cursor).map(|s| s.key.clone())
                    } else {
                        None
                    };
                    if let Some(key) = key {
                        self.storage.options.query = dh_app::FileQuery::default();
                        if page == StoragePage::Types {
                            self.storage.options.query.category = Some(key);
                        } else {
                            self.storage.options.query.age = Some(key);
                        }
                        self.storage.page = Some(StoragePage::Search);
                        self.storage.cursor = 0;
                    }
                }
            }
            _ => return false,
        }
        true
    }
}

fn entries(state: &StorageState) -> Vec<&ExplorerEntry> {
    let Some(view) = &state.view else {
        return vec![];
    };
    match state.page {
        Some(StoragePage::Explorer) => view.children.iter().collect(),
        Some(StoragePage::Largest) => view.largest.iter().collect(),
        Some(StoragePage::Search) => view.matches.iter().collect(),
        Some(StoragePage::Tree) => {
            let mut rows = Vec::new();
            let mut pending = vec!["root"];
            while let Some(id) = pending.pop() {
                if let Some(entry) = view.tree.iter().find(|e| e.node.id == id) {
                    rows.push(entry);
                    if state.expanded.contains(id) {
                        let children: Vec<_> = view
                            .tree
                            .iter()
                            .filter(|e| e.node.parent_id.as_deref() == Some(id))
                            .collect();
                        pending.extend(children.into_iter().rev().map(|e| e.node.id.as_str()));
                    }
                }
            }
            rows
        }
        _ => vec![],
    }
}
fn selected_entry(state: &StorageState) -> Option<&ExplorerEntry> {
    entries(state).get(state.cursor).copied()
}
fn row_count(state: &StorageState) -> usize {
    match state.page {
        Some(StoragePage::Sources) => state.sources.len(),
        Some(StoragePage::Types) => state.view.as_ref().map_or(0, |v| v.by_type.len()),
        Some(StoragePage::Ages) => state.view.as_ref().map_or(0, |v| v.by_age.len()),
        _ => entries(state).len(),
    }
}

pub fn draw(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let state = &app.storage;
    let mut rows = Vec::new();
    let mut title = text(app.language, "Speicherexplorer", "Storage explorer").to_owned();
    if state.page == Some(StoragePage::Sources) {
        title = text(
            app.language,
            "Quellen: Leertaste wählen; F2 übernehmen",
            "Sources: space to select; F2 to apply",
        )
        .into();
        rows = state
            .sources
            .iter()
            .map(|s| {
                format!(
                    "[{}] {} | {:?} | {}",
                    if state.selected.contains(&s.id) {
                        "x"
                    } else {
                        " "
                    },
                    safe(&s.path.display),
                    s.kind,
                    s.volume_identity.as_deref().unwrap_or("?")
                )
            })
            .collect();
    } else if let Some(view) = &state.view {
        title = format!(
            "{} | {} B / {}{} B | {} | {:?}",
            title,
            view.directory.node.total_size,
            if view.directory.allocation.complete {
                ""
            } else {
                ">="
            },
            view.directory.allocation.known_bytes,
            view.directory
                .node
                .path
                .as_ref()
                .map_or("Scan", |p| p.display.as_str()),
            state.options.sort
        );
        if matches!(state.page, Some(StoragePage::Types | StoragePage::Ages)) {
            let stats = if state.page == Some(StoragePage::Types) {
                &view.by_type
            } else {
                &view.by_age
            };
            rows = stats
                .iter()
                .map(|s| {
                    let share = if view.directory.node.total_size == 0 {
                        0.0
                    } else {
                        s.logical_bytes as f64 / view.directory.node.total_size as f64
                    };
                    format!(
                        "{:<18} {:>12} B {:>8} {:>5.1}% {}",
                        label(app.language, &s.key),
                        s.logical_bytes,
                        s.file_count,
                        share * 100.0,
                        "#".repeat((share * 20.0).round() as usize)
                    )
                })
                .collect();
            title.push_str(&format!(" | {}", view.as_of));
        } else {
            if state.page == Some(StoragePage::Search) {
                title.push_str(&format!(" | {}/{}", view.matches.len(), view.match_count));
                title.push_str(&format!(
                    " | ext={} type={} age={} | R: reset",
                    state.options.query.extension.as_deref().unwrap_or("*"),
                    state.options.query.category.as_deref().unwrap_or("*"),
                    state.options.query.age.as_deref().unwrap_or("*")
                ));
            }
            rows = entries(state)
                .iter()
                .map(|e| {
                    let path = e.node.path.as_ref().map_or("Scan", |p| p.display.as_str());
                    let mut detail = String::new();
                    if state.columns.files {
                        detail.push_str(&format!(" {}f", e.node.file_count));
                    }
                    if state.columns.directories {
                        detail.push_str(&format!(" {}d", e.directory_count));
                    }
                    if state.columns.share {
                        detail.push_str(&format!(" {:.1}%", e.share * 100.0));
                    }
                    if state.columns.allocated {
                        detail.push_str(&format!(
                            " {}{}B",
                            if e.allocation.complete { "" } else { ">=" },
                            e.allocation.known_bytes
                        ));
                    }
                    format!(
                        "{:>12} B {} {}{}",
                        e.node.total_size,
                        "#".repeat((e.share.min(1.0) * 12.0).round() as usize),
                        safe(path),
                        detail
                    )
                })
                .collect();
        }
    }
    super::render::list(frame, rows, state.cursor, area, &title, true);
}
