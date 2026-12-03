# Desktop-GUI

Die Desktop-Anwendung unter `apps/desktop` verwendet Tauri 2, React, TypeScript und Vite. Scan, Persistenz, Filter, Verzeichniskennzahlen und Treemap-Layout stammen aus denselben Rust-Diensten wie CLI und TUI. Deutsch ist Standard; Englisch ist in der Kopfzeile und in den Einstellungen auswählbar.

## Bedienung

- **Scan:** ein vollständiger Container-Pfad pro Zeile, Scan starten, laufenden Vorgang abbrechen oder zuletzt gespeichertes Ergebnis laden. Worker und gleichzeitig geöffnete Dateien lassen sich in den Einstellungen begrenzen. Ein abgebrochener Scan wird als solcher gespeichert und bleibt analysierbar.
- **Treemap:** Fläche nach Speicherverbrauch, Duplikatvolumen oder Dateianzahl; Farbe nach Duplikatanteil. Klick oder Enter auf Verzeichnisse öffnet sie, Breadcrumbs und Zurück wechseln den Bereich. Tooltip und Details zeigen den Kontext. Nullgewichte bleiben über die Eintragsliste erreichbar; sehr kleine Flächen können als „Weitere“ geöffnet werden.
- **Duplikate:** Suche nach Name/Pfad, Mindestgröße als exakte Bytezahl, Endung, Verzeichnis und Sortierung. Der Endungsfilter `-` steht für Dateien ohne Endung. Eine Datei muss die kombinierten Gruppenfilter erfüllen; anschließend bleiben alle Fundorte ihrer Gruppe sichtbar. Außenliegende Kopien werden gekennzeichnet und können in der Treemap aufgedeckt werden.
- **Einstellungen:** Deutsch/Englisch, Hell/Dunkel, 1–64 Worker und 1–256 gleichzeitig geöffnete Dateien. Sprache und Darstellung gelten sofort; Grenzen gelten für den nächsten Scan. Einstellungen werden im lokalen Webview-Speicher gespeichert, keine Scanquellen verändert.

Gespeicherte Reports werden ohne erneuten Zugriff auf ihre Quelldateien analysiert. Ein neuer Scan verwendet keine gespeicherten Hashes als Cache. Filter, Verzeichnis und Dateiauswahl bleiben beim erneuten Scan soweit vorhanden erhalten; Dateiauswahl wird anhand des nativen Pfads wiedergefunden. Fehlgeschlagene Jobs verdrängen die bisherige Analyse nicht.

Das Einsparpotenzial berücksichtigt erkannte Hardlinks und ist kein Maß tatsächlich freigebbarer Blöcke. Unvollständige Ergebnisse beziehungsweise unbekannte Identitäten werden ausgewiesen. BLAKE3-Gleichheit ist hashbasierte Verifikation, kein byteweiser Nachvergleich.

## Sandbox und Architektur

Auch die GUI verweigert den Start außerhalb der Docker-Entwicklungsumgebung, bevor Tauri eigenen Anwendungsspeicher anlegt. Scanquellen bleiben auf `/opt/fixtures` und `/workspace/fixtures` beschränkt; SQLite liegt getrennt unter `/workspace/state/desktop.sqlite`. Keine Datei-, Shell-, HTTP- oder Dialog-Plugins werden freigegeben. Die Haupt-Webview erhält nur die benötigten Event-Listener-Rechte. Eine CSP begrenzt Ressourcen auf lokale App-Inhalte und Tauri-IPC.

