# Lokale Entwicklung in Docker

Aktualisierung vom 3. Dezember 2026: Der Nutzer hat das private GitHub-Remote und externe CI freigegeben. Der erste Push nach `main` ist erfolgt; weitere Änderungen laufen über PRs mit Squash-Merge. Linux-Docker und die kurzlebige Windows-VM verwenden weiterhin ausschließlich künstliche Daten. Details, Live-Läufe und die Einschränkung beim Branch-Schutz: [CI und Beitragsworkflow](CI.md). Frühere Befunde unten beschreiben den damaligen lokalen Stand.

Ergänzung vom 23. November 2026: Eine ausdrücklich gebaute [native Vorabversion](NATIVE_PREVIEW.md) kann aus dem Container exportiert werden. Entwicklung und automatisierte Scans bleiben auf künstliche Daten in kurzlebigen Containern begrenzt. In Ubuntu 24.04 unter WSL wurde die exportierte CLI-Hilfe gestartet. Die GUI-Laufzeitbibliotheken wurden anschließend nach ausdrücklicher Nutzerfreigabe installiert und per `ldd` vollständig aufgelöst; ein GUI-Start unter WSL steht noch aus. Git bleibt auf Wunsch des Nutzers lokal.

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

Slice 1 wurde anschließend erfolgreich geprüft: 20 Engine-, 9 SQLite- und 15 CLI-Tests (44 insgesamt), `cargo fmt --all --check`, Clippy ohne Warnungen und eine ausführbare Scan-/Report-Demo. Die Testfälle und verbleibenden Grenzen sind in [SCANNING.md](SCANNING.md) dokumentiert.

Stand nach Slice 2: **84 erfolgreiche Tests** (21 gemeinsame Analyse, 20 Engine, 9 SQLite, 12 Treemap-Layout, 22 CLI), Formatierung und Clippy ohne Warnungen. Die weiterhin isolierte Sandbox wurde erneut per Docker-Inspect bestätigt. Text-/JSON-Analyse-Demo erfolgreich ausgeführt: 6 Dateien / 62 B im ausgewählten Bereich, 3 normierte Rechtecke einschließlich eines „Weitere“-Bereichs und ein Nullgewicht-Eintrag. Architektur und Semantik: [ANALYSIS.md](ANALYSIS.md).

Stand nach Slice 3: **105 erfolgreiche Rust-Tests** (21 Analyse, 20 Engine, 9 SQLite, 12 Layout, 24 CLI, 19 TUI), Formatierung und Clippy ohne Warnungen. Fünf echte Pseudoterminal-Prüfungen bestätigen Scan, Laden, Fehlerbehandlung, interaktiven Demo-Start, Abbruch und Terminalwiederherstellung. Python 3 wird dafür ausdrücklich im Image installiert; keine Host-Abhängigkeit. Docker-Isolation erneut erfolgreich geprüft. Der damalige letzte Neubau verwendete wegen eines hängenden Cargo-Paketindexes das bereits vorhandene Entwicklungsimage als Abhängigkeitsbasis, aktuelle Quellen und `cargo build --offline --locked`, ohne Netzwerk; anschließend lief `scripts/test.ps1 -SkipBuild` vollständig erfolgreich. Bedienung: [TUI.md](TUI.md).

Stand nach Slice 4: **115 Rust-Tests, acht Playwright-Tests, fünf Pseudoterminal-Prozesse und echte native Tauri-/WebKit-Integration erfolgreich**. Der reguläre Desktop-Docker-Build, TypeScript-Prüfung, Vite-Build, Rust-Formatierung und Clippy ohne Warnungen sind abgenommen. Scan, SQLite-Laden, Abbruch und Navigation laufen über die gemeinsame Rust-Basis; Namen und Inhalte des künstlichen GUI-Testbestands sind unverändert. Docker-Inspect erneut erfolgreich, sechs Screenshots exportiert und gesichtet, eigene Testcontainer entfernt. Kein Host-App-Start. Native Windows-Prüfungen bleiben offen. Details: [DESKTOP.md](DESKTOP.md).

Zusätzliche vollständige Desktop-Prüfung, optional mit Screenshot-Export in das ignorierte Projektverzeichnis:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -ExportScreenshots
```

Vollständiger Anwendungsprüflauf einschließlich Image-Build und Isolationsprüfung:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1
```

Mit `-SkipBuild` lässt sich ein unverändertes, bereits gebautes Image prüfen. Nach Quellcodeänderungen immer neu bauen. Tests und Formatierungsprüfung arbeiten mit einer Kopie des im Image enthaltenen Quellcodes im tmpfs; kein Host-Mount wird verwendet.

Interaktive Shell mit derselben Isolation:

```powershell
docker compose run --rm --no-deps dev bash
```

Im Image steht `dphunt` als vorkompiliertes CLI bereit. Der Default-Befehl prüft weiterhin nur Werkzeuge und Sandbox; das dabei erzeugte Wegwerf-Rustprogramm ist ausdrücklich kein Scan-Test. `scripts/test.ps1` führt zusätzlich die echten Anwendungsprüfungen aus. Eine Demo mit anschließender Report-Abfrage im selben Container startet über `docker compose run --rm --no-deps dev bash /opt/sandbox/demo.sh`.

Die Entwicklungsversion benötigt `DUPLICATE_HUNTER_SANDBOX=1` (in Compose gesetzt) und einen Docker-Container. Scanquellen sind zusätzlich auf `/opt/fixtures` und `/workspace/fixtures`, Datenbanken auf `/workspace/state` beschränkt. Das ist eine vorübergehende Schutzgrenze für die Entwicklung, keine Erweiterung des Produkt-Scope.

