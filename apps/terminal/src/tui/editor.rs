use crate::ui::{Language, text};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKind {
    Scan,
    Filters,
    Search,
    Help,
}

#[derive(Clone, Debug)]
pub struct Editor {
    pub kind: EditorKind,
    pub values: Vec<String>,
    pub active: usize,
    pub cursor: usize,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditResult {
    Continue,
    Apply,
    Cancel,
}

impl Editor {
    pub fn new(kind: EditorKind, values: Vec<String>) -> Self {
        let cursor = values.first().map_or(0, |s| s.chars().count());
        Self {
            kind,
            values,
            active: 0,
            cursor,
            error: None,
        }
    }
    pub fn title(&self, language: Language) -> &'static str {
        match self.kind {
            EditorKind::Scan => text(language, "Neuer Scan", "New scan"),
            EditorKind::Filters => text(language, "Filter", "Filters"),
            EditorKind::Search => text(language, "Suche", "Search"),
            EditorKind::Help => text(language, "Hilfe", "Help"),
        }
    }
    pub fn labels(&self, language: Language) -> Vec<&'static str> {
        match self.kind {
            EditorKind::Scan => vec![
                text(
                    language,
                    "Verzeichnisse (eine Zeile pro Pfad)",
                    "Directories (one path per line)",
                ),
                "Worker (1–64)",
                text(
                    language,
                    "Gleichzeitige Hash-Dateien (1–256)",
                    "Concurrent hash files (1–256)",
                ),
            ],
            EditorKind::Filters => vec![
                text(language, "Suchtext", "Search text"),
                text(language, "Mindestgröße in Bytes", "Minimum size in bytes"),
                text(
                    language,
                    "Endung (leer: alle, -: ohne Endung)",
                    "Extension (blank: all, -: no extension)",
                ),
                text(
                    language,
                    "Gespeichertes Verzeichnis (leer: ganzer Scan)",
                    "Saved directory (blank: whole scan)",
                ),
            ],
            EditorKind::Search => vec![text(language, "Suchtext", "Search text")],
            EditorKind::Help => vec![],
        }
    }
    pub fn key(&mut self, key: KeyEvent) -> EditResult {
        if key.code == KeyCode::Esc {
            return EditResult::Cancel;
        }
        if self.kind == EditorKind::Help {
            return if matches!(
                key.code,
                KeyCode::Char('q') | KeyCode::F(1) | KeyCode::Char('?')
            ) {
                EditResult::Cancel
            } else {
                EditResult::Continue
            };
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s')
            || key.code == KeyCode::F(2)
        {
            return EditResult::Apply;
        }
        if key.code == KeyCode::Enter && !(self.kind == EditorKind::Scan && self.active == 0) {
            return EditResult::Apply;
        }
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => {
                self.active = if key.code == KeyCode::BackTab {
                    (self.active + self.values.len() - 1) % self.values.len()
                } else {
                    (self.active + 1) % self.values.len()
                };
                self.cursor = self.values[self.active].chars().count();
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => {
                self.cursor = (self.cursor + 1).min(self.values[self.active].chars().count())
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.values[self.active].chars().count(),
            KeyCode::Backspace if self.cursor > 0 => {
                let start = byte_offset(&self.values[self.active], self.cursor - 1);
                let end = byte_offset(&self.values[self.active], self.cursor);
                self.values[self.active].replace_range(start..end, "");
                self.cursor -= 1;
            }
            KeyCode::Delete => {
                let start = byte_offset(&self.values[self.active], self.cursor);
                let end = byte_offset(&self.values[self.active], self.cursor + 1);
                self.values[self.active].replace_range(start..end, "");
            }
            KeyCode::Enter => self.insert("\n"),
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && !c.is_control() =>
            {
                self.insert(&c.to_string())
            }
            _ => {}
        }
        EditResult::Continue
    }
    pub fn insert(&mut self, text: &str) {
        let multiline = self.kind == EditorKind::Scan && self.active == 0;
        let remaining = 32768_usize.saturating_sub(self.values[self.active].len());
        let text: String = text
            .chars()
            .filter(|c| !c.is_control() || multiline && *c == '\n')
            .take(remaining / 4)
            .collect();
        let at = byte_offset(&self.values[self.active], self.cursor);
        self.values[self.active].insert_str(at, &text);
        self.cursor += text.chars().count();
    }
}
fn byte_offset(value: &str, cursor: usize) -> usize {
    value
        .char_indices()
        .nth(cursor)
        .map_or(value.len(), |(i, _)| i)
}
