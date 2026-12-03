# Engine, CLI und Persistenz – Slice 1

Codeabgleich: 3. Dezember 2026; historische Testnachweise siehe [V1-Abnahme](ACCEPTANCE.md). Engine, CLI und Persistenz sind implementiert und unter Linux im Container geprüft; GUI und TUI nutzen inzwischen dieselbe Basis. Native Windows-Abnahme bleibt offen. E01–E06 wurden anschließend umgesetzt und am selben Tag isoliert unter Linux geprüft.

Der bestehende Scan-/Report-Vertrag bleibt erhalten. Seit Slice 2 bietet `report --analysis` zusätzlich [gemeinsame Filter, Navigation und Treemap-View-Modelle](ANALYSIS.md), ohne Quelldateien erneut zu öffnen.

## Nutzung der Sandbox

Die Standard-Buildvariante ist auf die Docker-Entwicklungsumgebung beschränkt. Der CLI-Start prüft den Sandbox-Modus und Docker; Scanwurzeln müssen unter `/opt/fixtures` oder `/workspace/fixtures` liegen. Datenbanken sind ausschließlich unter `/workspace/state` zulässig. Symbolische Links und mehrfach verlinkte bestehende Datenbankdateien werden als Datenbankziel abgewiesen. Scanquellen und eigene Anwendungsdaten sind räumlich getrennt. Die explizite [native Vorabversion](NATIVE_PREVIEW.md) ergänzt frei gewählte Verzeichnisse und dauerhafte, von allen Oberflächen gemeinsam genutzte Reports im lokalen Anwendungsdatenverzeichnis.

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/demo.sh
```

Diese Demo erzeugt eigene künstliche Dateien im tmpfs, scannt sie und lädt den gespeicherten Scan mit einem zweiten CLI-Prozess auf Englisch. Verifiziertes Ergebnis: 3 Dateien, 1 Duplikatgruppe, 44 B Duplikatvolumen, 22 B theoretisches Einsparpotenzial; identische Scan-ID und Werte im erneut geladenen Report.

Interaktiv im selben Container:

```powershell
docker compose run --rm --no-deps dev bash
```

Innerhalb der Container-Shell:

```bash
dphunt scan /opt/fixtures --workers 2 --max-open-files 2
dphunt report --language en
dphunt report --format json
dphunt report --id <SCAN-ID> --format json
dphunt scan --help
```

Der statische Bestand `/opt/fixtures` enthält absichtlich eine unlesbare Datei. Sein Scan liefert daher ein Teilergebnis und Exit-Code 1. Die Demo verwendet einen vollständig lesbaren eigenen Bestand.

**SQLite persistiert zwischen Prozessen im selben Container. Beim Entfernen des Containers verschwinden sämtliche Sandbox-Ergebnisse.** Ein neuer `docker compose run` startet einen frischen Arbeitsbereich. Es gibt bewusst kein persistentes Host- oder Docker-Datenvolume.

Globale Optionen dürfen vor oder nach dem Unterbefehl stehen:

| Option | Standard | Bedeutung |
|---|---|---|
| `--language de\|en` | `de` | Sprache für Texte und Hilfe |
| `--format text\|json` | `text` | Ausgabeformat |
| `--database PATH` | `/workspace/state/scans.sqlite` | Eigene Ergebnisdatenbank, Elternverzeichnis muss bestehen |
| `--quiet`, `-q` | aus | Fortschritt auf stderr ausblenden |
| `scan --workers N` | 4 | 1 bis 64 angeforderte Hash-Worker |
| `scan --max-open-files N` | 4 | 1 bis 256 gleichzeitige Hash-Dateioperationen |

Die tatsächliche Worker-Anzahl ist das Minimum der beiden Parallelitätsgrenzen. Verzeichnis-Traversierung und Metadatenerfassung laufen nacheinander; Hashing verwendet einen eigenen begrenzten Rayon-Pool. Während einer Hash-Operation ist höchstens eine Scan-Datei geöffnet. Die erneute Pfadvalidierung öffnet ihre Datei erst nach Schließen des Hash-Handles.

## Exit-Codes und Ausgabe

| Code | Bedeutung |
|---|---|
| 0 | Vollständiger Scan/Report oder Hilfe/Version |
| 1 | Teilergebnis, beispielsweise wegen unlesbarer Dateien oder ungültiger zusätzlicher Wurzeln |
| 2 | Ungültiger Aufruf oder keine erlaubten/gültigen Scanwurzeln |
| 3 | Kein gespeicherter Scan beziehungsweise angefragte Scan-ID fehlt |
| 4 | Betriebsfehler, beispielsweise Sandbox-Sperre, unzulässiges Datenbankziel oder fehlgeschlagene Persistenz |
| 130 | Kontrollierter Scanabbruch; gespeicherte Reports behalten diesen Status und Code |

Textausgabe ist Deutsch oder Englisch. JSON-Schlüssel, Status-/Fehlercodes und Rohdiagnosen sind sprachunabhängig. Fortschritt erscheint ausschließlich auf stderr; stdout enthält bei `--format json` genau ein JSON-Ergebnis. Terminal-Steuerzeichen in Textpfaden werden maskiert. Ein geschlossener stdout-Consumer wird ohne Panic behandelt.

Ctrl+C (unter Unix auch SIGTERM/SIGHUP) setzt einen gemeinsamen Abbruch-Token. Die Engine prüft ihn zwischen Traversierungs- und Leseoperationen. Ein blockierender Betriebssystem-/NAS-Leseaufruf lässt sich damit nicht gewaltsam unterbrechen. Ein kontrollierter Abbruch speichert den bis dahin erfassten Bestand als `cancelled`; es werden keine unvollständigen Duplikatgruppen als Ergebnis ausgegeben. Ein harter Prozessabbruch vor der Persistierung hinterlässt keinen neuen Scan.

## Architektur und Pipeline

- `dh-core`: verlustfreie Pfade und Modelle, Plattformadapter, Scanner, Hashing, Gruppen/Kennzahlen, Fortschritt und Abbruch. Keine Datenbank- oder UI-Abhängigkeit, keine Datei-Schreiboperationen.
- `dh-data`: normalisierte SQLite-Tabellen, versionierte Migration und transaktionale Speicherung/Laden. Kein Cache für Folgescans.
- `apps/terminal` (`dphunt`): clap-Aufrufe, Entwicklungsschutz, Sprachdarstellung, Signalbehandlung und Anbindung der Engine/Persistenz. Die vorhandene [TUI](TUI.md) verwendet dieselben Dienste.

1. Scanwurzeln validieren, ohne Symlinks/Reparse Points zu verfolgen. Überlappende kanonische Wurzeln zusammenfassen; angefragte und wirksame Wurzeln getrennt aufbewahren.
2. Reguläre Dateien und Verzeichnisse erfassen, einschließlich leerer Verzeichnisse. Unlesbare Dateien und Traversierungsfehler strukturiert melden und fortfahren. Spezielle Dateien überspringen.
3. Lesbare Dateien nach Größe gruppieren. Eindeutige Größen werden nicht gehasht.
4. Kandidaten mit BLAKE3 über erste/letzte 64 KiB vorfiltern; bis einschließlich 128 KiB wird der Inhalt ohne Überlappung einmal pro Teilhash gelesen.
5. Nur verbleibende Kandidaten vollständig streamend mit BLAKE3 hashen. Je Worker höchstens ein 64-KiB-Lesepuffer, kein vollständiges Laden der Dateiinhalte.
6. Größe, Änderungszeit, Identität und unter Unix zusätzlich ctime vor/nach Hashing und nochmals vor Gruppenbildung prüfen. Erkannte Änderungen schließen den Eintrag aus verifizierten Gruppen aus und erzeugen einen Fehlerstatus.
7. Gruppen ausschließlich aus vollständigen Hashes gleicher Größe bilden, stabil nach Größe/Hash sortieren. Fundort-IDs folgen einer stabilen Pfadsortierung, unabhängig von der Worker-Anzahl.
8. Ergebnis atomar in SQLite speichern. Neue Scans lesen Kandidaten erneut; gespeicherte Hashes werden nicht wiederverwendet.

Unter Linux verwendet der Dateiadapter [`openat2`](https://man7.org/linux/man-pages/man2/openat2.2.html) mit `RESOLVE_NO_SYMLINKS`/`RESOLVE_NO_MAGICLINKS`, um alle Pfadkomponenten beim Dateiöffnen ohne Linkverfolgung aufzulösen. Die aktuelle Linux-Implementierung benötigt dafür Kernel 5.6 oder neuer; sie fällt bei fehlendem Systemaufruf mit einem lesbaren Fehlerstatus aus, statt auf unsichere Linkverfolgung zurückzufallen. Windows-Code kapselt Reparse-Point-Öffnung und Handle-basierte Identität; er ist hier noch nicht nativ geprüft.

## Kennzahlen und Datenformat

Die Verzeichniserfassung erfolgt sequenziell mit WalkDir, das Hashing parallel über Rayon. [E03](STORAGE_EXPLORER.md) ergänzt Benutzer-Ausschlüsse, Hash-Mindestgröße und optionale Hardlink-Alias-Unterdrückung in CLI/GUI/TUI. Die wirksamen Optionen werden im Ergebnis-Schema 2 gespeichert. Live-Ereignisse liefern weiterhin Fortschritt; eine laufend aktualisierte Analyse und parallele Traversierung bleiben E09/E10.

- `total_files`: erfasste reguläre Dateipfade, einschließlich als unlesbar markierter Einträge.
- `total_bytes`: logische Summe ihrer erfassten Größen; Hardlink-Pfade bleiben dabei Fundorte. Kein Wert tatsächlich allokierter Blöcke.
- `duplicate_bytes`: logische Summe aller Fundorte innerhalb verifizierter Gruppen.
- `copy_count`: Anzahl der Fundorte einer Gruppe.
- `physical_copy_count`: Anzahl unterschiedlicher Dateisystemidentitäten; Hardlink-Aliase zählen einmal. Bei fehlender Identität unbekannt (`null`).
- `potential_savings`: je Gruppe `(physical_copy_count - 1) × size`, andernfalls `null`; im Scan die Summe bekannter Gruppenwerte. Ein reiner Hardlink-Verbund spart theoretisch 0 B.
- `savings_complete`: nur bei vollständigem, fehlerfreiem Lauf und bekannten Gruppenidentitäten wahr. Ein Teilergebnis kann unbekannte weitere Duplikate enthalten.
- `stats.bytes_read`: tatsächlich gelesene Hash-Daten; Teilhash und Vollhash zählen jeweils mit. Hash-Zähler geben erfolgreich abgeschlossene Hash-Operationen an; ein später als verändert erkannter Eintrag kann vorher erfolgreich gehasht worden sein.

Byte-Summen und Multiplikationen verwenden geprüfte u64-Arithmetik. Ein Überlauf bricht mit Fehler ab. SQLite speichert Bytewerte als Dezimaltext, damit Werte oberhalb von i64 nicht abgeschnitten werden. IDs/Zähler werden vor Integer-Einfügungen geprüft konvertiert.

`NativePath` enthält lesbares `display`, `encoding` und verlustfreie `raw`-Bytes. Unix-Dateinamen werden als native Bytes, Windows-Namen als UTF-16LE gespeichert. `display` darf wegen möglicher Ersetzungszeichen nicht als Identität oder zum Dateiöffnen verwendet werden. Zeitangaben sind vorzeichenbehaftete Dezimalwerte in Nanosekunden seit der Unix-Epoche.

Dateistatus: `unique_size` ohne Hashbedarf, `partial_only` nach Vorfilter ohne Vollhashbedarf, `verified` nach vollständigem Hash, `unreadable`, `changed` oder `cancelled`. Neu: `below_minimum` unterhalb der Hash-Mindestgröße und `hardlink_alias` bei ausdrücklich ausgelassenen Alias-Fundorten. `verified` bedeutet nicht zwingend Mitgliedschaft in einer Duplikatgruppe. `discovered` ist ein Zwischenstatus.

## SQLite

Migrationen: `0001_initial.sql` und `0002_storage_settings.sql`, `PRAGMA user_version = 2`, eigene Application-ID. Tabellen: `scans`, `roots`, `directories`, `files`, `duplicate_groups`, `group_files`, `scan_errors` und `preferences`. Neue Metadaten/Optionen sind versioniert; Schema-1-Reports bleiben ohne schreibende Migration lesbar. Fremdschlüssel sichern Gruppenmitgliedschaften; eine fehlgeschlagene Transaktion hinterlässt keine halben Scan-Ergebnisse. Unbekannte neuere Schemas und fremde Datenbanken werden abgewiesen.

`report` öffnet die Datenbank ausschließlich lesend und erzeugt keine fehlende Datenbank. Ohne ID lädt es den zuletzt eingefügten Scan. Ein Scanlauf wird einschließlich Teilergebnis-/Abbruchstatus vollständig gespeichert und identisch rekonstruiert. Der Scanner beginnt keine Datenbanktransaktion während des Hashens.

SQLite-Speicherung ist kein Scanvergleich, Hash-Cache oder portabler SQLite-Export. Die GUI lädt bisher nur den letzten Scan; Core, CLI und TUI unterstützen auch eine Scan-ID. JSON-Reports enthalten die vollständige erfasste Dateiliste; CSV, HTML und ein dedizierter Datei-/Exportdialog fehlen. Einzelheiten und Planung stehen im [Featureabgleich](FEATURE_AUDIT.md) und [Erweiterungsplan](FEATURE_ROADMAP.md).

`dphunt sources` und `dphunt inspect` ergänzen Quellenübersicht, Explorer, Statistiken und allgemeine Dateisuche. Der neue Explorer liest ausschließlich den gespeicherten Scan und verwendet eigene präzise View-Modelle. Aufrufe, JSON-Vertrag, Block-/Hardlink-Semantik und Grenzen: [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

## Verifikation und Grenzen

`scripts/test.ps1` baut das Image und führt offline im isolierten Non-root-Container aus:

- `cargo fmt --all --check`
- CLI-/TUI-Lauf: 21 Analyse-, 20 Engine-, 11 Persistenz-/Abnahme-, 12 Layout-, 24 CLI- und 19 TUI-Tests, insgesamt 107 erfolgreich. Der Desktop-Lauf ergänzt zehn Rust-Tests und prüft den gesamten Workspace.
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`
- Fünf echte Pseudoterminal-Prüfungen für interaktive Scan-/Report-Nutzung, Fehler, Demo, Abbruch und Terminalwiederherstellung; Details in [TUI.md](TUI.md).
- Werkzeug-/Isolationsprüfung einschließlich verweigerter Schreiboperationen, unveränderter Fixture-Inhalte und tatsächlichem Docker-Inspect.

