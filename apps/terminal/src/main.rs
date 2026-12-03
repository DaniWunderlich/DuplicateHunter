mod analysis;
mod storage;
use dphunt::{sandbox, tui, ui};

use clap::{Arg, ArgAction, Command, error::ErrorKind};
use dh_core::{ScanControl, ScanError, ScanOptions, ScanStatus, scan};
use dh_data::Database;
use std::{
    ffi::OsString,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use ui::{Language, text};

fn command(language: Language) -> Command {
    let help = || {
        Arg::new("help")
            .short('h')
            .long("help")
            .action(ArgAction::Help)
            .help(text(language, "Hilfe anzeigen", "Show help"))
    };
    let base = |name: &'static str| {
        Command::new(name)
            .disable_help_flag(true)
            .disable_version_flag(true)
            .disable_help_subcommand(true)
            .help_template(text(
                language,
                "{about}\n\nAufruf: {usage}\n\n{all-args}",
                "{about}\n\nUsage: {usage}\n\n{all-args}",
            ))
            .next_help_heading(text(language, "Optionen", "Options"))
            .arg(help())
    };
    let command = base("dphunt")
        .version(env!("CARGO_PKG_VERSION"))
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help(text(language, "Version anzeigen", "Show version")),
        )
        .about(text(
            language,
            if dh_runtime::native::enabled() {
                "Duplicate Hunter – ausschließlich lesende Dateianalyse"
            } else {
                "Duplicate Hunter – ausschließlich lesende Dateianalyse (Docker-Sandbox)"
            },
            if dh_runtime::native::enabled() {
                "Duplicate Hunter – read-only file analysis"
            } else {
                "Duplicate Hunter – read-only file analysis (Docker sandbox)"
            },
        ))
        .subcommand_required(true)
        .subcommand(
            base("tui")
                .args(storage::scan_arguments(language))
                .about(text(
                    language,
                    "Interaktive Terminaloberfläche öffnen",
                    "Open the interactive terminal interface",
                ))
                .arg(
                    Arg::new("roots")
                        .num_args(0..)
                        .value_parser(clap::value_parser!(PathBuf))
                        .help(text(
                            language,
                            "Optionale Scanwurzeln; mit Angabe sofort scannen",
                            "Optional scan roots; start scanning when supplied",
                        )),
                )
                .arg(
                    Arg::new("scan-id")
                        .long("scan-id")
                        .conflicts_with("roots")
                        .help(text(
                            language,
                            "Gespeicherten Scan laden; Standard ist der neueste",
                            "Load a saved scan; defaults to the latest",
                        )),
                )
                .arg(
                    Arg::new("workers")
                        .long("workers")
                        .default_value("4")
                        .value_parser(clap::value_parser!(u16).range(1..=64))
                        .help(text(
                            language,
                            "Hash-Worker (1–64, Standard 4)",
                            "Hash workers (1–64, default 4)",
                        )),
                )
                .arg(
                    Arg::new("max-open-files")
                        .long("max-open-files")
                        .default_value("4")
                        .value_parser(clap::value_parser!(u16).range(1..=256))
                        .help(text(
                            language,
                            "Gleichzeitige Hash-Dateien (1–256, Standard 4)",
                            "Concurrent hash files (1–256, default 4)",
                        )),
                )
                .arg(
                    Arg::new("no-color")
                        .long("no-color")
                        .action(ArgAction::SetTrue)
                        .help(text(
                            language,
                            "Darstellung ohne Farben",
                            "Display without colours",
                        )),
                ),
        )
        .subcommand_help_heading(text(language, "Befehle", "Commands"))
        .arg(
            Arg::new("language")
                .long("language")
                .global(true)
                .value_parser(["de", "en"])
                .default_value("de")
                .help(text(
                    language,
                    "Sprache für Bedienung und Meldungen",
                    "Language for help and messages",
                )),
        )
        .arg(
            Arg::new("database")
                .long("database")
                .global(true)
                .value_parser(clap::value_parser!(PathBuf))
                .help(text(
                    language,
                    "SQLite-Datei im Anwendungsdatenverzeichnis",
                    "SQLite file in the application data directory",
                )),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .global(true)
                .value_parser(["text", "json"])
                .default_value("text")
                .help(text(
                    language,
                    "Ausgabeformat; JSON ist sprachunabhängig",
                    "Output format; JSON is language independent",
                )),
        )
        .arg(
            Arg::new("quiet")
                .short('q')
                .long("quiet")
                .global(true)
                .action(ArgAction::SetTrue)
                .help(text(
                    language,
                    "Fortschritt auf stderr unterdrücken",
                    "Suppress progress on stderr",
                )),
        )
        .subcommand(
            base("scan")
                .args(storage::scan_arguments(language))
                .about(text(
                    language,
                    if dh_runtime::native::enabled() {
                        "Verzeichnisse scannen und Ergebnis speichern"
                    } else {
                        "Testverzeichnisse scannen und Ergebnis speichern"
                    },
                    if dh_runtime::native::enabled() {
                        "Scan directories and save the result"
                    } else {
                        "Scan fixture directories and save the result"
                    },
                ))
                .arg(
                    Arg::new("roots")
                        .required(true)
                        .num_args(1..)
                        .value_name(text(language, "VERZEICHNIS", "DIRECTORY"))
                        .value_parser(clap::value_parser!(PathBuf))
                        .help(text(
                            language,
                            if dh_runtime::native::enabled() {
                                "Scanverzeichnisse; eigene Anwendungsdaten werden ausgelassen"
                            } else {
                                "Verzeichnisse unter /opt/fixtures oder /workspace/fixtures"
                            },
                            if dh_runtime::native::enabled() {
                                "Scan directories; application data is omitted"
                            } else {
                                "Directories under /opt/fixtures or /workspace/fixtures"
                            },
                        )),
                )
                .arg(
                    Arg::new("workers")
                        .long("workers")
                        .default_value("4")
                        .value_parser(clap::value_parser!(u16).range(1..=64))
                        .help(text(language, "Hash-Worker (1–64)", "Hash workers (1–64)")),
                )
                .arg(
                    Arg::new("max-open-files")
                        .long("max-open-files")
                        .default_value("4")
                        .value_parser(clap::value_parser!(u16).range(1..=256))
                        .help(text(
                            language,
                            "Gleichzeitige Hash-Dateioperationen (1–256)",
                            "Concurrent hashing file operations (1–256)",
                        )),
                ),
        )
        .subcommand(
            base("report")
                .about(text(
                    language,
                    "Gespeicherten Scan erneut anzeigen",
                    "Display a saved scan",
                ))
                .args(analysis::arguments(language))
                .arg(Arg::new("id").long("id").help(text(
                    language,
                    "Scan-ID; ohne Angabe der zuletzt gespeicherte Scan",
                    "Scan ID; defaults to the most recently saved scan",
                ))),
        );
    clean_help(
        command
            .subcommand(storage::command(language))
            .subcommand(base("sources").about(text(
                language,
                "Eingehängte Quellen auflisten",
                "List mounted sources",
            ))),
    )
}

