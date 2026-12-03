# Featureabgleich zur TreeSize-Ideensammlung

Stand: 3. Dezember 2026. Aktualisiert nach der Implementierung von E01–E06 auf `feature/storage-explorer-e01-e06`. Der erste Abgleich bezog sich auf `08312aa`; die nachfolgenden Befunde berücksichtigen nun die neuen Funktionen, Tests und Migration 2.

## Grundlage und Lesart

Grundlage ist die bereitgestellte „TreeSize – Featureanalyse für Duplicate Hunter“. Die darin genannten Prioritäten sind Vorschläge. Dieser Abgleich prüft Duplicate Hunter; die Herstellerangaben zu TreeSize wurden nicht erneut recherchiert. Die ursprüngliche [Vision](../doc/VISION.md) und [Spezifikation 0.1](../doc/SPEC.md) bleiben maßgeblich. Storage Explorer, File Inspector, Storage History und Cleanup Planner sind mögliche Erweiterungen, keine stillschweigende Änderung der V1-Abnahme.

| Kürzel | Bedeutung |
|---|---|
| U | Im Code als nutzbare Funktion umgesetzt, innerhalb der unten genannten Plattformgrenzen. |
| T | Teilweise umgesetzt; konkrete Einschränkung steht in der Zeile. |
| O | Offen; benötigte Funktion fehlt. |
| Z | Optionale spätere Erweiterung, derzeit zurückgestellt. |
| X | Nicht im empfohlenen Umfang; ursprünglicher Vorschlag mit Priorität „Keine“. |

Prioritäten der Eingabe: H = hoch, M = mittel, N = niedrig, K = keine. Status und Priorität sind voneinander unabhängig. Slice-IDs E01–E22 und O01–O06 verweisen auf den [Erweiterungsplan](FEATURE_ROADMAP.md). „Slice 5“ bezeichnet die bereits bestehende Plattformabnahme.

**Prüfgrenze:** E01–E06 sind umgesetzt. Am 3. Dezember bestanden unter Linux 141 Rust-Tests, zwölf Browser-Tests, fünf Terminal-Prozessprüfungen, drei Berichtvergleichstests und native GUI; zusätzlich die reguläre native CLI/TUI/GUI einschließlich X11-Zwischenablage. Unter Windows bestanden 79 Rust-Tests, CLI, drei ConPTY-Fälle und echte WebView2-GUI einschließlich Explorer und unveränderter Quellen. Beide unabhängig erzeugten Plattformberichte und der CI-Gesamtcheck sind erfolgreich. Reale externe Datenträger/NAS, reguläre Windows-Ordnerauswahl/Pfadaktionen und komprimierte Windows-Dateien bleiben praktische Grenzen. Einzelheiten und Laufnachweis: [ACCEPTANCE.md](ACCEPTANCE.md).

## Nachweise im Repository

