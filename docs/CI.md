# GitHub-CI und Beitragsworkflow

Stand: 3. Dezember 2026. Repository: [DaniWunderlich/DuplicateHunter](https://github.com/DaniWunderlich/DuplicateHunter). Der Nutzer hat den ersten Push nach `main` und externe GitHub-Actions-Läufe ausdrücklich freigegeben. Nach diesem Bootstrap folgen Änderungen über Feature-/Fix-Branches und Pull Requests mit Squash-Merge.

Erfolgreicher vollständiger Linux-/Windows-Lauf mit unabhängigen Plattformberichten und Gesamtcheck: [47155471963 auf `a01bf36`](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47155471963). Die ersten Hosted-Läufe deckten Windows-Präfix-, Allokations-, Runner-CPU- und WebDriver-Probleme auf; deren Korrekturen und die tatsächlichen Nachweise stehen in [ACCEPTANCE.md](ACCEPTANCE.md).

## Auslöser und Prüfungen

[validate.yaml](../.github/workflows/validate.yaml) startet bei Pull Requests nach `main`, bei Pushes auf `main` und manuell über `workflow_dispatch`. Reine Feature-Branch-Pushes ohne Pull Request lösen keinen zweiten identischen Lauf aus. Ein neuer Stand desselben PRs ersetzt einen älteren noch laufenden Durchlauf.

| Check | Inhalt |
|---|---|
| `Workflow lint` | Actionlint 1.7.12 im per Digest festgelegten Wegwerfcontainer. |
| `Linux tests` | Vollständiger Docker-Build mit Formatierung, Clippy, Frontend-Linting/Typprüfung, Rust-/Browser-/Terminaltests und nativer Tauri-/WebKit-Integration. Zusätzlich reguläre native CLI/TUI/GUI mit Ordnerauswahl, gemeinsamen Reports und Pfadaktionen. |
| `Windows tests` | Native Rust-/Dateisystemtests, CLI, echte ConPTY-Prozesse und Tauri/WebView2 auf einer kurzlebigen `windows-2025`-VM. |
| `Platform comparison` | Vergleich unabhängig erzeugter Linux-/Windows-Berichte mit gleichen synthetischen Inhalten und Soll-Kennzahlen. |
| `Required checks` | Abschließender Status; erfolgreich nur, wenn alle vier vorherigen Checks erfolgreich sind. Fehler, Abbruch oder übersprungene Voraussetzungen werden nicht als erfolgreiche Gesamtabnahme behandelt. |

Der letzte Check ist der vorgesehene Pflichtstatus für `main`. GitHub hat die Einrichtung des Branch-Schutzes am 3. Dezember mit HTTP 403 abgelehnt: Für dieses private Repository ist dafür GitHub Pro oder ein öffentliches Repository erforderlich. Die Sichtbarkeit bleibt unverändert privat. Die PR-Prüfungen laufen, können im aktuellen Tarif aber weder einen Merge mit Fehlern noch direkte Pushes technisch verhindern. Der vereinbarte PR-Ablauf gilt deshalb weiterhin als Arbeitsregel.

Squash-Merge ist aktiviert; Merge-Commits und Rebase-Merges sind deaktiviert. Gemergte PR-Branches werden automatisch gelöscht. Das Workflow-Token ist auch in den Repository-Einstellungen auf lesende Rechte begrenzt und darf keine Pull Requests genehmigen. Die Workflowdefinition allein ist kein Nachweis eines bestandenen Hosted-Laufs. Den aktuellen Stand zeigt [GitHub Actions](https://github.com/DaniWunderlich/DuplicateHunter/actions/workflows/validate.yaml).

## Isolation, Berechtigungen und Nachweise

- Jeder Linux-Anwendungslauf verwendet künstliche Dateien in einem Non-root-Wegwerfcontainer: schreibgeschütztes Root-Dateisystem, keine Host-Mounts, persistenten Volumes, veröffentlichten Ports oder Runtime-Netzwerkverbindungen.
- Die CI setzt `DH_SANDBOX_CPUS=2`, passend zum privaten Standardrunner. Lokal bleibt das Compose-Limit ohne diese Variable bei vier CPUs; das Speicherlimit bleibt in beiden Fällen bei 4 GiB.
- Windows-Tests akzeptieren ausschließlich die ausdrücklich gekennzeichnete GitHub-hosted VM mit run-spezifischen Fixture-/State-Verzeichnissen. Persönliche Hosts und Self-hosted Runner werden vor Setup/App-Start abgewiesen. Die tatsächliche Isolation liefert die wegwerfbare VM.
- WebView2 wird über die von Microsoft dokumentierten Runtime-Registryschlüssel geprüft. Fehlt die Runtime auf der Server-VM, installiert nur diese VM den Microsoft-signierten Evergreen-Bootstrapper. Der Treiber muss zum Build der tatsächlichen Runtime passen; nötigenfalls wird die passende, Microsoft-signierte Treiberversion in das Wegwerfverzeichnis geladen. Runtime-/Treiberversionen stehen im Log. Der installierte Edge-Stable-Browser ersetzt diese Prüfung nicht. Diese Runner-Runtime ist wie die apt-Pakete kein fest eingefrorener Build-Eingang.
- Die erste WebView2-Sitzung darf bis zu 120 Sekunden starten. Nur lesende DOM-Warteabfragen wiederholen kurzzeitig unterbrochene Transportverbindungen innerhalb ihres begrenzten Wartezeitraums; verändernde IPC- und WebDriver-Aufrufe werden nicht automatisch wiederholt. Ein fehlgeschlagener Windows-Lauf erfasst zusätzlich den Desktop der isolierten VM zur Startdiagnose.
- Windows startet die echte Tauri-Anwendung mit run-spezifischem WebView-Profil und lokalem Debugging-Port; der Microsoft-WebDriver verbindet sich anschließend per `debuggerAddress`. Startausgaben und WebDriver-Logs gehören zu den Diagnoseartefakten. Dies folgt dem [Microsoft-Attach-Verfahren](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webdriver#approach-2-attaching-to-a-running-webview2-app). Unter Linux startet `tauri-driver` den WebKitWebDriver mit aktivierter Automation; die W3C-Anfragen gehen direkt an dessen nativen Port 4445. Dadurch entfällt die zusätzliche HTTP-Verbindung des Proxys samt dessen wiederverwendeten, teilweise zurückgesetzten Verbindungen. Verändernde Anfragen werden nicht wiederholt. Die gleichen GUI-/IPC-Prüfungen laufen auf beiden Plattformen.
- Die Windows-Testvariante übergibt Profil und Debugging-Port über die native WebView-API. Aktuelle WebView2-Runtimes ignorieren Debugging-Argumente aus Umgebungsvariablen bei erhöhten Prozessen; siehe [Wry #1782](https://github.com/tauri-apps/wry/issues/1782). Die zusätzliche API-Konfiguration ist ausschließlich für `windows + hosted-windows-tests` kompiliert und wird erst nach erfolgreicher Hosted-VM-Startsperre erreicht. Reguläre Builds erhalten dadurch keinen Debugging-Port.
- Toolchain und Paketversionen bleiben festgelegt; die GitHub-Actions-Schritte sind auf geprüfte Commit-SHAs gepinnt. Checkout speichert keine Zugangsdaten, das Workflow-Token hat ausschließlich `contents: read`. Es werden keine Repository-Secrets benötigt und keine PR-Texte als Shellcode ausgewertet.
- Plattformberichte, synthetische Screenshots und Diagnose-Logs werden als Actions-Artefakte drei Tage aufbewahrt. Fehlerdiagnosen werden auch bei fehlgeschlagenen Jobs hochgeladen, soweit sie bereits erzeugt wurden.
- Die CI verändert keine persönlichen Dateien und veröffentlicht keine Pakete, Installer oder Releases. Es gibt keinen Deployment-Schritt; Lizenz und Release-Verfahren bleiben getrennte Entscheidungen.

## Weitere Änderungen

1. Eigenen Branch von aktuellem `main` erstellen.
2. Zusammenhängende Code-, Infrastruktur-, Test- und Dokumentationsänderungen getrennt committen.
3. Branch pushen und Pull Request nach `main` öffnen.
4. `Required checks` und die zugehörigen Prüfungen erfolgreich abschließen.
5. Per Squash-Merge integrieren; keine direkten Folge-Pushes nach `main`.

Abnahmekriterien und tatsächlich erreichte Plattformnachweise: [ACCEPTANCE.md](ACCEPTANCE.md). Lokale Aufrufe: [DEVELOPMENT.md](DEVELOPMENT.md) und [NATIVE_PREVIEW.md](NATIVE_PREVIEW.md).

Grundlage für den Gesamtstatus: [GitHub-Dokumentation zu abhängigen Pflichtchecks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).
