# Duplicate Hunter – Technical Specification

**Version:** 0.1  
**Status:** Initial Draft  
**Plattformen:** Windows, Linux  
**Lizenz:** Open Source, Lizenz noch festzulegen

## 1. Ziel und Scope

Duplicate Hunter ist eine lokale Anwendung zur performanten Erkennung, Analyse und Visualisierung identischer Dateien.

Die Anwendung stellt drei Oberflächen bereit:

- **GUI:** Desktop-Anwendung mit interaktiver Treemap
- **TUI:** Terminal-Anwendung mit vergleichbarer Funktionalität
- **CLI:** Kommandozeilenwerkzeug für Scans, Reports und Automatisierung

Alle Oberflächen verwenden dieselbe Rust-Engine und dieselben Datenmodelle.

### V1 – Funktionsumfang

- Mehrere Verzeichnisse und Laufwerke scannen
- Lokale, externe und eingebundene Netzwerk-Dateisysteme unterstützen
- Identische Dateien inhaltsbasiert erkennen
- Duplikate unabhängig von Dateinamen und Speicherort gruppieren
- Speicherverbrauch und Duplikatanteile berechnen
- Hierarchische Treemap mit Drill-down
- Duplikatgruppen mit Fundorten anzeigen
- Filter, Suche und Sortierung
- Scanfortschritt und Fehler anzeigen
- Grundlegende CLI für Scans und Reports

**V1 ist strikt read-only.**

Es werden keine Dateien gelöscht, verschoben, umbenannt oder inhaltlich verändert.

### Nicht Bestandteil von V1

- Bereinigung oder Löschung von Duplikaten
- Hardlink- oder Symlink-Verwaltung
- Persistenter Scan-Cache zur Wiederverwendung von Hashes
- Dateivorschau
- Cloud- oder Serverbetrieb
- Automatisierte Hintergrundscans
- Komplexe Statistiken und Reporting

---

## 2. Technologie-Stack

| Komponente | Technologie | Aufgabe |
|---|---|---|
| Sprache | Rust | Gemeinsame Engine |
| Desktop | Tauri 2 | Native Desktop-Anwendung |
| Frontend | React + TypeScript | GUI |
| Build | Vite | Frontend-Build |
| TUI | Ratatui | Terminaloberfläche |
| Terminal I/O | Crossterm | Tastatur und Terminalsteuerung |
| CLI | clap | Kommandozeileninterface |
| Scanner | walkdir | Dateisystem-Traversierung |
| Hashing | BLAKE3 | Inhaltsbasierte Erkennung |
| Parallelisierung | Rayon | Parallele Verarbeitung |
| Datenbank | SQLite | Persistierte Scan-Ergebnisse |
| Serialisierung | serde | Gemeinsame Datenformate |
| Logging | tracing | Diagnose und Fehleranalyse |

Rust und Node.js werden für die Entwicklung benötigt. Die ausgelieferten Anwendungen benötigen keine separate Rust- oder Node.js-Laufzeit.

Abhängigkeiten werden im Projekt versioniert und über Lockfiles reproduzierbar aufgelöst.

---

## 3. Architektur

Die Anwendung wird als **Rust Workspace mit mehreren Crates** aufgebaut.

```text
duplicate-hunter/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── VISION.md
├── SPEC.md
│
├── crates/
│   ├── dh-core/
│   │   ├── scanner/
│   │   ├── hashing/
│   │   ├── duplicates/
│   │   └── models/
│   │
│   ├── dh-data/
│   │   └── sqlite/
│   │
│   ├── dh-app/
│   │   ├── services/
│   │   ├── filters/
│   │   ├── navigation/
│   │   └── view_models/
│   │
│   └── dh-treemap/
│       └── layout/
│
├── apps/
│   ├── desktop/
│   │   ├── src/              # React / TypeScript
│   │   └── src-tauri/        # Tauri
│   │
│   └── terminal/
│       ├── src/
│       └── Cargo.toml
│
├── docs/
│   ├── README.md
│   ├── architecture.md
│   ├── scanning.md
│   └── ui.md
│
└── tests/
```

### Verantwortlichkeiten

**dh-core**

- Dateisystem-Scanning
- Hashberechnung
- Duplikaterkennung
- Fachliche Datenmodelle
- Scanstatus und Fehlerbehandlung

**dh-data**

- SQLite-Anbindung
- Persistierung abgeschlossener Scan-Ergebnisse
- Datenbankmigrationen
- Vorbereitung für späteren Scan-Cache

**dh-app**

