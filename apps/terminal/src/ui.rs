use dh_core::{IssueKind, ScanPhase, ScanResult, ScanStatus};
use std::{
    ffi::OsString,
    io::{self, Write},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    De,
    En,
}

impl Language {
    pub fn from_args(args: &[OsString]) -> Self {
        let mut language = Self::De;
        let mut args = args.iter().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--" {
                break;
            }
            if arg == "--language" {
                if let Some(value) = args.next() {
                    language = if value == "en" { Self::En } else { Self::De };
                }
            } else if arg == "--language=en" {
                language = Self::En;
            } else if arg == "--language=de" {
                language = Self::De;
            }
        }
        language
    }
}

pub fn text(language: Language, de: &'static str, en: &'static str) -> &'static str {
    match language {
        Language::De => de,
        Language::En => en,
    }
}

pub fn safe(value: &str) -> String {
    value
        .chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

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
