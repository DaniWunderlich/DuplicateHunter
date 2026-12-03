# Implementierungsplan und V1-Stand

Stand: 3. Dezember 2026. Grundlage sind `doc/VISION.md` und `doc/SPEC.md` Version 0.1. Dieser Plan dokumentiert die bestehenden Slices 0–5 und ihren historischen Prüfstand; der vollständige V1-Umfang bleibt erhalten. Der aktuelle [Featureabgleich](FEATURE_AUDIT.md) und der [Erweiterungsplan E01–E22](FEATURE_ROADMAP.md) ergänzen die nachfolgenden Arbeiten, ohne abgeschlossene Slices neu zu nummerieren.

## Vereinbarte Entscheidungen

- Zuerst eine echte Rust-Engine mit CLI, anschließend gemeinsame Anwendungslogik, Treemap und Oberflächen.
- Anwendung zunächst Deutsch und Englisch; Deutsch ist Standard. Technische JSON-Schlüssel und CLI-Kommandos bleiben sprachunabhängig. Sprache wird explizit auswählbar, ohne Abhängigkeit von der Betriebssystemsprache.
- V1 verändert keine Scan-Dateien. Datenbank und eigene temporäre Arbeitsdaten sind davon getrennt.
- Entwicklung und erste Tests ausschließlich in Docker mit künstlichen Daten. Keine persönlichen Verzeichnisse oder Laufwerke mounten, auch nicht schreibgeschützt.
- Keine Installation von Rust, Node-Abhängigkeiten oder Anwendungsdiensten auf dem Host.
- Ergänzung am 23. November 2026: reguläre native Vorabversion auf Wunsch des Nutzers vorbereiten; Builds und automatisierte Tests bleiben isoliert. Git-Commits vorerst ausschließlich lokal, kein GitHub-Remote anlegen. WSL ist als Linux-Build-/Nutzungsumgebung möglich und ersetzt keine native Windows-Abnahme.
- Aktualisierung am 3. Dezember 2026: Die frühere Beschränkung auf lokale Commits ist durch die ausdrückliche Freigabe des privaten GitHub-Remotes und externer CI ersetzt. Nur der Erstpush war direkt nach `main` freigegeben; weitere Änderungen folgen per PR und Squash-Merge. [CI-Konfiguration und Tarifgrenze beim Branch-Schutz](CI.md).
- Lizenz bleibt auf Wunsch offen. **Wiedervorlage zum erreichten Engine-/CLI-Slice:** passende [Lizenzoptionen](LICENSING_OPTIONS.md) sind bereitgestellt; eine Auswahl steht weiterhin aus. Keine Lizenz behaupten oder Release veröffentlichen. Dies ist ein Projektmeilenstein, kein zeitgesteuerter Reminder.
- Computersteuerung ist für diesen Arbeitsschritt nicht erforderlich. Spätere optische Tests erfolgen automatisiert.

## Ausgangslage

Vorbereitung begann mit zwei ausgearbeiteten Produktdokumenten, leerer README und leerer `.gitignore`, ohne Quellcode oder Git-Commits. Inzwischen existieren Rust-Workspace, Cargo-Manifeste, Lockfiles, Terminaloberfläche, Desktop-GUI und Container-Tests. Das private Remote `DaniWunderlich/DuplicateHunter` enthält den initialen Stand. Der veröffentlichte CI-Workflow unter `.github/workflows/validate.yaml` prüft PRs und `main`; tatsächliche Ergebnisse stehen in [ACCEPTANCE.md](ACCEPTANCE.md), historische Slice-Nachweise unten bleiben erhalten.

Die Regeln aus `C:/Develop/WIP/AGENTS.md` gelten: dedizierter Feature-Branch, kleine getrennte Commits, isolierte Tests, spätere Integration über PR mit Squash-Merge. Keine direkten Pushes nach `main` und keine Releases. Vorbereitung: `feature/container-development`; Engine/CLI: `feature/engine-cli`; gemeinsame Analyse: `feature/shared-analysis`; Terminaloberfläche: `feature/terminal-tui`.

