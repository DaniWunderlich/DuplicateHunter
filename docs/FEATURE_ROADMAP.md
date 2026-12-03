# Erweiterungsplan in vertikalen Slices

Stand: 3. Dezember 2026. Grundlage: [Featureabgleich](FEATURE_AUDIT.md), [Vision](../doc/VISION.md), [SPEC 0.1](../doc/SPEC.md) und [bisheriger Implementierungsplan](IMPLEMENTATION_PLAN.md). **E01–E06 sind im Code umgesetzt und unter Linux isoliert geprüft. E07–E22 und O01–O06 bleiben geplant.** Bedienung und Grenzen: [Speicherexplorer](STORAGE_EXPLORER.md). Das private GitHub-Remote und externe CI sind inzwischen ausdrücklich freigegeben; [CI und PR-Ablauf](CI.md). Schreibende Bereinigung und Releases bleiben getrennte Entscheidungen.

## Rahmen und Priorisierung

Die bestehenden Slices 0–4 und die native Vorabversion werden nicht neu implementiert. **Slice 5 – native Windows-/Linux-Abnahme** ist innerhalb der synthetischen Testgrenzen automatisiert abgeschlossen; [Laufnachweis und Praxisgrenzen](ACCEPTANCE.md). E01–E06 sind ebenfalls umgesetzt, als nächste funktionale Erweiterung bleibt E07. V3 umfasst getrennt freizugebende Dateioperationen. Die ursprüngliche V1-Definition of Done wird durch die Ideensammlung nicht erweitert.

Die fünf vorgeschlagenen Produktsäulen werden schrittweise abgedeckt: Storage Explorer (E01–E05), File Inspector (E06–E08), Duplicate Hunter (bestehende Basis, E16/E19), Storage History (E11–E13/E17/E18), Cleanup Planner (E20/E21, Ausführung E22). Vorhandene Treemap und Duplikatliste bleiben erhalten.

| Etappe | Slices | Ergebnis |
|---|---|---|
| V1 automatisiert abgenommen | bestehender Slice 5 | Windows-/Linux-Nachweise und unabhängiger Berichtvergleich erfolgreich; Praxisgrenzen dokumentiert. |
| V2, E01–E06 umgesetzt | E01 → E02 → E03 → E04 → E05 → E06 | Quellen auswählen, Speicher korrekt einordnen, Speicherfresser und beliebige Dateien finden. |
| V2, Suche/Bedienung | E07 → E08; E09/E10 | Datums-/Attributsuche, Profile, Live-Analyse und gemessene Leistung. |
| V2, Historie/Reports | E11 → E12 → E13; E14 → E15 | Offline-Historie, Deltas, weiterverwendbare Exporte. |
| V2, wiederholte Analyse | E16 → E17 → E18; E19 | Cache, Änderungsverfolgung, geplante Scans, zusätzliche Duplikatansichten/Katalog. |
| Vorbereitung V3 | E20 → E21 | Erhaltungsregeln, Auswahl und rein lesende Bereinigungssimulation. |
| V3, gesonderter Umfang | E22 | Kontrollierte Dateioperationen. |
| Optional | O01–O06 | Plattform-Spezialfälle, Remote-Quellen und zusätzliche Ausgabe-/Dateioperationen. |

Die Etappen sind Prioritätsgruppen, keine zwingend lineare technische Kette. Die jeweiligen Voraussetzungen stehen pro Slice. Erweiterungen können isoliert in Linux-Docker vorbereitet werden, solange eine Windows-Testumgebung fehlt; dadurch wird Slice 5 nicht automatisch abgeschlossen.

Ausführungsentscheidung vom 3. Dezember: Zunächst wurden E01–E06 bei ausdrücklich vertagter Windows-Abnahme lokal vorgezogen. Anschließend gab der Nutzer das private GitHub-Remote und externe CI frei. Native Windows-Ausführung und unabhängiger Plattformberichtvergleich sind inzwischen erfolgreich; reale USB-/NAS-Abnahme bleibt separat offen.

## Gemeinsame Definition of Done

