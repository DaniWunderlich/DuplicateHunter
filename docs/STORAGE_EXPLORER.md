# Speicherexplorer, Statistiken und Dateisuche – E01–E06

Stand: 3. Dezember 2026. Die Erweiterungen verwenden die vorhandene Rust-Engine, SQLite und die drei bestehenden Oberflächen. Quellen werden weiterhin ausschließlich gelesen. Echte Windows-/WebView2-/ConPTY-Läufe sind inzwischen nachgewiesen; Cross-Kompilierung und native Ausführung bleiben getrennte Nachweise. Aktuelle Ergebnisse und verbleibende Praxisgrenzen stehen in [ACCEPTANCE.md](ACCEPTANCE.md).

## Quellenübersicht und Pfadaktionen

`dphunt sources` beziehungsweise `sources --format json` listet eingehängte Quellen auf, ohne einen Scan zu starten. Die native Linux-Variante liest Mountinformationen, Windows verwendet die logischen Laufwerke. Typ, Erreichbarkeit, Dateisystem und Kapazität/freie Bytes sind soweit verfügbar enthalten. UUID beziehungsweise Volume-GUID sind optionale Geräteidentitäten; ein Laufwerksbuchstabe oder Mountpfad wird nicht als dauerhafte Identität ausgegeben.

In der GUI zeigt **Quellen anzeigen / aktualisieren** eine Liste mit expliziter Mehrfachauswahl. **Ausgewählte Pfade hinzufügen** ergänzt die Pfadeingabe, ohne deren Entwurf zu ersetzen oder einen Scan auszulösen. In der TUI öffnet `s` die Quellenliste, Leertaste wählt, F2 übernimmt in das Scanformular. Bekannte Auswahl-IDs werden unmittelbar vor dem Scan erneut geprüft: Eine entfernte oder inzwischen anders identifizierte Quelle verlangt eine neue Auswahl. Unbekannte Geräteidentität bleibt als Einschränkung sichtbar; die Prüfung ist kein Dateisystem-Snapshot und verhindert keinen Gerätewechsel nach Prüfungsende.

Der Sandbox-Build listet ausschließlich seine künstlichen Fixture-Wurzeln. Reale Laufwerke oder persönliche NAS-Freigaben werden durch die Tests nicht verwendet. Windows-Verzeichnisse mit Reparse Points bleiben entsprechend der bestehenden Scannerregel ausgeschlossen. Die Laufwerksübersicht ist kein Raw-Disk-, MFT- oder Netzwerkprotokoll-Scanner. Bereits eingebundene Netzwerkpfade können als normale Scanwurzeln eingegeben werden; reale USB-/NAS-Fälle sind separat abzunehmen.