## Slice 0 – Entwicklungsumgebung und Isolation

- Fest versionierte Rust-/Node-Toolchain mit Image-Digests.
- Linux-Build-Werkzeuge, SQLite und Tauri-Systembibliotheken im Image.
- Non-root-Ausführung, unveränderliches Root-Dateisystem, keine Capabilities, kein Runtime-Netzwerk, keine Ports, keine Host-Mounts und kein Docker-Socket.
- Temporäre Arbeitsdaten und spätere Testdatenbanken im tmpfs; isolierte Testcontainer pro Lauf.
- Toolchain-Smoke-Test und negative Schreibtests, anschließend Container entfernen.

Abnahme: ein Befehl baut die Umgebung, kompiliert und lintet offline ein Wegwerf-Rustprogramm, führt Node/SQLite aus, prüft Headless-Display und kontrolliert tatsächliche Docker-Einstellungen. Das ist ein Umgebungstest und noch kein Scan-Funktionstest.

Status: am 22. November 2026 erfolgreich abgeschlossen. Details und konkrete Werkzeugversionen stehen in [DEVELOPMENT.md](DEVELOPMENT.md).

## Slice 1 – Engine und erste nutzbare CLI

In kleinen, jeweils prüfbaren Schritten umsetzen:

1. Rust-Workspace mit `dh-core` und `apps/terminal`; `dphunt`, clap, serde und gemeinsame Modelle. Feste Abhängigkeitsversionen, `Cargo.lock`, `cargo fmt`, Clippy ohne Warnungen. Keine leeren Platzhalter-Crates für spätere Funktionen.
2. Scanner mit mehreren Wurzeln, überlappenden Pfaden, Dateimetadaten und strukturierten Fehlern. Symlinks einschließlich als Wurzel übergebener Links nicht verfolgen; Hardlink-Identitäten hinter Plattformadapter kapseln. Unlesbare Einträge überspringen und melden. Nicht-UTF-8-Pfade und Windows-Pfadkonventionen ausdrücklich berücksichtigen.
3. Größenfilter → BLAKE3-Teilhash (erste/letzte 64 KiB ohne Doppelzählung kleiner Dateien) → Vollhash → deterministische Gruppen. Nur passende Kandidaten hashen; Inhalte streamen, Worker/gleichzeitige Dateioperationen begrenzen. Metadaten und Identität vor/nach Hashing prüfen; erkannte Änderungen aus verifizierten Gruppen ausschließen. Teilhash ist kein Identitätsnachweis.
4. Getrennte Kennzahlen für logische Dateisummen, Duplikatvolumen und theoretisches Einsparpotenzial. Erkannte Hardlinks nicht als physisch unabhängige Kopien zählen. Fehlende Identität als Einschränkung ausweisen. Leere Dateien dürfen Gruppen bilden, erzeugen aber kein Einsparpotenzial. Keine Behauptung über tatsächlich freigebbare Blöcke bei Kompression oder Dateisystem-Deduplizierung.
5. `dphunt scan <root>...` mit Text-/JSON-Ausgabe, expliziter Sprachwahl, Fortschritt auf stderr und sauberem JSON auf stdout. Exit-Codes für vollständigen Lauf, Teilergebnis, ungültige Eingabe und Abbruch definieren. Kontrollierter Abbruch und fortgesetzte Fehlerbehandlung.
6. `dh-data` mit versionierten SQLite-Migrationen und transaktional gespeicherten Scan-Ergebnissen. `dphunt report` / `--format json` lädt Ergebnisse erneut. Datenbank zunächst nur im Container-Arbeitsbereich. Neue Scans verwenden noch keine gespeicherten Hashes als Cache.

