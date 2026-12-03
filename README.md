# Duplicate Hunter

[English](README.en.md)

[![Tests bestanden auf aa852c5](https://img.shields.io/badge/Tests%20%28aa852c5%29-bestanden-2ea44f)](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47169641507)
[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](Cargo.toml)
[![TypeScript](https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white)](apps/desktop/package.json)
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&logoColor=white)](apps/desktop/src-tauri/Cargo.toml)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](apps/desktop/package.json)
[![Plattformen: Windows und Linux](https://img.shields.io/badge/Plattformen-Windows%20%7C%20Linux-0078D4)](docs/ACCEPTANCE.md)
[![Sprachen: Deutsch und Englisch](https://img.shields.io/badge/Sprachen-DE%20%7C%20EN-4B5563)](docs/DESKTOP.md)

Lokale Anwendung zum Erkennen und Visualisieren identischer Dateien für Windows und Linux. Eine gemeinsame Rust-Engine versorgt Desktop-GUI (Tauri 2 / React), Terminal-TUI (Ratatui) und CLI (`dphunt`). Automatisierte Anwendungsprüfungen laufen isoliert unter Linux in Docker und nativ auf kurzlebigen Windows-VMs.

**Stand:** Rust-Engine, CLI, Terminal-TUI und Desktop-GUI sind in der Docker-Sandbox implementiert: mehrstufige BLAKE3-Erkennung, Hardlinks, Deutsch/Englisch, Text-/JSON-Ausgabe und SQLite-Reports. GUI und TUI bieten Treemap, Duplikatliste, Suche, Filter und verknüpfte Navigation über die gemeinsame Anwendungslogik. Die GUI ergänzt Hell/Dunkel und Ressourceneinstellungen. V1 liest gescannte Dateien ausschließlich.

## Screenshots

Beide Oberflächen zeigen einen Scan mit synthetischen Beispieldateien.

### Desktop-GUI

**Treemap mit Speicherverbrauch nach Verzeichnis**

![Treemap mit Speicherverbrauch nach Verzeichnis](docs/screenshots/gui-treemap.png)

**Duplikatgruppen mit Filtern und Einsparpotenzial**

![Duplikatgruppen mit Filtern und Einsparpotenzial](docs/screenshots/gui-duplicates.png)

**Dateisuche im Speicherexplorer mit Suchtext und Wildcard**

![Dateisuche im Speicherexplorer mit Suchtext und Wildcard](docs/screenshots/gui-file-search.png)

**Dateialter und Speicheranteile im Speicherexplorer**

![Dateialter und Speicheranteile im Speicherexplorer](docs/screenshots/gui-file-age.png)

### Terminal-TUI

**Treemap mit Verzeichnissen und Duplikatanteilen**

![Treemap mit Verzeichnissen und Duplikatanteilen](docs/screenshots/tui-treemap.jpg)

**Duplikatgruppen mit Fundorten und BLAKE3-Hash**

![Duplikatgruppen mit Fundorten und BLAKE3-Hash](docs/screenshots/tui-duplicates.jpg)

**Filterdialog für Suchtext, Mindestgröße, Dateiendung und Verzeichnis**

![Filterdialog für Suchtext, Mindestgröße, Dateiendung und Verzeichnis](docs/screenshots/tui-filters.jpg)

**Speicherverbrauch und Dateianzahl nach Dateityp**

![Speicherverbrauch und Dateianzahl nach Dateityp](docs/screenshots/tui-file-types.jpg)

## Entwicklung

Benötigt werden Git und Docker Desktop mit Linux-Containern sowie Docker Compose. Rust, Node.js, SQLite und Linux-GUI-Bibliotheken werden im Entwicklungsimage bereitgestellt; eine Installation auf dem Host ist dafür nicht erforderlich.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

Der Befehl baut das Image, prüft Werkzeuge und Isolation und entfernt seinen Testcontainer. Testdaten werden im Image künstlich erzeugt. Es gibt keine Host-Mounts, veröffentlichten Ports oder Netzwerkverbindungen im Testcontainer. Schreibbare Arbeitsdaten liegen in temporären Speicherdateisystemen.

Docker legt Images und Build-Cache in seinem eigenen Speicher ab. Die Anwendung erhält keinen Zugriff auf persönliche Host-Dateien.

CLI/TUI einschließlich Rust-Tests, fünf Pseudoterminal-Prüfungen, Formatierung und Clippy prüfen:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1
```

Desktop-GUI zusätzlich einschließlich des gesamten Rust-Workspace, Playwright und echter nativer Tauri-/WebKit-Integration prüfen:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -ExportScreenshots
```

Die GUI läuft dabei auf einer virtuellen Anzeige im Container. Erzeugte Screenshots werden optional nach `.tmp/desktop-screenshots/` kopiert, ohne Host-Mount für die Anwendung. Architektur und Bedienung: [Desktop-GUI](docs/DESKTOP.md).

Prüfstand vom 3. Dezember 2026: Unter Linux bestanden 141 Rust-Tests, zwölf Browser-Tests, fünf Terminal-Prozesse, drei Berichtvergleichstests und native Tauri-Integration. Unter Windows bestanden 79 Rust-Tests, native CLI, drei ConPTY-Abläufe und die echte Tauri-/WebView2-GUI. Die CI prüft beide Plattformen und vergleicht ihre unabhängig erzeugten Berichte. Tatsächliche Laufnachweise und verbleibende Grenzen: [Abnahmematrix](docs/ACCEPTANCE.md).

Demo mit künstlichen Dateien scannen und den gespeicherten Report im selben Container auf Englisch laden:

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/demo.sh
```

Gemeinsame Analyse mit Verzeichnis-/Dateitypfilter ausprobieren; Kopien außerhalb des gewählten Verzeichnisses bleiben sichtbar:

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/analysis-demo.sh
```

Mit zusätzlichem `--json` liefert diese Demo die gemeinsamen View-Modelle einschließlich normierter Treemap-Rechtecke.

Interaktive Terminaloberfläche mit künstlichen Dateien starten (in einem Terminal, ohne `-T`):

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/tui-demo.sh
```

Pfeiltasten wählen, Enter öffnet, Tab wechselt Treemap/Duplikatliste, `f` öffnet Filter, F1 die Hilfe und `q` beendet. Mit zusätzlichem `--language en` auf Englisch starten. Alle Tasten und Optionen: [Terminal-TUI](docs/TUI.md).

Die Linux-Standardentwicklungsversion akzeptiert ausschließlich Scanquellen unter `/opt/fixtures` oder `/workspace/fixtures`; eigene Datenbanken liegen unter `/workspace/state`. **Testdaten und Scan-Ergebnisse verschwinden beim Entfernen des Containers.** Die Windows-CI verwendet entsprechend getrennte, run-spezifische Fixture-/State-Verzeichnisse auf einer Wegwerf-VM.

Eine ausdrücklich gebaute [native Vorabversion](docs/NATIVE_PREVIEW.md) ergänzt frei wählbare Verzeichnisse, native Ordnerauswahl und dauerhaft gespeicherte Reports, die CLI, TUI und GUI gemeinsam nutzen. Linux-Binaries lassen sich ohne Host-Toolchain exportieren:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/build-native.ps1 -Platform Linux
```

Die reguläre Variante lässt sich mit `scripts/test-desktop.ps1 -NativePreview` ebenfalls ausschließlich im isolierten Container mit künstlichen Daten prüfen. Der Windows-Build ist vorbereitet und setzt vorhandene MSVC-/Rust-/Node-Werkzeuge voraus; den tatsächlichen Plattform-Prüfstand dokumentiert die [Abnahmematrix](docs/ACCEPTANCE.md).

Der Erstpush nach `main` ist erfolgt. Weitere Änderungen laufen über Pull Requests mit Linux-/Windows-Tests, Plattformvergleich und Squash-Merge. [CI und Beitragsworkflow](docs/CI.md) beschreiben die Prüfungen und die tarifbedingte Grenze beim Branch-Schutz. [Aktuelle CI-Läufe](https://github.com/DaniWunderlich/DuplicateHunter/actions/workflows/validate.yaml).

[Projektunterlagen und Entwicklungsplan](docs/README.md)

Die TreeSize-/DH-Ideensammlung ist mit Stand 3. Dezember 2026 gegen den Code abgeglichen: [Featurestatus und Lücken](docs/FEATURE_AUDIT.md), [priorisierter Slice-Plan](docs/FEATURE_ROADMAP.md). E01–E06 sind umgesetzt: Quellenübersicht, optionale Blockbelegung, Scanoptionen, Speicherexplorer, Statistiken und allgemeine Dateisuche über `dphunt inspect`. [Bedienung und Grenzen](docs/STORAGE_EXPLORER.md). Scanvergleich und zusätzliche Exportformate folgen später; die Anwendung bleibt read-only.

## Lizenz

Noch nicht festgelegt. Zum erreichten CLI-Meilenstein liegen [passende Optionen](docs/LICENSING_OPTIONS.md) für die spätere Entscheidung vor.
