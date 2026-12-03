use clap::{Arg, ArgAction, ArgMatches, Command};
use dh_app::{ExplorerOptions, ExplorerSort, FileQuery, ScanIndex};
use dphunt::{
    sandbox,
    ui::{Language, text},
};
use std::{
    io::{self, Write},
    path::PathBuf,
};

pub fn scan_arguments(language: Language) -> Vec<Arg> {
    vec![
        Arg::new("exclude")
            .long("exclude")
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(PathBuf))
            .help(text(
                language,
                "Verzeichnis ausschließen (wiederholbar)",
                "Exclude a directory (repeatable)",
            )),
        Arg::new("min-duplicate-size")
            .long("min-duplicate-size")
            .default_value("0")
            .value_parser(clap::value_parser!(u64))
            .help(text(
                language,
                "Hash-Mindestgröße in Bytes; Speicheranalyse bleibt vollständig",
                "Minimum hashing size in bytes; retain all storage entries",
            )),
        Arg::new("ignore-hardlinks")
            .long("ignore-hardlinks")
            .action(ArgAction::SetTrue)
            .help(text(
                language,
                "Nur einen Hardlink-Fundort je Datei auf Duplikate prüfen",
                "Check only one hardlink location per file for duplicates",
            )),
    ]
}

pub fn exclusions(
    options: &ArgMatches,
    language: Language,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error + Send + Sync>> {
    let paths: Vec<_> = options
        .get_many::<PathBuf>("exclude")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    if !paths.is_empty() {
        sandbox::validate_roots(&paths, language)?;
    }
    Ok(paths)
}

pub fn command(language: Language) -> Command {
    Command::new("inspect")
        .disable_help_flag(true)
        .help_template(text(
            language,
            "{about}\n\nAufruf: {usage}\n\n{all-args}",
            "{about}\n\nUsage: {usage}\n\n{all-args}",
        ))
        .next_help_heading(text(language, "Optionen", "Options"))
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::Help)
                .help(text(language, "Hilfe anzeigen", "Show help")),
        )
        .about(text(
            language,
            "Speicherexplorer und allgemeine Dateisuche aus gespeichertem Scan",
            "Storage explorer and general file search from a saved scan",
        ))
        .arg(Arg::new("id").long("id"))
        .arg(
            Arg::new("directory")
                .long("directory")
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("view")
                .long("view")
                .default_value("children")
                .value_parser([
                    "children",
                    "largest",
                    "search",
                    "types",
                    "extensions",
                    "ages",
                    "tree",
                ]),
        )
        .arg(
            Arg::new("sort")
                .long("sort")
                .default_value("size")
                .value_parser(["name", "size", "allocated", "files", "directories"]),
        )
        .arg(
            Arg::new("ascending")
                .long("ascending")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("limit")
                .long("limit")
                .default_value("20")
                .value_parser(clap::value_parser!(u32).range(1..=100_000)),
        )
        .arg(Arg::new("search").long("search"))
        .arg(Arg::new("extension").long("extension"))
        .arg(Arg::new("wildcard").long("wildcard").help(text(
            language,
            "Dateiname: * und ?, Backslash maskiert",
            "Filename: * and ?, backslash escapes",
        )))
        .arg(
            Arg::new("min-size")
                .long("min-size")
                .default_value("0")
                .value_parser(clap::value_parser!(u64)),
        )
        .arg(
            Arg::new("max-size")
                .long("max-size")
                .value_parser(clap::value_parser!(u64)),
        )
        .arg(
            Arg::new("empty-files")
                .long("empty-files")
                .action(ArgAction::SetTrue)
                .conflicts_with("empty-directories"),
        )
        .arg(
            Arg::new("empty-directories")
                .long("empty-directories")
                .action(ArgAction::SetTrue),
        )
        .arg(Arg::new("category").long("category"))
        .arg(Arg::new("age").long("age"))
        .arg(Arg::new("columns").long("columns").help(text(
            language,
            "Zusatzspalten: allocated,files,directories,share",
            "Extra columns: allocated,files,directories,share",
        )))
        .arg(
            Arg::new("save-columns")
                .long("save-columns")
                .action(ArgAction::SetTrue)
                .requires("columns"),
        )
        .arg(Arg::new("as-of").long("as-of").help(text(
            language,
            "Auswertungszeitpunkt: Unix-Nanosekunden",
            "Evaluation time: Unix nanoseconds",
        )))
}