Abnahme: CLI scannt ausschließlich künstliche Container-Daten, erkennt umbenannte identische Dateien, trennt unterschiedliche Dateien gleicher Größe und zeigt nach erneutem Laden dieselben Ergebnisse. Alle unten genannten Integrationsfälle sind abgedeckt. Vergleichbare Textausgaben in Deutsch/Englisch, identisches JSON-Schema. Quell-Dateiinhalte und Verzeichnisstruktur bleiben unverändert.

Status: am 22. November 2026 in der Linux-Docker-Sandbox erfolgreich umgesetzt und geprüft: 20 Engine-, 9 Persistenz- und 15 CLI-Tests (44 insgesamt), Formatierung und Clippy ohne Warnungen. Auch echter SIGINT-Abbruch, transaktionaler SQLite-Roundtrip, ausbleibender Hash-Cache und die unveränderte Isolation sind verifiziert. Eine ausführbare Demo lädt dasselbe gespeicherte Ergebnis in Deutsch und Englisch. Native Windows-Validierung folgt weiterhin separat.

Die Entwicklungsversion ist zusätzlich durch einen Container- und Pfad-Check eingeschränkt. Details und verbleibende Grenzen, insbesondere bei gleichzeitig geänderten Dateien, stehen in [SCANNING.md](SCANNING.md). Lizenzoptionen sind zur erneuten Besprechung bereitgestellt, noch keine Lizenz angewendet.

## Slice 2 – Gemeinsame Anwendungs- und Treemap-Logik

- `dh-app`: Filter, Sortierung, Navigation und gemeinsame View-Modelle.
- Verzeichnisfilter lässt alle Fundorte einer passenden Gruppe sichtbar.
- `dh-treemap`: Squarified-Layout, normierte Koordinaten, Seitenverhältnis, alle drei Visualisierungsmodi, definierter Umgang mit Nullgewichten und sehr kleinen Rechtecken.
- Tests für Filtersemantik, korrekte Aggregation, Flächen, Überlappungsfreiheit, Grenzfälle und deterministische Navigation.

Status: am 22. November 2026 erfolgreich umgesetzt und in der Linux-Docker-Sandbox geprüft. `dh-app` erstellt einen validierten Verzeichnisindex und gemeinsame serialisierbare View-Modelle mit Filtern, Sortierung, Breadcrumbs, Dateiauswahl, Scanfehlern und Navigation. `dh-treemap` liefert ein deterministisches Squarified-Layout mit allen drei Modi, Nullgewichten und navigierbarem „Weitere“-Bereich. Navigation bewahrt aktive Suchfilter und Sortierung.

Die bestehenden CLI-Reports bleiben unverändert; `report --analysis` bindet die gemeinsame Logik zusätzlich nutzbar an. Eine Text-/JSON-Demo weist Filter mit außenliegenden Kopien und normierte Rechtecke nach. Alle 84 Tests (21 Analyse, 20 Engine, 9 SQLite, 12 Layout, 22 CLI), Formatierung, Clippy und Docker-Isolation sind erfolgreich. Keine zusätzlichen externen Rust-Abhängigkeiten; bestehende Versionspins wurden beibehalten. Details stehen in [ANALYSIS.md](ANALYSIS.md).

## Slice 3 – Terminal-TUI

Ratatui/Crossterm an die vorhandene Anwendungslogik anbinden: Scanstart, Fortschritt, Abbruch, Treemap, Gruppenliste, Suche/Filter, Details, verknüpfte Navigation. Tastaturbelegung gemäß Spezifikation. Terminalzustand auch bei Fehlern wiederherstellen; kleine Terminalgrößen berücksichtigen. Terminalrendering und Eingabefolgen automatisiert testen.

Status: am 22. November 2026 in der Linux-Docker-Sandbox umgesetzt und geprüft. Ratatui 0.30.2/Crossterm 0.29.0 verwenden dieselben Analyse- und Layoutdienste wie die CLI. Scan, SQLite und Indexaufbau laufen im Hintergrund; Treemap, Duplikatliste, Fundorte, Details, Fehler, Suche/Filter und erneute Scans sind per Tastatur bedienbar. Deutsch ist Standard, Englisch explizit wählbar. Schmale Terminals, farblose Anzeige und Wiederherstellung des Terminalzustands sind berücksichtigt.