| Referenz | Implementierung und passende Tests |
|---|---|
| B1 Scanner | [scanner.rs](../crates/dh-core/src/scanner.rs), [platform.rs](../crates/dh-core/src/platform.rs), [Scanning-Tests](../crates/dh-core/tests/scanning.rs), [Windows-Testquellen](../crates/dh-core/tests/windows.rs). Mehrere Wurzeln, sequenzielles WalkDir, Rayon-Hashing, Ereignisse, Abbruch, Identität, interne Ausschlüsse. |
| B2 Hashing/Kennzahlen | [hashing.rs](../crates/dh-core/src/hashing.rs), [Modelle](../crates/dh-core/src/models.rs), [Scanning-Tests](../crates/dh-core/tests/scanning.rs). Größe → Teilhash → Vollhash, Metadatenprüfung, Hardlink-bereinigtes theoretisches Einsparpotenzial. |
| B3 Analyse | [Modelle](../crates/dh-app/src/models.rs), [Index](../crates/dh-app/src/index.rs), [Session](../crates/dh-app/src/session.rs), [Analyse-Tests](../crates/dh-app/tests/analysis.rs). Snapshot-Hierarchie, Gruppenfilter, Navigation und logische Summen. |
| B4 Treemap | [Layout](../crates/dh-treemap/src/lib.rs), [Layout-Tests](../crates/dh-treemap/tests/layout.rs). Gemeinsames Squarified-Layout mit drei Gewichtungsmodi und Duplikatfarben. |
| B5 Persistenz | [SQLite-Dienst](../crates/dh-data/src/lib.rs), [Schema 1](../crates/dh-data/migrations/0001_initial.sql), [Persistenztests](../crates/dh-data/tests/persistence.rs), [V1-Test](../crates/dh-data/tests/v1_acceptance.rs). Speichern und Laden nach ID bzw. zuletzt gespeichertem Scan; [Migration 2](../crates/dh-data/migrations/0002_storage_settings.sql) ergänzt Blockinformationen, Scanoptionen und Präferenzen. |
| B6 CLI/Export | [CLI](../apps/terminal/src/main.rs), [Analyseargumente](../apps/terminal/src/analysis.rs), [Ausgabe](../apps/terminal/src/ui.rs), [CLI-Tests](../apps/terminal/tests/cli.rs). `scan`, `report`, `tui`, Text/JSON, Exit-Codes. |
| B7 Oberflächen | [Desktop](../apps/desktop/src/App.tsx), [Tauri-Kommandos](../apps/desktop/src-tauri/src/lib.rs), [Desktop-Service](../apps/desktop/src-tauri/src/service.rs), [TUI](../apps/terminal/src/tui/model.rs), [TUI-Rendering](../apps/terminal/src/tui/render.rs). |
| B8 Laufzeit | [Jobs](../crates/dh-runtime/src/job.rs), [native Pfade](../crates/dh-runtime/src/native.rs), [native Tests](../ci/native-preview.py). Hintergrundausführung, dauerhafte gemeinsame Reports und Ausschluss eigener Zustandsdaten. |
| B9 Integration | [Browser-Tests](../apps/desktop/tests/desktop.spec.ts), [Desktop-Rust-Tests](../apps/desktop/src-tauri/tests/desktop.rs), [TUI-Tests](../apps/terminal/tests/tui.rs), [Plattformabnahme](ACCEPTANCE.md). Vorhandene Tests sind kein Nachweis eines erneuten erfolgreichen Laufs. |
| B10 E01–E06 | [Quellen](../crates/dh-core/src/sources.rs), [Explorer/Dateisuche/Statistiken](../crates/dh-app/src/explorer.rs), [native Pfadaktionen/Präferenzen](../crates/dh-runtime/src/paths.rs), [GUI](../apps/desktop/src/Storage.tsx), [CLI](../apps/terminal/src/storage.rs), [TUI](../apps/terminal/src/tui/storage.rs), [Bedienung und Grenzen](STORAGE_EXPLORER.md). |