Dateizeilen bieten **Pfad kopieren**, **Im Dateimanager zeigen** und **Elternordner öffnen**; in der TUI `c`, `x` und `X`. Die Aktion löst eine gespeicherte Datei-ID in ihren nativen Pfad auf, nicht einen beliebigen Frontend-Pfad. Windows verwendet `clip.exe`/Explorer, Linux `wl-copy` bei Wayland beziehungsweise `xclip` bei X11. Zur Auswahl einer Datei wird unter Linux [FileManager1.ShowItems](https://wiki.freedesktop.org/Specifications/file-manager-interface/) über `gdbus` versucht; ohne unterstützenden Dienst öffnet `xdg-open` ihren Elternordner. Die Datei wird nicht ausgeführt. Dafür müssen ein Dateimanager und die entsprechenden Werkzeuge installiert sein (`wl-clipboard` oder `xclip`, außerdem `xdg-utils`; `gdbus` für die gezielte Auswahl). Die erforderlichen Testwerkzeuge sind im aktualisierten Docker-Image enthalten; auf dem persönlichen Host wurden keine Pakete installiert.

Kopieren eines gespeicherten Pfads funktioniert auch offline. Zum Anzeigen muss die Quelle noch erreichbar sein. Nicht als Text darstellbare native Pfade werden in der GUI-Quellenauswahl gesperrt und bei Zwischenablageaktionen abgewiesen, statt einen verlustbehafteten Anzeigepfad zu verwenden. CLI, Snapshot und Rust-Modell bewahren weiterhin native Bytes beziehungsweise UTF-16.

## Logische Größe und belegte Bytes

`FileEntry.storage` enthält optionale `allocated_size`, `sparse` und `compressed`. Linux erfasst die vom Dateisystem gemeldeten Blöcke × 512; Sparse-/Kompressionsattribute bleiben dort unbekannt, da sich diese nicht zuverlässig aus einer kleineren Blocksumme ableiten lassen. Windows fragt am geöffneten Handle für gewöhnliche Dateien `FileStandardInfo.AllocationSize` ab; `FileCompressionInfo.CompressedFileSize` wird nur für Sparse-/komprimierte Dateien verwendet. Die Kompressionsabfrage allein liefert bei gewöhnlichen Dateien deren logische Länge und wäre als Blockbelegung falsch. Verfügbare Attribute werden getrennt erfasst; fehlende Unterstützung liefert unbekannte Werte.

Die bestehenden `total_bytes` und Treemapflächen bleiben **logische Dateisummen**. Der Explorer ergänzt `allocation.known_bytes` und `allocation.complete`. Innerhalb jedes Verzeichnisbereichs werden bekannte Hardlink-Identitäten einmal gezählt. Daher müssen belegte Bytes benachbarter Verzeichnisse oder Statistikgruppen nicht additiv sein: Dieselbe Identität kann in mehreren Bereichen vorkommen. Eine unvollständige Summe erscheint als bekannte Untergrenze; sie ist keine gemessene Nullbelegung. Bei einer einzelnen Datei bleibt eine bekannte Blockbelegung auch bei unbekannter Identität bekannt, während eine übergeordnete deduplizierte Summe dann unvollständig bleibt.

Belegte Bytes und theoretisches Duplikat-Einsparpotenzial sind verschiedene Werte. Kompression, Sparse-Dateien, Reflinks oder Dateisystem-Deduplizierung erlauben daraus keine Garantie tatsächlich freigebbarer Blöcke.

## Scanoptionen

```bash
dphunt scan /workspace/fixtures/data --exclude /workspace/fixtures/data/cache
dphunt scan /workspace/fixtures/data --min-duplicate-size 1048576 --ignore-hardlinks
```

Diese Beispielpfade müssen zuvor als künstliche Daten im Container angelegt werden. Native Builds akzeptieren eigene freigegebene Verzeichnisse; der Standard-Build behält seine Pfadgrenzen. `--exclude` ist wiederholbar und bezeichnet bestehende Verzeichnisse; der Vergleich erfolgt komponentenweise. Ein Ausschluss von `cache` schließt nicht `cache-backup` aus. Interne Ausschlüsse eigener Anwendungsdaten bleiben wirksam.

`--min-duplicate-size` begrenzt das Hashing **vor** der Kandidatenprüfung. Kleinere Dateien bleiben mit Größe, Metadaten und Status `below_minimum` im Speicherexplorer. `--ignore-hardlinks` prüft je bekannter Identität einen Fundort; die anderen Fundorte bleiben als `hardlink_alias` im Dateibestand sichtbar. Die Standardwerte 0 Bytes und ausgeschaltete Alias-Unterdrückung erhalten das bisherige Verhalten.

GUI-Scanformular und TUI-Scanformular bieten dieselben Optionen. `scan` und `tui` akzeptieren dieselben CLI-Schalter. Die wirksamen Optionen werden als `ScanResult.settings` gespeichert und in der GUI offengelegt. Bei übersprungenen kleinen Dateien wird `savings_complete` konservativ falsch; Scanstatus `complete` beschreibt weiterhin den abgeschlossenen Erfassungslauf. Nachträgliche Gruppenfilter (`report --analysis --min-size`) ändern den Hashumfang nicht.

## Explorer und allgemeine Dateisuche

Die GUI ergänzt einen **Speicherexplorer** mit Verzeichnisliste, aufklappbarem Baum, globaler Rangliste größter Dateien, allgemeiner Suche und Statistiken. Die Sortierung unterstützt Name, logische/belegte Größe, Datei- und Unterverzeichnisanzahl. Gleichstände bleiben deterministisch, unbekannte allokierte Summen stehen in beiden Richtungen zuletzt. Die Rangliste enthält auch einzigartige Dateien. Dateiauswahl öffnet die bestehende Treemap-Position, Verzeichnisse lassen sich weiter untersuchen.

Dateizähler sind rekursiv, Unterverzeichniszähler schließen den jeweiligen Knoten selbst aus. Der virtuelle Gesamtbereich zählt auch die eigentlichen Scanwurzeln als Verzeichnisse. Größenbalken/Prozente beziehen sich in Kindlisten und Suchtreffern auf den gewählten Bereich, im Baum auf das jeweilige Elternverzeichnis. Sie sind unabhängig vom bestehenden Duplikat-Farbanteil der Treemap.

Spaltenpräferenzen sind als `ExplorerColumns` gemeinsam definiert und liegen in einer geschützten eigenen `preferences.sqlite`. GUI, TUI und CLI verwenden diese Ablage. GUI-Checkboxen speichern einzeln; TUI `p` schaltet die Zusatzspalten gemeinsam um. Die CLI kann mit `--columns allocated,files,directories,share` temporär wählen und mit `--save-columns` ausdrücklich speichern. Die geladene Scan-Datenbank wird dabei nicht verändert.

```bash
dphunt inspect --view largest --limit 20
dphunt inspect --view tree --sort size
dphunt inspect --view search --search backup --extension zip --min-size 1024 --max-size 1048576
dphunt inspect --view search --wildcard '*.txt'
dphunt inspect --view search --empty-files
dphunt inspect --view search --empty-directories
dphunt inspect --id <SCAN-ID> --directory /workspace/fixtures/data --format json
```

`inspect` lädt einen gespeicherten Scan, ohne Quelldateien erneut zu öffnen. `FileQuery` sucht über alle erfassten Dateien, einschließlich einzigartiger und unlesbarer Einträge. Name/Pfad und Endung werden ohne Groß-/Kleinschreibung verglichen. Wildcards gelten für den vollständigen Dateinamen: `*` für beliebig viele Zeichen, `?` für eines, Backslash maskiert das nächste Zeichen. Ein abschließender unvollständiger Backslash ist ungültig. Es gibt keine implizite Regex-Syntax.

Größengrenzen sind inklusive und beziehen sich auf logische Bytes. Leere Dateien und leere Verzeichnisse sind getrennte, nicht gleichzeitig aktivierbare Modi; ein leeres Verzeichnis hat keine direkten Kinder. Dateien ohne Endung sind über eine leere Endung suchbar; GUI/TUI verwenden dafür `-`. Die maximale Größe muss mindestens der Mindestgröße entsprechen. Bestehende Duplikatfilter und die Anzeige außenliegender Kopien bleiben unabhängig erhalten.

`--limit` begrenzt Rangliste und angezeigte allgemeine Treffer (1–100000). `match_count` nennt die gesamte Trefferzahl. GUI-Standard ist 100, CLI/TUI-Standard 20; die TUI erhöht das Limit mit `+`. JSON enthält das vollständige Explorer-View-Modell einschließlich begrenzter Trefferlisten, Bereichshierarchie und ungefilterter Bereichsstatistiken. Das ist noch kein dedizierter CSV- oder reiner Trefferlistenexport (E14).

## Dateityp- und Altersstatistiken

```bash
dphunt inspect --view types
dphunt inspect --view extensions
dphunt inspect --view ages
dphunt inspect --view search --category images
dphunt inspect --view search --age years_3_plus
```

Statistiken partitionieren alle Dateifundorte des gewählten Bereichs nach Kategorie, letzter Endung oder Änderungsalter. Logische Summen und Dateizähler stimmen mit dem Bereich überein. Medien, Archive, Datenträgerabbilder und Dokumente sind über eine feste Endungstabelle kategorisiert, keine Inhalts-/MIME-Analyse. „Sonstige“, „ohne Endung“ und unbekannte Zeitwerte sind ausdrücklich enthalten. Endungsstatistiken verwenden `.endung` beziehungsweise den Schlüssel `no_extension`, damit eine tatsächliche Endung dieses Namens nicht mit fehlender Endung zusammenfällt.

Altersklassen: Zukunft, [0,30), [30,365), [365,1095) und ab 1095 Tagen sowie unbekannt; ein Tag entspricht 86400 Sekunden. Standard-Auswertungszeitpunkt ist der gespeicherte Scanabschluss, nicht die beim späteren Öffnen aktuelle Uhrzeit. `--as-of` kann einen expliziten Referenzzeitpunkt als vorzeichenbehaftete Unix-Nanosekunden setzen. Er wird als `as_of` exportiert; die GUI zeigt ihn lesbar in UTC. Nicht lesbare oder ungültige Änderungszeiten landen in „unbekannt“.

CLI/TUI stellen Tabellen und Balken dar, die GUI ergänzt Kreisdiagramme mit Legende. Ein Klick auf eine Kategorie oder Endung öffnet die allgemeine Trefferliste mit dem zugehörigen Segmentfilter; in der TUI Enter auf Typ-/Alterszeilen. Allgemeine Datumsintervalle, Suchprofile und Besitzeranalyse bleiben spätere Slices.

## TUI-Tasten

| Taste | Funktion |
|---|---|
| `s`, Leertaste, F2 | Quellen anzeigen, auswählen und ins Scanformular übernehmen |
| `v`, `b`, `g` | Speicherliste, aufklappbarer Baum, größte Dateien |
| `u` | Allgemeine Dateisuche bearbeiten |
| `R` | Allgemeine Dateifilter einschließlich Statistiksegment explizit zurücksetzen |
| `t`, `y` | Dateityp-/Altersstatistik |
| Pfeile, Enter, Backspace | Eintrag auswählen, öffnen/aufklappen, Bereich nach oben |
| `o`, `a` | Explorer-Sortierung und Richtung |
| `p`, `+` | Zusatzspalten umschalten, mehr Treffer anzeigen |
| `c`, `x`, `X` | Pfad kopieren, Dateimanager, Elternordner |
| Esc/Tab | Explorer verlassen; bestehende Analysefilter bleiben erhalten |
| F1, Bild auf/ab | Hilfe öffnen und scrollen |

## Datenformat und Grenzen

Neue Scans verwenden Ergebnis-Schema 2, SQLite verwendet Migration `0002_storage_settings.sql`. Bestehende Schema-1-Scans lassen sich unverändert lesen; fehlende Blockinformationen bleiben unbekannt. Schreibendes Öffnen eigener Datenbanken migriert transaktional, ein Read-only-Report migriert nicht. Ältere Programme müssen neuere Datenbankschemas weiterhin ablehnen. Die neue Explorer-API hat ein eigenes Schema 1; technische Zahlen erreichen JavaScript weiterhin als Dezimalstrings.

Nachträgliche Explorer-Abfragen lesen nur den Snapshot. Quellzustand und Datum können daher vom heutigen Dateisystem abweichen. Diese Slices enthalten noch keinen Snapshot-Diff, Cache, Watcher, Live-Ergebnisstream, CSV/HTML-Export oder schreibende Bereinigung. Der Scanner traversiert weiterhin sequenziell und hasht parallel.

Technische Referenzen: [Linux-Mountinformationen](https://www.kernel.org/doc/html/latest/filesystems/proc.html), [Windows-Laufwerksinformationen](https://learn.microsoft.com/en-us/windows/win32/fileio/obtaining-volume-information), [Dateiinformationen am Windows-Handle](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex). Plattformnachweise, einschließlich verbleibender Grenzen, stehen in [ACCEPTANCE.md](ACCEPTANCE.md).
