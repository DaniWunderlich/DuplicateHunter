use crate::ui::{Language, text};
use clap::{Arg, ArgAction, ArgMatches};
use dh_app::*;
use dh_core::ScanResult;
use std::path::PathBuf;

pub fn arguments(language: Language) -> Vec<Arg> {
    vec![
        Arg::new("analysis")
            .long("analysis")
            .action(ArgAction::SetTrue)
            .help(text(
                language,
                "Gemeinsame Analyse mit Filtern und Treemap-Koordinaten anzeigen",
                "Show shared analysis with filters and treemap coordinates",
            )),
        Arg::new("directory")
            .long("directory")
            .requires("analysis")
            .value_parser(clap::value_parser!(PathBuf))
            .help(text(
                language,
                "Gespeichertes absolutes Verzeichnis eingrenzen; alle Kopien bleiben sichtbar",
                "Scope to a saved absolute directory; keep all copies visible",
            )),
        Arg::new("search")
            .long("search")
            .requires("analysis")
            .help(text(
                language,
                "Dateiname oder Pfad suchen (ohne Groß-/Kleinschreibung)",
                "Search filename or path (case insensitive)",
            )),
        Arg::new("min-size")
            .long("min-size")
            .requires("analysis")
            .value_parser(clap::value_parser!(u64))
            .help(text(
                language,
                "Mindestdateigröße in Bytes",
                "Minimum file size in bytes",
            )),
        Arg::new("extension")
            .long("extension")
            .requires("analysis")
            .help(text(
                language,
                "Letzte Dateiendung, z. B. txt oder .TXT",
                "Last filename extension, e.g. txt or .TXT",
            )),
        Arg::new("sort")
            .long("sort")
            .requires("analysis")
            .value_parser(["size", "copies", "savings"])
            .help(text(
                language,
                "Sortierung: size/copies/savings (Standard: savings absteigend)",
                "Sort: size/copies/savings (default: savings descending)",
            )),
        Arg::new("ascending")
            .long("ascending")
            .requires("analysis")
            .action(ArgAction::SetTrue)
            .help(text(
                language,
                "Aufsteigend sortieren; unbekannte Werte bleiben am Ende",
                "Sort ascending; keep unknown values last",
            )),
        Arg::new("mode")
            .long("mode")
            .requires("analysis")
            .value_parser(["storage", "duplicates", "files"])
            .help(text(
                language,
                "Treemap-Modus: storage/duplicates/files (Standard: storage)",
                "Treemap mode: storage/duplicates/files (default: storage)",
            )),
        Arg::new("width")
            .long("width")
            .requires("analysis")
            .value_parser(clap::value_parser!(f64))
            .help(text(
                language,
                "Darstellungsbreite (Standard: 1200)",
                "Viewport width (default: 1200)",
            )),
        Arg::new("height")
            .long("height")
            .requires("analysis")
            .value_parser(clap::value_parser!(f64))
            .help(text(
                language,
                "Darstellungshöhe (Standard: 800)",
                "Viewport height (default: 800)",
            )),
        Arg::new("min-area")
            .long("min-area")
            .requires("analysis")
            .value_parser(clap::value_parser!(f64))
            .help(text(
                language,
                "Kleine Flächen unter diesem Anteil in Weitere bündeln (Standard: 0.0001)",
                "Group smaller area fractions into Other (default: 0.0001)",
            )),
        Arg::new("reveal-file")
            .long("reveal-file")
            .requires("analysis")
            .conflicts_with("directory")
            .value_parser(clap::value_parser!(u64))
            .help(text(
                language,
                "Gespeicherte Datei-ID in ihrer Treemap-Position auswählen",
                "Select a saved file ID at its treemap location",
            )),
    ]
}

pub fn build(scan: &ScanResult, args: &ArgMatches) -> Result<AnalysisView, AnalysisError> {
    let mut session = AnalysisSession::new(ScanIndex::new(scan)?);
    session.set_query(DuplicateQuery {
        search: args
            .get_one::<String>("search")
            .cloned()
            .unwrap_or_default(),
        min_size: args.get_one::<u64>("min-size").copied().unwrap_or_default(),
        extension: args.get_one::<String>("extension").cloned(),
        sort: match args.get_one::<String>("sort").map(String::as_str) {
            Some("size") => GroupSort::Size,
            Some("copies") => GroupSort::Copies,
            _ => GroupSort::Savings,
        },
        ascending: args.get_flag("ascending"),
    })?;
    if let Some(path) = args.get_one::<PathBuf>("directory") {
        let id = session.index().directory_id(path)?;
        session.navigate(NavigationAction::ShowDuplicates { directory_id: id })?;
    }
    if let Some(file_id) = args.get_one::<u64>("reveal-file") {
        session.navigate(NavigationAction::RevealFile { file_id: *file_id })?;
    }
    let defaults = ViewOptions::default();
    session.view(ViewOptions {
        mode: match args.get_one::<String>("mode").map(String::as_str) {
            Some("duplicates") => VisualisationMode::Duplicates,
            Some("files") => VisualisationMode::Files,
            _ => VisualisationMode::Storage,
        },
        layout: LayoutOptions {
            width: args
                .get_one::<f64>("width")
                .copied()
                .unwrap_or(defaults.layout.width),
            height: args
                .get_one::<f64>("height")
                .copied()
                .unwrap_or(defaults.layout.height),
            min_area: args
                .get_one::<f64>("min-area")
                .copied()
                .unwrap_or(defaults.layout.min_area),
        },
    })
}