## 1. Festplattenanalyse und Scanning

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| S01 | Verfügbare Laufwerke automatisch erkennen | H | U | Native Quellenübersicht mit Typ, optionaler Identität/Kapazität und expliziter Mehrfachauswahl; Sandbox nur Fixture-Wurzeln (B10). |
| S02 | Komplette Festplatten analysieren | H | T | Eingehängte Dateisystemwurzel ist als Verzeichnis scanbar (B1), Quellenauswahl vorhanden (E01); keine Raw-Disk-Analyse und keine Praxisabnahme kompletter persönlicher Laufwerke. |
| S03 | Einzelne Verzeichnisse analysieren | H | U | B1/B6/B7; freie Pfade in der expliziten nativen Buildvariante. |
| S04 | Mehrere Verzeichnisse/Laufwerke analysieren | H | U | Mehrere disjunkte Wurzeln, Überlappungen bereinigt, gemeinsame Gruppen (B1/B2). Reale Laufwerke siehe S05/S06. |
| S05 | Externe Festplatten/USB | H | T | Generischer Pfadscan möglich; Geräteidentität, Entfernen während Scan und reale Datenträger nicht abgenommen. E01. |
| S06 | Netzlaufwerke/NAS | H | T | Eingebundene Pfade über generischen Scanner; kein eigener Netzwerkclient. Share-/Identitäts-/Verbindungsabbruchtests fehlen. E01. |
| S07 | Paralleles Multithreading beim Scanning | H | T | Hashing läuft begrenzt über Rayon; Verzeichniserfassung mit WalkDir sequenziell (B1). E10. |
| S08 | Ergebnisse bereits während des Scans | H | T | Phasen, Pfade, Dateizähler und gelesene Bytes; neue Analyse erst nach Abschluss/Speicherung (B1/B7/B8). E09. |
| S09 | Scan abbrechen | H | U | Token, CLI-Signale, GUI/TUI-Abbruch und gespeicherter Abbruchstatus; blockierende OS-Leseaufrufe begrenzen Reaktionszeit (B1/B8). |
| S10 | Verzeichnisse ausschließen | H | U | Wiederholbares `--exclude`, GUI-/TUI-Formular und wirksame Snapshot-Optionen; interne State-Ausschlüsse bleiben aktiv (B1/B10). |
| S11 | Dateigröße und belegten Speicher unterscheiden | H | U | Optionale Blockbelegung, logische Summen und hardlinkbereinigte Bereichswerte getrennt; Unbekannt-/Teilstatus (B10). Keine garantierte physische Freigabe. |
| S12 | Lange Dateipfade | H | U | Native Pfade verlustfrei; Windows-Langpfadtest mit mehr als 260 Zeichen tatsächlich unter MSVC ausgeführt, Scan und Pfad-/Inhaltsroundtrip bestanden (B1). |
| S13 | Hardlinks erkennen | H | U | Volume-/Dateiidentität; Aliase sichtbar, bei theoretischem Einsparpotenzial keine unabhängigen Kopien (B1/B2). |
| S14 | Komprimierte Dateien berücksichtigen | M | T | Logische Größe und gemeldete Blockbelegung vorhanden; normale Windows-Allokation mit Regression nativ geprüft, Kompressions-/Sparse-Abfrage implementiert. Native komprimierte Windows-Spezialfälle bleiben ungeprüft. Keine Archiv-Inhaltssuche (B10). |
| S15 | Auf Dateisystemänderungen automatisch reagieren | M | O | Manuelles Rescan vorhanden; keine Watcher/inkrementelle Aktualisierung. E17. |
| S16 | NTFS-MFT-Scan | M | Z | Kein MFT-Backend. O01. |
| S17 | Alternative NTFS-Datenströme (ADS) | N | Z | Nur regulärer Dateidatenstrom erfasst. O01. |
| S18 | Linux über SSH scannen | N | Z | Keine Remote-Adapter. O02. |
| S19 | VHDX scannen | N | Z | Kein Image-Parser oder eigener Mount-Ablauf; bereits eingehängte Verzeichnisse sind normale Quellen. O02. |
| S20 | S3/Azure Blob/Google Drive | N | Z | Keine Konnektoren; separates Produkt-/Datenschutzkonzept nötig. O02. |
| S21 | Smartphones/MTP | K | X | Nicht eingeplant. |
| S22 | Outlook/SharePoint | K | X | Nicht eingeplant. |

