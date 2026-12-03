use dh_core::{IssueKind, ScanPhase, ScanResult, ScanStatus};
use std::io::{self, Write};

pub use dh_runtime::locale::{Language, safe, text};

pub fn phase(language: Language, phase: ScanPhase) -> &'static str {
    match phase {
        ScanPhase::Discovering => text(language, "Dateien erfassen", "Discovering files"),
        ScanPhase::PartialHash => text(language, "Teilhash berechnen", "Computing partial hashes"),
        ScanPhase::FullHash => text(language, "Vollhash berechnen", "Computing full hashes"),
        ScanPhase::Finalizing => text(language, "Ergebnis prüfen", "Validating result"),
    }
}

pub fn issue_label(language: Language, issue: IssueKind) -> &'static str {
    match issue {
        IssueKind::InvalidRoot => text(
            language,
            "Ungültiges Scanverzeichnis oder symbolischer Link",
            "Invalid scan directory or symbolic link",
        ),
        IssueKind::Io => text(
            language,
            "Datei oder Verzeichnis nicht lesbar",
            "File or directory not readable",
        ),
        IssueKind::Changed => text(
            language,
            "Während des Scans verändert; nicht verifiziert",
            "Changed during scan; not verified",
        ),
        IssueKind::UnsupportedFile => text(
            language,
            "Nicht unterstützter Dateityp",
            "Unsupported file type",
        ),
        IssueKind::IdentityUnavailable => text(
            language,
            "Dateisystemidentität nicht verfügbar",
            "Filesystem identity unavailable",
        ),
    }
}

pub fn write_result(result: &ScanResult, language: Language, json: bool) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    let output = if json {
        serde_json::to_writer_pretty(&mut stdout, result)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(stdout))
    } else {
        write_text(&mut stdout, result, language)
    };
    match output {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        output => output,
    }
}

fn write_text(out: &mut impl Write, result: &ScanResult, language: Language) -> io::Result<()> {
    writeln!(
        out,
        "Duplicate Hunter — {}",
        text(
            language,
            "Hashbasierte Duplikatanalyse (nur lesend)",
            "Hash-based duplicate analysis (read only)"
        )
    )?;
    writeln!(out, "Scan: {}", result.id)?;
    let status = match result.status {
        ScanStatus::Complete => text(language, "Vollständig", "Complete"),
        ScanStatus::Partial => text(language, "Teilergebnis", "Partial result"),
        ScanStatus::Cancelled => text(language, "Abgebrochen", "Cancelled"),
    };
    writeln!(out, "Status: {status}")?;
    writeln!(
        out,
        "{}: {}",
        text(language, "Dateien", "Files"),
        result.total_files
    )?;
    writeln!(
        out,
        "{}: {} B",
        text(language, "Logisches Dateivolumen", "Logical file volume"),
        result.total_bytes
    )?;
    writeln!(
        out,
        "{}: {}",
        text(language, "Duplikatgruppen", "Duplicate groups"),
        result.duplicate_groups.len()
    )?;
    writeln!(
        out,
        "{}: {} B",
        text(
            language,
            "Duplikatvolumen (Fundorte)",
            "Duplicate volume (locations)"
        ),
        result.duplicate_bytes
    )?;
    writeln!(
        out,
        "{}: {} B",
        text(
            language,
            "Bekanntes theoretisches Einsparpotenzial",
            "Known theoretical savings"
        ),
        result.potential_savings
    )?;
    if !result.savings_complete {
        writeln!(
            out,
            "{}",
            text(
                language,
                "Einige Einsparwerte sind mangels Dateisystemidentität unbekannt.",
                "Some savings are unknown because filesystem identity is unavailable."
            )
        )?;
    }
    writeln!(
        out,
        "{}",
        text(
            language,
            "Kein Nachweis tatsächlich freigebbarer Blöcke; keine Dateien verändert.",
            "No measurement of reclaimable blocks; no files modified."
        )
    )?;
    for group in &result.duplicate_groups {
        let physical = group
            .physical_copy_count
            .map(|n| n.to_string())
            .unwrap_or_else(|| text(language, "unbekannt", "unknown").into());
        let savings = group
            .potential_savings
            .map(|n| format!("{n} B"))
            .unwrap_or_else(|| text(language, "unbekannt", "unknown").into());
        writeln!(
            out,
            "\n{} {}: {} B; {} {}; {} {}; {} {}",
            text(language, "Gruppe", "Group"),
            group.id,
            group.size,
            group.copy_count,
            text(language, "Fundorte", "locations"),
            physical,
            text(language, "eigenständige Dateien", "distinct files"),
            text(language, "Einsparpotenzial", "potential savings"),
            savings
        )?;
        writeln!(out, "BLAKE3: {}", group.full_hash)?;
        for id in &group.file_ids {
            if let Some(file) = result.files.iter().find(|file| file.id == *id) {
                let path = file
                    .path
                    .to_path_buf()
                    .map(|path| format!("{path:?}"))
                    .unwrap_or_else(|_| safe(&file.path.display));
                writeln!(out, "  {path}")?;
            }
        }
    }
    for issue in &result.errors {
        writeln!(
            out,
            "{}: {} — {}",
            text(language, "Hinweis", "Notice"),
            safe(&issue.path.display),
            issue_label(language, issue.kind)
        )?;
    }
    Ok(())
}