## Dateisystemgrenzen

- Keine Bind-Mounts, persistenten Volumes, Laufwerksfreigaben, Host-Devices oder Docker-Socket im Container.
- `/opt/fixtures` enthält ausschließlich beim Image-Build erzeugte synthetische Dateien: Kopien, gleich große unterschiedliche Inhalte, leere Dateien, Hardlink, Symlink und unlesbare Datei.
- Image und Fixtures werden zur Laufzeit über ein unveränderliches Root-Dateisystem bereitgestellt.
- Ausschließlich `/workspace`, `/tmp` und Docker-übliche temporäre Systembereiche sind beschreibbar. Build-Ausgaben und eigene SQLite-Dateien gehören nach `/workspace`; Daten verschwinden mit dem Container.
- Non-root UID/GID 10001, alle Capabilities entfernt, Privilegienerhöhung gesperrt, Ressourcen begrenzt, kein Runtime-Netzwerk und keine veröffentlichten Ports.
- `.dockerignore` lässt nur Docker-Hilfsdateien, Toolchain-/Cargo-Manifeste, Lockfiles sowie Rust-/Frontend-Quellen, das Anwendungssymbol, Migrationen und Tests der freigegebenen Workspace-Pfade in den Build-Kontext. `.git`, persönliche Daten, `node_modules`, Build-Ausgaben und `.env` werden nicht übertragen.

Docker speichert heruntergeladene Images und Build-Cache auf dem Host in seinem eigenen Speicher. Die Isolation verhindert den Zugriff der entwickelten Anwendung auf Host-Dateien; Docker selbst benötigt weiterhin Speicherplatz. Dies ersetzt keine VM-Isolation gegen Schwachstellen im Container-Runtime-Kernel.

## Quellcode und Abhängigkeiten

Quellcode wird nach `/opt/project` in das Image kopiert. CLI-/TUI-Tests kopieren ihn nach `/workspace/project` und legen Build-Ausgaben unter `/workspace/target` ab. Der Desktop-Target kompiliert die Rust-Testprogramme bereits offline im Image und führt sie anschließend im Non-root-Container aus; nur der Browser-Testbuild entsteht im tmpfs. Kein beschreibbares Quellcode-Mount vom Host. Ein Testlauf verändert weder lokale Quellen noch ein Host-Testverzeichnis. Der optionale Wrapper-Export schreibt ausschließlich erzeugte Screenshots nach `.tmp/desktop-screenshots/`, ohne der App Host-Zugriff zu geben.

Abhängigkeiten werden beim Image-Build mittels `cargo fetch --locked` und für das Frontend `npm ci --ignore-scripts` geladen; Build und Tests arbeiten anschließend offline mit den Lockfiles. Neue Versionen erfordern einen Image-Neubau. `Cargo.lock` und `apps/desktop/package-lock.json` sind versioniert. Die Docker-Buildstufe `dependency-lock` ist nur für eine bewusste Rust-Lockfile-Aktualisierung vorgesehen; normale Builds verwenden `dev` für CLI/TUI oder `desktop` für die zusätzliche GUI-Abnahme. Keine Docker-CLI im Container und keine Verbindung zu bestehenden Host-Diensten. SQLite ist über rusqlite eingebunden und benötigt keinen separaten Datenbankserver.

Playwright 1.65.1 einschließlich zugehörigem Chromium sowie tauri-driver 2.1.0 werden ausschließlich im Desktop-Image installiert. Native Linux-Tauri-Integration ist mit Xvfb und WebKitWebDriver geprüft. Die Browser-Tests verwenden einen gekennzeichneten Testadapter; sie ersetzen diesen nativen Nachweis nicht. Windows-Builds und Windows-Dateisystem-/Webview-Semantik sind weiterhin nicht validiert.

Stand nach Vorbereitung von Slice 5 am 23. November 2026: 117 Rust-Tests, acht Playwright-Tests, fünf echte Terminal-Prozesse, drei Berichtvergleichstests und native Linux-GUI erneut erfolgreich. Der portable Linux-Bericht ist mit `scripts/test-desktop.ps1 -ExportEvidence` exportierbar. Windows-GNU-Cross-Kompilierung und Clippy sind im zusätzlichen Docker-Ziel geprüft; `scripts/check-windows-cross.ps1` macht diese Prüfung wiederholbar. Die native Windows-Ausführung bleibt mangels Testziel offen. Es wurden keine Windows-Features aktiviert und keine Anwendung auf dem persönlichen Host ausgeführt. Workflow, zusätzliche Startsperren und Abnahmematrix: [ACCEPTANCE.md](ACCEPTANCE.md).

Der Desktop-Build prüft nun auch ESLint 10.15.0 mit typescript-eslint 8.73.0 und React-Hooks-Regeln. Deren stabiler Parser unterstützt TypeScript 7 noch nicht; der Projektcompiler wurde deshalb auf 6.0.3 festgelegt und vollständig erneut geprüft. Normale Builds behalten ihre Docker-Grenzen. Nur ein ausdrücklich gebauter Windows-Hosted-Test kann den getrennten run-spezifischen Testbereich verwenden; dies öffnet keine persönlichen Host-Verzeichnisse.

## Referenzen

- [Docker Compose Service-Konfiguration](https://docs.docker.com/reference/compose-file/services/)
- [Tauri 2: Systemvoraussetzungen](https://v2.tauri.app/start/prerequisites/)
- [Tauri: native WebDriver-Tests](https://v2.tauri.app/develop/tests/webdriver/)
- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