Abgedeckt sind insbesondere unterschiedliche Namen, gleiche Größe mit verschiedenen Inhalten, gleiche Dateiränder mit unterschiedlichem Mittelstück, leere Dateien, 64-/128-KiB-Grenzen, mehrere/überlappende Wurzeln, leere Verzeichnisse, Symlinks/Schleifen, Hardlinks, unlesbare Dateien/Verzeichnisse, Nicht-UTF-8-Pfade, Dateiänderung/-austausch, späte Änderungen, begrenzte Parallelität, echter SIGINT-Abbruch mit Exit 130, SQLite-Rollback, fremde/neue Schemas, sprachunabhängiges JSON, lokalisierte Texte, kein Hash-Cache und Schutz der Scanquellen vor Datenbank-Schreibzugriffen.

**Keine atomare Dateisystem-Momentaufnahme:** Änderungen mit unveränderter Größe, Identität und identischen beobachtbaren Zeitstempeln können unentdeckt bleiben. Schnelle gleiche Größen bei grober Zeitauflösung beziehungsweise bewusst zurückgesetzte Metadaten sind kein belastbarer Änderungsnachweis. Auch Änderungen nach der letzten Prüfung sind möglich. Änderungstests steuern deshalb den Eingriffszeitpunkt über Events und ändern den mtime ausdrücklich; sie verlassen sich nicht auf Sleeps oder die Zeitauflösung des Dateisystems. Ein optionaler byteweiser Vergleich ist weiterhin einem späteren Slice vorbehalten.

