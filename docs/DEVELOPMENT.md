# Lokale Entwicklung in Docker

## Voraussetzungen und Befund

Am 22. November 2026 geprüft:

| Voraussetzung | Befund |
|---|---|
| Git | vorhanden; lokaler Feature-Branch, kein Remote konfiguriert |
| Docker Desktop | 4.99.0; Linux-Engine 29.9.3 erreichbar |
| Docker Compose / Buildx | 5.7.0 / 0.38.1 vorhanden |
| Docker-Ressourcen | rund 31 GiB RAM und 32 logische CPUs verfügbar; Sandbox auf 4 GiB/4 CPUs begrenzt |
| Host-Rust/Cargo | nicht im PATH; für Container-Workflow nicht erforderlich |
| Host-Node/npm | 22.14.0 / 11.12.1; werden für die Sandbox nicht verwendet |
| Native Windows-C++-Werkzeuge | VS 2022 Community und VS 2019 BuildTools mit C++-Komponente gefunden |
| Windows WebView2 | Runtime-Verzeichnisse vorhanden; kein nativer App-Build getestet |

Docker-Zugriff benötigt in der eingeschränkten Agent-Ausführungsumgebung zusätzliche Ausführungsrechte. Das ändert keine Container-Isolation und erfordert keine Änderung der Docker-Konfiguration.

Das Image stellt Rust 1.100.0 mit Cargo, rustfmt, Clippy und rust-analyzer sowie Node 26.13.0 mit npm bereit. Beide Basisimages sind per Digest festgehalten. C/C++-Compiler, pkg-config, SQLite, WebKitGTK 4.1, GTK, OpenSSL, Tauri-Systembibliotheken, Xvfb und WebKitWebDriver werden beim Build installiert. Debian-Paketstände sind noch nicht per Snapshot eingefroren; identische Basisimages bedeuten daher noch keinen vollständig bitreproduzierbaren apt-Build.

## Start und Prüfung

Im Repository:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

Ohne erneuten Image-Build:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1 -SkipBuild
```

Das Skript erzeugt einen eindeutig benannten Testcontainer, führt Readiness-Checks aus, inspiziert die tatsächliche Isolation und entfernt ausschließlich diesen Container im Abschlussblock. Kein globales Pruning und keine Änderungen an fremden Containern oder Volumes.

## Verifizierter Stand

Am 22. November 2026 erfolgreich gebaut und ausgeführt (Exit-Code 0):

- Rust 1.100.0: Wegwerf-Crate offline formatiert, mit Clippy geprüft, kompiliert und ausgeführt.
- Node 26.13.0 / npm 11.20.0 ausführbar; SQLite-Testdatenbank ausschließlich unter `/workspace` geschrieben und gelesen.
- WebKitGTK 2.50.6 mit API 4.1, GTK 3.24.38 und OpenSSL 3.0.22 über pkg-config gefunden. WebKitWebDriver vorhanden, virtuelle Anzeige mit Xvfb gestartet.
- Schreib-, Lösch-, Umbenennungs- und Erstellungsversuche im Fixture-Bestand verweigert; Inhaltsprüfsummen unverändert; unlesbare Fixture tatsächlich nicht lesbar.
- Non-root, entfernte Capabilities und `no-new-privileges` innerhalb des Containers bestätigt.
- Docker-Inspect bestätigt unveränderliches Root-Dateisystem, deaktiviertes Netzwerk sowie keine Bind-Mounts, persistenten Volumes oder veröffentlichten Ports.
- Testcontainer nach Abschluss entfernt.

Noch nicht geprüft: Scanner, BLAKE3-Erkennung, Anwendungs-Persistenz, React/Tauri, TUI und native Windows-Anwendung. Dafür existiert noch kein Anwendungscode.

Interaktive Shell mit derselben Isolation:

```powershell
docker compose run --rm --no-deps dev bash
```

Aktuell ist noch kein Anwendungscode vorhanden. Der Default-Befehl prüft nur Werkzeuge und Sandbox. Das kompilierte Rustprogramm ist ein Wegwerf-Smoke-Test ohne Abhängigkeiten und belegt keine Scanner-Funktionalität.

## Dateisystemgrenzen

- Keine Bind-Mounts, persistenten Volumes, Laufwerksfreigaben, Host-Devices oder Docker-Socket im Container.
- `/opt/fixtures` enthält ausschließlich beim Image-Build erzeugte synthetische Dateien: Kopien, gleich große unterschiedliche Inhalte, leere Dateien, Hardlink, Symlink und unlesbare Datei.
- Image und Fixtures werden zur Laufzeit über ein unveränderliches Root-Dateisystem bereitgestellt.
- Ausschließlich `/workspace`, `/tmp` und Docker-übliche temporäre Systembereiche sind beschreibbar. Build-Ausgaben und eigene SQLite-Dateien gehören nach `/workspace`; Daten verschwinden mit dem Container.
- Non-root UID/GID 10001, alle Capabilities entfernt, Privilegienerhöhung gesperrt, Ressourcen begrenzt, kein Runtime-Netzwerk und keine veröffentlichten Ports.
- `.dockerignore` lässt aktuell nur `docker/` und `rust-toolchain.toml` in den Build-Kontext. `.git`, persönliche Daten und `.env` werden nicht übertragen.

Docker speichert heruntergeladene Images und Build-Cache auf dem Host in seinem eigenen Speicher. Die Isolation verhindert den Zugriff der entwickelten Anwendung auf Host-Dateien; Docker selbst benötigt weiterhin Speicherplatz. Dies ersetzt keine VM-Isolation gegen Schwachstellen im Container-Runtime-Kernel.

## Erweiterung bei Beginn der Umsetzung

Für Slice 1 werden ausschließlich die erforderlichen Quellpfade und Cargo-Manifeste in der Build-Allowlist ergänzt. Quellcode wird in das Image kopiert und für Builds bei Bedarf in den temporären Arbeitsbereich kopiert. Kein beschreibbares Quellcode-Mount vom Host.

Abhängigkeiten beim Image-Build mittels Lockfile laden; Tests laufen danach offline mit `--locked` und ohne Netz. Neue Versionen erfordern einen Image-Neubau. Keine Docker-CLI im Container und keine Verbindung zu bestehenden Host-Diensten. SQLite benötigt keinen separaten Datenbankserver.

Playwright-Browser und `tauri-driver` sind noch nicht installiert; ihre konkreten Versionen werden mit dem GUI-Testprojekt festgelegt. Systembibliotheken und virtuelle Anzeige sind vorbereitet. Windows-Builds, native Tauri-Integration und Windows-Dateisystemsemantik sind noch nicht validiert.

## Referenzen

- [Docker Compose Service-Konfiguration](https://docs.docker.com/reference/compose-file/services/)
- [Tauri 2: Systemvoraussetzungen](https://v2.tauri.app/start/prerequisites/)
- [Tauri: native WebDriver-Tests](https://v2.tauri.app/develop/tests/webdriver/)
- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
