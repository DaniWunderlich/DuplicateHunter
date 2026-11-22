# Duplicate Hunter

[English](README.en.md)

Lokale Anwendung zum Erkennen und Visualisieren identischer Dateien unter Windows und Linux. Eine gemeinsame Rust-Engine soll Desktop-GUI (Tauri 2 / React), Terminal-TUI (Ratatui) und CLI (`dphunt`) versorgen.

**Stand:** Planung und Docker-Entwicklungsumgebung. Scanner und Oberflächen sind noch nicht implementiert. V1 wird gescannte Dateien ausschließlich lesen.

## Entwicklung

Benötigt werden Git und Docker Desktop mit Linux-Containern sowie Docker Compose. Rust, Node.js, SQLite und Linux-GUI-Bibliotheken werden im Entwicklungsimage bereitgestellt; eine Installation auf dem Host ist dafür nicht erforderlich.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

Der Befehl baut das Image, prüft Werkzeuge und Isolation und entfernt seinen Testcontainer. Testdaten werden im Image künstlich erzeugt. Es gibt keine Host-Mounts, veröffentlichten Ports oder Netzwerkverbindungen im Testcontainer. Schreibbare Arbeitsdaten liegen in temporären Speicherdateisystemen.

Docker legt Images und Build-Cache in seinem eigenen Speicher ab. Die Anwendung erhält keinen Zugriff auf persönliche Host-Dateien.

[Projektunterlagen und Entwicklungsplan](docs/README.md)

## Lizenz

Noch nicht festgelegt. Die Lizenzwahl wird nach dem ersten nutzbaren CLI-Schritt erneut besprochen.
