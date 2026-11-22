# Duplicate Hunter – Vision

## Idee

**Duplicate Hunter** ist eine schnelle, ressourcenschonende Anwendung zum Auffinden und Analysieren doppelter Dateien unter Windows und Linux.

Sie erkennt identische Dateien unabhängig von Dateinamen und Speicherort und macht sichtbar, wo Speicherplatz durch redundante Dateien belegt wird.

Die Anwendung arbeitet vollständig lokal, ohne Cloud oder Server.

## Ziel

Duplicate Hunter soll nicht nur Duplikate auflisten, sondern die Speicherbelegung und Dateistruktur **verständlich, interaktiv und visuell erforschbar machen**.

Dafür bietet die Anwendung zwei zentrale Ansichten:

- **Treemap:** Hierarchische Visualisierung der Verzeichnisse. Flächengrössen zeigen den Speicherverbrauch, Farben den Duplikatanteil. Per Drill-down lässt sich bis auf Dateiebene navigieren.
- **Duplikatliste:** Identische Dateien werden unabhängig von ihrem Speicherort gruppiert. Filter, Sortierung und Detailinformationen ermöglichen eine gezielte Analyse.

Beide Ansichten sind miteinander verknüpft und ermöglichen den direkten Wechsel zwischen Verzeichnisstruktur und Duplikatgruppen.

## Drei Oberflächen – eine Engine

Duplicate Hunter bietet drei unterschiedliche Zugänge zur selben Funktionalität:

| Oberfläche | Einsatzzweck |
|---|---|
| **Desktop GUI** | Grafische Analyse mit interaktiver Treemap und Duplikatliste |
| **Terminal TUI** | Vergleichbare Visualisierung und Bedienung direkt im Terminal |
| **CLI** | Automatisierte Scans, Reports und Skriptintegration |

Alle drei Oberflächen verwenden eine gemeinsame, unabhängig entwickelte **Rust-Engine**.

Die GUI und TUI sollen funktional weitgehend gleichwertig sein, ohne die unterschiedlichen Möglichkeiten von Desktop und Terminal zu ignorieren.

## Technologie

- **Rust:** Scanner, Duplikaterkennung und gemeinsame Anwendungslogik
- **Tauri 2 + React/TypeScript:** Desktop GUI
- **Ratatui:** Interaktive Terminaloberfläche
- **clap:** Kommandozeileninterface (`dphunt`)
- **BLAKE3:** Inhaltsbasierte Duplikaterkennung
- **Rayon:** Parallele Dateiverarbeitung
- **SQLite:** Lokale Speicherung von Scan-Ergebnissen und Cache

Unterstützt werden lokale Laufwerke, Verzeichnisse, externe Datenträger und eingebundene NAS-Freigaben unter Windows und Linux.

## Entwicklungsstrategie

### V1 – Erkennen und Visualisieren

- Verzeichnisse und Laufwerke scannen
- Identische Dateien zuverlässig erkennen und gruppieren
- Speicherverbrauch und Duplikatanteile visualisieren
- Interaktive Treemap mit Drill-down
- Duplikatliste mit Filtern und Sortierung
- GUI, TUI und grundlegende CLI bereitstellen

**V1 arbeitet ausschliesslich lesend. Dateien werden weder verändert noch gelöscht.**

### Spätere Erweiterungen

- SQLite-basierter Scan-Cache zur Beschleunigung wiederholter Scans
- Erweiterte Statistiken, Filter und Exporte
- Sichere, kontrollierte Bereinigung erkannter Duplikate
- Erweiterte CLI-Automatisierung und Headless-Betrieb

## Leitprinzipien

**Ein Core, drei Oberflächen.** Keine duplizierte Geschäftslogik.

**Visualisierung statt Datenfriedhof.** Duplikate und Speicherverbrauch sollen auf einen Blick verständlich werden.

**Sicherheit vor Bereinigung.** Erkennung und Analyse sind strikt von dateiverändernden Operationen getrennt.

**Performance durch Rust.** Speicher- und ressourcenschonende Verarbeitung auch grosser Dateibestände.

**Lokal und plattformübergreifend.** Keine Cloud-Abhängigkeit, keine Telemetrie, Windows und Linux.

## Projektcharakter

Duplicate Hunter ist ein praxisorientiertes Open-Source- und Portfolio-Projekt.

Es demonstriert den gezielten Einsatz von Rust für performante Dateiverarbeitung sowie die Wiederverwendung einer gemeinsamen Engine über Desktop-, Terminal- und Kommandozeilenoberflächen hinweg.