- Jeder Slice liefert eine verwendbare Funktion vom gemeinsamen Rust-Dienst bis zur CLI und, soweit interaktiv sinnvoll, GUI und TUI. Terminalgerechte Tabellen/Balken sind zulässig; fachliche Ergebnisse bleiben gleich. Oberflächen dürfen keine eigenen Filter-/Aggregationsregeln nachbauen.
- Deutsche und englische Texte, Deutsch als Standard; technische JSON-Felder bleiben sprachunabhängig. Bestehende Kommandos, gespeicherte Scans, Filterentwürfe und Navigation erhalten kompatibles Verhalten oder eine ausdrücklich versionierte Migration.
- Neue Metadaten sind optional mit erkennbarem Unbekannt-Status. Alte Snapshots bleiben lesbar. Fehlende Informationen werden nicht als 0, „gelöscht“, „einzigartig“ oder sicher freigebbarer Speicher ausgegeben.
- Automatisierte Nachweise mit synthetischen Daten in kurzlebiger Docker-Sandbox ohne persönliche Host-Mounts. Relevante Windows-Funktionen zusätzlich in isolierter Windows-Umgebung prüfen; Cross-Kompilierung allein reicht nicht. Keine persönlichen Laufwerke/NAS-Freigaben ohne gesonderte Freigabe testen.
- Passende Core-/Integrationsprüfungen, Formatierung/Lint/Build der betroffenen Teile; bei UI-Änderungen automatisierte Interaktions- und visuelle Prüfung. Quellinhalte und Struktur vor/nach lesenden Funktionen unverändert. Dokumentation und [Featurestatus](FEATURE_AUDIT.md) im selben Slice aktualisieren.
- Keine pauschale Neuimplementierung bestehender Features. Aufwandsschätzung und konkrete CLI-Syntax nach technischer Eingrenzung des jeweiligen Slice; die Beispielbefehle der Eingabe sind kein bestehender API-Vertrag.

## Bestehender Slice 5 – automatisiert abgeschlossen

**Nutzwert:** V1 tatsächlich für Windows und Linux belegen. Die freigegebene isolierte Hosted-Windows-Umgebung und Linux-Docker bestanden den vollständigen Lauf einschließlich Plattformvergleich. Konkrete Nachweise und Grenzen in [ACCEPTANCE.md](ACCEPTANCE.md).

**Umfang:** Native MSVC-/WebView2-/ConPTY-Läufe, dieselben synthetischen Abnahmebestände und unabhängig erzeugte Linux-/Windows-Berichte. Vorhandene Windows-Pfad-/Hardlink-/Sharing-Tests wirklich ausführen. Lizenzentscheidung bleibt eigener offener Punkt vor Veröffentlichung; keine Lizenz erfinden.

**Abnahme:** Alle zehn Kriterien der [Abnahmematrix](ACCEPTANCE.md) mit Laufnachweisen erfüllt, semantischer Berichtvergleich erfolgreich. WSL-/Cross-Builds nicht als Windows-Ausführung zählen. Deckt X01 sowie die Plattformgrenzen von S02/S12 ab.

## E01 – Quellenübersicht und native Pfadaktionen

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Eingehängte lokale/externe/Netzwerkquellen finden und Ergebnisse im Dateimanager lokalisieren. Voraussetzung: bestehende native Buildvariante; kann getrennt von E02 entwickelt werden.

**Lieferumfang:** Gemeinsames Volume-/Mount-Modell mit stabiler Identität soweit verfügbar, Typ, Erreichbarkeit und optionaler Kapazität; explizite Mehrfachauswahl statt automatischem Scan. CLI-Quellenliste, GUI-Auswahl und TUI-Auswahl. Pfad kopieren und Datei/Elternordner im OS-Dateimanager anzeigen; keine ungefragte Inhaltsausführung. Offline-Snapshots bleiben ohne angeschlossene Quelle bedienbar.

**Abnahme:** Synthetische Quellenadapter, fehlende Berechtigungen, Entfernen einer Quelle und unbekannte Volume-IDs; negative Verwechslung eines Geräts bei erneut vergebenem Laufwerksbuchstaben. Native lange Pfade >260 Zeichen, Unicode und UNC-/Mount-Verhalten in isolierten Plattformumgebungen prüfen. Tatsächliche USB-/NAS-Tests separat ausweisen, falls kein entsprechendes Testziel verfügbar ist. Deckt S01/S02/S05/S06/S12 und C01–C03 ab.

## E02 – Logische Größe und Blockbelegung

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Dateigrößen von belegtem Speicher unterscheiden. Voraussetzung: vorhandene Plattformadapter; Volume-Zuordnung aus E01 verwenden, soweit vorhanden.

**Lieferumfang:** Optionale `allocated_size` und verfügbare Sparse-/Kompressionsinformationen im Core, SQLite-Migration und JSON-Versionierung. Logische und allokierte Summen in CLI/GUI/TUI getrennt anzeigen. Hardlinks für physische Summen nach Identität deduplizieren; bei mehreren Verzeichnissen eine nachvollziehbare Zuordnungsregel oder getrennte gemeinsame Belegung ausweisen. Unbekannte Werte und unvollständige Summen kennzeichnen.

