# Duplicate Hunter

[English](README.en.md)

Lokale Anwendung zum Erkennen und Visualisieren identischer Dateien unter Windows und Linux. Eine gemeinsame Rust-Engine soll Desktop-GUI (Tauri 2 / React), Terminal-TUI (Ratatui) und CLI (`dphunt`) versorgen.

**Stand:** Rust-Engine, CLI und interaktive Terminal-TUI sind in der Docker-Sandbox implementiert: mehrstufige BLAKE3-Erkennung, Hardlinks, Deutsch/Englisch, Text-/JSON-Ausgabe und SQLite-Reports. Die TUI bietet Treemap, Duplikatliste, Suche, Filter und verknüpfte Navigation über die gemeinsame Anwendungslogik. Die Desktop-GUI folgt. V1 liest gescannte Dateien ausschließlich.

## Entwicklung

Benötigt werden Git und Docker Desktop mit Linux-Containern sowie Docker Compose. Rust, Node.js, SQLite und Linux-GUI-Bibliotheken werden im Entwicklungsimage bereitgestellt; eine Installation auf dem Host ist dafür nicht erforderlich.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

Der Befehl baut das Image, prüft Werkzeuge und Isolation und entfernt seinen Testcontainer. Testdaten werden im Image künstlich erzeugt. Es gibt keine Host-Mounts, veröffentlichten Ports oder Netzwerkverbindungen im Testcontainer. Schreibbare Arbeitsdaten liegen in temporären Speicherdateisystemen.

Docker legt Images und Build-Cache in seinem eigenen Speicher ab. Die Anwendung erhält keinen Zugriff auf persönliche Host-Dateien.

Anwendung einschließlich aller 105 Rust-Tests, fünf Pseudoterminal-Prüfungen, Formatierung und Clippy prüfen:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1
```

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

Die Entwicklungsversion akzeptiert ausschließlich Scanquellen unter `/opt/fixtures` oder `/workspace/fixtures`; eigene Datenbanken liegen unter `/workspace/state`. **Testdaten und Scan-Ergebnisse verschwinden beim Entfernen des Containers.** Es gibt derzeit keine Freigabe für Host-Scans. Native Windows-Tests stehen noch aus.

[Projektunterlagen und Entwicklungsplan](docs/README.md)

## Lizenz

Noch nicht festgelegt. Zum erreichten CLI-Meilenstein liegen [passende Optionen](docs/LICENSING_OPTIONS.md) für die spätere Entscheidung vor.
