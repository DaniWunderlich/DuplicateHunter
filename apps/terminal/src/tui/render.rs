use super::{EditorKind, TuiApp, worker::Stage};
use crate::ui::{self, text};
use dh_app::{ViewKind, VisualisationMode};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

pub fn map_size(width: u16, height: u16) -> (u16, u16) {
    let body_height = height.saturating_sub(7);
    let side = if width >= 64 {
        (width / 3).clamp(20, 42)
    } else {
        0
    };
    (
        width.saturating_sub(side).saturating_sub(2),
        body_height.saturating_sub(2),
    )
}

pub fn draw(frame: &mut Frame<'_>, app: &TuiApp) {
    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }
    if area.width < 24 || area.height < 8 {
        frame.render_widget(
            Paragraph::new(text(
                app.language,
                "Terminal zu klein. Vergrößern; Esc schließt Formulare, Ctrl+C bricht ab/beendet.",
                "Terminal too small. Enlarge it; Esc closes forms, Ctrl+C cancels/quits.",
            ))
            .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(4),
        ])
        .split(area);
    let view_name = if app.storage.page.is_some() {
        text(app.language, "Speicherexplorer", "Storage explorer")
    } else if app.pane() == ViewKind::Treemap {
        "Treemap"
    } else {
        text(app.language, "Duplikate", "Duplicates")
    };
    let mut status = String::from(text(
        app.language,
        "Kein Scan – n: neuer Scan",
        "No scan – n: new scan",
    ));
    if let Some(view) = &app.view {
        let state = match view.scan_status {
            dh_core::ScanStatus::Complete => text(app.language, "Vollständig", "Complete"),
            dh_core::ScanStatus::Partial => text(app.language, "Teilergebnis", "Partial"),
            dh_core::ScanStatus::Cancelled => text(app.language, "Abgebrochen", "Cancelled"),
        };
        let crumbs = view
            .breadcrumbs
            .iter()
            .map(|b| {
                if b.is_other {
                    text(app.language, "Weitere", "Other").into()
                } else {
                    ui::safe(&b.label)
                }
            })
            .collect::<Vec<_>>()
            .join(" / ");
        status = format!(
            "{state} | {} {} | {} B | {} {} | {crumbs}",
            view.scope.file_count,
            text(app.language, "Dateien", "files"),
            view.scope.total_size,
            view.scan_errors.len(),
            text(app.language, "Fehler", "errors")
        );
    }
    if let Some(progress) = &app.progress {
        let stage = match progress.stage {
            Stage::Preparing => text(app.language, "Analyse aufbereiten", "Preparing analysis"),
            Stage::Loading => text(
                app.language,
                "Gespeicherten Scan laden",
                "Loading saved scan",
            ),
            Stage::Saving => text(app.language, "Ergebnis speichern", "Saving result"),
            Stage::Scanning => progress.event.as_ref().map_or(
                text(app.language, "Scan vorbereiten", "Preparing scan"),
                |e| ui::phase(app.language, e.phase),
            ),
        };
        let (files, bytes) = progress
            .event
            .as_ref()
            .map_or((0, 0), |e| (e.files_seen, e.bytes_read));
        status = format!(
            "{stage} | {files} {} | {bytes} B | {}",
            text(app.language, "Dateien", "files"),
            text(app.language, "Esc/Ctrl+C: abbrechen", "Esc/Ctrl+C: cancel")
        );
    }
    frame.render_widget(
        Paragraph::new(status).block(Block::bordered().title(format!(
            "Duplicate Hunter | {view_name} | {}",
            if app.no_color {
                text(app.language, "ohne Farbe", "no colour")
            } else {
                text(
                    app.language,
                    "Duplikate: grün 0% – rot 100%",
                    "Duplicates: green 0% – red 100%",
                )
            }
        ))),
        rows[0],
    );
    if app.storage.page.is_some() {
        super::storage::draw(frame, app, rows[1]);
    } else if app.view.is_none() {
        frame.render_widget(Paragraph::new(text(app.language, "n: Scanverzeichnisse eingeben\nr: erneut scannen\nF1: alle Tasten\nScanquellen werden ausschließlich gelesen.", "n: enter scan directories\nr: rescan\nF1: all keys\nScan sources are read only.")).block(Block::bordered().title(text(app.language, "Start", "Start"))).wrap(Wrap { trim: false }), rows[1]);
    } else if app.show_details {
        details(frame, app, rows[1]);
    } else if app.pane() == ViewKind::Treemap {
        treemap(frame, app, rows[1]);
    } else {
        duplicates(frame, app, rows[1]);
    }
    let sort = app
        .view
        .as_ref()
        .map(|v| {
            format!(
                "{} {}",
                match v.query.sort {
                    dh_app::GroupSort::Size => text(app.language, "Größe", "Size"),
                    dh_app::GroupSort::Copies => text(app.language, "Kopien", "Copies"),
                    dh_app::GroupSort::Savings => text(app.language, "Einsparpotenzial", "Savings"),
                },
                if v.query.ascending { "↑" } else { "↓" }
            )
        })
        .unwrap_or_default();
    let filter = if app.storage.page.is_some() {
        text(app.language,"v: Explorer | b: Baum | g: größte | u: Dateisuche | s: Quellen | t/y: Typ/Alter | p: Spalten | +: mehr | c/x: Pfad","v: explorer | b: tree | g: largest | u: file search | s: sources | t/y: type/age | p: columns | +: more | c/x: path").into()
    } else {
        app.view
            .as_ref()
            .map(|v| {
                format!(
                    "{}={} | min={} B | ext={} | {sort}",
                    text(app.language, "Suche", "Search"),
                    ui::safe(&v.query.search),
                    v.query.min_size,
                    ui::safe(v.query.extension.as_deref().unwrap_or("*"))
                )
            })
            .unwrap_or_default()
    };
    let notice = if app.quitting {
        text(
            app.language,
            "Scan wird abgebrochen und gespeichert; danach beenden.",
            "Cancelling and saving scan before exit.",
        )
        .into()
    } else {
        ui::safe(&app.notice)
    };
    frame.render_widget(Paragraph::new(format!("Tab: {} | Enter: {} | Backspace: {} | /: {} | f: {} | F1: {} | q: {}\n{filter}\n{notice}", text(app.language, "Ansicht", "view"), text(app.language, "öffnen", "open"), text(app.language, "zurück", "up"), text(app.language, "Suche", "search"), text(app.language, "Filter", "filters"), text(app.language, "Hilfe", "help"), text(app.language, "Ende", "quit"))).wrap(Wrap { trim: false }), rows[2]);
    if app.editor.is_some() {
        editor(frame, app, area);
    }
}