- Gemeinsame Anwendungslogik
- Filter und Sortierung
- Navigation zwischen Verzeichnissen und Duplikatgruppen
- Aufbereitung der Daten für GUI und TUI

**dh-treemap**

- Hierarchische Layoutberechnung
- Gewichtung der Flächen
- Berechnung normalisierter Rechteckkoordinaten
- Unterstützung verschiedener Visualisierungsmodi

**apps/desktop**

- Tauri-Kommandos
- React-Oberfläche
- Grafische Treemap
- Interaktive Duplikatliste

**apps/terminal**

- Ratatui-TUI
- clap-CLI
- Terminalgerechte Darstellung der Treemap
- Text- und JSON-Ausgabe

### Architekturprinzipien

- Keine Geschäftslogik in React oder Ratatui duplizieren.
- Keine direkte Datenbankabhängigkeit der UI.
- Scanner und Hashing unabhängig von Tauri entwickeln.
- Gemeinsame fachliche Modelle für alle Oberflächen.
- Plattformabhängige Dateisystemoperationen kapseln.
- Keine Netzwerkdienste oder Serverkomponenten.

---

## 4. Duplikaterkennung

### 4.1 Scan-Pipeline

Die Erkennung erfolgt mehrstufig, um unnötiges Lesen grosser Dateien zu vermeiden.

```text
Dateisystem
    │
    ▼
1. Verzeichnisse traversieren
    │
    ▼
2. Dateien und Metadaten erfassen
    │
    ▼
3. Gruppierung nach Dateigrösse
    │
    ▼
4. Teil-Hash für Kandidaten
    │
    ▼
5. Vollständiger BLAKE3-Hash
    │
    ▼
6. Duplikatgruppen bilden
    │
    ▼
7. Ergebnisse persistieren
    │
    ▼
8. GUI / TUI / CLI
```

### Phase 1 – Dateisystem-Scan

Für jede reguläre Datei werden mindestens erfasst:

- Vollständiger Pfad
- Dateiname
- Dateigrösse
- Änderungszeitpunkt
- Dateisystemidentität, soweit verfügbar
- Scanstatus

Symbolische Links werden in V1 nicht verfolgt.

Nicht lesbare Dateien und Verzeichnisse werden protokolliert, ohne den gesamten Scan abzubrechen.

Überlappende Scan-Wurzeln werden erkannt, damit Dateien nicht mehrfach erfasst werden.

### Phase 2 – Grössenvergleich

Dateien gleicher Grösse werden gruppiert.

Dateien mit eindeutiger Grösse benötigen keine Hashberechnung.

### Phase 3 – Teil-Hash

Für verbleibende Kandidaten wird ein BLAKE3-Hash über definierte Dateibereiche berechnet.

Standardvorschlag:

- Erste 64 KiB
- Letzte 64 KiB
- Bei kleinen Dateien vollständiger Inhalt

Der Teil-Hash dient ausschliesslich als Vorfilter und ist kein Nachweis identischer Inhalte.

### Phase 4 – Vollständiger Hash

Verbleibende Kandidaten werden vollständig gelesen und mit BLAKE3 gehasht.

Dateien mit identischer Grösse und identischem vollständigem Hash werden einer Duplikatgruppe zugeordnet.

Die Ergebnisse werden als **hashbasierte Duplikatgruppen** gekennzeichnet. Ein BLAKE3-Hash liefert einen sehr starken Identitätsnachweis, ist jedoch kein mathematisch absoluter Beweis für Bytegleichheit.

Ein optionaler byteweiser Vergleich ist für einen späteren Slice vorgesehen.

### 4.2 Dateisystembesonderheiten

- Dateien können während des Scans verändert werden.
- Nicht lesbare Dateien werden als Fehler erfasst.
- Hardlinks dürfen nicht als unabhängig belegter Speicher gezählt werden.
- Symlinks werden nicht verfolgt.
- Unterschiedliche Dateisysteme können unterschiedliche Metadaten bereitstellen.

Für V1 werden Metadaten vor und nach dem Hashing geprüft.

Bei erkennbaren Veränderungen wird das Ergebnis als ungültig beziehungsweise nicht verifiziert markiert.

Hardlinks werden anhand ihrer Dateisystemidentität erkannt, soweit die Plattform diese zuverlässig bereitstellt.

**Wichtig:** Hashbasierte Gleichheit, physisch getrennte Kopien und tatsächlich freigebbarer Speicherplatz sind unterschiedliche Konzepte.

---

## 5. Datenmodell