## 2. Visualisierung

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| V01 | Hierarchischer Verzeichnisbaum | H | U | Aufklappbarer GUI-/TUI-Verzeichnisbaum plus vorhandene Kindlisten, Breadcrumbs und Dateireveal (B3/B10). |
| V02 | Interaktive 2D-Treemap | H | U | Gemeinsames Layout, SVG-GUI und Terminalzellen (B4/B7). |
| V03 | Drill-down bis zur Datei | H | U | Verzeichnisse, „Weitere“, Dateiauswahl und verknüpfte Gruppenposition (B3/B7). |
| V04 | Relative Speicherbalken | H | U | Relative Größenbalken in Speicherlisten und Statistiken, gemeinsame Rust-Kennzahlen (B10). |
| V05 | Prozentuale Belegung je Verzeichnis | H | U | Größenanteil am Bereich, im Baum am Elternverzeichnis; getrennt vom Treemap-Duplikatanteil (B10). |
| V06 | Sortierung nach Größe | H | U | Explorer-Kinder/Treffer nach Name, Größe, Belegung und Zählern sortierbar; bestehende Gruppensortierung erhalten (B10). |
| V07 | Datei- und Unterverzeichnisanzahl | H | U | Rekursive Datei-/Unterverzeichniszähler, mit definiertem Umgang mit virtueller Wurzel (B10). |
| V08 | Größte Dateien als Rangliste | H | U | Globale Top-N-Dateiliste einschließlich einzigartiger Dateien, mit Reveal und Ergebnislimit (B10). |
| V09 | Kreisdiagramme | M | U | GUI-Kreisdiagramm mit zugeordneten Statistikfarben/Tabellen; CLI/TUI als Tabellen/Balken (B10). |
| V10 | Balkendiagramme | M | U | GUI-Speicherbalken, terminalgerechte Balken und gemeinsame Aggregationen (B10). |
| V11 | Speicherbelegung nach Dateityp | H | U | Statistik nach letzter Endung und festen Dateikategorien, mit Drill-down zur Dateisuche (B10). |
| V12 | Speicherbelegung nach Dateialter | H | U | Änderungsalter mit festen Tagesgrenzen, gespeicherter Referenzzeit und Unbekannt-/Zukunftsgruppen (B10). |
| V13 | Speicherbelegung nach Besitzer | N | Z | Besitzer nicht erfasst. O03. |
| V14 | Konfigurierbare Tabellenspalten | M | U | Gemeinsames Spaltenmodell und eigene geschützte SQLite-Präferenzen für GUI/TUI/CLI (B10). |
| V15 | 3D-Treemap | K | X | Nicht eingeplant; bestehendes 2D-Layout bleibt Grundlage. |

## 3. Duplikatsuche

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| D01 | Duplikate anhand von Namen | M | O | Namen sind Suchfilter; keine eigenständige Namens-Kandidatensuche. E19. |
| D02 | Größe und Metadaten vergleichen | H | T | Größen-Vorfilter und Metadatenprüfung zur Änderungserkennung; kein separat wählbarer Metadaten-Suchmodus (B1/B2). E19. |
| D03 | Inhaltsbasierte Hashsuche | H | U | BLAKE3 mit vollständigem Hash als Gruppennachweis (B2). |
| D04 | Über mehrere Verzeichnisse suchen | H | U | Gemeinsame Pipeline und Gruppen über Wurzeln hinweg (B1/B2). |
| D05 | Laufwerksübergreifend suchen | H | U | Keine Beschränkung auf ein Volume; Identität enthält Volume (B1/B2). Reale Datenträgerabnahme siehe S05/S06. |
| D06 | Identische Dateien gruppieren | H | U | Stabile hashbasierte Gruppen, unabhängig vom Dateinamen (B2/B3). |
| D07 | Theoretisches Einsparpotenzial | H | U | Getrennt von Duplikatvolumen und tatsächlicher Blockbelegung, mit Unbekannt-/Teilstatus (B2). |
| D08 | Mindestgröße untersuchter Dateien | H | U | `--min-duplicate-size` begrenzt Hashing vor der Prüfung; Speicheranalyse behält kleinere Dateien. Gruppenfilter bleibt separat (B10). |
| D09 | Vorhandene Hardlinks ausschließen | H | U | Optionale Alias-Unterdrückung prüft je bekannter Identität einen Fundort; alle Pfade bleiben im Speicherbestand. Standard wie bisher (B10). |
| D10 | Identische Verzeichnisse | M | O | Keine Verzeichnis-Signaturen oder Vergleichsgruppen. E19. |
| D11 | Einzigartige Dateien suchen | M | O | Einzelne Dateien sind navigierbar; kein eigener vollständiger Eindeutigkeitsreport mit Unbekannt-Status. E19. |
| D12 | Älteste Kopien markieren | M | O | Keine Bereinigungsauswahl. E20. |
| D13 | Neueste Kopien markieren | M | O | Keine Bereinigungsauswahl. E20. |
| D14 | Bevorzugte Verzeichnisse bei Auswahl | H | O | Verzeichnisfilter ist keine Erhaltungs-/Auswahlregel. E20. |
| D15 | Vergleichsansicht von Dateien | M | T | Gruppendetails und Fundorte vorhanden; kein direkter Metadaten-/Inhaltsvergleich nebeneinander (B7). E20; Inhaltsvorschau optional. |
| D16 | Persistente Auswahlregeln/Favoriten | M | O | Nur GUI-Sprache/Theme/Ressourcengrenzen gespeichert; keine fachlichen Regeln. E20. |
| D17 | Deduplizierung durch Hardlinks | M | O | Hardlinks werden erkannt, nicht erstellt. Erst V3, E22. |