**Abnahme:** Normale/leere/sparse Dateien, Hardlinks über Verzeichnisse hinweg, unterstützte komprimierte Dateien, nicht unterstützte Dateisysteme und Alt-Snapshots. Allokierte Größe ist weiterhin keine Garantie tatsächlich freigebbarer Blöcke bei Reflinks oder Dateisystem-Deduplizierung. Deckt S11/S14 ab.

## E03 – Benutzerdefinierte Scanoptionen

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Unnötiges Scannen/Hashing gezielt vermeiden. Voraussetzung: vorhandene Scanpipeline.

**Lieferumfang:** Frei wählbare Verzeichnis-Ausschlüsse in allen drei Oberflächen. Semantik und wirksame Optionen im Snapshot speichern. Mindestgröße für die **Duplikatprüfung** vor dem Hashing anwenden, aber weiterhin alle nicht ausgeschlossenen Dateien für Speicherstatistiken erfassen. Option für Hardlink-Aliase in Kandidaten/Ergebnisdarstellung; mindestens eine repräsentative Identität erhalten und Aliase nachvollziehbar lassen. Interne State-Ausschlüsse bleiben wirksam.

**Abnahme:** Ausschlüsse komponentenweise statt bloßer Präfix, überlappende Wurzeln, Ausschluss der Wurzel, null Byte und Größen-Grenzwerte. Hash-Lesezähler belegen übersprungene Kandidaten. Unterschied zwischen Scanumfang, Hashumfang und nachträglichem Gruppenfilter sichtbar. Deckt S10, D08/D09 ab.

## E04 – Speicherexplorer und größte Dateien

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Auch einzelne große Dateien und Verzeichnisse unabhängig von Duplikaten untersuchen. Voraussetzungen: bestehender Index; E02 für optionale physische Spalten.

**Lieferumfang:** Aufklappbarer Verzeichnisbaum/terminalgerechte Hierarchie, sortierbare Kindliste, globale Top-N-Dateiliste, Datei-/Unterverzeichniszähler, relativer Größenanteil am gewählten Elternbereich und Speicherbalken. Spaltenauswahl als gemeinsame Präferenz. Treemap-/Dateireveal aus Liste und Rangliste. Größenanteil ausdrücklich vom Duplikat-Farbanteil unterscheiden.

**Abnahme:** Globale Rangliste enthält große einzigartige Dateien; rekursive Zähler bei leeren und verschachtelten Verzeichnissen stimmen. Stabile Sortierung, Nullsummen, Rundung, unbekannte physische Werte, große Zahlen und kleine Terminal-/Fenstergrößen. Alle Ansichten ergeben dieselben Summen. Deckt V01/V04–V08/V14 ab.

## E05 – Dateityp- und Altersstatistiken

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Medien, Archive, Images und alte Datenbestände erkennen. Voraussetzungen: E04; zunächst gespeichertes Änderungsdatum, später zusätzliche Zeitfelder aus E07.

**Lieferumfang:** Gemeinsame Aggregationen nach Endung/Kategorie und definierten Altersklassen, je Anzahl, logischen/optional allokierten Bytes und Anteil. Tabellen und Balken in CLI/TUI, Balken-/Kreisdiagramme in GUI mit gleichwertigen Zahlen. Kategorien „Sonstige“, „ohne Endung“ und „Zeit unbekannt“ explizit. Vom Segment zur allgemeinen Dateiliste navigieren, sobald E06 integriert ist.

**Abnahme:** Kategorien partitionieren den Bestand ohne Doppelzählung; Summe entspricht dem gewählten Scanbereich. Fester Auswertungszeitpunkt, klare inklusive/exklusive Altersgrenzen und Erhalt dieses Zeitpunkts im Export. Leere/ungültige Zeitwerte und alte Snapshots sind nachvollziehbar. Deckt V09–V12 ab.

## E06 – Allgemeine Dateisuche

**Status:** Implementiert; isolierte Linux-Nachweise und verbleibende Plattformgrenzen siehe [ACCEPTANCE.md](ACCEPTANCE.md) und [STORAGE_EXPLORER.md](STORAGE_EXPLORER.md).

**Nutzwert:** Alle erfassten Dateien durchsuchen, auch ohne Duplikate. Voraussetzung: bestehender Index; E04 für Listen-/Reveal-Anbindung.

**Lieferumfang:** Eigenständige `FileQuery` mit Name/Pfad, Endung, dokumentierten Wildcards, minimaler/maximaler logischer Größe, leeren Dateien und leeren Verzeichnissen. Gemeinsame Ergebnisliste und nichtinteraktive CLI-Ausgabe. Bestehende `DuplicateQuery` und ihre Semantik für außenliegende Kopien bleiben kompatibel.