### FileEntry

Repräsentiert eine gescannte Datei.

```text
FileEntry
├── id
├── scan_id
├── path
├── name
├── size
├── modified_at
├── filesystem_identity
├── partial_hash
├── full_hash
├── status
└── error
```

### DuplicateGroup

Repräsentiert Dateien mit identischem Inhalt.

```text
DuplicateGroup
├── id
├── size
├── full_hash
├── file_ids[]
├── copy_count
└── potential_savings
```

### DirectoryNode

Repräsentiert ein Verzeichnis innerhalb der gescannten Hierarchie.

```text
DirectoryNode
├── id
├── parent_id
├── path
├── total_size
├── file_count
├── duplicate_file_count
├── duplicate_bytes
└── children[]
```

### ScanResult

```text
ScanResult
├── id
├── roots[]
├── started_at
├── completed_at
├── status
├── total_files
├── total_bytes
├── duplicate_groups
├── potential_savings
└── errors[]
```

Die tatsächliche Persistenzstruktur wird relational normalisiert. Die dargestellten Modelle beschreiben die fachliche API.

### Speicherplatzberechnung

Für eine Duplikatgruppe mit physisch getrennten Kopien gilt vereinfacht:

```text
potential_savings = (copy_count - 1) × file_size
```

Das ist ein theoretischer Wert unter der Annahme, dass eine Kopie erhalten bleibt.

Hardlinks, Dateisystem-Deduplizierung, Kompression und ähnliche Besonderheiten können das tatsächlich freigebbare Volumen beeinflussen.

Deshalb werden zwei Kennzahlen unterschieden:

- **Duplikatvolumen:** Gesamtes Volumen der Dateien, die zu Duplikatgruppen gehören.
- **Theoretisches Einsparpotenzial:** Volumen der überzähligen Kopien unter Berücksichtigung erkannter Hardlinks.

Diese Werte dürfen nicht gleichgesetzt werden.

---

## 6. Treemap

Die Treemap visualisiert die Dateisystemhierarchie.

### Grundprinzip

- Jedes Rechteck repräsentiert ein Verzeichnis oder eine Datei.
- Die Rechteckfläche entspricht einer gewählten Kennzahl.
- Farben visualisieren den Duplikatanteil.
- Per Drill-down wird in Unterverzeichnisse navigiert.
- Breadcrumbs ermöglichen die Rücknavigation.

### Visualisierungsmodi

| Modus | Fläche | Farbe |
|---|---|---|
| Speicherverbrauch | Gesamte Dateigrösse | Duplikatanteil |
| Duplikatvolumen | Volumen duplizierter Dateien | Duplikatanteil |
| Dateianzahl | Anzahl Dateien | Anzahl Duplikatdateien |

Standard: **Speicherverbrauch mit farblichem Duplikatanteil.**

### Gemeinsame Layoutberechnung

Der Rust-Core berechnet die Treemap auf Grundlage einer hierarchischen Datenstruktur.

Vorgesehen ist ein Squarified-Treemap-Algorithmus.

Er liefert normalisierte Rechteckkoordinaten:

```text
TreemapNode
├── id
├── parent_id
├── label
├── x
├── y
├── width
├── height
├── weight
└── duplicate_ratio
```

Die Layoutberechnung berücksichtigt die verfügbare Darstellungsfläche und deren Seitenverhältnis.

### GUI

React rendert die Rechtecke grafisch, beispielsweise mittels SVG.

Unterstützt werden:

- Mausnavigation
- Hover-Informationen
- Auswahl von Verzeichnissen und Dateien
- Drill-down
- Breadcrumb-Navigation
- Wechsel der Visualisierungsmodi
- Direkter Wechsel zur Duplikatliste

### TUI

Ratatui verwendet dieselbe Treemap-Hierarchie und denselben Layoutalgorithmus.

Die Darstellung erfolgt über farbige Terminalzellen.

Navigation:

| Taste | Funktion |
|---|---|
| Pfeiltasten | Rechteck auswählen |
| Enter | Verzeichnis öffnen |
| Backspace | Übergeordnetes Verzeichnis |
| Tab | Ansicht wechseln |
| `/` | Suche |
| `q` | Beenden |

Sehr kleine Rechtecke können zu einem navigierbaren `Other`-Bereich zusammengefasst werden.

Die Terminaldarstellung darf sich in Layout und Detailgrad von der GUI unterscheiden.

---

## 7. Duplikatliste

Die Duplikatliste stellt identische Dateien gruppiert dar.

