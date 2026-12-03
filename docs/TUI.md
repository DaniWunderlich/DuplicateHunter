# Interaktive Terminaloberfläche – Slice 3

Die Ratatui-/Crossterm-TUI verwendet die vorhandene Engine, SQLite-Persistenz und gemeinsame Analyse-/Treemap-Logik. Die nachfolgenden Beispiele betreffen die Linux-Docker-Sandbox. Die ausdrücklich gebaute [native Vorabversion](NATIVE_PREVIEW.md) verwendet frei gewählte Verzeichnisse und dieselbe dauerhafte Datenbank wie GUI und CLI. Ohne Pfadangabe lädt sie den letzten Report und bietet andernfalls die Verzeichniseingabe an. Tatsächliche Windows-ConPTY- und Linux-PTY-Nachweise stehen in [ACCEPTANCE.md](ACCEPTANCE.md).

## Start

Nach dem Image-Build (`scripts/test.ps1` baut und prüft automatisch):

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/tui-demo.sh
```

Die Demo erzeugt nur künstliche Container-Dateien und startet einen Scan direkt in der TUI. Mit Enter die Scanwurzel öffnen, danach Ordner und Dateien auswählen. `Tab` wechselt zur Duplikatliste, `q` beendet. Für Englisch oder farblose Ausgabe die Demo mit `--language en` beziehungsweise `--no-color` starten.

Direkte Aufrufe in einem interaktiven Terminal:

```powershell
docker compose run --rm --no-deps dev dphunt tui
docker compose run --rm --no-deps dev dphunt tui /opt/fixtures --workers 2
docker compose run --rm --no-deps dev dphunt tui --language en --no-color
```

Ohne Pfade lädt die TUI den neuesten gespeicherten Scan; ohne Datenbank erscheint die Startansicht. `--scan-id ID` lädt einen bestimmten gespeicherten Scan. Mit Pfadargumenten startet sofort ein neuer Scan. `--database` und die Worker-/Dateigrenzen entsprechen der CLI.

Die TUI benötigt stdin und stdout als echtes Terminal. Kein `-T` verwenden, Ausgabe nicht in eine Datei umleiten. `--format json` ist für die TUI unzulässig; dafür die nichtinteraktiven Scan-/Report-Kommandos verwenden. Hilfe (`dphunt tui --help`) funktioniert auch ohne Terminal und ohne App-Dateien zu erzeugen.

Wie bisher liegen Scanquellen ausschließlich unter `/opt/fixtures` oder `/workspace/fixtures`, Datenbanken unter `/workspace/state`. Die TUI verwendet dieselbe gemeinsame Pfadprüfung wie die CLI; Hintergrundjobs prüfen die Grenzen nochmals vor Datei-/Datenbankzugriffen. Ergebnisse leben nur im aktuellen Container. Nach `--rm` gehen auch SQLite-Ergebnisse verloren. Die statischen Fixtures enthalten absichtlich eine unlesbare Datei; ihr Teilergebnis ist erwartetes Verhalten.

## Bedienung

| Taste | Funktion |
|---|---|
| Pfeiltasten | Treemap-Rechteck räumlich auswählen; im Listenfokus Eintrag wechseln. |
| `Enter` | Ordner/„Weitere“ öffnen; bei Dateien zur Gruppe wechseln, sofern der aktive Filter sie zulässt. In der Duplikatliste zuerst Fundorte fokussieren, dann ausgewählten Fundort in der Treemap zeigen. |
| `Backspace` | „Weitere“ schließen oder zum Elternverzeichnis wechseln. |
| `Tab` | Treemap und Duplikatliste am selben Verzeichnis-/„Weitere“-Kontext wechseln. |
| `d` | Duplikate für den ausgewählten Ordner oder „Weitere“-Bereich öffnen. |
| `l` | Eintragsliste fokussieren; in der Duplikatansicht zwischen Gruppen und Fundorten wechseln. |
| `Home` / `End` | Anfang/Ende der aktiven Liste. |
| `/` | Suchtext bearbeiten. |
| `f` | Suchtext, Mindestgröße, letzte Dateiendung und gespeichertes Verzeichnis bearbeiten. |
| `o` / `a` | Sortierung nach Einsparpotenzial/Größe/Kopien durchschalten beziehungsweise Richtung wechseln. Unbekannte Werte bleiben am Ende. |
| `m` | Speicherverbrauch, Duplikatvolumen und Dateianzahl durchschalten. |
| `e` | Scanfehler statt Dateidetails anzeigen. |
| `i` | Detailbereich groß anzeigen/zurück; insbesondere für schmale Terminals. |
| `PageUp` / `PageDown` | Details beziehungsweise Fehlerliste scrollen. |
| `n` | Formular für neuen Scan öffnen. |
| `r` | Mit den eingestellten Wurzeln und Grenzen erneut scannen. |
| `Esc` / `Ctrl+C` | Laufenden Scan kontrolliert abbrechen; in einem Formular verwirft Esc zunächst den Entwurf. Ctrl+C ohne laufenden Job beendet. |
| `F1` / `?` | Tastaturhilfe; Esc oder q schließt sie. |
| `q` | Beenden. Ein laufender Scan wird zuvor abgebrochen und sein Ergebnis gespeichert. In Eingabefeldern bleibt q ein normales Zeichen. |

In Formularen wechselt `Tab`/`Shift+Tab` das Feld. Pfeile links/rechts, Home/End, Backspace/Delete bearbeiten Unicode-Text. Enter übernimmt Suche/Filter; im Scanpfadfeld fügt Enter eine neue Zeile hinzu. `Ctrl+S` oder `F2` bestätigt jedes Formular, Esc verwirft den Entwurf. Für mehrere Scanwurzeln eine Zeile pro Pfad verwenden. Der leere Endungsfilter bedeutet alle Endungen, `-` bedeutet Dateien ohne Endung.

Ungültige Werte oder ein unbekanntes gespeichertes Verzeichnis lassen den Dialog mit Fehlerhinweis offen; die bisherigen Filter bleiben erhalten. Alle Filter-/Gruppenregeln stammen aus `dh-app`: Eine Kopie muss alle Filter erfüllen, anschließend bleiben sämtliche anderen Fundorte ihrer Gruppe sichtbar. `*` kennzeichnet vollständige Filtertreffer, `[außen]` Kopien außerhalb des aktuellen Verzeichniskontexts. Verzeichnisfilter öffnen keine Quelle erneut.

Beim Wiederholungsscan bleiben Suchfilter, Sortierung, Visualisierungsmodus und – soweit noch vorhanden – Verzeichnisposition sowie ausgewählte Datei erhalten. Dateien werden dafür über ihren nativen Pfad wiedergefunden, nicht über möglicherweise veränderte Scan-IDs. Ein neuer Scan baut den temporären „Weitere“-Kontext neu auf. Ein laufender Job verdrängt die vorhandene Analyse nicht vorzeitig; Fehler lassen die bestehende Ansicht und Datenbankeinträge erhalten.

## Darstellung

Die Treemap verwendet die normierten Rechtecke aus `dh-app`/`dh-treemap`. Für typische Terminalzellen wird ein Breiten-/Höhenverhältnis von 1:2 angenommen. Kleine Gewichte werden abhängig von der verfügbaren Zellzahl zu „Weitere“ zusammengefasst. Nullgewichte und durch Zellrundung nicht sinnvoll beschriftbare Einträge bleiben über die Eintragsliste erreichbar.

Farben verwenden eine einfache Terminalpalette mit numerischen Duplikatanteilen. `--no-color`, gesetztes `NO_COLOR` oder `TERM=dumb` schalten Farben ab; Auswahl bleibt über Hervorhebung und Listenmarker erkennbar. `TERM=dumb` bedeutet dabei nur den Farbverzicht; ein interaktiver, ANSI-fähiger Terminalemulator bleibt Voraussetzung.

Breite Terminals zeigen Treemap, Eintragsliste und Details nebeneinander. Schmale Terminals bieten die Eintragsliste mit `l` und volle Details mit `i`. Sehr kleine Terminals zeigen einen Hinweis statt überlaufender Widgets. Die Fehlerliste bleibt über `e`, bei Bedarf zusammen mit `i`, erreichbar. Lange Pfade und vollständige Hashes können im Detailbereich gescrollt werden. Dateinamen und Fehlermeldungen werden vor Terminalausgabe von Steuerzeichen maskiert.

## Ausführung und Sicherheit

`apps/terminal/src/tui/` trennt Editor, Zustandssteuerung, Rendering und Terminal-Lebenszyklus. Seit dem Desktop-Slice liegen Hintergrundjobs, Sandbox-Prüfungen und Sprachbasis gemeinsam in `dh-runtime`; die Terminalmodule exportieren diese für bestehende Aufrufer weiter. Es werden weder Dateierkennung, Gruppenfilter noch Speicherkennzahlen in der Oberfläche nachgebaut.

Scan, SQLite-Laden/-Speichern und Aufbau des Scanindexes laufen in einem benannten Hintergrundthread. Fortschritt überschreibt einen einzigen gemeinsamen aktuellen Stand; für das abschließende Ergebnis existiert ein begrenzter Kanal. Die Tastaturschleife pollt Events während der Arbeit weiter und aktualisiert nur die Darstellung. Ansichtsnavigation und Layout benutzen den vorbereiteten In-Memory-Index.

Ein Scanabbruch setzt den vorhandenen `ScanControl`-Token. Der gespeicherte Scan erhält `cancelled`; die TUI selbst bleibt für Analyse oder einen neuen Scan offen. Ein normales Beenden der TUI liefert Exit-Code 0, auch wenn ein angezeigter Scan teilweise oder abgebrochen ist. Die bisherigen Exit-Codes der nichtinteraktiven CLI bleiben unverändert. Beenden während einer laufenden Arbeit fordert deren Abbruch an und wartet bedienbar auf den Abschluss. Betriebssystem-I/O kann weiterhin erst zwischen Leseoperationen kooperativ abgebrochen werden; eine bereits abgeschlossene Speicherung wird nicht rückgängig gemacht.

Ein Terminal-Guard stellt Raw-Modus, sichtbaren Cursor und Hauptbildschirm auch bei zurückgegebenen Fehlern wieder her. Ein Panic-Hook setzt den Terminalzustand vor der Panic-Ausgabe des UI-Threads zurück. Externe SIGINT-/SIGTERM-/SIGHUP-Signale fordern kontrolliertes Beenden an. Harte Prozessabbrüche wie SIGKILL können keinen Rust-Aufräumcode ausführen.

## Prüfung

`scripts/test.ps1` prüft die gesamte Anwendung offline im bisherigen isolierten Non-root-Container. Die TUI-Erweiterung umfasst:

- Ratatui-TestBackend und echte Tastaturfolgen: Drill-down, Verzeichnis-/Dateireveal, Filterentwürfe, Unicode, Sortierung, alle Modi, Nullgewichte, „Weitere“, Scanabbruchbedienung, Wiederholungsscans und erhaltene Fehler.
- Terminalgrößen von 0 × 0 bis 140 × 45, farblose Darstellung, lokalisierte Labels und maskierte Steuerzeichen. Ein Preview-Test erzeugt vollständige Textframes für Treemap und Duplikatliste.
- Echte Hintergrundscans mit SQLite-Roundtrip sowie kontrolliert abgebrochenem und erneut geladenem Ergebnis; fehlende Reports oder unzulässige Scanpfade erzeugen keine Datenbank.
- Ein Python-Pseudoterminal startet den echten `dphunt`-Prozess für Scan/Beenden, gespeicherten Scan mit Signalbeenden, behebbaren Workerfehler, Demo-Start und aktiven Scanabbruch. Neben Exit-Status und gespeichertem Ergebnis werden ursprüngliche Terminalattribute, Rückkehr vom Alternativbildschirm und wieder sichtbarer Cursor geprüft.

Am 22. November 2026 erfolgreich geprüft: 105 Rust-Tests (21 gemeinsame Analyse, 20 Engine, 9 SQLite, 12 Layout, 24 CLI, 19 TUI), Formatierung, Clippy ohne Warnungen und alle fünf Pseudoterminal-Fälle. Die erzeugten 100 × 30-Textframes für Treemap und Duplikatliste wurden gesichtet: Verzeichnisse, Gruppen, Fundorte, Details mit umgebrochenem Hash und Bedienhinweise sind sichtbar. Docker-Inspect bestätigt unveränderte Isolation; die Testcontainer wurden entfernt.

Der abschließende Quellstand dieses Terminal-Slices wurde nach einer Störung des Cargo-Paketindexes offline auf Basis des zuvor gebauten Entwicklungsimages mit denselben gesperrten Abhängigkeiten neu kompiliert und anschließend mit `scripts/test.ps1 -SkipBuild` vollständig geprüft. Ein erstmaliger Image-Build benötigt weiterhin Downloads. Die zusätzliche Desktop-Abnahme ist inzwischen in [DESKTOP.md](DESKTOP.md) dokumentiert; native Windows-Terminaltests und bildschirmbezogene Plattformunterschiede bleiben offen.

## Ergänzung E01–E06 vom 3. Dezember 2026

`v` öffnet den Speicherexplorer, `b` den aufklappbaren Baum, `g` die größten Dateien, `u` die allgemeine Dateisuche und `t`/`y` Typ-/Altersstatistiken. `s` öffnet die explizite Quellenwahl, Leertaste wählt, F2 übernimmt ins Scanformular. Dieses enthält jetzt Ausschlüsse, Hash-Mindestgröße und Hardlink-Alias-Option. In Exploreransichten sortieren `o`/`a`, `p` schaltet die gemeinsam gespeicherten Zusatzspalten und `+` erhöht das Ergebnislimit. F1-Hilfe ist mit Bild auf/ab scrollbar. Vorhandene Duplikatfilter und Tastaturabläufe bleiben erhalten.

Bedienung, Datenvertrag und Grenzen: [Speicherexplorer E01–E06](STORAGE_EXPLORER.md). Aktuelle Nachweise: [ACCEPTANCE.md](ACCEPTANCE.md).
