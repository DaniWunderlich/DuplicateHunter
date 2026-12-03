# Gemeinsame Analyse und Treemap – Slice 2

Codeabgleich: 3. Dezember 2026. Funktioniert mit gespeicherten Scan-Snapshots vollständig ohne erneuten Dateisystemzugriff. GUI und TUI verwenden dieselben View-Modelle und das gemeinsame Layout. E01–E06 sind umgesetzt; native Windows-/Linux-Läufe und unabhängiger Berichtvergleich sind bestanden. Laufnachweise und Praxisgrenzen siehe [V1-Abnahme](ACCEPTANCE.md).

## Ausprobieren

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/analysis-demo.sh
docker compose run --rm --no-deps dev bash /opt/sandbox/analysis-demo.sh --json
```

Jeder Aufruf erzeugt einen eigenen künstlichen Bestand im Container, scannt ihn und analysiert dessen gespeicherten SQLite-Report. Die Textdemo filtert auf `downloads`, `.txt` und mindestens 2 B. Sie zeigt die passende 22-B-Datei dort zusammen mit ihrer anders benannten `.bin`-Kopie unter `backup`; eine Kopie ist als Filtertreffer markiert. Die JSON-Demo gibt den ungefilterten Verzeichnisbereich mit Flächenschwelle 0.1 aus: 6 Dateifundorte / 62 B, 2 Gruppen, 3 Rechtecke einschließlich „Weitere“, 1 Nullgewicht-Eintrag; die normierten Flächen summieren sich innerhalb der Rundungstoleranz zu 1.

Weitere Aufrufe im selben interaktiven Sandbox-Container:

```bash
dphunt report --analysis --directory /workspace/fixtures/analysis/downloads
dphunt report --analysis --search SOURCE --extension .TXT --min-size 2
dphunt report --analysis --sort copies --ascending --format json
dphunt report --analysis --mode duplicates --width 80 --height 24 --format json
dphunt report --analysis --reveal-file 1 --format json
```

Diese Beispielpfade existieren nur nach Ausführung der Demo im selben Container. File-IDs gehören zum jeweiligen Scan; die tatsächlich gewünschte ID aus `scan`/`report --format json` übernehmen. Ergebnisse verschwinden nach Entfernen des Containers. `report` ohne `--analysis` behält sein bisheriges JSON-Schema und Verhalten.

## Zuständigkeiten

- `dh-app`: aus `ScanResult` einen validierten Verzeichnisindex aufbauen; Filter, Sortierung, Navigation und serialisierbare View-Modelle erstellen. Keine SQLite-, Dateisystem- oder UI-Abhängigkeit.
- `dh-treemap`: gewichtete Knoten für ein vorgegebenes Seitenverhältnis anordnen; normierte Koordinaten und „Weitere“-Ziele liefern. Keine Scan-, Pfad-, Datenbank- oder UI-Logik.
- CLI: SQLite-Snapshot laden, Optionen an die gemeinsame Logik übergeben, Text oder JSON ausgeben. GUI und TUI verwenden dieselben Rust-Typen über ihre Adapter.

Der Lockfile enthält nur zusätzliche lokale Workspace-Einträge. Bestehende externe Versionen wurden unverändert übernommen, ohne neue Registry-Abhängigkeiten einzuführen.

## Filter und Sortierung

Ein Gruppenfilter ist erfüllt, wenn **mindestens eine einzelne Datei gleichzeitig** im gewählten Verzeichnisbereich liegt und alle Dateifilter erfüllt. Treffer unterschiedlicher Kopien werden nicht über mehrere Filter hinweg kombiniert.

| Filter | Semantik |
|---|---|
| `--directory PATH` | Absoluter gespeicherter Verzeichnispfad, komponentenweise eingegrenzt; keine Existenzprüfung und kein neuer Scan. |
| `--search TEXT` | Teilstring im nativen lesbaren Pfad, einschließlich Dateiname; beide Seiten werden in Kleinschreibung verglichen. |
| `--min-size BYTES` | Inklusive Untergrenze je Datei. |
| `--extension EXT` | Letzte Dateiendung; führende Punkte und äußere Leerzeichen werden entfernt, Kleinschreibung vereinheitlicht. Ein leerer Wert im Rust-API matcht Namen ohne Endung. |
| `--sort size\|copies\|savings` | Dateigröße, Anzahl Fundorte oder theoretisches Gruppeneinsparpotenzial; Standard `savings`. |
| `--ascending` | Aufsteigende statt standardmäßig absteigender Sortierung. Unbekannte Einsparwerte bleiben in beiden Richtungen am Ende. |

Gleichstände werden anhand der stabilen Gruppen-ID aufgelöst. Eine passende Gruppe liefert immer **alle** Fundorte, auch Kopien außerhalb des Verzeichnisses oder ohne passende Endung/Suchzeichenfolge. `FileLocation.in_scope` und `matches_filter` unterscheiden Verzeichniszugehörigkeit und vollständigen Treffer. Der repräsentative Name stammt von einem tatsächlich passenden Fundort.

Filter beeinflussen die Duplikatliste. Die Treemap zeigt weiterhin den vollständigen ausgewählten Verzeichnisbereich; ihre Flächenwerte werden nicht heimlich durch einen Text- oder Endungsfilter verändert.

Diese Gruppenfilter bleiben unabhängig von der neuen allgemeinen `FileQuery`: [E06](STORAGE_EXPLORER.md) durchsucht alle erfassten Dateien und ergänzt Wildcards, Maximalgröße sowie Leerdatei-/Leerordnersuche. Regex, Datums-/Attributintervalle, OR-Ausdrücke und Suchprofile bleiben E07/E08. `DuplicateQuery.min_size` begrenzt weiterhin fertige Gruppen; die neue Scanoption `min_duplicate_size` wirkt dagegen vor dem Hashing.

Die bisherige Treemap behält logische Gewichte und Duplikatanteile als Farbe. Der neue [Speicherexplorer](STORAGE_EXPLORER.md) ergänzt Baum, sortierbare Kindliste, globale Dateirangliste, Unterverzeichniszähler, optionale Blockbelegung und Dateityp-/Altersstatistiken. Größenanteile beziehen sich dort auf den Bereich beziehungsweise im Baum auf das Elternverzeichnis. `RevealFile` bleibt interne Navigation; separate native Pfadaktionen öffnen den Dateimanager oder kopieren den verlustfrei aufgelösten Dateipfad.

## Hierarchie, Kennzahlen und IDs

`ScanIndex` baut iterativ einen virtuellen Wurzelknoten `root`, die wirksamen Scanwurzeln, Verzeichnisse und Dateiknoten auf. Leere Verzeichnisse bleiben erhalten. Fehlende Eltern in der gespeicherten Verzeichnisliste werden allein anhand der Snapshot-Pfade ergänzt. Doppelte IDs/Pfade, überlappende wirksame Wurzeln, ungültige Gruppenreferenzen, widersprüchliche Größen und aggregierte Überläufe werden abgewiesen.

Dateiknoten heißen `file:<Scan-Datei-ID>`. Verzeichnisknoten verwenden BLAKE3 über Pfadkodierung und verlustfreie native Pfadbytes; ihre IDs hängen nicht von Dateinamen-Ersetzungszeichen oder UI-Sprache ab. Kindknoten werden stabil nach Verzeichnis/Datei und nativem Pfad sortiert. Pfade müssen zur laufenden Plattform passen; inkompatible native Kodierungen werden abgewiesen statt als andere Pfade interpretiert. Fehlerhafte lesbare Display-Felder ersetzen keine native Pfadidentität.

`TreeNode` enthält `total_size`, `file_count`, `duplicate_file_count` und `duplicate_bytes`. Eltern aggregieren die Werte ihrer Dateifundorte mit geprüfter u64-Arithmetik. Hardlinks bleiben mehrere sichtbare Fundorte mit logischen Größen; Einsparwerte werden aus den Engine-Gruppen übernommen und nicht aus diesen logischen Summen neu hergeleitet.

Die View trennt drei Ebenen:

- `directory`: unveränderter Verzeichnisknoten mit seinen vollständigen Snapshot-Kennzahlen.
- `scope`: Kennzahlen der gerade betrachteten direkten Kindbereiche; innerhalb „Weitere“ nur dessen Teilmenge. Das ist die lokale Kennzahl für die aktuelle Ansicht.
- `duplicate_summary`: vollständige passende Gruppen einschließlich außenliegender Kopien. Ihre globalen Gruppenwerte können über die lokalen Bereichsgrößen hinausgehen. `matching_location_count` weist die tatsächlichen Treffer aus.

`scan_status` und `scan_errors` bleiben erhalten; ein Teilergebnis wird durch Filter nicht vollständig. Für ausgewählte Dateien steht `selected_file` mit den ursprünglichen Metadaten, Status und Hashes bereit, auch wenn es sich um eine einzelne oder unlesbare Datei handelt.

## Navigation

`AnalysisSession` hält Index, Abfrage und `NavigationState`. Unzulässige Aktionen lassen den bisherigen Zustand unangetastet.

| Aktion | Verhalten |
|---|---|
| `OpenDirectory` | In ein gespeichertes Verzeichnis wechseln; Treemap-Ansicht. |
| `ShowDuplicates` | Dieselbe Verzeichnisposition als Kontext der Duplikatliste öffnen. |
| `RevealFile` | In das Elternverzeichnis wechseln, Datei und zugehörige Gruppe auswählen; Treemap-Ansicht. Suchfilter und Sortierung bleiben erhalten. |
| `SelectGroup` | Gruppe auswählen; gegebenenfalls zu einer passenden Dateiposition wechseln. Verbirgt der aktive Dateifilter die gesamte Gruppe, Fehler zurückgeben statt Filter zu löschen. |
| `OpenOther` | Die vom Layout gelieferten direkten Kind-IDs als temporären „Weitere“-Bereich öffnen. Leere, doppelte oder fremde IDs werden abgewiesen. |
| `Up` | „Weitere“ schließen oder zum tatsächlichen Elternverzeichnis wechseln; an `root` verbleiben. |

Breadcrumbs führen von `root` zum aktuellen Verzeichnis und gegebenenfalls „Weitere“. Öffnen eines echten Unterverzeichnisses verlässt den temporären Sammelbereich; `Up` führt anschließend zum tatsächlichen Elternverzeichnis. Filteränderungen entfernen eine jetzt unsichtbare Gruppenauswahl in der Duplikatliste; sie löschen weder die Abfrage noch eine Dateiauswahl in der Treemap.

Der Sonderbereich wird anhand der gelieferten IDs geöffnet, ohne Dateisystempfade zu konstruieren. In ihm werden seine Mitglieder einzeln angeordnet, ohne sofort erneut in einen weiteren Sammelbereich zu verschwinden. Gewichte und Farben bleiben identisch zu den zugrunde liegenden Knoten.

## Layout

Das Verfahren folgt dem ursprünglichen [Squarified-Treemap-Algorithmus von Bruls, Huizing und van Wijk](https://www.win.tue.nl/~vanwijk/stm.pdf). Es sortiert Gewichte absteigend und erweitert jeweils eine Zeile, solange sich deren schlechtestes Seitenverhältnis nicht verschlechtert. Gleichstände werden über IDs aufgelöst.

| Modus | CLI-Wert | Fläche | `duplicate_ratio` |
|---|---|---|---|
| Speicherverbrauch | `storage` | Logische Dateigröße | Duplikatbytes / gesamte Bytes |
| Duplikatvolumen | `duplicates` | Logische Duplikatbytes | Duplikatbytes / gesamte Bytes |
| Dateianzahl | `files` | Anzahl Dateifundorte | Duplikatfundorte / gesamte Fundorte |

Standard ist `storage`. Bei Nenner 0 ist der Farbanteil 0. Leere duplizierte Dateien haben somit im Größenmodus keine Fläche, im Dateianzahlmodus dagegen Gewicht 1 und Duplikatanteil 1.

Die Viewport-Breite/-Höhe (`--width`, `--height`, Standard 1200 × 800) bestimmt die Layout-Optimierung. Zurückgegebene `x`, `y`, `width` und `height` liegen normiert zwischen 0 und 1. Viewports müssen endlich und positiv sein; das Seitenverhältnis muss zwischen 10⁻⁶ und 10⁶ liegen. Gleiches Seitenverhältnis erzeugt dieselben normierten Koordinaten.

`--min-area` bezeichnet einen normierten Flächenanteil zwischen 0 und 1, Standard 0.0001. Kleinere positive Knoten werden zu `LayoutTarget::Other` zusammengefasst, mit vollständiger Mitgliederliste, summiertem Gewicht und nach Gewicht gemitteltem Farbanteil. Nullgewichte landen separat in `zero_weight_ids`; es wird keine künstliche Fläche für sie erfunden. Ihre Knoten bleiben in `children` und sind über die Liste navigierbar.

Ungültige/mehrfache IDs, nicht endliche Farben, Farben außerhalb [0,1] und überlaufende Gewichtssummen liefern Fehler. Geometrie verwendet f64 und damit Rundungstoleranzen. Bei extrem ungleichen u64-Gewichten wird ein darstellbarer Reststreifen reserviert, damit kleine positive Einträge nicht durch eine auf 1 gerundete Großfläche verloren gehen. Das kann Teilpixel-Flächen minimal verschieben; es ist keine Pixel-Garantie für spätere Terminal-/SVG-Renderer.

## Prüfstand

`scripts/test.ps1` wurde nach Integration erfolgreich im unverändert isolierten Container ausgeführt:

- 21 gemeinsame Analyse-Tests: Aggregation, alle Filter/Sortierungen, außenliegende Kopien, Navigation mit erhaltenen Filtern, Breadcrumbs, „Weitere“, Hardlinks, native Pfade, ungültige Snapshots, Überläufe, erhaltene Fehler und ausgewählte Dateidetails.
- 12 Layout-Tests: Flächenproportionalität, Begrenzung auf den Canvas, Überlappungsfreiheit, Nullgewichte, „Weitere“, ungültige Werte, u64-Extremfälle, Determinismus und JSON-Roundtrip. Der generierte Test prüft zusätzlich 720 deterministische Kombinationen aus Gewichtsmengen, Seitenverhältnissen und Flächenschwellen.
- 22 CLI-Tests: zusätzlich zur bisherigen CLI Analysefilter, Dateireveal, alle Modi, JSON-Sprachunabhängigkeit, unveränderte bisherige Reports, erhaltener Teilergebnisstatus und unveränderte SQLite-Datenbank.
- Weiterhin 20 Engine- und 9 SQLite-Tests. **Insgesamt 84 Tests erfolgreich**, Formatierung geprüft und Clippy ohne Warnungen.

Analyse nach Entfernen der gesamten künstlichen Quelle ist getestet. Text-/JSON-Demo und tatsächliche Docker-Isolation sind separat geprüft; alle zugehörigen Container wurden entfernt.

Seit Slice 3 verwendet die [Ratatui-Terminaloberfläche](TUI.md) dieselben View-Modelle. `NavigationAction::SwitchView` wechselt Treemap/Duplikatliste unter Erhalt von Verzeichnis-, „Weitere“- und Filterkontext. Terminal-Zellrundung, Tastaturfolgen und echte Terminalprozesse sind zusätzlich geprüft; der Terminal-Prüfumfang umfasst 105 Rust-Tests und fünf Pseudoterminal-Prüfungen.

Die [Desktop-GUI](DESKTOP.md) rendert diese Rechtecke als SVG und nutzt dieselben Gruppen, Filter und Navigation über Tauri-Kommandos. Ganzzahlige Werte werden für JavaScript verlustfrei als Dezimalstrings adaptiert; keine Filter- oder Layoutberechnung wird in TypeScript nachgebaut. Native WebKit-/WebView2-Nachweise sind in [ACCEPTANCE.md](ACCEPTANCE.md) verlinkt.