**Abnahme:** Einzigartige/unlesbare/duplizierte Dateien, leere Verzeichnisse, keine Endung, Unicode, Wildcard-Escaping und widersprüchliche Größenintervalle. Treffer nutzen nur Snapshot-Daten. Deckt F01–F03/F05/F09 und Grundlagen der Profile Space Hogs/Empty Directories ab.

## E07 – Datums- und Attributfilter

**Nutzwert:** Alte Backups und temporäre/attributbezogene Dateien gezielt finden. Voraussetzungen: E06; kompatible Metadatenmigration wie E02.

**Lieferumfang:** Optionale Erstellungs-/Zugriffszeiten und portable, plattformspezifisch ergänzte Attribute erfassen. Änderungs-, Erstellungs- und Zugriffsintervalle in `FileQuery`; klar definierte Regeln für temporäre Dateien. UTC als Speicherformat, explizite Anzeige-/Filterzeitzone und vorzeichenbehaftete Zeitwerte bewahren. Zugriffsalter ist wegen Dateisystemregeln und Lesezugriffen nur eingeschränkt aussagekräftig.

**Abnahme:** Nicht unterstützte Birth-/Access-Zeit, fehlende Attribute, Tagesgrenzen, DST und alte Snapshots. Ein unbekanntes Datum erfüllt keinen Datumsfilter als vermeintliches sehr altes Datum. Deckt F06–F08/F10/F11 ab.

## E08 – Erweiterte Filter und Suchprofile

**Nutzwert:** Wiederkehrende Analysen speichern und kombinieren. Voraussetzungen: E05–E07; Duplikatprofile mit vorhandenen Gruppen, zusätzliche Modi später E19.

**Lieferumfang:** Validierter gemeinsamer Ausdrucksbaum für AND/OR und begrenzte Regex-Suche. Vordefinierte Profile aus der Eingabe: Space Hogs, Forgotten Files, Duplicate Archives, Empty Directories, Old Backups, Media Files, Duplicate Downloads und Development Clutter. Profile mit eigenem Namen und versionierter Filterdefinition lokal speichern, in CLI/GUI/TUI laden/bearbeiten. Pfad-/Zeit-/Endungsregeln erklären statt vermeintlich sichere Löschkandidaten versprechen.

**Abnahme:** AND gilt weiterhin für dieselbe Datei/Kopie, OR und Gruppierung sind explizit; fehlerhafte Ausdrücke ändern keine aktive Abfrage. Profile roundtrippen verlustfrei; relative Altersfilter verwenden einen festen Auswertungszeitpunkt. „Duplicate Archives“ vergleicht ganze Archive. Deckt F04/F12–F14 und alle acht vorgeschlagenen Profile ab.

## E09 – Vorläufige Ergebnisse während des Scans

**Nutzwert:** Speicherverteilung bereits während langer Scans sehen. Voraussetzung: bestehende Ereignis-/Job-Pipeline; E04 für die Exploreransicht.

**Lieferumfang:** Gedrosselte, versionierte Fortschrittssnapshots mit vorläufigen Verzeichnissummen und erfassten Dateien; Kennzeichnung „vorläufig“. GUI/TUI können navigieren, ohne die Scanarbeit zu blockieren; CLI kann optional strukturierte Fortschrittsereignisse getrennt vom finalen Report liefern. Vollständige Duplikatgruppen erst nach gültiger Abschlussprüfung veröffentlichen.

**Abnahme:** Abbruch/Fehler in jeder Phase, unveränderte letzte abgeschlossene Analyse, langsame Renderer und begrenzte Ereigniswarteschlange. Finales Ergebnis entspricht einem Scan ohne Live-Ansicht. Deckt S08 ab.

## E10 – Messbare Scannerleistung

**Nutzwert:** Beschleunigung und Ressourcennutzung nachvollziehbar machen. Voraussetzung: bestehender Scanner, E09 bei geänderter Ereignisstrategie.

**Lieferumfang:** Reproduzierbare lokale Benchmarks und Metriken für Traversierung, Teil-/Vollhash, Laufzeit, Dateien/s, gelesene Bytes/s und RAM-Spitze. Danach begrenzte parallele Verzeichniserfassung mit deterministischer Ergebnissortierung, weiterhin getrennte Limits für Traversierung/Hashing/offene Dateien. Speicherbedarf des vollständigen Kandidaten-/Analyseindexes dokumentieren.

**Abnahme:** Synthetische breite/tiefe Bäume, viele kleine und wenige große Dateien, langsamer Quelladapter, Abbruch und harte Ressourcenlimits. Gruppen/Kennzahlen bleiben gleich; Benchmark mit Baseline und gemessener Verbesserung/Mehrkosten, ohne unbelegte Performancegarantie. Ausschließlich lokale Diagnostik, keine externe Telemetrie. Deckt S07/X10 ab.

