mod analysis;
mod ui;

use clap::{Arg, ArgAction, Command, error::ErrorKind};
use dh_core::{ScanControl, ScanError, ScanOptions, ScanStatus, path_without_links, scan};
use dh_data::Database;
use std::{
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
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
            "Duplicate Hunter – ausschließlich lesende Dateianalyse (Docker-Sandbox)",
            "Duplicate Hunter – read-only file analysis (Docker sandbox)",
        ))
        .subcommand_required(true)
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
                .default_value("/workspace/state/scans.sqlite")
                .help(text(
                    language,
                    "Eigene SQLite-Datei unter /workspace/state",
                    "Own SQLite file under /workspace/state",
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
                .about(text(
                    language,
                    "Testverzeichnisse scannen und Ergebnis speichern",
                    "Scan fixture directories and save the result",
                ))
                .arg(
                    Arg::new("roots")
                        .required(true)
                        .num_args(1..)
                        .value_name(text(language, "VERZEICHNIS", "DIRECTORY"))
                        .value_parser(clap::value_parser!(PathBuf))
                        .help(text(
                            language,
                            "Verzeichnisse unter /opt/fixtures oder /workspace/fixtures",
                            "Directories under /opt/fixtures or /workspace/fixtures",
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
    clean_help(command)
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
    if std::env::var("DUPLICATE_HUNTER_SANDBOX").as_deref() != Ok("1")
        || !Path::new("/.dockerenv").exists()
    {
        return Err(text(
            language,
            "Diese Entwicklungsversion läuft ausschließlich in der Docker-Sandbox.",
            "This development version runs exclusively in the Docker sandbox.",
        )
        .into());
    }
    let database = matches
        .get_one::<PathBuf>("database")
        .expect("default database");
    let json = matches
        .get_one::<String>("format")
        .is_some_and(|f| f == "json");
    let quiet = matches.get_flag("quiet");
    let (subcommand, options) = matches.subcommand().expect("required command");
    if subcommand == "report" {
        let database = database_path(database, false, language)?;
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
        if options.get_flag("analysis") {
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
    for root in &roots {
        let normal = normalise_absolute(root)?;
        if ![Path::new("/opt/fixtures"), Path::new("/workspace/fixtures")]
            .iter()
            .any(|base| normal.starts_with(base))
        {
            eprintln!(
                "{}: {}",
                text(
                    language,
                    "Scanquelle außerhalb der erlaubten Container-Testverzeichnisse",
                    "Scan root outside permitted container fixture directories"
                ),
                ui::safe(&root.to_string_lossy())
            );
            return Ok(2);
        }
    }
    // Validate the state destination before scanning or creating application files.
    let database = database_path(database, true, language)?;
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

fn normalise_absolute(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut normal = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => {
                normal.pop();
            }
            Component::CurDir => {}
            _ => normal.push(component.as_os_str()),
        }
    }
    Ok(normal)
}

fn database_path(path: &Path, create: bool, language: Language) -> AppResult<PathBuf> {
    let normal = normalise_absolute(path)?;
    let base = Path::new("/workspace/state");
    let denied = text(
        language,
        "Die Datenbank muss außerhalb der Scandaten unter /workspace/state liegen; Links sind unzulässig.",
        "The database must be outside scan data under /workspace/state; links are forbidden.",
    );
    if !normal.starts_with(base) || normal == base {
        return Err(denied.into());
    }
    if create {
        fs::create_dir_all(base)?;
    }
    if base.exists() {
        path_without_links(base).map_err(|_| denied)?;
    }
    let parent = normal.parent().ok_or(denied)?;
    // Allow only existing subdirectories, avoiding unexpected directory creation.
    if parent.exists() {
        let canonical = path_without_links(parent).map_err(|_| denied)?;
        if !canonical.starts_with(base) {
            return Err(denied.into());
        }
    } else if create {
        return Err(denied.into());
    }
    if normal.symlink_metadata().is_ok() {
        path_without_links(&normal).map_err(|_| denied)?;
        let file = dh_core::open_readonly(&normal)?;
        // A state file hardlinked to scan data must never be opened for writing.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if file.metadata()?.nlink() > 1 {
                return Err(denied.into());
            }
        }
    }
    Ok(normal)
}