Der vorgeschlagene Algorithmus ist **bis auf die optionale Byte-für-Byte-Verifikation umgesetzt**: Größenkandidaten → Teilhash (erste/letzte 64 KiB, kleine Dateien ohne Überlappung) → Vollhash → Gruppen/Kennzahlen. Metadaten/Identität werden zusätzlich geprüft. Bytevergleich wird in E19 ergänzt; vorhandenes `verification` kennzeichnet hashbasierte Ergebnisse.

## 4. Dateisuche und Filter

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| F01 | Dateinamen suchen | H | U | Eigenständige Dateisuche über alle erfassten Dateien, unabhängig von Gruppen; bestehender Gruppenfilter bleibt erhalten (B10). |
| F02 | Dateiendungen suchen | H | U | Endungsfilter in allgemeiner Dateisuche sowie bestehendem Gruppenfilter; ohne Groß-/Kleinschreibung (B10). |
| F03 | Wildcards | H | U | Vollständiger Dateiname mit `*`, `?` und Backslash-Escaping; gemeinsame Semantik (B10). |
| F04 | Reguläre Ausdrücke | M | O | Kein Regex-Suchmodus. E08. |
| F05 | Minimale/maximale Dateigröße | H | U | Inklusive minimale/maximale logische Größe in der allgemeinen Dateisuche; Hash-Mindestgröße separat (B10). |
| F06 | Erstellungsdatum | H | O | Nicht im Dateimodell/Schema. E07. |
| F07 | Änderungsdatum | H | T | `modified_at` gespeichert; kein Datumsfilter. E07. |
| F08 | Letzter Zugriff | M | O | Nicht im Dateimodell/Schema. E07. |
| F09 | Leere Dateien | H | U | Expliziter Leerdateifilter über alle erfassten Dateien; separate Leerordnersuche (B10). |
| F10 | Temporäre Dateien | M | O | Keine definierte Erkennungsregel/Attribute oder Profile. E07/E08. |
| F11 | Dateiattribute | M | O | Einzelne Plattformattribute intern zur Linkprüfung; keine suchbaren Attribute. E07. |
| F12 | AND-/OR-Filter | M | T | Feste Filter werden per AND auf dieselbe Kopie angewandt; kein OR oder Ausdrucksmodell (B3). E08. |
| F13 | Vordefinierte Suchprofile | M | O | Keine fachlichen Suchprofile. E08. |
| F14 | Eigene Suchprofile speichern | M | O | Keine serialisierten fachlichen Profile. E08. |
| F15 | Innerhalb von Archiven suchen | N | Z | Archive werden als ganze Dateien gehasht, nicht geöffnet. O04. |
| F16 | Volltext in Dateien suchen | N | Z | Kein Volltextindex/Parser. O04. |
| F17 | Nach Zugriffsberechtigungen suchen | K | X | Nicht eingeplant. |