fn treemap(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let side = if area.width >= 64 {
        (area.width / 3).clamp(20, 42)
    } else {
        0
    };
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(1), Constraint::Length(side)])
        .split(area);
    let mode = match app.mode {
        VisualisationMode::Storage => text(app.language, "Speicherverbrauch", "Storage"),
        VisualisationMode::Duplicates => text(app.language, "Duplikatvolumen", "Duplicate volume"),
        VisualisationMode::Files => text(app.language, "Dateianzahl", "File count"),
    };
    let block = Block::bordered().title(format!(
        "{mode} | m: {} | l: {}",
        text(app.language, "Modus", "mode"),
        text(app.language, "Liste", "list")
    ));
    let inner = block.inner(columns[0]);
    frame.render_widget(block, columns[0]);
    let view = app.view.as_ref().expect("view");
    for (i, rectangle) in view.layout.rectangles.iter().enumerate() {
        let x0 = (rectangle.x * f64::from(inner.width)).floor() as u16;
        let x1 = ((rectangle.x + rectangle.width) * f64::from(inner.width))
            .floor()
            .min(f64::from(inner.width)) as u16;
        let y0 = (rectangle.y * f64::from(inner.height)).floor() as u16;
        let y1 = ((rectangle.y + rectangle.height) * f64::from(inner.height))
            .floor()
            .min(f64::from(inner.height)) as u16;
        let rect = Rect::new(
            inner.x + x0,
            inner.y + y0,
            x1.saturating_sub(x0),
            y1.saturating_sub(y0),
        );
        if rect.width == 0 || rect.height == 0 {
            continue;
        }
        let choice = &app.choices[i];
        let selected = i == app.cursor;
        let style = style(app, rectangle.duplicate_ratio, selected);
        let label = format!(
            "{}\n{} | {:.0}%",
            ui::safe(&choice.label),
            rectangle.weight,
            rectangle.duplicate_ratio * 100.0
        );
        frame.render_widget(
            Paragraph::new(label)
                .style(style)
                .block(if rect.width >= 3 && rect.height >= 3 {
                    Block::bordered().style(style)
                } else {
                    Block::default().style(style)
                })
                .wrap(Wrap { trim: false }),
            rect,
        );
    }
    if view.layout.rectangles.is_empty() {
        frame.render_widget(
            Paragraph::new(text(
                app.language,
                "Keine positiven Flächengewichte. l: Eintragsliste verwenden.",
                "No positive area weights. Use the entry list with l.",
            ))
            .wrap(Wrap { trim: false }),
            inner,
        );
    }
    if side == 0 {
        // Keep all entries, including zero weights, accessible on narrow terminals.
        if app.list_focus {
            let items = app
                .choices
                .iter()
                .map(|c| format!("{} | {}", ui::safe(&c.label), c.weight))
                .collect();
            list(
                frame,
                items,
                app.cursor,
                columns[0],
                text(
                    app.language,
                    "Einträge (l: Treemap)",
                    "Entries (l: treemap)",
                ),
                true,
            );
        }
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(columns[1]);
        let items = app
            .choices
            .iter()
            .map(|c| {
                format!(
                    "{} | {} | {:.0}%",
                    ui::safe(&c.label),
                    c.weight,
                    c.ratio * 100.0
                )
            })
            .collect();
        list(
            frame,
            items,
            app.cursor,
            rows[0],
            text(app.language, "Einträge (l)", "Entries (l)"),
            app.list_focus,
        );
        details(frame, app, rows[1]);
    }
}