## E11 – Historienauswahl und benannte Snapshots

**Nutzwert:** Frühere Scans gezielt wiederfinden und offline öffnen. Voraussetzungen: vorhandenes SQLite; E01 für Volume-Identität.

**Lieferumfang:** Scanliste mit ID, Name, Zeitpunkt, Wurzeln, wirksamen Optionen und Teilstatus. Auswahl/Benennung in CLI, GUI und TUI; GUI lädt nicht mehr nur den letzten Scan. Verfügbarkeit von Quellen getrennt vom Snapshot-Inhalt anzeigen. Katalog-Metadaten bilden die Grundlage für E19.

**Abnahme:** Mehrere Scans derselben/verschiedener Wurzeln, Neustart, vollständig entfernte künstliche Quelle, alte unbenannte Scans und widersprüchliche Gerätenamen. Snapshot-ID ist stabil; Dateipfade bleiben mit ihrer nativen Kodierung gespeichert. Plattformfremde Snapshots mit inkompatiblen Pfaden klar ablehnen bzw. nur in ausdrücklich unterstützter Berichtssicht öffnen. Deckt H02 und Grundlage X11 ab.

## E12 – Zwei Scans vergleichen

**Nutzwert:** Wachstum, Schrumpfung und Dateiveränderungen erkennen. Voraussetzungen: E11; wirksame Scanoptionen aus E03.

**Lieferumfang:** Gemeinsamer Diff für kompatible Wurzeln mit Verzeichnis-Deltas, hinzugefügten/entfernten Dateien und beobachtbaren Metadaten-/Hashänderungen. Vorzeichenbehaftete Differenzen ohne u64-Unterlauf. CLI-Text/JSON, GUI-Vergleichsliste und TUI-Vergleich. Unterschiedliche Ausschlüsse, Teilresultate und nicht erfasste Bereiche sichtbar abgrenzen.

**Abnahme:** Deterministischer synthetischer Vorher-/Nachher-Bestand, unveränderte Datei, Wachstum, Schrumpfung, leere Verzeichnisse, Fehler und geänderte Scanoptionen. Nicht gelesene/ausgeschlossene Pfade gelten nicht als sicher gelöscht; fehlender Hash ist keine nachgewiesene Inhaltsgleichheit. Deckt H03–H05 und die Dateiebene der Eingabe ab.

## E13 – Duplikatverlauf und Speicherentwicklung

**Nutzwert:** Neue Redundanz und historische Einsparpotenziale erkennen. Voraussetzung: E12.

**Lieferumfang:** Neue/beseitigte Gruppen anhand Inhalt statt scanlokaler IDs vergleichen, Historie von logischen/allokierten Größen und theoretischem Einsparpotenzial. Zeitreihen in GUI und tabellarische/Balkenansicht in TUI/CLI. Verschiebungs-/Umbenennungshinweise nur bei ausreichenden Identitäten/Hashes; Mehrdeutigkeit explizit statt raten.

**Abnahme:** Geänderte Gruppen-IDs, Hardlinks, gleicher Inhalt an mehreren neuen Pfaden und unvollständige Hashabdeckung. Beseitigte Gruppe bedeutet nicht nachweislich physisch freigegebene Blöcke. Historische Kennzahlen behalten ihre ursprüngliche Bedeutung. Deckt H06 und zusätzliche Duplikat-/Umbenennungshistorie ab.

## E14 – CSV und gezielte Exporte

**Nutzwert:** Listen und gefilterte Ergebnisse weiterverarbeiten. Voraussetzungen: bestehende Reports, E06 für alle Dateitreffer; E11 für komfortable Snapshot-Auswahl.

**Lieferumfang:** Export von vollständigen Dateilisten, Duplikatgruppen und aktuellen allgemeinen/duplikatbezogenen Treffern nach CSV/Text/JSON. Gemeinsamer Exportdienst, CLI-stdout/-Zieldatei und GUI/TUI-Aktion. Exportumfang, Filter, Quellscan, Einheiten, Status und Schema klar angeben. Ungefilterte Treemap-Daten nicht versehentlich als gefilterte Dateiliste bezeichnen.

**Abnahme:** Unicode/native Pfade, Anführungszeichen, Zeilenumbrüche, Tabellenkalkulations-Formelpräfixe und Werte >2^53 ohne Präzisionsverlust. Keine Scanquelle als Ausgabe überschreiben; fehlgeschlagene Ausgabe hinterlässt keine vermeintlich vollständige Datei. Scan-/Report-JSON bleibt kompatibel. Deckt R01/R04/R07 und dedizierte Exporte für R05 ab.