Hashbasierte Gleichheit ist kein mathematisch absoluter Beweis. Einsparpotenzial misst keine Dateisystem-Deduplizierung, Kompression oder tatsächlich freigebbaren Blöcke. Lesezugriffe können vom Dateisystem verwaltete Zugriffszeiten beeinflussen; die Engine schreibt weder Inhalte noch Metadaten selbst.

Gemeinsame Filter, Navigation und Treemap-Koordinaten sind seit Slice 2 umgesetzt; Terminal-TUI und [Desktop-GUI](DESKTOP.md) nutzen dieselben Dienste. `dh-runtime` kapselt gemeinsame Hintergrundjobs und Sandbox-Regeln. Native Windows-Dateisystem-/Webview-Validierung folgt im Plattform-Slice. Die Integrationstests sind ausdrücklich Linux-Sandbox-Tests; keine behauptete Windows- oder Remote-CI-Abnahme.

Seit der Plattformvorbereitung existiert zusätzlich eine standardmäßig deaktivierte Windows-Hosted-Testvariante. Sie verwendet ausschließlich den run-spezifischen Fixture-/State-Bereich der kurzlebigen VM; normale Builds werden dadurch nicht für Host-Scans freigegeben. Windows-GNU-Cross-Prüfung ist erfolgreich, native Ausführung steht noch aus. Details: [ACCEPTANCE.md](ACCEPTANCE.md).