Diese Grenzen gelten für den Standardbuild. Die [native Vorabversion](NATIVE_PREVIEW.md) wird ausdrücklich mit `native-app` gebaut: native Ordnerauswahl über einen Rust-Adapter des [Tauri-Dialog-Plugins](https://v2.tauri.app/plugin/dialog/), leere Scanvorgabe und eine mit CLI/TUI geteilte `scans.sqlite`. Webview-Daten liegen neben den Reports unter `DuplicateHunter/webview`, sodass sie ebenfalls vom Scan ausgeschlossen sind. Das Fenster wird aus seiner Konfiguration im Rust-Setup angelegt; die native Datenablage wird vorher geprüft. Es werden keine allgemeinen Datei-, Shell- oder Dialog-Kommandorechte für JavaScript ergänzt.

`dh-runtime` enthält die zuvor in der Terminalanwendung liegenden Sandbox-Prüfungen, Sprachbasis und Hintergrundjobs. TUI und GUI verwenden diesen gemeinsamen Code. `Controller` im Desktop-Rust-Adapter verwaltet eine Analyse und höchstens einen Job. Tauri-Kommandos führen blockierende Zustandsarbeit über `spawn_blocking` aus; Scans, SQLite und Indexvorbereitung laufen im bestehenden Hintergrundjob. Ein separater Fortschritts-Pump sendet höchstens ungefähr alle 80 ms einen zusammengefassten Status. Die Oberfläche bleibt während des Scans navigierbar.

Abschlussrevisionen lösen das Laden der gemeinsamen View-Modelle aus. React rendert ausschließlich die von Rust gelieferten Rechtecke und Gruppen. IPC überträgt ganzzahlige IDs, Dateigrößen und Zähler als Dezimalstrings, damit JavaScript u64-Werte nicht rundet; Layoutkoordinaten bleiben Fließkommazahlen. Eingabefehler verändern keine gültigen Filter. Bei Schließen des Fensters während eines Jobs wird dessen Abbruch angefordert und vor dem tatsächlichen Schließen auf den Abschluss gewartet. Betriebssystem-I/O und begonnene Speicherung bleiben kooperativ, nicht hart unterbrechbar.

## Automatisierte Prüfung

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1
```

Der zusätzliche Docker-Build-Target `desktop` enthält feste npm-/Cargo-Lockfiles, Playwright Chromium, `tauri-driver` und WebKitWebDriver. Das CLI-/TUI-Image bleibt separat verwendbar. Ein frischer Build benötigt Netzwerk für Abhängigkeitsdownloads; die Anwendungstests laufen ohne Runtime-Netzwerk und ohne veröffentlichte Ports.

Rust-Tests werden im Image offline kompiliert und gelintet. Ihre von Cargo gemeldeten Testprogramme laufen anschließend als UID 10001 im unveränderlichen Container mit künstlichen Daten. Dadurch benötigen die GTK-Test-Builds keinen großen beschreibbaren Buildbereich zur Laufzeit. `scripts/test.ps1` prüft weiterhin CLI/TUI und die gemeinsame Basis; `scripts/test-desktop.ps1` deckt zusätzlich den gesamten Rust-Workspace und die GUI ab.

Der Testlauf unterscheidet zwei Nachweise:

1. **Playwright/Chromium:** React-Interaktionen und Screenshots mit einem sichtbar gekennzeichneten Browser-Testadapter. Ein ausschließlich für Tests gebauter lokaler Stdio-Harness ruft denselben Rust-Controller auf. Der HTTP-Testserver bindet nur an Container-Loopback und existiert ausschließlich im Testprojekt. Der normale Vite-Build enthält weder diesen Adapter noch seinen Endpunkt.
2. **Native Linux-Integration:** die kompilierte Tauri-Anwendung unter Xvfb mit `tauri-driver` und WebKitWebDriver. Echte IPC, Scans, SQLite, Treemap-/Gruppennavigation, Dateireveal, Abbruch und verweigerte Host-/Plugin-Zugriffe werden separat geprüft. Dieser Nachweis kann durch einen Browser-Test nicht ersetzt werden.

WebKit verwendet für diese Non-root-Containerprüfung Software-Rendering und deaktiviert seinen zusätzlichen Prozess-Sandboxmechanismus, weil die äußere Docker-Sandbox keine dafür benötigten Privilegien erhält. Die äußeren Grenzen bleiben bestehen: alle Capabilities entfernt, `no-new-privileges`, kein Netzwerk, keine Host-Mounts, keine persistenten Volumes, unveränderliches Root-Dateisystem und nur tmpfs-Arbeitsdaten. Dies ist keine Freigabe für eine Ausführung der Anwendung auf dem Host.

Optional lassen sich ausschließlich die erzeugten Screenshots in das ignorierte Projektverzeichnis kopieren:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -SkipBuild -ExportScreenshots
```

`-SkipBuild` setzt ein bereits mit den aktuellen Quellen gebautes Desktop-Image voraus. Für den Export bleibt der eindeutige Testcontainer bis zum Kopieren aktiv; danach wird er einschließlich seiner temporären Daten entfernt. Die App erhält dabei keinen Host-Mount. Ausgabe: `.tmp/desktop-screenshots/`.

Am 22. November 2026 wurde der reguläre Desktop-Docker-Build einschließlich `npm ci`, TypeScript-Prüfung, Vite-Build, `cargo fmt`, Offline-Kompilierung und Clippy ohne Warnungen erfolgreich ausgeführt. Festgeschriebene direkte Versionen: Tauri 2.12.7, Tauri-Build 2.7.6, Tauri-JS-API 2.12.5, React 19.3.1, TypeScript 7.0.2, Vite 8.3.8, Playwright 1.65.1 und tauri-driver 2.1.0. Die bestehenden Rust-Pins bleiben in den Workspace-Manifesten festgelegt; beide Lockfiles sind versioniert.

In der anschließenden Non-root-Sandbox bestanden **115 Rust-Tests** (21 Analyse, 20 Engine, 9 SQLite, 12 Layout, 24 CLI, 19 TUI, 10 Desktop), **acht Playwright-Tests**, **fünf Pseudoterminal-Prozesse** und der separate native Tauri-/WebKit-Ablauf. Tastaturzugriff auf „Weitere“, erhaltene Filter, außenliegende Kopien, alle Modi, Nullgewichte, ungültige Werte, Sprach-/Darstellungspräferenzen, schmale Ansicht, Scanabbruch, Wiederholungsscans und kontrolliertes Fensterschließen sind abgedeckt. Der native Ablauf verifiziert zusätzlich echte IPC, SQLite-Laden und verweigerte Host-/Filesystem-Plugin-Zugriffe.

Namen und SHA-256-Inhaltswerte des künstlichen GUI-Testbestands sind nach Browser- und nativen Scans unverändert. Docker-Inspect bestätigt die oben genannten Grenzen. Sechs erzeugte Screenshots für Treemap, ausgewählte Datei, Duplikatliste, schmale Ansicht, helles Design und native Tauri-Anwendung wurden exportiert und gesichtet. Die eigenen Testcontainer wurden entfernt.

Native Windows-Builds und Windows-Dateisystem-/Webview-Tests gehören zum folgenden Plattform-Slice. Es gibt weiterhin keine veröffentlichte Desktop-Version, CI oder konfigurierte Remote-Integration.

Ergänzung vom 23. November 2026: Die Linux-Abnahme umfasst inzwischen 117 Rust-Tests und drei zusätzliche Berichtvergleichstests; Browser-, Terminal- und native GUI-Prüfungen bleiben erfolgreich. Frontend-Linting ist hinzugekommen; TypeScript ist dafür kompatibel auf 6.0.3 festgelegt. Die GUI bezieht den zulässigen Standardpfad jetzt vom Rust-Backend. Windows-CI und native Tests sind konkret vorbereitet, aber noch nicht ausgeführt. Aktueller Stand: [V1-Abnahme](ACCEPTANCE.md).

## Referenzen

- [Tauri: Rust-Kommandos](https://v2.tauri.app/develop/calling-rust/)
- [Tauri: Events](https://v2.tauri.app/develop/calling-frontend/)
- [Tauri: WebDriver manuell einrichten](https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- [Playwright: Docker](https://playwright.dev/docs/docker)

## Ergänzung E01–E06 vom 3. Dezember 2026

Die zusätzliche Ansicht **Speicherexplorer** bietet Baum, Verzeichnisliste, größte Dateien, allgemeine Dateisuche sowie Typ-/Endungs-/Altersstatistiken mit Drill-down. Das Scanformular ergänzt Quellenwahl, Ausschlüsse, Hash-Mindestgröße und Hardlink-Alias-Option. Dateizeilen bieten native Pfadaktionen. Die gemeinsame Explorer-Logik liegt in Rust; Spaltenpräferenzen werden in eigener geschützter SQLite-Ablage mit CLI/TUI geteilt. Die mobile Navigation berücksichtigt jetzt fünf Ansichten.

Bedienung, Datenvertrag und Grenzen: [Speicherexplorer E01–E06](STORAGE_EXPLORER.md). Aktuelle Nachweise: [ACCEPTANCE.md](ACCEPTANCE.md).