Die vorgeschlagenen Profile sind alle offen: **Space Hogs** (E06/E08), **Forgotten Files** (E07/E08), **Duplicate Archives** (E08/E19; ganze Archive), **Empty Directories** (E06/E08), **Old Backups** (E07/E08), **Media Files** (E05/E08), **Duplicate Downloads** (E08/E19), **Development Clutter** (E08). Leere Verzeichnisse bleiben im Index erhalten und sind nun explizit suchbar; benannte wiederverwendbare Profile fehlen weiterhin. Profile sollen ausschließlich Treffer liefern; keine implizite Bereinigung.

## 5. Scan-Historie und Entwicklung

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| H01 | Scans speichern | H | U | Transaktionales SQLite einschließlich Hashes, Fehlern und Teilstatus (B5). |
| H02 | Ältere Scans laden | H | T | Core/CLI/TUI nach ID; GUI lädt nur zuletzt gespeicherten Scan. Keine Historienauswahl/-benennung (B5/B6/B7). E11. |
| H03 | Zwei Scans vergleichen | H | O | Kein fachlicher Snapshot-Diff. Der CI-Plattformberichtvergleich ist etwas anderes. E12. |
| H04 | Gewachsene Verzeichnisse | H | O | Keine Größen-Deltas. E12. |
| H05 | Geschrumpfte Verzeichnisse | H | O | Keine Größen-Deltas. E12. |
| H06 | Speicherentwicklung visualisieren | M | O | Keine Zeitreihe/Verlaufsansicht. E13. |
| H07 | Windows-Dateisystem-Snapshots vergleichen | N | Z | Keine VSS-/Snapshot-Anbindung. O01. |
| H08 | Regelmäßige automatische Scans | M | O | CLI aufrufbar, aber kein dokumentierter/geprüfter Scheduling-Vertrag. E18. |
| H09 | Grenzwertbenachrichtigungen | N | Z | Keine Auswertung/Benachrichtigung; lokal zuerst. E18. |

Zusätzliche Dateivergleiche aus der Eingabe: **hinzugefügte/entfernte/veränderte Dateien** fehlen (E12); **neue/beseitigte Duplikate und historisches Einsparpotenzial** fehlen (E13); **vermutete Verschiebungen/Umbenennungen** fehlen (E13, ausdrücklich nur bei ausreichenden Identitäts-/Hashdaten). Speicherung allein ist noch kein Verlauf. Fehlende/unlesbare Bereiche dürfen nicht als sicher gelöscht interpretiert werden.

## 6. Dateiverwaltung und Bereinigung

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| C01 | Datei im Dateimanager öffnen | H | U | Native Dateimanageraktion nach gespeicherter Datei-ID; Windows Explorer, Linux ShowItems mit Elternordner-Fallback. Datei wird nicht ausgeführt (B10). |
| C02 | Speicherort im Dateimanager öffnen | H | U | Native Elternordneraktion, unter Linux Adapteraufruf mit genau einem Pfadargument geprüft (B10). |
| C03 | Dateipfad kopieren | H | U | Native Zwischenablageaktion; X11-Kopieren im Container praktisch geprüft, nicht darstellbare Textpfade werden abgewiesen (B10). |
| C04 | Dateien löschen | M | O | Absichtlich außerhalb V1. V3, E22; permanentes Löschen gesondert optional. |
| C05 | Papierkorb | M | O | Kein schreibender Dienst. V3, E22. |
| C06 | Verschieben | M | O | Kein schreibender Dienst. V3, E22. |
| C07 | Kopieren | N | Z | Zusätzliche Dateioperation. O06. |
| C08 | Archivieren | N | Z | Zusätzliche Dateioperation. O06. |
| C09 | Massenumbenennung | N | Z | Zusätzliche Dateioperation. O06. |
| C10 | Durch Hardlinks ersetzen | M | O | Gleiche offene Funktion wie D17. V3, E22. |
| C11 | Regelbasierte Massenoperationen | M | O | Auswahl E20, Simulation E21, Ausführung erst E22. |
| C12 | Operationsprotokoll | H | O | Scanfehler sind kein Bereinigungsjournal. Planprotokoll E21, Ausführungsjournal E22. |
| C13 | NTFS-Kompression ausführen | K | X | Nicht eingeplant; Kompression nur messend in E02 berücksichtigen. |
| C14 | Berechtigungen verändern | K | X | Nicht eingeplant. |