Jede Gruppe zeigt:

- Repräsentativen Dateinamen
- Dateigrösse
- Anzahl Kopien
- Theoretisches Einsparpotenzial
- Sämtliche Fundorte
- BLAKE3-Hash
- Scanstatus

Unterschiedliche Dateinamen innerhalb einer Gruppe sind zulässig.

### V1-Filter

- Dateiname oder Pfad
- Mindestdateigrösse
- Dateityp beziehungsweise Dateiendung
- Verzeichnis
- Sortierung nach Grösse, Anzahl Kopien oder Einsparpotenzial

GUI und TUI bieten dieselben fachlichen Filtermöglichkeiten.

### Navigation

Aus der Treemap kann die Duplikatliste für ein ausgewähltes Verzeichnis geöffnet werden.

Umgekehrt kann aus der Duplikatliste zur Position einer Datei in der Treemap navigiert werden.

Bei einem Verzeichnisfilter bleiben auch Kopien sichtbar, die ausserhalb des gefilterten Verzeichnisses liegen.

---

## 8. GUI, TUI und CLI

### Desktop GUI

**Stack:** Tauri 2, React, TypeScript, Vite

Hauptbereiche:

```text
Duplicate Hunter
├── Scan
├── Treemap
├── Duplikatliste
└── Einstellungen
```

Die GUI kommuniziert über Tauri-Kommandos mit der Rust-Anwendungslogik.

Länger laufende Scans melden Fortschritt und Fehler über Events.

### Terminal TUI

**Stack:** Ratatui, Crossterm

Die TUI bietet:

- Scanauswahl und Scanstart
- Fortschrittsanzeige
- Interaktive Treemap
- Duplikatliste
- Detailansicht
- Filter und Navigation

Die Bedienung erfolgt primär über die Tastatur.

Terminalgrösse und Farbfähigkeiten werden berücksichtigt.

### CLI

**Stack:** clap

Programmname: `dphunt`

Vorgesehene V1-Kommandos:

```bash
dphunt scan ~/Downloads
dphunt scan /mnt/data /mnt/backup
dphunt report
dphunt report --format json
dphunt tui
```

Der genaue Aufruf unter Windows berücksichtigt die dortigen Pfadkonventionen.

Die CLI verwendet denselben Core und dieselben Scan-Ergebnisse wie GUI und TUI.

Für automatisierte Nutzung werden strukturierte Ausgaben und aussagekräftige Exit-Codes vorgesehen.

Die CLI darf keine interaktive Eingabe voraussetzen.

---

## 9. Persistenz

SQLite dient in V1 zur Speicherung von:

- Scanläufen
- Scan-Wurzeln
- Dateimetadaten
- Hash-Ergebnissen
- Duplikatgruppen
- Scanfehlern

Die Datenbank liegt im plattformüblichen lokalen Anwendungsdatenverzeichnis.

Datenbankmigrationen werden versioniert.

### Abgrenzung V1/V2

V1 speichert Scan-Ergebnisse zur späteren Anzeige.

**V1 verwendet gespeicherte Hashes noch nicht zur Beschleunigung neuer Scans.**

Ein intelligenter Scan-Cache mit Invalidierung anhand von Metadaten und Dateisystemidentitäten ist Bestandteil von V2.

---

## 10. Performance und Ressourcen

Duplicate Hunter soll auch grosse Dateibestände mit vielen Tausend Dateien verarbeiten können.

Grundprinzipien:

- Streaming statt vollständigem Laden von Dateiinhalten
- Hashing nur für relevante Kandidaten
- Begrenzte parallele Verarbeitung
- Konfigurierbare Worker-Anzahl
- Begrenzung gleichzeitiger Dateioperationen
- Fortschrittsmeldungen
- Abbruch laufender Scans
- Keine Blockierung der Benutzeroberfläche

Rayon wird für geeignete parallele Verarbeitung eingesetzt.

Die Parallelität muss insbesondere bei HDDs und NAS-Freigaben begrenzt werden können, da übermässiger Parallelismus die Leistung verschlechtern kann.

GUI und TUI sollen auch während längerer Scans bedienbar bleiben.

---

## 11. Sicherheit und Datenschutz

### Read-only-Prinzip

V1 darf keine Operationen bereitstellen, die gescannte Dateien verändern.

Insbesondere ausgeschlossen:

- Löschen
- Verschieben
- Umbenennen
- Überschreiben
- Hardlink-Erstellung
- Symlink-Erstellung

Die SQLite-Datenbank und eigene Anwendungsdateien dürfen selbstverständlich geschrieben werden.

