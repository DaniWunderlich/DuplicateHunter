# Projektunterlagen

- [Vision](../doc/VISION.md) – ursprüngliche Produktziele
- [Spezifikation 0.1](../doc/SPEC.md) – maßgeblicher V1-Umfang
- [Entwicklungsplan](IMPLEMENTATION_PLAN.md) – Reihenfolge, Entscheidungen und Abnahmekriterien
- [Featureabgleich zur TreeSize-Ideensammlung](FEATURE_AUDIT.md) – jede Idee mit Codebefund, Umsetzungsgrad und verbleibender Lücke, Stand 3. Dezember 2026
- [Erweiterungsplan in Slices](FEATURE_ROADMAP.md) – priorisierte V2-Erweiterungen, Bereinigungsplanung, getrennte V3-Ausführung und optionale Ideen
- [Lokale Entwicklung](DEVELOPMENT.md) – Docker-Sandbox, Werkzeuge und Grenzen
- [Engine, CLI und Persistenz](SCANNING.md) – Datenmodell, Aufrufe, Exit-Codes und Prüfgrenzen
- [Gemeinsame Analyse und Treemap](ANALYSIS.md) – Filtersemantik, Navigation, View-Modelle und Layout
- [Terminal-TUI](TUI.md) – interaktive Demo, Tastaturbedienung, Hintergrundjobs und Terminaltests
- [Desktop-GUI](DESKTOP.md) – Tauri/React, Bedienung, gemeinsame Rust-Dienste, Browser- und native Tests
- [Native Vorabversion](NATIVE_PREVIEW.md) – reguläre Buildvariante, gemeinsame Reports, Ordnerauswahl und Linux-/Windows-Builds
- [V1-Abnahme und Plattformnachweise](ACCEPTANCE.md) – Kriterienmatrix, Linux-Belege und vorbereitete Windows-CI mit offenem Lauf
- [Lizenzoptionen](LICENSING_OPTIONS.md) – Wiedervorlage zum ersten nutzbaren CLI-Meilenstein, noch keine Auswahl

Die vorhandenen Ausgangsdokumente bleiben unverändert unter `doc/`. Neue Entwicklungsdokumentation liegt gemäß Spezifikation unter `docs/`.

Der Featureabgleich ist ein statischer Abgleich des aktuellen Codes und vorhandener Tests, kein neuer Testlauf. Die ursprüngliche V1-Abnahme bleibt verbindlich; Vorschläge für einen umfassenderen Storage Analyzer sind im Erweiterungsplan als geplante Arbeit gekennzeichnet.