**Sicherheitsanforderungen der Eingabe:** V1 bleibt read-only. Dry-Run, explizite Bestätigung, geschützte Verzeichnisse, Erhalt mindestens einer Kopie, erneute Identitäts-/Inhaltsprüfung und Journal sind für spätere Bereinigung noch zu implementieren (E20–E22). Ein Hardlink verändert die Semantik späterer Schreibzugriffe; ein berechneter Gewinn ist keine automatische Empfehlung zur Verlinkung.

## 7. Reporting und Automation

| ID | Vorschlag | Prio | Status | Befund / fehlende Arbeit |
|---|---|---|---|---|
| R01 | CSV | H | O | Kein CSV-Writer. E14. |
| R02 | Text | H | U | Textausgabe bei Scan/Report/Analyse auf stdout, umleitbar (B6). |
| R03 | JSON | H | U | Vollständiger `ScanResult` oder `AnalysisView`, technische Schlüssel sprachunabhängig (B6). |
| R04 | Komplette Dateilisten exportieren | H | T | Ungefiltertes JSON enthält alle erfassten Dateien; kein eigenständiger Listen-/CSV-Export. E14. |
| R05 | Duplikatgruppen exportieren | H | U | Gruppen im Scan-/Report-JSON und Text, gefiltert im Analyse-JSON (B6). Separates CSV folgt E14. |
| R06 | Gespeicherte Scans exportieren | H | U | `report --id … --format json`, ohne erneuten Quellzugriff (B5/B6). |
| R07 | Gefilterte Ergebnisse exportieren | M | T | Gruppen- und allgemeine Treffer im jeweiligen Text-/JSON-View; kein reiner Trefferlistenexport/Exportdialog. Bereichsstatistiken bleiben ungefiltert. E14. |
| R08 | HTML | M | O | Kein HTML-Bericht. E15. |
| R09 | SQLite-Export | M | T | Interne SQLite-Persistenz vorhanden; kein portabler, auswählbarer Export mit Import-/Versionsvertrag. E15. |
| R10 | Excel | N | Z | Kein XLSX-Writer. O05. |
| R11 | PDF | N | Z | Kein PDF-Report. O05. |
| R12 | Diagramme als Bilder | N | Z | GUI-SVG ist noch kein Export. O05. |
| R13 | Automatisierter CLI-Aufruf | H | U | Nichtinteraktives Scan/Report, JSON auf stdout, Fortschritt stderr, Statuscodes (B6). |
| R14 | Zeitgesteuerte Scans | M | O | Gleiche Lücke wie H08. E18. |
| R15 | E-Mail-Versand | K | X | Nicht eingeplant. |

Die Beispielkommandos `dh usage`, `dh largest`, `dh duplicates`, `dh snapshot …` und `dh report … --format html` aus der Eingabe **existieren nicht**. Das Projekt heißt auf der CLI `dphunt` und hat bisher `scan`, `report`, `tui`. `--min-size` ist eine Bytezahl für `report --analysis` und `inspect`, kein Scanargument und akzeptiert keine Angabe `100MB`. Für das Hashing gibt es jetzt `scan --min-duplicate-size`. Erweiterungen sollen in die bestehende CLI passen; neue Syntax ist erst mit dem jeweiligen Slice festzulegen.

## 8. Zusätzliche DH-Ideen