pub fn write_analysis(
    view: &dh_app::AnalysisView,
    language: Language,
    json: bool,
) -> io::Result<()> {
    let mut out = io::stdout().lock();
    let output = if json {
        serde_json::to_writer_pretty(&mut out, view)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(out))
    } else {
        (|| {
            writeln!(
                out,
                "Duplicate Hunter — {}",
                text(language, "Gemeinsame Analyse", "Shared analysis")
            )?;
            writeln!(out, "Scan: {}", safe(&view.scan_id))?;
            let status = match view.scan_status {
                ScanStatus::Complete => text(language, "Vollständig", "Complete"),
                ScanStatus::Partial => text(language, "Teilergebnis", "Partial result"),
                ScanStatus::Cancelled => text(language, "Abgebrochen", "Cancelled"),
            };
            writeln!(out, "Status: {status}")?;
            let crumbs: Vec<_> = view
                .breadcrumbs
                .iter()
                .map(|c| {
                    if c.is_other {
                        text(language, "Weitere", "Other").into()
                    } else {
                        safe(&c.label)
                    }
                })
                .collect();
            writeln!(
                out,
                "{}: {}",
                text(language, "Verzeichnis", "Directory"),
                crumbs.join(" / ")
            )?;
            writeln!(
                out,
                "{}: {} {}; {} B",
                text(language, "Aktueller Bereich", "Current scope"),
                view.scope.file_count,
                text(language, "Dateien", "files"),
                view.scope.total_size
            )?;
            writeln!(
                out,
                "{}: {}; {}: {}",
                text(language, "Duplikatgruppen", "Duplicate groups"),
                view.duplicate_summary.group_count,
                text(language, "Passende Fundorte", "Matching locations"),
                view.duplicate_summary.matching_location_count
            )?;
            writeln!(
                out,
                "{}: {} B",
                text(
                    language,
                    "Bekanntes theoretisches Einsparpotenzial (ganze Gruppen)",
                    "Known theoretical savings (whole groups)"
                ),
                view.duplicate_summary.known_potential_savings
            )?;
            writeln!(
                out,
                "Treemap: {} {}; {} {}",
                view.layout.rectangles.len(),
                text(language, "Flächen", "rectangles"),
                view.layout.zero_weight_ids.len(),
                text(
                    language,
                    "Einträge ohne Flächengewicht",
                    "entries without area weight"
                )
            )?;
            for group in &view.duplicate_groups {
                writeln!(
                    out,
                    "\n{} {}: {} — {} B",
                    text(language, "Gruppe", "Group"),
                    group.group.id,
                    safe(&group.representative_name),
                    group.group.size
                )?;
                for location in &group.locations {
                    let marker = if location.matches_filter { "*" } else { " " };
                    let path = location
                        .file
                        .path
                        .to_path_buf()
                        .map(|p| format!("{p:?}"))
                        .unwrap_or_else(|_| safe(&location.file.path.display));
                    writeln!(out, "  {marker} {path}")?;
                }
            }
            for issue in &view.scan_errors {
                writeln!(
                    out,
                    "{}: {} — {}",
                    text(language, "Hinweis", "Notice"),
                    safe(&issue.path.display),
                    issue_label(language, issue.kind)
                )?;
            }
            Ok(())
        })()
    };
    match output {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        output => output,
    }
}

pub fn storage_label(language: Language, key: &str) -> &str {
    match key {
        "videos" => text(language, "Videos", "Videos"),
        "archives" => text(language, "Archive", "Archives"),
        "images" => text(language, "Bilder", "Images"),
        "audio" => "Audio",
        "documents" => text(language, "Dokumente", "Documents"),
        "disk_images" => text(language, "Datenträgerabbilder", "Disk images"),
        "other" => text(language, "Sonstige", "Other"),
        "no_extension" => text(language, "Ohne Endung", "No extension"),
        "future" => text(language, "Zukünftiges Datum", "Future date"),
        "days_0_30" => "0–30 d",
        "days_30_365" => "30–365 d",
        "years_1_3" => text(language, "365–1095 Tage", "365–1095 days"),
        "years_3_plus" => text(language, "Ab 1095 Tagen", "1095 days and older"),
        "unknown" => text(language, "Unbekannt", "Unknown"),
        _ => key,
    }
}