Alle 105 Rust-Tests (21 Analyse, 20 Engine, 9 SQLite, 12 Layout, 24 CLI, 19 TUI), Formatierung, Clippy und fünf echte Pseudoterminal-Prüfungen erfolgreich. Docker-Inspect bestätigt weiterhin keine Host-Mounts, Volumes, Ports oder Runtime-Netzwerk. Der abschließende Neubau erfolgte nach einer Störung des Paketindexes offline aus dem zuvor gebauten Entwicklungsimage mit denselben gesperrten Abhängigkeiten und aktuellen Quellen. Interaktive Demo und Bedienung: [TUI.md](TUI.md).

## Slice 4 – Desktop-GUI

Tauri 2 / React / TypeScript / Vite. Tauri-Kommandos und Events adaptieren dieselben Rust-Services. Keine duplizierte Fachlogik in TypeScript.

- Scan, Treemap, Duplikatliste und Einstellungen mit Deutsch/Englisch.
- Fortschritt/Abbruch ohne blockierende Oberfläche; Breadcrumbs und wechselseitige Navigation.
- Playwright für React-Interaktionen und gezielte Screenshots, mit ausdrücklich gekennzeichnetem Testadapter für Tauri-Kommandos.
- Native Tauri-Integration zusätzlich unter Linux mit Xvfb, WebKitWebDriver und `tauri-driver` testen. Ein bestandener Browser-Test belegt keine funktionierende native IPC- oder Dateisystemanbindung.
- Keine Anwendungs-Serverarchitektur einführen. Falls Browser-Tests einen Testserver benötigen, nur isoliert innerhalb einer dafür vorgesehenen Testumgebung, ohne Host-Dateizugriff.

Status: am 22. November 2026 umgesetzt und über den regulären Desktop-Docker-Build erfolgreich abgenommen. Die native Tauri-/React-Anwendung bietet Scanstart, Fortschritt/Abbruch, SQLite-Laden, SVG-Treemap mit allen Modi, Drill-down und „Weitere“, Breadcrumbs, Gruppenfilter/-sortierung, sämtliche Fundorte, Dateireveal und Einstellungen für Sprache, Darstellung und Ressourcengrenzen. `dh-runtime` teilt Hintergrundjobs und Sandbox-Regeln mit der TUI; React dupliziert keine Fachlogik. Umsetzung auf `feature/desktop-gui`.

115 Rust-Tests, acht Playwright-Tests, fünf echte Terminal-Prozesstests und der separate native Tauri-/WebKit-Ablauf erfolgreich. Formatierung, TypeScript, Vite-Build und Clippy ohne Warnungen geprüft. Screenshots einschließlich schmaler Ansicht und Hell/Dunkel gesichtet. Inhalte und Dateinamen des GUI-Testbestands unverändert; Docker-Isolation per Inspect bestätigt. Kein Host-App-Start und keine Windows-Abnahme behauptet. Bedienung, genaue Werkzeugversionen und Prüfgrenzen: [DESKTOP.md](DESKTOP.md).

**Historischer offener Meilenstein nach Slice 4: Slice 5 – Plattformvalidierung und V1-Abnahme.** Dieser Schritt ist inzwischen innerhalb synthetischer Testgrenzen automatisiert abgeschlossen; der Abschlussnachweis folgt unten. Persönliche Host-Verzeichnisse bleiben außerhalb der Testfreigabe.

## Slice 5 – Plattformvalidierung und V1-Abnahme

Linux-Container ersetzen keine Windows-Tests. Nach bestandenen Sandbox-Tests folgen getrennte Windows-Builds und Tests mit synthetischen Daten in einer isolierten Windows-Testumgebung, beispielsweise einem temporären CI-Runner. Keine App-Tests auf persönlichen Dateien. Ein nativer lokaler Windows-Test mit Host-Dateizugriff ist nicht Bestandteil der aktuellen Freigabe.