### Datenschutz

- Vollständig lokale Verarbeitung
- Keine Cloud-Dienste
- Keine Telemetrie
- Keine Übertragung von Dateinamen, Pfaden oder Hashes
- Keine externe Benutzerverwaltung

Dateipfade und Metadaten können sensible Informationen enthalten. Deshalb werden Logs und exportierte Ergebnisse entsprechend behandelt.

---

## 12. Tests und Qualität

### Unit Tests

- Grössengruppierung
- Teil-Hashing
- Vollständiges Hashing
- Duplikatgruppenbildung
- Speicherplatzberechnung
- Filter und Sortierung
- Treemap-Layout

### Integrationstests

- Identische Dateien mit unterschiedlichen Namen
- Unterschiedliche Dateien gleicher Grösse
- Leere Dateien
- Nicht lesbare Dateien
- Verschachtelte Verzeichnisse
- Symbolische Links
- Hardlinks
- Änderungen während des Scans
- Mehrere Scan-Wurzeln
- Scanabbruch
- SQLite-Persistenz

### Plattformtests

Die Anwendung wird unter Windows und Linux getestet.

Plattformspezifische Dateisystemunterschiede werden durch Integrationstests abgedeckt.

### Entwicklungswerkzeuge

- `cargo fmt`
- `cargo clippy`
- `cargo test`
- TypeScript-Typprüfung
- Frontend-Linting
- Automatisierte Builds für Windows und Linux

---

## 13. Dokumentation

Die Projektdokumentation liegt im Verzeichnis `docs/`.

`docs/README.md` dient als zentraler Index.

Dokumentationsprinzipien:

- Markdown als Standardformat
- Kurze, präzise Dokumente
- Sinnvolle interne Verlinkung
- Architekturentscheidungen nachvollziehbar dokumentieren
- Dokumentation bei Änderungen aktualisieren

Die Dokumentation soll die Implementierung erklären, nicht den Quellcode unnötig wiederholen.

---

## 14. Entwicklungsphasen

### V1 – Erkennung und Visualisierung

**Ziel:** Vollständig nutzbare, ausschliesslich lesende Anwendung.

- Rust Workspace und gemeinsamer Core
- Dateisystem-Scanner
- BLAKE3-Duplikaterkennung
- SQLite-Persistenz
- Gemeinsame Treemap-Logik
- Desktop GUI
- Terminal TUI
- Grundlegende CLI
- Duplikatliste, Filter und Navigation
- Tests und Dokumentation

### V2 – Optimierung und Analyse

- Persistenter Scan-Cache
- Inkrementelle Wiederholungsscans
- Erweiterte Filter
- Statistiken
- Zusätzliche Exportformate
- Performanceoptimierungen

### V3 – Sichere Bereinigung

- Auswahl einzelner oder mehrerer Duplikate
- Erneute Prüfung vor Veränderungen
- Optionaler byteweiser Vergleich
- Kontrolliertes Verschieben in den Papierkorb
- Plattformabhängige Sicherheitsmechanismen
- Protokollierung der Bereinigung

Die Bereinigung wird als eigenständige, explizit freizugebende Funktion implementiert.

---

## 15. Definition of Done – V1

V1 gilt als abgeschlossen, wenn:

1. Dieselben Verzeichnisse unter Windows und Linux gescannt werden können.
2. Identische Dateien unabhängig vom Dateinamen erkannt werden.
3. Duplikatgruppen und Speicherkennzahlen korrekt berechnet werden.
4. Die GUI eine interaktive Treemap und Duplikatliste bereitstellt.
5. Die TUI eine funktional vergleichbare Navigation und Darstellung ermöglicht.
6. Die CLI Scans ausführen und Ergebnisse ausgeben kann.
7. Ergebnisse in SQLite gespeichert und erneut angezeigt werden können.
8. Scanfehler und Scanabbrüche kontrolliert behandelt werden.
9. Automatisierte Tests für die Kernfunktionen vorhanden sind.
10. Keine Funktion gescannte Dateien verändert oder löscht.

## 16. Leitprinzip

> **One engine. Three interfaces. Zero unnecessary duplicates.**

Rust übernimmt die performante und zuverlässige Dateiverarbeitung.

GUI, TUI und CLI sind unterschiedliche Zugänge zu derselben fachlichen Funktionalität.

Duplicate Hunter soll zuerst zuverlässig erkennen und verständlich visualisieren. Erst danach kommen Optimierung und sichere Bereinigung.