## E15 – Offline-HTML und portabler SQLite-Bericht

**Nutzwert:** Ergebnisse ohne Anwendung ansehen bzw. definiert weitergeben. Voraussetzungen: E05/E11/E14, Vergleichsberichte nach E12/E13.

**Lieferumfang:** Eigenständiger HTML-Bericht ohne externe Ressourcen, mit Tabellen, optional Diagrammen und ausgewiesenen Filtern/Teilstatus. Ausgewählten Scan als portable SQLite-Datei mit Schema-/Versionsvertrag exportieren; Wiederladen über validierten Import oder expliziten Berichtmodus innerhalb der bestehenden State-Schutzgrenzen. Exportdatei darf nicht mit interner laufender Datenbank verwechselt werden.

**Abnahme:** Bösartige Dateinamen HTML-escapen, keine Remote-Abfragen, sensible Pfade bewusst im gewählten Exportumfang. SQLite-Roundtrip, fremde/neuere Schemas, fehlende Daten, sichere Ausgabepfade und unveränderte Quelldatenbank. Deckt R08/R09 ab.

## E16 – Persistenter Hash-Cache

**Nutzwert:** Unveränderte Kandidaten bei Folgescans nicht erneut vollständig lesen. Voraussetzungen: versionierte Persistenz; stabile Datei-/Volume-Identität, soweit die Quelle sie bietet (E01).

**Lieferumfang:** Separater Cache für Teil-/Vollhash mit Algorithmus-/Sample-Version, Größe, Änderungsmarkern und Identität; keine Gleichsetzung mit gespeicherten Scans. Cache-Hits/Misses lokal ausweisen, Cache deaktivieren/neu prüfen können. Unsichere Quellen ohne belastbare Identität konservativ erneut lesen. Hashherkunft und verbliebene Änderungsgrenzen sichtbar machen.

**Abnahme:** Dateiaustausch, gleiche Größe bei geändertem Inhalt, Hardlinks, veränderte Sample-Version, Laufwerksbuchstaben-Reuse, beschädigter Cache und Hash-Abbruch. Lesen/Hashen vor und nach Metadatenprüfungen bleibt Pflicht. Metadatenidentität garantiert keine Inhaltsidentität bei zurückgesetzten Zeiten; daher keine absolute Sicherheit versprechen und vor V3 frisch verifizieren. Deckt X06 ab.

## E17 – Inkrementelle Wiederholung und Watcher

**Nutzwert:** Änderungen effizient erfassen. Voraussetzungen: E11/E16; Vergleichsregeln aus E12.

**Lieferumfang:** Zuerst expliziter inkrementeller Rescan, danach optionaler lokaler Watch-Modus. Änderungen, neue/entfernte Pfade und betroffene Gruppen neu berechnen; vollständiger Rescan als Rückfall. Watcher nur Hinweise, kein alleiniger Wahrheitsnachweis. Offline-Quellen und Lücken/Überlauf erkennen; neue abgeschlossene Snapshots statt historische Scans umzuschreiben.

**Abnahme:** Verzeichnisverschiebung, Löschung, Mountverlust, Event-Duplikate/-Verlust, Überlauf, Neustart und Abbruch. Ergebnis bei zugänglichem unverändertem Bestand entspricht einem frischen vollständigen Scan; Teilzugriff darf keine sicheren Löschereignisse vortäuschen. Deckt S15/X07 ab.

## E18 – Scheduling und lokale Grenzwerte

**Nutzwert:** Wiederkehrende Analysen ohne geöffnetes UI ausführen. Voraussetzungen: E08/E11/E14; Cache/inkrementelle Nutzung optional E16/E17.

**Lieferumfang:** Dokumentierter, nichtinteraktiver Profil-/Reportvertrag für Windows-Aufgabenplanung und Linux-Timer/Cron; zunächst Beispiele und explizit erzeugte Konfiguration statt automatisch installierter Dienste. Locks für überlappende Läufe, Aufbewahrung eigener Reports, Status/Fehler und lokale Grenzwerte mit maschinenlesbarer Ausgabe. Desktopbenachrichtigung nur als optionale lokale Ergänzung; kein E-Mail-Dienst.

**Abnahme:** Zeitzone/DST, offline Quelle, verpasster/gleichzeitiger Lauf, Abbruch und Speicherfehler. Vorhandene CLI-Exit-Codes kompatibel halten bzw. zusätzliche Alarmzustände explizit versionieren. Keine persönlichen Scheduler-Aufgaben während der Entwicklung anlegen. Deckt H08/H09/R14 ab.

## E19 – Zusätzliche Duplikatansichten und Offline-Katalog