fn clean_help(command: Command) -> Command {
    command
        .mut_args(|arg| {
            if arg.get_action().takes_values() {
                arg.hide_default_value(true).hide_possible_values(true)
            } else {
                arg
            }
        })
        .mut_subcommands(clean_help)
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    let language = Language::from_args(&args);
    let matches = match command(language).try_get_matches_from(&args) {
        Ok(matches) => matches,
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(_) => {
            eprintln!(
                "{}",
                text(
                    language,
                    "Ungültige Argumente. Hilfe: dphunt --help oder dphunt scan --help",
                    "Invalid arguments. Help: dphunt --help or dphunt scan --help"
                )
            );
            return ExitCode::from(2);
        }
    };
    match run(&matches, language) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{}: {}", text(language, "Fehler", "Error"), error);
            ExitCode::from(4)
        }
    }
}

type AppResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn run(matches: &clap::ArgMatches, language: Language) -> AppResult<u8> {
    sandbox::ensure(language)?;
    let default_database = sandbox::default_database();
    let database = matches
        .get_one::<PathBuf>("database")
        .unwrap_or(&default_database);
    let json = matches
        .get_one::<String>("format")
        .is_some_and(|f| f == "json");
    let quiet = matches.get_flag("quiet");
    let (subcommand, options) = matches.subcommand().expect("required command");
    if subcommand == "sources" {
        return storage::write_sources(language, json);
    }
    let user_excluded_paths = if matches!(subcommand, "scan" | "tui") {
        match storage::exclusions(options, language) {
            Ok(paths) => paths,
            Err(error) => {
                eprintln!("{error}");
                return Ok(2);
            }
        }
    } else {
        Vec::new()
    };
    if subcommand == "tui" {
        if json {
            eprintln!(
                "{}",
                text(
                    language,
                    "Die TUI verwendet kein JSON-Ausgabeformat.",
                    "The TUI does not use JSON output."
                )
            );
            return Ok(2);
        }
        let roots: Vec<PathBuf> = options
            .get_many::<PathBuf>("roots")
            .map(|r| r.cloned().collect())
            .unwrap_or_default();
        let auto_scan = !roots.is_empty();
        if auto_scan && let Err(error) = sandbox::validate_roots(&roots, language) {
            eprintln!("{error}");
            return Ok(2);
        }
        return tui::run(
            tui::TuiConfig {
                roots: if roots.is_empty() {
                    sandbox::default_roots()
                } else {
                    roots
                },
                database: database.clone(),
                workers: usize::from(*options.get_one::<u16>("workers").expect("default workers")),
                max_open_files: usize::from(
                    *options
                        .get_one::<u16>("max-open-files")
                        .expect("default file limit"),
                ),
                excluded_paths: user_excluded_paths,
                min_duplicate_size: *options
                    .get_one::<u64>("min-duplicate-size")
                    .expect("default minimum"),
                ignore_hardlink_aliases: options.get_flag("ignore-hardlinks"),
                expected_sources: vec![],
            },
            language,
            options.get_flag("no-color"),
            options.get_one::<String>("scan-id").cloned(),
            auto_scan,
        );
    }
    if subcommand == "report" || subcommand == "inspect" {
        let database = sandbox::database_path(database, false, language)?;
        if !database.exists() {
            eprintln!(
                "{}",
                text(
                    language,
                    "Noch kein gespeicherter Scan vorhanden.",
                    "No saved scan available yet."
                )
            );
            return Ok(3);
        }
        let store = Database::read_only(&database).map_err(|_| text(language, "Datenbank kann nicht geöffnet werden. Dateirechte, Datenformat und Schemaversion prüfen.", "Cannot open database. Check permissions, file format and schema version."))?;
        let Some(result) = store
            .load(options.get_one::<String>("id").map(String::as_str))
            .map_err(|_| {
                text(
                    language,
                    "Gespeichertes Ergebnis kann nicht gelesen werden.",
                    "Cannot read the saved result.",
                )
            })?
        else {
            eprintln!(
                "{}",
                text(
                    language,
                    "Gespeicherter Scan nicht gefunden.",
                    "Saved scan not found."
                )
            );
            return Ok(3);
        };
        if subcommand == "inspect" {
            if let Err(error) = storage::inspect(&result, options, language, json) {
                if matches!(
                    error.downcast_ref::<dh_app::AnalysisError>(),
                    Some(
                        dh_app::AnalysisError::InvalidFilter
                            | dh_app::AnalysisError::UnknownNode
                            | dh_app::AnalysisError::NotDirectory
                    )
                ) || error
                    .downcast_ref::<io::Error>()
                    .is_some_and(|e| e.kind() == io::ErrorKind::InvalidInput)
                {
                    eprintln!(
                        "{}",
                        text(
                            language,
                            "Ungültige Explorer- oder Suchoptionen. Hilfe: dphunt inspect --help",
                            "Invalid explorer or search options. Help: dphunt inspect --help"
                        )
                    );
                    return Ok(2);
                }
                return Err(error);
            }
        } else if options.get_flag("analysis") {
            match analysis::build(&result, options) {
                Ok(view) => ui::write_analysis(&view, language, json)?,
                Err(
                    error @ (dh_app::AnalysisError::InvalidScan(_)
                    | dh_app::AnalysisError::InvalidPath),
                ) => {
                    return Err(format!("{}: {error}", text(language, "Gespeicherte Scandaten sind für diese Analyse ungültig oder inkompatibel", "Saved scan data is invalid or incompatible for this analysis")).into());
                }
                Err(_) => {
                    eprintln!(
                        "{}",
                        text(
                            language,
                            "Ungültige Analyseoptionen oder unbekanntes Verzeichnis/Datei-ID. Hilfe: dphunt report --help",
                            "Invalid analysis options or unknown directory/file ID. Help: dphunt report --help"
                        )
                    );
                    return Ok(2);
                }
            }
        } else {
            ui::write_result(&result, language, json)?;
        }
        return Ok(status_code(result.status));
    }
    let roots: Vec<PathBuf> = options
        .get_many::<PathBuf>("roots")
        .expect("required roots")
        .cloned()
        .collect();
    if let Err(error) = sandbox::validate_roots(&roots, language) {
        eprintln!("{error}");
        return Ok(2);
    }
    // Validate the state destination before scanning or creating application files.
    let database = sandbox::database_path(database, true, language)?;
    let last = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
    let control = ScanControl::with_observer(move |event| {
        if quiet {
            return;
        }
        let mut last = last.lock().expect("progress lock");
        if event.kind == dh_core::EventKind::PhaseStarted
            || last.elapsed() >= Duration::from_millis(250)
        {
            let phase = ui::phase(language, event.phase);
            let _ = writeln!(
                io::stderr().lock(),
                "{phase}: {} {}; {} {}",
                event.files_seen,
                text(language, "Dateien", "files"),
                event.bytes_read,
                text(language, "Bytes gelesen", "bytes read")
            );
            *last = Instant::now();
        }
    });
    let cancellation = control.clone();
    ctrlc::set_handler(move || cancellation.cancel())?;
    let result = match scan(
        &ScanOptions {
            roots,
            excluded_paths: sandbox::scan_exclusions()?
                .into_iter()
                .chain(user_excluded_paths)
                .collect(),
            min_duplicate_size: *options
                .get_one::<u64>("min-duplicate-size")
                .expect("default minimum"),
            ignore_hardlink_aliases: options.get_flag("ignore-hardlinks"),
            workers: usize::from(*options.get_one::<u16>("workers").expect("default workers")),
            max_open_files: usize::from(
                *options
                    .get_one::<u16>("max-open-files")
                    .expect("default file limit"),
            ),
        },
        &control,
    ) {
        Ok(result) => result,
        Err(ScanError::NoValidRoots(issues)) => {
            eprintln!(
                "{}",
                text(
                    language,
                    "Keine gültigen Scanverzeichnisse.",
                    "No valid scan directories."
                )
            );
            for issue in issues {
                eprintln!(
                    "{}: {}",
                    ui::safe(&issue.path.display),
                    ui::issue_label(language, issue.kind)
                );
            }
            return Ok(2);
        }
        Err(ScanError::InvalidOptions) => return Ok(2),
        Err(error) => return Err(error.into()),
    };
    Database::open(&database).and_then(|mut store| store.save(&result)).map_err(|_| text(language, "Ergebnis kann nicht gespeichert werden. Datenbankrechte, freien Speicher und Schemaversion prüfen.", "Cannot save result. Check database permissions, free space and schema version."))?;
    ui::write_result(&result, language, json)?;
    Ok(status_code(result.status))
}

fn status_code(status: ScanStatus) -> u8 {
    match status {
        ScanStatus::Complete => 0,
        ScanStatus::Partial => 1,
        ScanStatus::Cancelled => 130,
    }
}