Vor V1-Abnahme alle zehn Kriterien aus SPEC Abschnitt 15 nachweisen. Windows-/Linux-CI erst behaupten, wenn sie tatsächlich eingerichtet und erfolgreich ausgeführt wurde. Das private Remote und der PR-/Squash-Ablauf sind inzwischen eingerichtet; Details in [CI.md](CI.md).

Stand am 23. November 2026 auf `feature/platform-validation`: gemeinsame portable Abnahmefälle, exakter Plattformbericht und negativer Berichtvergleich umgesetzt. Linux-Docker-Abnahme mit 117 Rust-, acht Browser-, fünf Terminal-Prozess- und drei Berichtvergleichstests sowie nativer Linux-GUI erfolgreich. Frontend-Linting ergänzt und auf eine unterstützte TypeScript-/ESLint-Kombination festgelegt. Windows-spezifische Quellzweige einschließlich Testquellen erfolgreich mit GNU-Ziel cross-kompiliert und gelintet; Konsolenmodus-Rücksetzung und Windows-Zustandspfad-/Hardlink-Schutz vorbereitet.

Der Workflow für Linux-Docker, eine kurzlebige GitHub-hosted Windows-VM und abschließenden Berichtvergleich ist statisch geprüft. Windows-Tests sind eine explizite, standardmäßig deaktivierte Buildvariante mit run-spezifischem Fixture-/State-Bereich; persönliche Hosts und Self-hosted Runner werden abgewiesen. Der lokale Wrapper-Schutz wurde ohne App-Start nachgewiesen. Es existiert weiterhin kein Remote; Windows Sandbox ist nicht installiert und Hyper-V-Inventarisierung nicht berechtigt. **Native Windows-Ausführung und vollständige V1-Abnahme bleiben offen, bis das isolierte Testziel feststeht.** Konkrete Matrix und Nachweise: [ACCEPTANCE.md](ACCEPTANCE.md).

## Ergänzungsmeilenstein – Native Vorabversion

Ergänzungsmeilenstein am 23. November 2026 auf `feature/native-preview`: reguläre, ausdrücklich gewählte Buildvariante mit nativer Ordnerauswahl, freien Scanverzeichnissen und gemeinsamer dauerhafter SQLite-Datenbank für alle Oberflächen umgesetzt. Eigene Report-/Webview-Daten werden vom Scan ausgeschlossen. Linux-Binaries lassen sich aus einem gestoppten Container exportieren; ein Windows-MSVC-Buildskript prüft vorhandene Werkzeuge ohne automatische Installation. Lokaler Windows-Preflight meldet fehlendes Rustup; Windows-Ausführung bleibt offen. 120 Rust-, acht Browser-, fünf bestehende Terminal-Prozess- und drei Berichtvergleichstests sowie native Linux-GUI erfolgreich; zusätzlich reguläre CLI-/TUI-/GUI-Abläufe mit echten Dialogen und Neustart nachgewiesen. Details und WSL-Voraussetzungen: [Native Vorabversion](NATIVE_PREVIEW.md). Kein Remote, Push, PR, Merge oder Release angelegt.

**Abschluss am 3. Dezember 2026:** Nach ausdrücklicher GitHub-Freigabe bestanden im [Gesamtlauf 47155471963](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47155471963) Linux mit 141 Rust-Tests und nativer regulärer Anwendung, Windows mit 79 Rust-Tests, CLI/ConPTY/WebView2 sowie der unabhängige Plattformberichtvergleich und `Required checks`. Windows-Präfix-/Allokationsfehler und plattformspezifische Testpfade wurden korrigiert. Die zehn V1-Kriterien sind innerhalb synthetischer Grenzen belegt. Reale USB-/NAS-Fälle, reguläre Windows-Ordnerdialoge/Pfadaktionen, Installer und Lizenzentscheidung bleiben getrennte Punkte. Vollständige Matrix: [ACCEPTANCE.md](ACCEPTANCE.md).