**Nutzwert:** Redundanz zwischen Beständen und einzigartige Dateien erkennen. Voraussetzungen: bestehende Hashgruppen; E01/E11 für scanübergreifende Quellidentität, E06 für Trefferlisten. In kleine Umsetzungsschritte aufteilen, jeder mit eigener Abnahme:

1. **E19a – Kandidaten und Verifikation:** Namens-/Größen-/Metadatenmodi klar als Kandidatensuche kennzeichnen; optionaler Bytevergleich mit Abbruch und Änderungserkennung. Unvollständige Vergleiche nie zu verifizierten Gruppen hochstufen. Abnahme: Namens-/Inhaltsgegensätze und kollidierende Test-Hashwerte.
2. **E19b – Einzigartige Dateien und identische Verzeichnisse:** Eindeutigkeit innerhalb ausdrücklich gewählter vollständiger Bestände; Fehler/ausgeschlossene Dateien als unbekannt. Verzeichnissignatur mit definierter Pfad-, Leerordner-, Hardlink- und Inhaltssemantik, keine Identität nur aus Summen. Abnahme: leere/verschachtelte Ordner, Fehler und Hardlink-Aliase.
3. **E19c – Redundanzmatrix und Katalog:** Paarweise gemeinsame Inhaltsbytes je gewählter Wurzel/Volume, jeden Inhalt pro Paar einmal zählen. Zellen sind nicht additiv. Offline-Katalog über ausgewählte Snapshots mit sichtbarer Aktualität/Verfügbarkeit und Vermeidung doppelter Zählung derselben Quelle. Abnahme: drei überlappende Volumes, doppelte Snapshots und unvollständige Hashabdeckung.

**Abnahme:** Gleiche Namen bei verschiedenem Inhalt, verschiedene Namen bei gleichem Inhalt, absichtlich kollidierende Test-Hashwerte für Byteprüfung, Hardlinks, leere Dateien/Verzeichnisse und Inhaltsmenge auf drei Volumes. Vorhandene Snapshots hashen nicht jede Datei vollständig: unzureichende Hashabdeckung melden oder expliziten vollständigen Katalogscan anbieten, keine vollständigen Überschneidungen behaupten. Deckt D01/D02/D10/D11, optionale Byteprüfung und X05/X11 ab.

## E20 – Erhaltungsregeln und Auswahl

**Nutzwert:** Kontrolliert festlegen, welche Kopien erhalten bleiben sollen. Voraussetzungen: E08/E19; weiterhin keine Quellschreibzugriffe.

**Lieferumfang:** Manuelle Auswahl, bevorzugte Verzeichnisse, älteste/neueste Kopie, persistente Regeln/Favoriten und Metadatenvergleich nebeneinander. Regelkonflikte und unbekannte Zeitfelder erklären. Ausgewählte Fundorte von physisch unabhängigen Kopien unterscheiden; mindestens eine unabhängige Kopie erhalten. Optionaler Inhaltsvergleich wird separat eingegrenzt, keine allgemeine Dateivorschau als V1-Feature.

**Abnahme:** Widersprüchliche Präferenzen, Zeitgleichheit/-unbekannt, Hardlink-Aliase, externe Gruppenkopien und veraltete Snapshots. Regelvorschläge bleiben überprüfbar und überschreiben keine manuelle Auswahl stillschweigend. Deckt D12–D16 und Auswahlteil C11 ab.

## E21 – Bereinigungsplan und Dry-Run

**Nutzwert:** Auswirkungen einer Auswahl vor jeder Dateioperation prüfen. Voraussetzung: E20; eigener Planungsdienst getrennt von Scanner/Analyse.

**Lieferumfang:** Versionierter Operationsplan mit Erhaltungsentscheidung, Schutzverzeichnissen, Quellen-/Zielidentität, Vorbedingungen, Warnungen und Planprotokoll. Lösch-/Verschiebe-/Hardlink-Simulation, erwartete theoretische Einsparung und getrennte Unsicherheiten allokierter Blöcke. Text-/JSON-Plan sowie GUI/TUI-Vorschau; keine Dateioperationen ausführen.

**Abnahme:** Ganze Gruppe ausgewählt, geschützte Wurzel, Zielkollision, fremdes Volume, Offline-Quelle, Hardlink-Aliase und inzwischen veränderte Dateien. Dry-Run verändert nur eigene Plandaten, Quelle bleibt byte-/strukturidentisch. Vorschau ist keine Zusicherung späterer Ausführbarkeit. Deckt X09, Plananteil C11/C12 und Sicherheitsvoraussetzungen der Eingabe ab.

## E22 – V3: kontrollierte Dateioperationen

