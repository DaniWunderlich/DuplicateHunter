use super::{editor::EditResult, *};
use crate::ui::{Language, text};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use dh_app::*;
use dh_core::{FileEntry, ScanResult};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Effect {
    None,
    StartScan(TuiConfig),
    Cancel,
    Quit,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub target: LayoutTarget,
    pub label: String,
    pub file_id: Option<u64>,
    pub weight: u64,
    pub ratio: f64,
}

pub struct TuiApp {
    pub language: Language,
    pub config: TuiConfig,
    pub no_color: bool,
    pub session: Option<AnalysisSession>,
    pub view: Option<AnalysisView>,
    pub choices: Vec<Choice>,
    pub cursor: usize,
    pub group: usize,
    pub location: usize,
    pub locations_focus: bool,
    pub list_focus: bool,
    pub detail_scroll: u16,
    pub show_errors: bool,
    pub show_details: bool,
    pub editor: Option<Editor>,
    pub notice: String,
    pub busy: bool,
    pub progress: Option<Progress>,
    pub quitting: bool,
    pub mode: VisualisationMode,
    pub storage: super::storage::StorageState,
    pending: Option<LayoutTarget>,
}

impl TuiApp {
    pub fn new(config: TuiConfig, language: Language, no_color: bool) -> Self {
        Self {
            language,
            config,
            no_color,
            session: None,
            view: None,
            choices: vec![],
            cursor: 0,
            group: 0,
            location: 0,
            locations_focus: false,
            list_focus: false,
            detail_scroll: 0,
            show_errors: false,
            show_details: false,
            editor: None,
            notice: String::new(),
            busy: false,
            progress: None,
            quitting: false,
            mode: VisualisationMode::Storage,
            storage: super::storage::StorageState::default(),
            pending: None,
        }
    }
    pub fn pane(&self) -> ViewKind {
        self.session
            .as_ref()
            .map_or(ViewKind::Treemap, |s| s.navigation().view)
    }
    pub fn install(&mut self, result: ScanResult) -> Result<(), AnalysisError> {
        let index = ScanIndex::new(&result)?;
        self.install_ready(result, index)
    }
    pub(crate) fn install_ready(
        &mut self,
        result: ScanResult,
        index: ScanIndex,
    ) -> Result<(), AnalysisError> {
        let roots = result
            .roots
            .iter()
            .map(|p| p.to_path_buf().map_err(|_| AnalysisError::InvalidPath))
            .collect::<Result<Vec<_>, _>>()?;
        let mut session = AnalysisSession::new(index);
        let old_file = self.selected_file().map(|f| f.path.clone());
        if let Some(previous) = &self.session {
            session.set_query(previous.query().clone())?;
            if let Some(path) = previous
                .index()
                .node(&previous.navigation().directory_id)
                .and_then(|node| node.path.as_ref())
                .and_then(|p| p.to_path_buf().ok())
                && let Ok(id) = session.index().directory_id(&path)
            {
                session.navigate(NavigationAction::OpenDirectory { id })?;
            }
            if let Some(path) = old_file {
                let file_id = session
                    .index()
                    .nodes()
                    .find(|n| n.path.as_ref() == Some(&path) && n.kind == NodeKind::File)
                    .and_then(|n| n.file_id);
                if let Some(file_id) = file_id {
                    session.navigate(NavigationAction::RevealFile { file_id })?;
                }
            }
            session.navigate(NavigationAction::SwitchView {
                view: previous.navigation().view,
            })?;
        }
        self.session = Some(session);
        self.config.roots = roots;
        self.cursor = 0;
        self.group = 0;
        self.location = 0;
        self.detail_scroll = 0;
        self.pending = None;
        if let Some(id) = self
            .session
            .as_ref()
            .and_then(|s| s.navigation().selected_file_id)
        {
            self.pending = self
                .session
                .as_ref()
                .and_then(|s| s.index().file_node(id))
                .map(|n| LayoutTarget::Node { id: n.id.clone() });
        }
        self.notice = text(
            self.language,
            "Scan gespeichert und geladen.",
            "Scan saved and loaded.",
        )
        .into();
        Ok(())
    }
    pub fn rebuild(&mut self, width: u16, height: u16) -> Result<(), AnalysisError> {
        let Some(session) = &self.session else {
            self.view = None;
            self.choices.clear();
            return Ok(());
        };
        let selected = self
            .pending
            .take()
            .or_else(|| self.choices.get(self.cursor).map(|c| c.target.clone()));
        let width = f64::from(width.max(1));
        let height = f64::from(height.max(1));
        let view = session.view(ViewOptions {
            mode: self.mode,
            layout: LayoutOptions {
                width,
                height: height * 2.0,
                min_area: (1.0 / (width * height)).min(1.0),
            },
        })?;
        let mut choices = Vec::new();
        for rectangle in &view.layout.rectangles {
            let (label, file_id) = match &rectangle.target {
                LayoutTarget::Node { id } => {
                    let node = view
                        .children
                        .iter()
                        .find(|n| &n.id == id)
                        .expect("layout child");
                    (node.label.clone(), node.file_id)
                }
                LayoutTarget::Other { member_ids } => (
                    format!(
                        "{} ({})",
                        text(self.language, "Weitere", "Other"),
                        member_ids.len()
                    ),
                    None,
                ),
            };
            choices.push(Choice {
                target: rectangle.target.clone(),
                label,
                file_id,
                weight: rectangle.weight,
                ratio: rectangle.duplicate_ratio,
            });
        }
        for id in &view.layout.zero_weight_ids {
            let node = view
                .children
                .iter()
                .find(|n| &n.id == id)
                .expect("zero-weight child");
            choices.push(Choice {
                target: LayoutTarget::Node { id: id.clone() },
                label: node.label.clone(),
                file_id: node.file_id,
                weight: 0,
                ratio: node.duplicate_ratio(self.mode),
            });
        }
        self.cursor = selected.as_ref().and_then(|target| choices.iter().position(|c| &c.target == target).or_else(|| match target { LayoutTarget::Node { id } => choices.iter().position(|c| matches!(&c.target, LayoutTarget::Other { member_ids } if member_ids.contains(id))), _ => None })).unwrap_or(0);
        if let Some(id) = view.navigation.selected_group_id {
            self.group = view
                .duplicate_groups
                .iter()
                .position(|g| g.group.id == id)
                .unwrap_or(self.group);
        }
        self.group = self
            .group
            .min(view.duplicate_groups.len().saturating_sub(1));
        self.location = self.location.min(
            view.duplicate_groups
                .get(self.group)
                .map_or(0, |g| g.locations.len().saturating_sub(1)),
        );
        self.choices = choices;
        self.view = Some(view);
        self.rebuild_storage()?;
        Ok(())
    }
    pub fn selected_file(&self) -> Option<&FileEntry> {
        if self.pane() == ViewKind::Duplicates {
            return self
                .view
                .as_ref()?
                .duplicate_groups
                .get(self.group)?
                .locations
                .get(self.location)
                .map(|l| &l.file);
        }
        let choice = self.choices.get(self.cursor)?;
        if let Some(id) = choice.file_id {
            self.session.as_ref()?.index().file(id)
        } else {
            let selected = self.view.as_ref()?.selected_file.as_ref()?;
            match &choice.target {
                LayoutTarget::Other { member_ids }
                    if member_ids.contains(&format!("file:{}", selected.id)) =>
                {
                    Some(selected)
                }
                _ => None,
            }
        }
    }
    pub fn handle_key(&mut self, key: KeyEvent) -> Effect {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
            return Effect::None;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return if self.busy {
                Effect::Cancel
            } else {
                Effect::Quit
            };
        }
        if let Some(editor) = &mut self.editor {
            match editor.key(key) {
                EditResult::Continue => return Effect::None,
                EditResult::Cancel => {
                    self.editor = None;
                    return Effect::None;
                }
                EditResult::Apply => return self.apply_editor(),
            }
        }
        if self.storage_key(key) {
            return Effect::None;
        }
        match key.code {
            KeyCode::Char('q') => Effect::Quit,
            KeyCode::Esc if self.busy => Effect::Cancel,
            KeyCode::Char('n') => {
                if !self.busy {
                    self.open_editor(EditorKind::Scan);
                }
                Effect::None
            }
            KeyCode::Char('r') if !self.busy => Effect::StartScan(self.config.clone()),
            KeyCode::Char('/') => {
                self.open_editor(EditorKind::Search);
                Effect::None
            }
            KeyCode::Char('f') => {
                self.open_editor(EditorKind::Filters);
                Effect::None
            }
            KeyCode::F(1) | KeyCode::Char('?') => {
                self.open_editor(EditorKind::Help);
                Effect::None
            }
            KeyCode::Char('e') => {
                self.show_errors = !self.show_errors;
                self.detail_scroll = 0;
                Effect::None
            }
            KeyCode::Char('i') => {
                self.show_details = !self.show_details;
                self.detail_scroll = 0;
                Effect::None
            }
            KeyCode::Char('l') => {
                if self.pane() == ViewKind::Treemap {
                    self.list_focus = !self.list_focus;
                } else {
                    self.locations_focus = !self.locations_focus;
                }
                Effect::None
            }
            KeyCode::PageDown => {
                self.detail_scroll = self.detail_scroll.saturating_add(5);
                Effect::None
            }
            KeyCode::PageUp => {
                self.detail_scroll = self.detail_scroll.saturating_sub(5);
                Effect::None
            }
            KeyCode::Char('m') => {
                self.mode = match self.mode {
                    VisualisationMode::Storage => VisualisationMode::Duplicates,
                    VisualisationMode::Duplicates => VisualisationMode::Files,
                    VisualisationMode::Files => VisualisationMode::Storage,
                };
                Effect::None
            }
            KeyCode::Char('o') => {
                self.change_sort(false);
                Effect::None
            }
            KeyCode::Char('a') => {
                self.change_sort(true);
                Effect::None
            }
            KeyCode::Tab => {
                let view = if self.pane() == ViewKind::Treemap {
                    ViewKind::Duplicates
                } else {
                    ViewKind::Treemap
                };
                self.navigate(NavigationAction::SwitchView { view });
                self.detail_scroll = 0;
                Effect::None
            }
            KeyCode::Backspace => {
                self.navigate(NavigationAction::Up);
                self.cursor = 0;
                self.group = 0;
                self.location = 0;
                Effect::None
            }
            KeyCode::Char('d') => {
                self.open_selection(true);
                Effect::None
            }
            KeyCode::Enter => {
                self.open_selection(false);
                Effect::None
            }
            KeyCode::Up
            | KeyCode::Down
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Home
            | KeyCode::End => {
                self.move_cursor(key.code);
                self.detail_scroll = 0;
                Effect::None
            }
            _ => Effect::None,
        }
    }
    pub fn paste(&mut self, text: &str) {
        if let Some(editor) = &mut self.editor
            && editor.kind != EditorKind::Help
        {
            editor.insert(text);
        }
    }
    fn navigate(&mut self, action: NavigationAction) {
        if let Some(session) = &mut self.session
            && session.navigate(action).is_err()
        {
            self.notice = text(
                self.language,
                "Navigation nicht möglich; Auswahl oder Filter prüfen.",
                "Cannot navigate; check selection or filters.",
            )
            .into();
        }
    }
    fn open_selection(&mut self, duplicates: bool) {
        if self.pane() == ViewKind::Duplicates {
            if !self.locations_focus {
                self.locations_focus = true;
                return;
            }
            if let Some(id) = self.selected_file().map(|f| f.id) {
                self.navigate(NavigationAction::RevealFile { file_id: id });
                self.pending = self.session.as_ref().and_then(|s| {
                    s.index()
                        .file_node(id)
                        .map(|n| LayoutTarget::Node { id: n.id.clone() })
                });
            }
            return;
        }
        let Some(choice) = self.choices.get(self.cursor).cloned() else {
            return;
        };
        match choice.target {
            LayoutTarget::Other { member_ids } => {
                self.navigate(NavigationAction::OpenOther { member_ids });
                if duplicates {
                    self.navigate(NavigationAction::SwitchView {
                        view: ViewKind::Duplicates,
                    });
                }
            }
            LayoutTarget::Node { id } => {
                let Some(session) = &self.session else {
                    return;
                };
                let node = session.index().node(&id).expect("indexed choice");
                if let Some(file_id) = node.file_id {
                    self.navigate(NavigationAction::RevealFile { file_id });
                    if let Some(group_id) = self
                        .session
                        .as_ref()
                        .and_then(|s| s.navigation().selected_group_id)
                    {
                        self.navigate(NavigationAction::SelectGroup { group_id });
                        self.locations_focus = true;
                    }
                    self.pending = Some(LayoutTarget::Node { id });
                } else if duplicates {
                    self.navigate(NavigationAction::ShowDuplicates { directory_id: id });
                } else {
                    self.navigate(NavigationAction::OpenDirectory { id });
                }
            }
        }
        self.cursor = 0;
        self.group = 0;
        self.location = 0;
    }
    fn change_sort(&mut self, direction: bool) {
        if let Some(session) = &mut self.session {
            let mut query = session.query().clone();
            if direction {
                query.ascending = !query.ascending;
            } else {
                query.sort = match query.sort {
                    GroupSort::Savings => GroupSort::Size,
                    GroupSort::Size => GroupSort::Copies,
                    GroupSort::Copies => GroupSort::Savings,
                };
            }
            let _ = session.set_query(query);
            self.group = 0;
            self.location = 0;
        }
    }
    pub(super) fn open_editor(&mut self, kind: EditorKind) {
        let query = self
            .session
            .as_ref()
            .map(|s| s.query().clone())
            .unwrap_or_default();
        let directory = self
            .view
            .as_ref()
            .and_then(|v| v.directory.path.as_ref())
            .map_or_else(String::new, |p| p.display.clone());
        let values = match kind {
            EditorKind::Scan => {
                if self.config.roots.iter().any(|p| p.to_str().is_none()) {
                    self.notice = text(
                        self.language,
                        "Nicht-UTF-8-Scanwurzeln bitte als CLI-Argumente verwenden.",
                        "Pass non-UTF-8 scan roots as CLI arguments.",
                    )
                    .into();
                    return;
                }
                vec![
                    self.config
                        .roots
                        .iter()
                        .map(|p| p.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    self.config.workers.to_string(),
                    self.config.max_open_files.to_string(),
                    self.config
                        .excluded_paths
                        .iter()
                        .map(|p| p.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    self.config.min_duplicate_size.to_string(),
                    self.config.ignore_hardlink_aliases.to_string(),
                ]
            }
            EditorKind::Filters => vec![
                query.search,
                query.min_size.to_string(),
                query
                    .extension
                    .map_or_else(String::new, |s| if s.is_empty() { "-".into() } else { s }),
                directory,
            ],
            EditorKind::Search => vec![query.search],
            EditorKind::Help => vec![],
            EditorKind::Files => {
                let q = &self.storage.options.query;
                vec![
                    q.search.clone(),
                    q.extension
                        .clone()
                        .map_or_else(String::new, |s| if s.is_empty() { "-".into() } else { s }),
                    q.wildcard.clone().unwrap_or_default(),
                    q.min_size.to_string(),
                    q.max_size.map(|n| n.to_string()).unwrap_or_default(),
                    q.empty_files.to_string(),
                    q.empty_directories.to_string(),
                ]
            }
        };
        self.editor = Some(Editor::new(kind, values));
    }
    fn apply_editor(&mut self) -> Effect {
        let editor = self.editor.as_ref().expect("active editor").clone();
        match self.validate_editor(&editor) {
            Ok(effect) => {
                self.editor = None;
                self.group = 0;
                self.location = 0;
                effect
            }
            Err(error) => {
                self.editor.as_mut().expect("active editor").error = Some(error);
                Effect::None
            }
        }
    }
    fn validate_editor(&mut self, editor: &Editor) -> Result<Effect, String> {
        let invalid = || {
            text(
                self.language,
                "Ungültige Eingabe; Werte und gespeichertes Verzeichnis prüfen.",
                "Invalid input; check values and saved directory.",
            )
            .to_owned()
        };
        if editor.values.len() != editor.labels(self.language).len() {
            return Err(invalid());
        }
        if editor.kind == EditorKind::Scan {
            let roots: Vec<_> = editor.values[0]
                .lines()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            crate::sandbox::validate_roots(&roots, self.language).map_err(|e| e.to_string())?;
            let workers = editor.values[1].parse::<usize>().map_err(|_| invalid())?;
            let max_open_files = editor.values[2].parse::<usize>().map_err(|_| invalid())?;
            if !(1..=64).contains(&workers) || !(1..=256).contains(&max_open_files) {
                return Err(invalid());
            }
            let excluded_paths: Vec<_> = editor.values[3]
                .lines()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            if !excluded_paths.is_empty() {
                crate::sandbox::validate_roots(&excluded_paths, self.language)
                    .map_err(|e| e.to_string())?;
            }
            let min_duplicate_size = editor.values[4].parse().map_err(|_| invalid())?;
            let ignore_hardlink_aliases = editor.values[5].parse().map_err(|_| invalid())?;
            self.config.roots = roots;
            self.config.workers = workers;
            self.config.max_open_files = max_open_files;
            self.config.excluded_paths = excluded_paths;
            self.config.min_duplicate_size = min_duplicate_size;
            self.config.ignore_hardlink_aliases = ignore_hardlink_aliases;
            return Ok(Effect::StartScan(self.config.clone()));
        }
        if editor.kind == EditorKind::Files {
            let mut options = self.storage.options.clone();
            options.query = FileQuery {
                search: editor.values[0].clone(),
                extension: match editor.values[1].as_str() {
                    "" => None,
                    "-" => Some(String::new()),
                    value => Some(value.into()),
                },
                wildcard: (!editor.values[2].is_empty()).then(|| editor.values[2].clone()),
                min_size: editor.values[3].parse().map_err(|_| invalid())?,
                max_size: if editor.values[4].is_empty() {
                    None
                } else {
                    Some(editor.values[4].parse().map_err(|_| invalid())?)
                },
                empty_files: editor.values[5].parse().map_err(|_| invalid())?,
                empty_directories: editor.values[6].parse().map_err(|_| invalid())?,
                ..options.query.clone()
            };
            self.session
                .as_ref()
                .ok_or_else(invalid)?
                .index()
                .explorer(options.clone())
                .map_err(|_| invalid())?;
            self.storage.options = options;
            self.storage.page = Some(super::storage::StoragePage::Search);
            self.storage.cursor = 0;
            return Ok(Effect::None);
        }
        let session = self.session.as_mut().ok_or_else(invalid)?;
        let mut query = session.query().clone();
        query.search = editor.values[0].clone();
        let mut directory_id = None;
        if editor.kind == EditorKind::Filters {
            query.min_size = editor.values[1].parse().map_err(|_| invalid())?;
            query.extension = match editor.values[2].as_str() {
                "" => None,
                "-" => Some(String::new()),
                value => Some(value.into()),
            };
            let current = self
                .view
                .as_ref()
                .and_then(|v| v.directory.path.as_ref())
                .map_or("", |p| p.display.as_str());
            if editor.values[3] != current {
                directory_id = Some(if editor.values[3].is_empty() {
                    ROOT_ID.into()
                } else {
                    session
                        .index()
                        .directory_id(&PathBuf::from(&editor.values[3]))
                        .map_err(|_| invalid())?
                });
            }
        }
        session.set_query(query).map_err(|_| invalid())?;
        if let Some(id) = directory_id {
            session
                .navigate(NavigationAction::ShowDuplicates { directory_id: id })
                .map_err(|_| invalid())?;
        }
        Ok(Effect::None)
    }
    fn move_cursor(&mut self, key: KeyCode) {
        if self.pane() == ViewKind::Duplicates {
            if key == KeyCode::Left {
                self.locations_focus = false;
                return;
            }
            if key == KeyCode::Right {
                self.locations_focus = true;
                return;
            }
            let groups = self.view.as_ref().map_or(0, |v| v.duplicate_groups.len());
            let locations = self
                .view
                .as_ref()
                .and_then(|v| v.duplicate_groups.get(self.group))
                .map_or(0, |g| g.locations.len());
            if self.locations_focus {
                self.location = linear(self.location, locations, key);
            } else {
                self.group = linear(self.group, groups, key);
                self.location = 0;
                if let Some(group_id) = self
                    .view
                    .as_ref()
                    .and_then(|v| v.duplicate_groups.get(self.group))
                    .map(|g| g.group.id)
                {
                    self.navigate(NavigationAction::SelectGroup { group_id });
                }
            }
            return;
        }
        if self.list_focus
            || self
                .view
                .as_ref()
                .is_none_or(|v| v.layout.rectangles.is_empty())
            || matches!(key, KeyCode::Home | KeyCode::End)
        {
            self.cursor = linear(self.cursor, self.choices.len(), key);
            return;
        }
        let Some(view) = &self.view else {
            return;
        };
        let rectangles = &view.layout.rectangles;
        let Some(current) = rectangles.get(self.cursor) else {
            self.cursor = linear(self.cursor, self.choices.len(), key);
            return;
        };
        let (cx, cy) = (
            current.x + current.width / 2.0,
            current.y + current.height / 2.0,
        );
        let candidate = rectangles
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let dx = r.x + r.width / 2.0 - cx;
                let dy = r.y + r.height / 2.0 - cy;
                let (forward, side) = match key {
                    KeyCode::Left => (-dx, dy),
                    KeyCode::Right => (dx, dy),
                    KeyCode::Up => (-dy, dx),
                    _ => (dy, dx),
                };
                (forward > 1e-12).then_some((i, forward * forward + side * side * 4.0))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        if let Some((i, _)) = candidate {
            self.cursor = i;
        }
    }
}

fn linear(current: usize, count: usize, key: KeyCode) -> usize {
    if count == 0 {
        return 0;
    }
    match key {
        KeyCode::Up | KeyCode::Left => current.saturating_sub(1),
        KeyCode::Down | KeyCode::Right => (current + 1).min(count - 1),
        KeyCode::Home => 0,
        KeyCode::End => count - 1,
        _ => current,
    }
}