## Featureabgleich und weitere Produktentwicklung

Am 3. Dezember 2026 wurden die bereitgestellten TreeSize-/DH-Ideen gegen Code, Tests und Dokumentation abgeglichen. Der ursprüngliche Abgleich war eine reine Dokumentationsänderung. Anschließend wurden E01–E06 auf Nutzerauftrag lokal umgesetzt und mit synthetischen Daten unter Linux geprüft. Die [vollständige Matrix](FEATURE_AUDIT.md) unterscheidet nutzbare Funktionen, Teilumsetzungen, fehlende Funktionen und bewusst zurückgestellte bzw. ausgeschlossene Ideen.

Wesentliche vorhandene Basis: mehrstufige BLAKE3-Erkennung, Hardlink-bereinigtes theoretisches Einsparpotenzial, mehrere Wurzeln, Abbruch, SQLite-Snapshots, gemeinsame Filter/Navigation, Treemap einschließlich Duplikatfarben, CLI/TUI/GUI und Offline-Analyse. Dabei gelten die Grenzen der [Plattformabnahme](ACCEPTANCE.md).

E01–E06 ergänzen Quellenübersicht, optionale Blockbelegung, Benutzer-Ausschlüsse und Hash-Mindestgröße, Speicherexplorer, Dateityp-/Altersstatistiken sowie allgemeine Dateisuche. Verbleibende größere Lücken sind Datums-/Attributintervalle und Profile, Historienauswahl/Scanvergleich, CSV/HTML-Reports und Hash-Cache/inkrementelle Scans. Fortschritt ist noch keine Live-Analyse; paralleles Hashing ist noch keine parallele Traversierung. Metadaten-/Namens-Kandidatensuche, einzigartige Dateien und Redundanzmatrix sind zusätzliche offene Analysefunktionen.

Der Nutzer hatte **E01–E06** bei zunächst vertagter Windows-Abnahme lokal freigegeben; diese Etappe ist umgesetzt. Die spätere GitHub-Freigabe ermöglichte den oben dokumentierten Plattformabschluss. Bedienung und Grenzen stehen in [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md). Der weitere Plan beginnt mit E07. Die weiteren Slices sind mit Voraussetzungen, Lieferumfang und Abnahmekriterien im [Erweiterungsplan](FEATURE_ROADMAP.md) beschrieben. Auswahl und Dry-Run bleiben lesend; tatsächliche Bereinigung bleibt entsprechend SPEC V3 und wird separat freigegeben. Niedrig priorisierte Remote-/Cloud- und Spezialfunktionen werden nicht zur V1-Pflicht.

## Erforderliche Funktionstests ab Slice 1

- Identische Inhalte mit verschiedenen Namen und Verzeichnissen.
- Gleiche Größe bei verschiedenen Inhalten; gleiches Anfangs-/Endstück bei verschiedenem Mittelstück.
- Leere/kleine/große Dateien, verschachtelte und leere Verzeichnisse.
- Symlinks und Schleifen, Hardlinks, unlesbare Dateien und Verzeichnisse unter Non-root.
- Ungültige, mehrere, doppelte und überlappende Scan-Wurzeln.
- Kontrollierte Änderungen/Austausch einer Datei während des Hashings über deterministische Test-Synchronisation.
- Begrenzte Parallelität, Fortschritt, Scanabbruch und korrekte Exit-Codes.
- SQLite-Roundtrip, Migrationen und transaktionales Verhalten bei Fehler/Abbruch.
- Negativer Schreibnachweis und Vorher-/Nachher-Vergleich von Inhalt und Struktur des Testbestands. Lesezugriffe können Dateisystem-Zugriffszeiten beeinflussen; keine eigene Metadatenänderung durch die Engine.