**Nutzwert:** Nach gesonderter Produktfreigabe tatsächlich bereinigen. Voraussetzungen: vollständige Plattformabnahme und E19–E21; explizit aktivierter V3-Modus. In getrennten vertikalen Schritten umsetzen:

1. **E22a – Papierkorb:** Plan prüfen, explizite Bestätigung, jede Quelle unmittelbar frisch prüfen, protokolliert in den plattformeigenen Papierkorb verschieben. Nicht unterstützte Ziele verweigern statt still permanent löschen. Abnahme: Wiederaufnahme/Fehlerjournal und nicht unterstützter Papierkorb.
2. **E22b – Verschieben:** Zielkollisionen, Volumewechsel, Metadaten und Teilerfolge behandeln; Quellverlust bei fehlgeschlagenem Kopieren verhindern. Vorbedingungen unmittelbar vor jedem Schritt erneut prüfen. Abnahme: voller Datenträger, Zielkollision und Abbruch während Volumewechsel.
3. **E22c – Hardlink-Deduplizierung:** Nur geeignete Quellen desselben Dateisystems/Volumes, unabhängige Erhaltungskopie und frisch verifizierter Inhalt; gemeinsame künftige Inhaltsänderungen ausdrücklich erklären. Verhalten bei Rennen/Abbruch begrenzen und dokumentieren. Abnahme: fremdes Volume, ausgetauschte Quelle und geänderte Identität.

**Abnahme:** Ausschließlich synthetische Wegwerfbestände in Linux-/Windows-Testumgebungen, Austausch nach Bestätigung, Teilfehler, Zielbelegung, fehlende Rechte, Absturz/Neustart und Journalwiederaufnahme. Kein pauschales Rollbackversprechen für mehrere Dateisystemoperationen. Bereinigungsjournal enthält tatsächliche Erfolge/Fehler. Permanentes Löschen bleibt optionale separate Entscheidung O06. Deckt D17/C04–C06/C10–C12 ab; C04 zunächst über Papierkorb.

## Optionale, zurückgestellte Slices

Diese Punkte schließen die restlichen Ideen nachvollziehbar ein, sind aber **keine Voraussetzung** für V1 oder die empfohlene erste V2-Etappe.

| ID | Umfang / Voraussetzung | Abnahme vor Übernahme |
|---|---|---|
| O01 | NTFS-MFT, ADS und Windows-Snapshot-/VSS-Lesen; E02/E10/E12 und eigene Windows-Testumgebung. | Zunächst je Backend getrennten Slice schneiden. Semantische Gleichheit mit generischem Scanner, Rechte-/Fehlerfälle, ADS-Größen ohne Doppelzählung und reproduzierbare Performance. Nur lesend, keine NTFS-Kompression ausführen. S16/S17/H07. |
| O02 | SSH, VHDX und S3/Azure Blob/Google Drive; zunächst Adapter-/Identitätskonzept. | Pro Quellentyp eigener Slice und explizite Umfangsentscheidung. Read-only-Testquellen, Anmeldegeheimnisse getrennt, Verbindungsfehler, Remote-Identitäten, keine Behauptung lokaler Block-/Hardlink-Semantik. Cloud widerspricht dem bisherigen rein lokalen Betrieb und braucht vor Umsetzung eine bewusste Produktentscheidung. S18–S20. |
| O03 | Besitzerbasierte Analyse; E02/E05/E07. | Plattformübergreifende Besitzer-/ID-Semantik, unbekannte/nicht auflösbare IDs, keine Berechtigungsänderung. V13. |
| O04 | Archiv-Inhaltssuche und Volltextsuche; E06/E08. | Je Funktion eigene Eingrenzung. Ressourcenlimits, verschachtelte/defekte Archive, keine Extraktion in Scanquellen, Status für nicht unterstützte Inhalte. F15/F16. |
| O05 | XLSX, PDF und Diagrammbilder; E05/E14/E15. | Je Format eigener Writer; numerische Präzision, Formel-/Pfadschutz, reproduzierbares Layout und Sichtprüfung mehrseitiger Ausgaben. R10–R12. |
| O06 | Kopieren, Archivieren, Massenumbenennen und optional permanentes Löschen; E21/E22. | Jede Operation separat freigeben, planen und mit Journal/Fehlerszenarien prüfen. Kein unbemerkter Ersatz nicht verfügbarer Papierkorbfunktionen. C07–C09 sowie permanente Variante C04. |

Nicht eingeplant bleiben MTP, Outlook/SharePoint, 3D-Treemap, Suche nach Berechtigungen, Änderung von Berechtigungen, aktive NTFS-Kompression und E-Mail-Versand (S21/S22/V15/F17/C13/C14/R15). Sie sind im [Abgleich](FEATURE_AUDIT.md) bewusst als X ausgewiesen.