pub fn inspect(
    scan: &dh_core::ScanResult,
    args: &ArgMatches,
    language: Language,
    json: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let index = ScanIndex::new(scan)?;
    let options = ExplorerOptions {
        directory_id: args
            .get_one::<PathBuf>("directory")
            .map(|p| index.directory_id(p))
            .transpose()?
            .unwrap_or_else(|| "root".into()),
        sort: match args.get_one::<String>("sort").map(String::as_str) {
            Some("name") => ExplorerSort::Name,
            Some("allocated") => ExplorerSort::Allocated,
            Some("files") => ExplorerSort::Files,
            Some("directories") => ExplorerSort::Directories,
            _ => ExplorerSort::Size,
        },
        ascending: args.get_flag("ascending"),
        limit: *args.get_one::<u32>("limit").expect("default") as usize,
        query: FileQuery {
            search: args
                .get_one::<String>("search")
                .cloned()
                .unwrap_or_default(),
            extension: args.get_one::<String>("extension").cloned(),
            wildcard: args.get_one::<String>("wildcard").cloned(),
            min_size: *args.get_one::<u64>("min-size").expect("default"),
            max_size: args.get_one::<u64>("max-size").copied(),
            empty_files: args.get_flag("empty-files"),
            empty_directories: args.get_flag("empty-directories"),
            category: args.get_one::<String>("category").cloned(),
            age: args.get_one::<String>("age").cloned(),
        },
        as_of: args.get_one::<String>("as-of").cloned(),
    };
    let view = index.explorer(options)?;
    let mut columns = dh_runtime::paths::explorer_columns()?;
    if let Some(value) = args.get_one::<String>("columns") {
        let selected: Vec<_> = value.split(',').filter(|s| !s.is_empty()).collect();
        if selected
            .iter()
            .any(|key| !["allocated", "files", "directories", "share"].contains(key))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid column selection / Ungültige Spaltenauswahl",
            )
            .into());
        }
        columns = dh_app::ExplorerColumns {
            allocated: selected.contains(&"allocated"),
            files: selected.contains(&"files"),
            directories: selected.contains(&"directories"),
            share: selected.contains(&"share"),
        };
        if args.get_flag("save-columns") {
            dh_runtime::paths::save_explorer_columns(&columns)?;
        }
    }
    let mut out = io::stdout().lock();
    if json {
        serde_json::to_writer_pretty(&mut out, &view)?;
        writeln!(out)?;
        return Ok(());
    }
    writeln!(
        out,
        "{}: {} / {:?} / {}",
        text(language, "Scan", "Scan"),
        dphunt::ui::safe(&view.scan_id),
        view.scan_status,
        view.as_of
    )?;
    writeln!(
        out,
        "{}: {} B; {}: {}{} B",
        text(language, "Logisch", "Logical"),
        view.directory.node.total_size,
        text(
            language,
            "Belegt (innerhalb Bereichs dedupliziert)",
            "Allocated (deduplicated within scope)"
        ),
        if view.directory.allocation.complete {
            ""
        } else {
            ">= "
        },
        view.directory.allocation.known_bytes
    )?;
    let selected = args.get_one::<String>("view").expect("default").as_str();
    let stats = match selected {
        "types" => Some(&view.by_type),
        "extensions" => Some(&view.by_extension),
        "ages" => Some(&view.by_age),
        _ => None,
    };
    if let Some(stats) = stats {
        for stat in stats {
            let share = if view.directory.node.total_size == 0 {
                0.0
            } else {
                stat.logical_bytes as f64 / view.directory.node.total_size as f64
            };
            writeln!(
                out,
                "{:<24} {:>12} B {:>6.1}% {:>8} {} {}",
                dphunt::ui::safe(dphunt::ui::storage_label(language, &stat.key)),
                stat.logical_bytes,
                share * 100.0,
                stat.file_count,
                "#".repeat((share * 24.0).round() as usize),
                if stat.allocation.complete {
                    stat.allocation.known_bytes.to_string()
                } else {
                    format!(">={}", stat.allocation.known_bytes)
                }
            )?;
        }
    } else {
        let rows = match selected {
            "largest" => &view.largest,
            "search" => &view.matches,
            "tree" => &view.tree,
            _ => &view.children,
        };
        for row in rows {
            let path = row
                .node
                .path
                .as_ref()
                .map_or("Scan", |p| p.display.as_str());
            let mut extra = String::new();
            if columns.share {
                extra.push_str(&format!(
                    " {:>6.1}% {}",
                    row.share * 100.0,
                    "#".repeat((row.share.min(1.0) * 20.0).round() as usize)
                ));
            }
            if columns.files {
                extra.push_str(&format!(" {}f", row.node.file_count));
            }
            if columns.directories {
                extra.push_str(&format!(" {}d", row.directory_count));
            }
            if columns.allocated {
                extra.push_str(&format!(
                    " {}{}B",
                    if row.allocation.complete { "" } else { ">=" },
                    row.allocation.known_bytes
                ));
            }
            writeln!(
                out,
                "{:>12} B {} {}",
                row.node.total_size,
                extra,
                dphunt::ui::safe(path)
            )?;
        }
        if selected == "search" {
            writeln!(
                out,
                "{}: {}",
                text(language, "Treffer gesamt", "Total matches"),
                view.match_count
            )?;
        }
    }
    Ok(())
}

pub fn write_sources(
    language: Language,
    json: bool,
) -> Result<u8, Box<dyn std::error::Error + Send + Sync>> {
    let sources = dh_runtime::paths::sources()?;
    if json {
        serde_json::to_writer_pretty(io::stdout().lock(), &sources)?;
        println!();
    } else {
        for source in sources {
            println!(
                "{} | {:?} | {} | {}",
                dphunt::ui::safe(&source.path.display),
                source.kind,
                if source.available {
                    text(language, "verfügbar", "available")
                } else {
                    text(language, "offline", "offline")
                },
                source.volume_identity.as_deref().unwrap_or(text(
                    language,
                    "Identität unbekannt",
                    "Identity unknown"
                ))
            );
        }
    }
    Ok(0)
}
