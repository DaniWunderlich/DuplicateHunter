# Duplicate Hunter

[English](README.en.md)

Lokale Anwendung zum Erkennen und Visualisieren identischer Dateien unter Windows und Linux. Eine gemeinsame Rust-Engine soll Desktop-GUI (Tauri 2 / React), Terminal-TUI (Ratatui) und CLI (`dphunt`) versorgen.

**Stand:** Rust-Engine und CLI sind in der Docker-Sandbox implementiert und getestet: mehrstufige BLAKE3-Erkennung, Hardlinks, Deutsch/Englisch, Text-/JSON-Ausgabe und SQLite-Reports. Gemeinsame Filter, Navigation, Verzeichniskennzahlen und Treemap-Layout für alle drei Visualisierungsmodi sind vorhanden. GUI und TUI folgen. V1 liest gescannte Dateien ausschließlich.

## Entwicklung

Benötigt werden Git und Docker Desktop mit Linux-Containern sowie Docker Compose. Rust, Node.js, SQLite und Linux-GUI-Bibliotheken werden im Entwicklungsimage bereitgestellt; eine Installation auf dem Host ist dafür nicht erforderlich.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

Der Befehl baut das Image, prüft Werkzeuge und Isolation und entfernt seinen Testcontainer. Testdaten werden im Image künstlich erzeugt. Es gibt keine Host-Mounts, veröffentlichten Ports oder Netzwerkverbindungen im Testcontainer. Schreibbare Arbeitsdaten liegen in temporären Speicherdateisystemen.

Docker legt Images und Build-Cache in seinem eigenen Speicher ab. Die Anwendung erhält keinen Zugriff auf persönliche Host-Dateien.

Anwendung einschließlich aller 84 Tests, Formatierung und Clippy prüfen:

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

Mit zusätzlichem `--json` liefert diese Demo die gemeinsamen View-Modelle einschließlich normierter Treemap-Rechtecke. Es gibt noch keine grafische Treemap-Oberfläche.

Die Entwicklungsversion akzeptiert ausschließlich Scanquellen unter `/opt/fixtures` oder `/workspace/fixtures`; eigene Datenbanken liegen unter `/workspace/state`. **Testdaten und Scan-Ergebnisse verschwinden beim Entfernen des Containers.** Es gibt derzeit keine Freigabe für Host-Scans. Native Windows-Tests stehen noch aus.

[Projektunterlagen und Entwicklungsplan](docs/README.md)

## Lizenz

Noch nicht festgelegt. Zum erreichten CLI-Meilenstein liegen [passende Optionen](docs/LICENSING_OPTIONS.md) für die spätere Entscheidung vor.
