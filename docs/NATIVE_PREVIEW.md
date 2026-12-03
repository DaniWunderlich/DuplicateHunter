# Native Vorabversion

Die reguläre Anwendung wird ausdrücklich mit dem Cargo-Feature `native-app` gebaut. CLI, TUI und GUI verwenden dieselbe Engine und dieselbe Datenbank. Standardbuilds ohne dieses Feature bleiben auf die Docker-Testumgebung begrenzt. `hosted-windows-tests` ist weiterhin eine gesonderte, eingeschränkte Windows-Testvariante; sie hat auf Windows Vorrang, falls beide Features gewählt werden.

## Daten und Bedienung

- Windows: `%LOCALAPPDATA%\DuplicateHunter\scans.sqlite`.
- Linux: `$XDG_DATA_HOME/DuplicateHunter/scans.sqlite`, ersatzweise `$HOME/.local/share/DuplicateHunter/scans.sqlite`.
- Alle drei Oberflächen verwenden diesen Reportpfad. Die GUI lädt den letzten Scan; die CLI kann ältere Ergebnisse mit `report --id <scan-id>` öffnen.
- In der GUI mehrere **Ordner hinzufügen** oder vollständige Pfade zeilenweise eingeben. Die Ordnerauswahl ergänzt vorhandene Eingaben; Abbrechen lässt sie stehen. Ein Scan startet erst mit **Scan starten**.
- Anwendungsdaten unter `DuplicateHunter` werden von der Dateierfassung ausgeschlossen, auch wenn ein übergeordnetes Verzeichnis gescannt wird. Dieser Bereich selbst ist keine zulässige Scanwurzel. Die GUI zeigt den Reportpfad an.
- `--database` bleibt auf diesen Anwendungsdatenbereich beschränkt. Andere vorhandene Dateien werden nicht als Datenbank geöffnet. Symlinks/Reparse-Pfade und Datenbankdateien mit mehreren Hardlinks werden abgewiesen.
- Scanquellen bleiben ausschließlich lesbar geöffnet. Es gibt keine Bereinigungsfunktion, keinen Hash-Cache und keine Netzwerkdienste.

## Linux aus Docker bauen

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/build-native.ps1 -Platform Linux
```

Das Skript baut im festgelegten Docker-Toolchain-Image und exportiert zwei Linux-Binaries und SHA256-Prüfsummen nach `.tmp/native-preview/linux/`. Es startet keine Anwendung und benötigt keine Rust-/Node-Installation auf dem Host. Die Vorabversion ist ein Debug-Build, kein Installer oder Release.

Mit `-SkipBuild` wird ein bereits mit den aktuellen Quellen gebautes Image ausschließlich exportiert. Ein älteres Image aktualisiert sich dadurch nicht selbst.

In einer passenden Linux-Installation beziehungsweise WSL-Distribution können diese Dateien verwendet werden. WSL baut und startet Linux-Programme; die Dateien sind keine Windows-EXEs. Die GUI braucht eine grafische Sitzung (unter WSL WSLg) und die Tauri-Systembibliotheken, insbesondere WebKitGTK 4.1 und GTK 3. Die Container enthalten diese Bibliotheken bereits. Auf dem Host werden keine Bibliotheken automatisch installiert.

Im Linux-Terminal, aus dem exportierten Verzeichnis:

```bash
chmod +x dphunt duplicate-hunter-desktop
./duplicate-hunter-desktop
./dphunt scan /vollstaendiger/pfad/zum/testbestand
./dphunt report --format json
./dphunt tui
```

Zunächst einen selbst angelegten künstlichen Testbestand verwenden. Auf neue Scans folgen dauerhaft gespeicherte Reports; das Entfernen eines Docker-Testcontainers löscht diese regulären Linux-Anwendungsdaten nicht.

## Windows-Build vorbereiten

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/build-native.ps1 -Platform Windows
```

Dieser Build braucht vorhandene Visual-Studio-C++-Buildwerkzeuge und das Windows SDK, Rust 1.100.0 für `x86_64-pc-windows-msvc` sowie Node 26.13.0. Das Skript prüft die Toolchain, baut Frontend und Rust mit Lockfiles und kopiert die Release-EXEs nach `.tmp/native-preview/windows/`. Es installiert keine Host-Werkzeuge und führt die EXEs nicht aus. Die GUI setzt eine installierte WebView2-Runtime voraus. Ein WSL-Build ersetzt diesen Windows-Build nicht.

Der Windows-Preflight prüft die bereits installierte Rustup-Toolchain und setzt einen expliziten Override, damit die Projektdatei keine Komponenten automatisch nachinstalliert. Das zuvor fehlende Windows-Icon ist als ICO mit dem unveränderten vorhandenen PNG-Bild ergänzt.