fn duplicates(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);
    let view = app.view.as_ref().expect("view");
    let groups = view
        .duplicate_groups
        .iter()
        .map(|g| {
            format!(
                "{} | {} B | {} {} | {} B",
                ui::safe(&g.representative_name),
                g.group.size,
                g.group.copy_count,
                text(app.language, "Kopien", "copies"),
                g.group
                    .potential_savings
                    .map_or_else(|| "?".into(), |n| n.to_string())
            )
        })
        .collect();
    list(
        frame,
        groups,
        app.group,
        columns[0],
        text(app.language, "Duplikatgruppen", "Duplicate groups"),
        !app.locations_focus,
    );
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(columns[1]);
    let locations = view
        .duplicate_groups
        .get(app.group)
        .map(|g| {
            g.locations
                .iter()
                .map(|l| {
                    format!(
                        "{} {} {}",
                        if l.matches_filter { "*" } else { " " },
                        if l.in_scope {
                            " "
                        } else {
                            text(app.language, "[außen]", "[outside]")
                        },
                        ui::safe(&l.file.path.display)
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    list(
        frame,
        locations,
        app.location,
        rows[0],
        text(
            app.language,
            "Fundorte (* Treffer, Enter: Treemap)",
            "Locations (* match, Enter: treemap)",
        ),
        app.locations_focus,
    );
    details(frame, app, rows[1]);
}

fn details(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let content = if app.show_errors {
        app.view
            .as_ref()
            .map(|v| {
                v.scan_errors
                    .iter()
                    .map(|e| {
                        format!(
                            "{}: {}\n{}",
                            ui::safe(&e.path.display),
                            ui::issue_label(app.language, e.kind),
                            ui::safe(&e.detail)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n\n")
            })
            .unwrap_or_default()
    } else if let Some(file) = app.selected_file() {
        format!(
            "{}\n{}: {} B\nStatus: {}\n{}: {}\nBLAKE3: {}\n{}",
            ui::safe(&file.path.display),
            text(app.language, "Größe", "Size"),
            file.size,
            file_status(app, file.status),
            text(app.language, "Datei-ID", "File ID"),
            file.id,
            file.full_hash.as_deref().unwrap_or("–"),
            file.error
                .as_ref()
                .map_or_else(String::new, |e| ui::issue_label(app.language, e.kind)
                    .into())
        )
    } else {
        text(
            app.language,
            "Datei auswählen.\ne: Scanfehler anzeigen\nBild↑/Bild↓: Details scrollen",
            "Select a file.\ne: show scan errors\nPgUp/PgDn: scroll details",
        )
        .into()
    };
    frame.render_widget(
        Paragraph::new(content)
            .block(Block::bordered().title(if app.show_errors {
                text(app.language, "Scanfehler (e)", "Scan errors (e)")
            } else {
                text(app.language, "Details (Bild↑/Bild↓)", "Details (PgUp/PgDn)")
            }))
            .wrap(Wrap { trim: false })
            .scroll((app.detail_scroll, 0)),
        area,
    );
}

pub(super) fn list(
    frame: &mut Frame<'_>,
    items: Vec<String>,
    selected: usize,
    area: Rect,
    title: &str,
    focused: bool,
) {
    let visible = usize::from(area.height.saturating_sub(2)).max(1);
    let mut state = ListState::default()
        .with_selected(if items.is_empty() {
            None
        } else {
            Some(selected)
        })
        .with_offset(selected.saturating_sub(visible / 2));
    let items: Vec<_> = if items.is_empty() {
        vec![ListItem::new("–")]
    } else {
        items.into_iter().map(ListItem::new).collect()
    };
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::bordered().title(title))
            .highlight_symbol(if focused { "> " } else { "  " })
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED)),
        area,
        &mut state,
    );
}

fn style(app: &TuiApp, ratio: f64, selected: bool) -> Style {
    let style = if app.no_color {
        Style::default()
    } else {
        Style::default().fg(Color::Black).bg(if ratio < 0.01 {
            Color::Green
        } else if ratio < 0.5 {
            Color::Yellow
        } else {
            Color::Red
        })
    };
    if selected {
        style.add_modifier(Modifier::BOLD | Modifier::REVERSED)
    } else {
        style
    }
}

fn editor(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let editor = app.editor.as_ref().expect("editor");
    let popup = Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    );
    frame.render_widget(Clear, popup);
    let content = if editor.kind == EditorKind::Help {
        text(app.language,
            "Pfeile: Rechteck/Liste auswählen | l: Listenfokus\nEnter: Verzeichnis/Weitere/Gruppe öffnen; Fundort in Treemap zeigen\nBackspace: Elternverzeichnis | Tab: Ansicht wechseln\nd: Duplikate der Auswahl | /: Suche | f: Filter\no: Größe/Kopien/Einsparpotenzial | a: Sortierrichtung\nm: Speicher/Duplikate/Dateianzahl | e: Scanfehler | i: Details groß\nBild↑/Bild↓: Details scrollen | n: neuer Scan | r: erneut scannen\nEsc/Ctrl+C: laufenden Scan abbrechen | q: beenden\nFormulare: Tab/Shift+Tab Feld, Enter übernehmen (Scanpfade: neue Zeile)\nCtrl+S oder F2: übernehmen | Esc: Entwurf verwerfen\nv: Explorer | b: Baum | g: größte Dateien | u: alle Dateien suchen\ns: Quellen (Leertaste/F2) | t: Dateitypen | y: Alter\nExplorer: o/a sortieren | p: Spalten | +: mehr Treffer | Esc: zurück\nc: Pfad kopieren | x/X: Dateimanager/Elternordner\nScanquellen werden ausschließlich gelesen.",
            "Arrows: select rectangle/list | l: list focus\nEnter: open directory/Other/group; reveal location in treemap\nBackspace: parent directory | Tab: switch view\nd: duplicates of selection | /: search | f: filters\no: size/copies/savings | a: sort direction\nm: storage/duplicates/file count | e: scan errors | i: full details\nPgUp/PgDn: scroll details | n: new scan | r: rescan\nEsc/Ctrl+C: cancel active scan | q: quit\nForms: Tab/Shift+Tab field, Enter apply (scan paths: newline)\nCtrl+S or F2: apply | Esc: discard draft\nv: explorer | b: tree | g: largest files | u: search all files\ns: sources (space/F2) | t: types | y: age\nExplorer: o/a sort | p: columns | +: more results | Esc: back\nc: copy path | x/X: file manager/parent folder\nScan sources are read only.").into()
    } else {
        let labels = editor.labels(app.language);
        let mut lines = Vec::new();
        for (i, value) in editor.values.iter().enumerate() {
            let value = if i == editor.active {
                let mut chars: Vec<_> = value.chars().collect();
                chars.insert(editor.cursor.min(chars.len()), '▏');
                chars.into_iter().collect::<String>()
            } else {
                value.clone()
            };
            lines.push(format!(
                "{} {}\n{}",
                if i == editor.active { ">" } else { " " },
                labels[i],
                value
            ));
        }
        lines.push(
            text(
                app.language,
                "Tab: Feld | Ctrl+S/F2: übernehmen | Esc: verwerfen",
                "Tab: field | Ctrl+S/F2: apply | Esc: discard",
            )
            .into(),
        );
        if let Some(error) = &editor.error {
            lines.push(ui::safe(error));
        }
        lines.join("\n\n")
    };
    let scroll = if editor.kind != EditorKind::Help {
        let prefix = content.split('▏').next().unwrap_or("");
        let width = usize::from(popup.width.saturating_sub(2)).max(1);
        let caret_line = prefix
            .split('\n')
            .map(|line| {
                ratatui::text::Line::raw(line)
                    .width()
                    .div_ceil(width)
                    .max(1)
            })
            .sum::<usize>()
            .saturating_sub(1);
        caret_line
            .saturating_sub(usize::from(popup.height.saturating_sub(2)) / 2)
            .min(usize::from(u16::MAX)) as u16
    } else {
        editor.cursor.min(usize::from(u16::MAX)) as u16
    };
    frame.render_widget(
        Paragraph::new(content)
            .block(Block::bordered().title(if editor.error.is_some() {
                format!(
                    "{} — {}",
                    text(app.language, "Fehler", "Error"),
                    editor.title(app.language)
                )
            } else {
                editor.title(app.language).into()
            }))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        popup,
    );
}

fn file_status(app: &TuiApp, status: dh_core::FileStatus) -> &'static str {
    use dh_core::FileStatus;
    match status {
        FileStatus::Discovered => text(app.language, "Erfasst", "Discovered"),
        FileStatus::UniqueSize => text(app.language, "Eindeutige Größe", "Unique size"),
        FileStatus::PartialOnly => text(app.language, "Teilhash", "Partial hash"),
        FileStatus::Verified => text(app.language, "Vollhash verifiziert", "Full hash verified"),
        FileStatus::Unreadable => text(app.language, "Nicht lesbar", "Unreadable"),
        FileStatus::Changed => text(app.language, "Verändert", "Changed"),
        FileStatus::Cancelled => text(app.language, "Abgebrochen", "Cancelled"),
        FileStatus::BelowMinimum => text(
            app.language,
            "Unter Hash-Mindestgröße",
            "Below hashing minimum",
        ),
        FileStatus::HardlinkAlias => text(
            app.language,
            "Hardlink-Fundort ausgelassen",
            "Hardlink alias omitted",
        ),
    }
}