| ID | Vorschlag | Status | Befund / fehlende Arbeit |
|---|---|---|---|
| X01 | Windows und Linux nativ | U | Linux-Docker/native Variante, Windows-MSVC/WebView2/ConPTY und unabhängiger CI-Berichtvergleich bestanden. Synthetische Grenzen und reguläre Windows-Vorabversion siehe Abnahmematrix. |
| X02 | GUI, TUI und CLI | U | Drei vorhandene Oberflächen, gemeinsame fachliche Ergebnisse; plattformabhängige Grenzen bleiben. B6/B7. |
| X03 | Gemeinsamer Rust-Core | U | Core, Persistenz, Analyse/Layout und Runtime getrennt; keine Filterkopie im Frontend. B1–B8. |
| X04 | Duplikat-Heatmap | U | Treemapfarbe zeigt bereits Duplikatanteil, mit drei Flächenmodi. B3/B4/B7. |
| X05 | Redundanzmatrix | O | Kein paarweiser Wurzel-/Volume-Vergleich; nicht additive Überschneidungen definieren. E19. |
| X06 | Persistenter Hash-Cache | O | Hashes gespeichert, bei neuen Scans nicht wiederverwendet. E16. |
| X07 | Inkrementelle Scans | O | Jeder Rescan beginnt vollständig neu. E17. |
| X08 | Offline-Analyse gespeicherter Scans | U | Index/Layout/Filter ausschließlich aus Snapshot; Quelle darf entfernt sein. B3/B5/B9. Native Pfadkodierung begrenzt plattformfremde Snapshots. |
| X09 | Bereinigungssimulation | O | Kein Operationsplan oder simuliertes Ergebnis. E21. |
| X10 | Performance-Telemetrie lokal | T | Byte-/Hash-/Worker-Zähler und Scanzeitstempel; keine Scan-/Hashrate, Durchsatz- oder RAM-Messung/Benchmarks. E10. Keine externe Telemetrie. |
| X11 | Laufwerksübergreifender Offline-Katalog | T | Mehrere Wurzeln und gespeicherte Scans; keine dauerhafte Volume-Identität, verfügbarkeitsbewusste Katalogsuche oder scanübergreifende Zusammenführung. E11/E19. |

## Ergebnis und Reihenfolge

Die sieben Featuretabellen der Eingabe enthalten 109 Punkte; zusammen mit elf zusätzlichen DH-Ideen umfasst die Matrix **120 Einträge: 45 umgesetzt, 18 teilweise umgesetzt, 34 offen, 16 zurückgestellt und sieben nicht eingeplant**. Die zusätzlichen Algorithmus-, Profil-, Dateiverlaufs- und Sicherheitsvorschläge sind bei den jeweiligen Abschnitten zugeordnet. Mehrfach genannte Fähigkeiten bleiben zur Nachvollziehbarkeit in mehreren Zeilen enthalten; die Zahlen sind deshalb kein Fertigstellungsprozentsatz.

Die Erkennungs-/Visualisierungsbasis ist vorhanden. E01–E06 ergänzen Quellenübersicht, Blockbelegung, Scanoptionen, Speicherexplorer, Statistiken und allgemeine Dateisuche. Die nächsten größeren Lücken sind **Datums-/Attributfilter und Suchprofile, nutzbare Historie/Scanvergleich, zusätzliche Exporte und Wiederholungsscans mit Cache**. Schreibende Bereinigung ist entsprechend der bestehenden Spezifikation erst V3.

Die zwölf vorgeschlagenen Slices der Eingabe werden nicht als neue Slices 1–12 übernommen: Scanner, Treemap, Duplikaterkennung, Persistenz und Text-/JSON-Reports existieren bereits. Der [Erweiterungsplan](FEATURE_ROADMAP.md) beginnt deshalb mit der offenen bisherigen V1-Abnahme und beschreibt anschließend nur verbleibende Arbeit. Die freigegebene erste Erweiterungsetappe E01–E06 ist im Code umgesetzt; Bedienung und Grenzen stehen in [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md). Spätere Etappen und optionale Ideen bleiben getrennt ausgewiesen.