## Isolierte Prüfung

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -NativePreview -ExportScreenshots
```

Der erste Lauf prüft den vorhandenen Workspace und die begrenzte Entwicklungsvariante. Der zweite prüft die reguläre Variante ohne Sandbox-Umgebungsflag, weiterhin in einem kurzlebigen Non-root-Container ohne Host-Mounts, Netzwerk oder veröffentlichte Ports. Nur künstliche Dateien unter dem tmpfs werden gescannt. Screenshots liegen anschließend in `.tmp/native-screenshots/`.

Die regulären Prozessprüfungen decken Reports nach Neustart, ältere Scan-IDs, fehlende Quellen, den Ausschluss aktiver Anwendungsdaten und Hardlink-Schutz ab. Der native Tauri-Ablauf prüft Ordnerauswahl, Scans außerhalb der Entwicklungs-Allowlist, gemeinsame GUI-/CLI-Reports und erneutes Laden nach einem GUI-Neustart. Diese Linux-Prüfung ersetzt keine Windows-/WebView2-Abnahme.

Seit dem 3. Dezember sind das private GitHub-Remote und externe CI ausdrücklich freigegeben. Der Erstpush ist erfolgt; weitere Änderungen folgen über PRs mit Squash-Merge. [CI und Beitragsworkflow](CI.md) sowie [Abnahmematrix](ACCEPTANCE.md) dokumentieren tatsächliche Hosted-Läufe und verbleibende Plattformgrenzen. Installer und Lizenzentscheidung bleiben offen.

Die Hosted-Windows-Testvariante hat inzwischen MSVC-, CLI-/ConPTY- und echte WebView2-GUI-Prüfungen samt Plattformberichtvergleich bestanden. Sie ist von der hier beschriebenen regulären `native-app`-Variante zu unterscheiden: Deren Windows-Ordnerauswahl und native Dateimanager-/Zwischenablageaktionen wurden nicht separat praktisch ausgeführt. Die reguläre Linux-Variante ist einschließlich Ordnerauswahl, Neustart und Zwischenablage geprüft.

## Geprüfter Stand am 23. November 2026

120 Rust-Tests, acht Browser-Tests, fünf bestehende Terminal-Prozessprüfungen, drei Berichtvergleichstests und die native Linux-GUI-Prüfung sind erfolgreich. Zusätzlich sind die regulären CLI-Prozessprüfungen, zwei echte TUI-Prozesse (Scan/Neustart), echte GTK-Ordnerauswahl einschließlich Abbrechen, gemeinsame GUI-/CLI-Reports, GUI-Neustart und Quellvergleich bestanden. Der Xvfb-Test fokussiert nur eingeblendete GTK-Dialoge und verwendet die feste virtuelle Bildschirmgeometrie. Beide WebDriver-Ports werden vor dem Test abgewartet.

Die aktuellen Quellen wurden mit den geprüften Build-Eingaben per SHA256 abgeglichen. Für die abschließenden Wiederholungen wurden vorhandene Container-Buildartefakte wiederverwendet und die geänderten Tests neu kompiliert. Windows-GNU-Cross-Kompilierung und Clippy sind sowohl für die eingeschränkte Hosted-Testvariante als auch für die reguläre CLI-Variante erfolgreich; das ist kein MSVC-/WebView2-Ausführungsnachweis.

Linux-Binaries und Prüfsummen sind exportiert; `dphunt --help` wurde erfolgreich in Ubuntu 24.04 unter WSL ausgeführt, ohne Scan oder Datenbankzugriff. Nach ausdrücklicher Nutzerfreigabe wurde dort `libwebkit2gtk-4.1-0` samt notwendigen Abhängigkeiten installiert: WebKitGTK/JavaScriptCoreGTK 2.52.6 und libsoup 3.4.4. `ldd` findet jetzt alle GUI-Bibliotheken; WSLg stellt `DISPLAY=:0` und `WAYLAND_DISPLAY=wayland-0` bereit. Eine GUI-Ausführung unter WSL wurde damit noch nicht geprüft. Der Windows-Preflight verweigert den Build wegen fehlendem Rustup, bevor Abhängigkeiten installiert oder Anwendungen gestartet werden.

Die exportierte GUI aus PowerShell über WSLg starten:

```powershell
wsl -d Ubuntu -- /mnt/c/Develop/WIP/Duplicate-Hunter/.tmp/native-preview/linux/duplicate-hunter-desktop
```

## Ergänzung E01–E06 vom 3. Dezember 2026

Die aktualisierte Linux-Vorabversion enthält Quellenübersicht, Blockbelegung, neue Scanoptionen, Speicherexplorer, Statistiken und allgemeine Dateisuche. Für native Pfadaktionen benötigt Linux einen Dateimanager, `xdg-utils` und je nach Sitzung `xclip` oder `wl-clipboard`; gezielte Dateiauswahl verwendet optional `gdbus`/FileManager1 mit Elternordner-Fallback. Diese Werkzeuge wurden ausschließlich im Docker-Testimage ergänzt, nicht in der persönlichen WSL-Installation. Windows-Laufnachweise werden in der [Abnahmematrix](ACCEPTANCE.md) geführt.

Die aktuellen geprüften Linux-Binaries sind erneut nach `.tmp/native-preview/linux` exportiert; `SHA256SUMS.txt` gehört zu diesem Stand. Die vorherigen Dateien liegen separat unter `.tmp/native-preview/linux-before-e01-e06-*`, das bisherige Image bleibt mit entsprechendem Backup-Tag erhalten. Die dokumentierten Startpfade bleiben gleich; auf dem Host wurde die Anwendung bei dieser Prüfung nicht gestartet.

Bedienung, Datenvertrag und Grenzen: [Speicherexplorer E01–E06](STORAGE_EXPLORER.md). Aktuelle Nachweise: [ACCEPTANCE.md](ACCEPTANCE.md).
