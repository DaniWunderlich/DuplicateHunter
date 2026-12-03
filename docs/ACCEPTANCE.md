# V1-Abnahme und Plattformnachweise

Stand: 3. Dezember 2026. Maßgeblich bleiben die zehn Kriterien aus [SPEC Abschnitt 15](../doc/SPEC.md). **Der automatisierte V1-Nachweis ist innerhalb der synthetischen Testgrenzen vollständig erbracht.** Im [erfolgreichen CI-Lauf auf `a01bf36`](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47155471963) bestanden Linux, native Windows-Ausführung, unabhängiger Plattformberichtvergleich und `Required checks`. Reale USB-/NAS-Bestände, Installer und die reguläre Windows-Vorabversion mit nativer Ordnerauswahl/Pfadaktionen sind dadurch nicht zusätzlich praktisch abgenommen.

Der ursprüngliche Dokumentationsabgleich vom 3. Dezember erzeugte noch keine neuen Anwendungsläufe. Anschließend wurden E01–E06 auf Nutzerauftrag lokal umgesetzt und erneut unter Linux geprüft; die Ergänzung am Ende dieses Dokuments beschreibt diese Nachweise. Die zunächst vertagte Windows-Abnahme ist durch die anschließende Freigabe des privaten GitHub-Remotes und externer CI wieder aufgenommen. Der [erste Hosted-Lauf](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47140581639) auf `90c56eb` scheiterte an Windows-Laufwerkspräfixen in der Pfadprüfung und einem Vier-CPU-Limit auf dem Zwei-CPU-Linux-Runner. [PR #1](https://github.com/DaniWunderlich/DuplicateHunter/pull/1) korrigiert diese Befunde sowie plattformabhängige Testpfade. Ein gestarteter Folgelauf gilt noch nicht als bestandene Abnahme; historische Nachweise und die zehn V1-Kriterien bleiben erhalten. [CI-Konfiguration und PR-Ablauf](CI.md).

## Abnahmematrix

| Nr. | Kriterium | Linux-Nachweis | Windows-Nachweis |
|---|---|---|---|
| 1 | Dieselben Verzeichnisse scannen | Gemeinsamer künstlicher Zwei-Wurzel-Bestand einschließlich überlappender Wurzel, Unicode und Hardlink | Gemeinsamer nativer Abnahmetest bestanden; Windows-Bericht erzeugt und heruntergeladen |
| 2 | Identische Inhalte unabhängig vom Namen | Engine-, CLI- und GUI-Scans; `same_synthetic_tree_has_portable_metrics_sqlite_and_linked_analysis` | Gemeinsamer Test, native CLI und echter WebView2-Scan bestanden |
| 3 | Gruppen und Kennzahlen korrekt | Erwartete 9 Dateien, 26 B, 14 B Duplikatvolumen und 5 B theoretisches Einsparpotenzial im gemeinsamen Bestand; weitere Grenzfalltests | Dieselben Sollwerte im nativen Windows-Bericht; unabhängiger CI-Plattformvergleich bestanden |
| 4 | Interaktive GUI | Playwright plus native Tauri-/WebKit-Integration mit Scan, Gruppen, Treemap, Reveal und Abbruch | Echte Tauri-/WebView2-GUI mit Scan, Treemap, Gruppen, Reveal, Explorer und Abbruch bestanden; Screenshots gesichtet |
| 5 | Vergleichbare TUI | Tastatur-/Rendering-Tests und echte Linux-Pseudoterminals | Drei echte ConPTY-Abläufe einschließlich Konsolenmodus-Rücksetzung bestanden; gemeinsame Analyse-/Navigationslogik unter Windows geprüft |
| 6 | CLI-Scans und Ergebnisse | Prozess- und Report-Integrationstests mit Text/JSON und Deutsch/Englisch | Native Scan-/Report-Prozesse einschließlich Sharing-Verletzung, Sprachwahl und Schutzgrenzen bestanden |
| 7 | SQLite speichern und erneut anzeigen | Vollständiger Roundtrip einschließlich Analyse; Teil-/Abbruchstatus bleibt erhalten | Gemeinsame Roundtrip-Tests, CLI-/TUI-Neustart und nativer GUI-Reload bestanden |
| 8 | Kontrollierte Fehler und Abbrüche | Deterministische Änderungstests, Teilresultate, SIGINT, GUI-/TUI-Abbruch und SQLite | Windows-Share-Lock, Dateiänderungsprüfungen, ConPTY-Abbruch und nativer GUI-Abbruch bestanden |
| 9 | Automatisierte Kerntests | Bestehende Suiten plus gemeinsame Abnahmefälle und negativer Berichtvergleich | Windows-spezifische UTF-16-, Junction-, Langpfad-, Alias- und Zustandsgrenzen-Tests tatsächlich ausgeführt |
| 10 | Quellen nicht verändern/löschen | Engine-/CLI-Nachweise, verweigerte Schreibtests und unveränderte GUI-Dateinamen/Inhaltsprüfsummen | Gemeinsame Quellvergleiche, CLI-Prüfsummen, Hardlink-Schutz und GUI-Vorher-/Nachher-Vergleich einschließlich abgebrochenem Scan bestanden |

Die Matrix ist kein Release- oder CI-Erfolgsbadge. Windows-Dateisysteme, WebView2, Netzwerkfreigaben und externe Datenträger sind durch die Linux-Sandbox nicht automatisch validiert. Lizenz und Freigabe produktiver Host-Scans bleiben getrennte offene Entscheidungen.

## Gemeinsamer Testbestand

`crates/dh-data/tests/v1_acceptance.rs` erzeugt ausschließlich temporäre synthetische Dateien. Zwei getrennte Wurzeln enthalten umbenannte Kopien, einen Hardlink, leere Dateien, gleiche Größen mit verschiedenen Inhalten und Unicode-Namen. Der Test prüft Engine-Kennzahlen, Gruppenzugehörigkeit, SQLite-Roundtrip, alle drei Layoutmodi, kombinierte Filter, außenliegende Kopien, Dateireveal und unveränderte Quelldateien.

Mit `DUPLICATE_HUNTER_ACCEPTANCE_OUTPUT` schreibt genau dieser Test einen semantischen Bericht. Native Pfade, Scan-IDs, Zeitstempel und Layout-Rundungen werden nicht plattformübergreifend gleichgesetzt. `scripts/compare-platform-evidence.py` verlangt dagegen gleiche erwartete Dateigruppen und Kennzahlen sowie getrennte Kennzeichnungen `linux`/`windows`. Fehlende Berichte, zwei Linux-Berichte und abweichende Werte schlagen fehl. Die Herkunft ergibt sich aus den getrennten Hosted-Jobs und ihren Logs; die JSON-Datei allein ist keine signierte Herkunftsbescheinigung.

Linux-Bericht und Screenshots regulär erzeugen:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -ExportEvidence -ExportScreenshots
```

Die Anwendung erhält keinen Host-Mount. Der Wrapper liest ausschließlich erzeugte Nachweise aus seinem eigenen laufenden Wegwerfcontainer nach `.tmp/platform-evidence/linux.json` beziehungsweise `.tmp/desktop-screenshots/` und entfernt den Container anschließend.

## Windows-Prüfung

Der veröffentlichte Workflow [validate.yaml](../.github/workflows/validate.yaml) verwendet Linux-Docker und einen getrennten `windows-2025`-Job sowie einen abschließenden Berichtvergleich. Actions sind auf Commit-SHAs festgelegt, Berechtigungen auf `contents: read` begrenzt, Checkout-Zugangsdaten werden nicht persistiert und Berichte nur drei Tage aufbewahrt. Es gibt keine Release- oder Deployment-Schritte.

[GitHub-hosted Standardrunner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) bieten frische VMs. Das ist die vorgesehene Isolationsgrenze für Windows; persönliche Dateien oder Host-Laufwerke werden dort nicht eingebunden. Vor der GitHub-Freigabe war lokal festgestellt worden: Docker verwendet Linux-Container, Windows Sandbox ist nicht installiert und Hyper-V-Inventarisierung ist für den aktuellen Benutzer nicht freigegeben. Auch nach der Remote-Freigabe wurde deshalb weder eine Host-Installation aktiviert noch eine Windows-App lokal gestartet.

`scripts/test-windows-ci.ps1` verweigert persönliche Hosts und Self-hosted Runner bereits vor der Vorbereitung. Die zusätzliche Rust-Buildoption `hosted-windows-tests` ist standardmäßig aus. Nur diese Windows-Testvariante akzeptiert den Hosted-Kontext mit Run-ID, Attempt und Marker; Quellen liegen unter dem run-spezifischen `RUNNER_TEMP/duplicate-hunter-…/fixtures`, SQLite getrennt unter `state`. Normale Builds behalten ihre Docker-Startsperre. Diese Umgebungskontrollen sind zusätzliche Fehlbedienungssperren; die tatsächliche Isolation liefert die kurzlebige VM.

Der Windows-Ablauf baut zunächst die Standard-CLI und prüft ihre Startsperre, danach die ausdrücklich freigegebene Testvariante. Er prüft gemeinsame Rust-Funktionen, Windows-UTF-16-Namen einschließlich ungepaarter Surrogate, Junctions/Reparse-Wurzeln, überlappende/case-aliased Pfade, Hardlinks, Sharing-Verletzungen, CLI-Reports, ConPTY-Scans und die native Tauri-Anbindung. Der Microsoft-Treiber muss zum Build der tatsächlichen WebView2-Runtime passen. Der erste Hosted-Befund war Runtime 157 gegenüber vorinstalliertem Edge-Treiber 158; der passende Runtime-Treiber wird nun separat bereitgestellt. Die App startet mit eigenem WebView-Profil und Diagnoseausgabe, anschließend verbindet sich der Treiber über das [Microsoft-Attach-Verfahren](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webdriver). Voraussetzungen und Signaturprüfung: [CI.md](CI.md).

Im [Hosted-Lauf auf `c3093ae`](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47148737165) sind die Linux-Suite einschließlich regulärer nativer Anwendung sowie die Windows-Kerntests, SQLite-Abnahme, CLI und alle drei ConPTY-Fälle bestanden. Der Windows-GUI-Start scheiterte noch an `DevToolsActivePort`; deshalb ist dieser Lauf insgesamt fehlgeschlagen und kein erfolgreicher Plattformvergleich nachgewiesen. Das Attach-Verfahren wird im anschließenden PR-Lauf geprüft.

Im [Hosted-Lauf auf `b2eb504`](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47152121284) bestand der vollständige Windows-Job: 78 Rust-Tests, CLI, drei ConPTY-Fälle, nativer GUI-Scan/SQLite-Reload/Abbruch sowie Explorer-IPC, Statistiken, Dateisuche, Quellen und Spalten. Runtime und Microsoft-Treiber waren jeweils `157.0.4341.60`. Der Windows-Bericht und die beiden GUI-Screenshots wurden heruntergeladen und die Screenshots gesichtet. Linux bestand Rust und Browser, scheiterte aber an einer zurückgesetzten Proxy-Verbindung; der Gesamtlauf blieb rot. Die native Linux-Anbindung spricht deshalb anschließend direkt mit WebKitWebDriver statt über den HTTP-Proxy.

Bei der visuellen Windows-Prüfung wurde zudem ein E02-Fehler erkannt: `FileCompressionInfo` liefert für gewöhnliche Dateien deren logische Länge. Die Korrektur nutzt dort `FileStandardInfo.AllocationSize`, mit einem Windows-Regressionstest für eine nicht blockbündige Datei. Sparse-/komprimierte Dateien behalten ihre gesonderte Abfrage. Der erfolgreiche native Lauf dieser Korrektur und der zusätzliche GUI-Quellvergleich werden im Folgelauf geprüft.

## Erfolgreicher Gesamtlauf vom 3. Dezember 2026

[CI-Lauf 47155471963](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47155471963), Quellstand `a01bf36e59155d1eb37f04888580087790c981db`:

- `Workflow lint`, `Linux tests`, `Windows tests`, `Platform comparison` und `Required checks` erfolgreich.
- Linux: frischer vollständiger Docker-Build, Formatierung, Clippy, Frontend-Lint/Typprüfung/Build, 141 Rust-Tests, zwölf Browser-Tests, fünf echte Terminal-Prozesse, drei Berichtvergleichstests sowie native WebKit-GUI und reguläre native CLI/TUI/GUI einschließlich Ordnerauswahl, Neustart und Zwischenablage bestanden.
- Windows: 79 Rust-Tests einschließlich tatsächlicher UTF-16-/Langpfad-/Junction-/Alias-/Änderungs-/Zustandsgrenzen-Tests und neuer Allokationsregression bestanden. Native CLI, drei ConPTY-Fälle mit Konsolenwiederherstellung, Tauri-/WebView2-GUI mit Explorer, Scan, Reload und Abbruch erfolgreich. GUI-Dateinamen und Inhalte vor/nach dem Test identisch, einschließlich des großen Abbruchbestands. Runtime und signaturgeprüfter Treiber jeweils `157.0.4341.60`.
- Linux-/Windows-Berichte aus getrennten Jobs desselben Quellstands erfolgreich verglichen: jeweils neun Dateien, 26 logische Bytes, 14 Duplikatbytes und fünf Bytes theoretisches Einsparpotenzial; gleiche erwartete Gruppen. Physische Blockbelegung und native Pfadkodierung werden nicht künstlich gleichgesetzt.
- Beide Berichte und die Windows-GUI-Screenshots wurden nach `.tmp/ci-47155471963/` heruntergeladen; Windows-Screenshots gesichtet. Die korrigierte Belegung wird getrennt von der logischen Größe angezeigt. Actions-Artefakte bleiben drei Tage verfügbar; Ablauf und Berechtigungen siehe [CI.md](CI.md).

Die V1-Matrix ist damit automatisiert belegt; dies ist keine Freigabe schreibender Bereinigung, kein Installer-/Release-Nachweis und kein Test persönlicher Dateien. Native Windows-Kompression/Sparse-Spezialfälle, reale externe Datenträger/NAS, reguläre Windows-Ordnerdialoge/Pfadaktionen und Wayland-Zwischenablage bleiben eigene Praxisgrenzen.

TUI-Start und -Ende werden innerhalb einer echten ConPTY-Konsole ausgeführt. Ein vorgeschalteter Testprozess vergleicht die Windows-Eingabe- und Ausgabemodi vor/nach dem TUI-Lauf. Die TUI sichert diese Modi vor Crossterm und setzt sie nach allen abschließenden Terminalbefehlen zurück; damit bleibt auch eine von Crossterm aktivierte VT-Ausgabeverarbeitung nicht unbeabsichtigt zurück.

Die Standard-Linux-Grenzen gelten unverändert. Für Windows werden gewöhnliche und verbatim kodierte Pfade auf dieselbe zugelassene Testwurzel bezogen; kanonische Eltern werden gegen die kanonische Zustandswurzel geprüft. Datenbankziele mit mehreren Hardlinks werden auf beiden Plattformen abgewiesen.

## Lokal mögliche Cross-Prüfung

Die ergänzte [native Vorabversion](NATIVE_PREVIEW.md) ist unter Linux inzwischen ebenfalls als reguläre Anwendung mit dauerhaftem, gemeinsamem Reportpfad und nativer Ordnerauswahl geprüft. Windows-Nachweise werden über die inzwischen freigegebene Hosted-CI ergänzt.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/check-windows-cross.ps1
```

Der Docker-Target `windows-cross-check` installiert MinGW und das Rust-Ziel `x86_64-pc-windows-gnu` ausschließlich im Image. Engine, Anwendungslogik, SQLite, Runtime und CLI einschließlich ihrer Windows-Testquellen werden kompiliert und mit Clippy geprüft. Dabei wird kein Windows-Programm ausgeführt. Der native GUI-Build mit MSVC und WebView2 bleibt Aufgabe des Hosted-Windows-Jobs.

Die Cross-Prüfung berücksichtigt jetzt zusätzlich die reguläre CLI-Variante mit `native-app`. Der bislang fehlende Windows-Iconpfad wurde mit einem ICO des bestehenden PNG-Bilds vervollständigt. Ein vorbereiteter lokaler MSVC-Build ersetzt die noch fehlende isolierte Windows-Ausführung nicht.

## Historischer Prüfstand vor dem GitHub-Bootstrap

- Frontend-Linting, TypeScript-Typprüfung und Vite-Build im Container erfolgreich. ESLint 10.15.0, typescript-eslint 8.73.0 und React-Hooks-Prüfungen sind gepinnt. TypeScript wurde auf 6.0.3 festgelegt, weil die stabile Linterversion den vorherigen Compiler 7.0.2 noch nicht unterstützt; Peer-Abhängigkeiten werden nicht erzwungen.
- Windows-GNU-Cross-Kompilierung und Clippy für die oben genannten Crates erfolgreich, einschließlich Windows-spezifischer Testquellen. Eine Windows-spezifische Clippy-Meldung zur UTF-16-Konvertierung wurde behoben.
- Workflow mit Actionlint 1.7.12 statisch erfolgreich geprüft. PowerShell-Syntax geprüft; die Windows-CI-Hülle hat diesen persönlichen Host vor Setup oder App-Start abgewiesen.
- Regulärer Docker-Build mit Frontend-Linting, Typprüfung, Rust-Formatierung und Clippy erfolgreich. Anschließend 117 Rust-Tests (21 Analyse, 20 Engine, 11 SQLite/Abnahme, 12 Layout, 24 CLI, 19 TUI, 10 Desktop), acht Playwright-Tests, fünf echte Terminal-Prozesse, drei negative/positive Berichtvergleichstests und native Linux-Tauri-/WebKit-Integration erfolgreich. Der Linux-Bericht wurde exportiert; Testdateinamen und -inhalte blieben unverändert. Docker-Inspect bestätigt weiterhin keine Host-Mounts, persistenten Volumes, Ports oder Runtime-Netzwerk. Eigene Testcontainer entfernt.
- Native Windows-Ausführung, MSVC-/WebView2-Abnahme, ConPTY-Lauf und plattformübergreifender Berichtvergleich: **noch ausstehend**. Workflow noch nicht veröffentlicht oder ausgeführt; keine externe CI als erfolgreich ausgewiesen.

Ergänzung vom 23. November 2026 auf `feature/native-preview`: 120 Rust-Tests (21 Analyse, 21 Engine, 11 SQLite/Abnahme, zwei Runtime, 12 Layout, 24 CLI, 19 TUI, zehn Desktop), acht Browser-Tests, fünf Terminal-Prozessprüfungen, drei Berichtvergleichstests und native Linux-GUI erfolgreich. Separat sind reguläre CLI-/TUI-/GUI-Abläufe einschließlich nativer GTK-Ordnerauswahl, Abbrechen der Auswahl, Neustart, gemeinsamem Reportzugriff und unveränderten Quellen bestanden. Die Tests liefen weiterhin ohne Host-Mounts, Runtime-Netzwerk oder Ports. Aktuelle Quellen und geprüfte Build-Eingaben wurden per SHA256 abgeglichen; vorhandene Container-Buildartefakte wurden wiederverwendet und geänderte Tests neu kompiliert. Linux-Binaries exportiert und CLI-Hilfe in Ubuntu-WSL ausgeführt. WebKitGTK 4.1 samt notwendigen Abhängigkeiten wurde danach auf ausdrücklichen Nutzerwunsch in Ubuntu-WSL installiert; `ldd` findet alle GUI-Bibliotheken und WSLg ist verfügbar. Ein GUI-Start unter WSL und die native Windows-Abnahme bleiben separat offen.

## E01–E06: lokale Erweiterungsprüfung vom 3. Dezember 2026

Für diese Erweiterungsprüfung hatte der Nutzer „Vorerst lokal weiterarbeiten; Windows-Abnahme offen lassen“ gewählt. Bei diesem damaligen Prüfschritt wurden kein Remote angelegt, kein Code veröffentlicht, keine externe CI gestartet und keine persönlichen Laufwerke oder NAS-Freigaben getestet. Die anschließende GitHub-Freigabe ist oben getrennt dokumentiert.

- **141 Rust-Tests erfolgreich:** 27 Analyse/Explorer einschließlich Glob-Semantik, 26 Engine/Quellen/Blockbelegungs-Tests, zwölf SQLite-/Abnahmefälle einschließlich Legacy-Migration, vier Runtime-Tests, zwölf Layout-, 27 CLI-, 22 TUI- und elf Desktop-Rust-Tests. Neue Fälle prüfen insbesondere Sparse-Dateien, physische Hardlink-Zählung, Hash-Mindestgröße, Ausschlüsse, Quellwechsel, Offline-Dateisuche, unbekannte Blockwerte, Statistikgrenzen, native Pfadkodierung und erhaltene TUI-Filter.
- **Zwölf Playwright-Tests erfolgreich:** bisherige acht Abläufe plus Quellen/Scanoptionen, allgemeine Dateisuche mit erhaltenem Entwurf, Baum/Rangliste/Statistik-Drill-down/gemeinsame Spalten und schmale englische Hellansicht. Die fünfte Navigationsschaltfläche wird mobil passend umgebrochen. Screenshots der neuen Ansichten wurden gesichtet.
- **Fünf echte Linux-TUI-Prozessfälle und drei Berichtvergleichstests erfolgreich.** Der Linux-Abnahmebericht wurde als `.tmp/platform-evidence/linux-storage.json` exportiert. Es ist weiterhin kein Windows-Gegenbericht vorhanden.
- **Native Linux-Tauri-/WebKit-Integration erfolgreich:** zusätzlich zu den bisherigen Abläufen neue Explorer-Kommandos, echte Exploreransicht, Statistik-Drill-down zur Dateisuche, Quellenübersicht und gemeinsame Spalten. Vorher-/Nachher-Prüfsummen und Dateinamen des künstlichen Bestands blieben gleich.
- **Reguläre native Linux-Variante erfolgreich:** CLI-/TUI-Neustart und gemeinsame Reports, native GTK-Ordnerauswahl samt Abbruch, neue Explorer-GUI und echte X11-Zwischenablage. Der Dateimanager-Adapter wurde mit einem aufzeichnenden Testprogramm auf genau ein Elternordnerargument geprüft; es wurde kein persönlicher Dateimanager geöffnet. Eine unterstützende FileManager1-Desktop-Sitzung wurde nicht praktisch simuliert. Quellen blieben unverändert.
- Formatierung, Clippy mit allen Features, Frontend-Linting, TypeScript und Vite-Build erfolgreich. Die Prüfung verwendet vorhandene fest versionierte Toolchain-/Abhängigkeitsimages und neu kompilierte Quellen. **85 aktuelle Build-Eingaben wurden per SHA256 bytegenau mit dem geprüften Container verglichen.** Frontend-Assets wurden vor dem Tauri-Build erstellt.
- Windows-GNU-Cross-Kompilierung und Clippy einschließlich der neuen Windows-API-Zweige und Langpfad-Testquellen erfolgreich. Kein Windows-Programm wurde dabei ausgeführt; MSVC/WebView2/ConPTY bleiben offen.
- Die geprüften Linux-Binaries wurden nach `.tmp/native-preview/linux` exportiert, einschließlich neuer SHA256-Liste. Die vorherige Ausgabe und ihr Image sind unter separaten lokalen `before-e01-e06`-Namen erhalten. Kein Host-App-Start; die 85 Build-Eingaben stimmen auch mit dem nativen Image überein.

Die Wegwerfcontainer liefen als UID 10001, mit schreibgeschütztem Root-Dateisystem, verworfenen Capabilities und `no-new-privileges`, ohne Host-Mounts, persistente Volumes, Ports oder Runtime-Netzwerk. Eigene Container wurden anschließend entfernt. Testlogs und Screenshots liegen ausschließlich ignoriert unter `.tmp/storage-*`.

Die [Featurematrix](FEATURE_AUDIT.md), der [Slice-Plan](FEATURE_ROADMAP.md) und die [Bedienung von E01–E06](STORAGE_EXPLORER.md) unterscheiden umgesetzten Code, Linux-Nachweise und verbleibende Plattformgrenzen. SQLite-Blockmetadaten sind keine Garantie freigebbarer Dateisystemblöcke. Reale USB-/NAS-Fehlerfälle, native Windows-Kompression und Wayland-Zwischenablage sind damit nicht praktisch abgenommen.
