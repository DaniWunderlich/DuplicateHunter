# Projektunterlagen

- [Vision](../doc/VISION.md) – ursprüngliche Produktziele
- [Spezifikation 0.1](../doc/SPEC.md) – maßgeblicher V1-Umfang
- [Entwicklungsplan](IMPLEMENTATION_PLAN.md) – Reihenfolge, Entscheidungen und Abnahmekriterien
- [Featureabgleich zur TreeSize-Ideensammlung](FEATURE_AUDIT.md) – jede Idee mit Codebefund, Umsetzungsgrad und verbleibender Lücke, Stand 3. Dezember 2026
- [Erweiterungsplan in Slices](FEATURE_ROADMAP.md) – priorisierte V2-Erweiterungen, Bereinigungsplanung, getrennte V3-Ausführung und optionale Ideen
- [Speicherexplorer E01–E06](STORAGE_EXPLORER.md) – Quellenwahl, belegte Bytes, Scanoptionen, Baum/Rangliste, Statistiken und allgemeine Dateisuche
- [Lokale Entwicklung](DEVELOPMENT.md) – Docker-Sandbox, Werkzeuge und Grenzen
- [GitHub-CI und Beitragsworkflow](CI.md) – PR-/Push-Prüfungen, Pflichtstatus, Artefakte und isolierte Hosted-Runner
- [Engine, CLI und Persistenz](SCANNING.md) – Datenmodell, Aufrufe, Exit-Codes und Prüfgrenzen
- [Gemeinsame Analyse und Treemap](ANALYSIS.md) – Filtersemantik, Navigation, View-Modelle und Layout
- [Terminal-TUI](TUI.md) – interaktive Demo, Tastaturbedienung, Hintergrundjobs und Terminaltests
- [Desktop-GUI](DESKTOP.md) – Tauri/React, Bedienung, gemeinsame Rust-Dienste, Browser- und native Tests
- [Native Vorabversion](NATIVE_PREVIEW.md) – reguläre Buildvariante, gemeinsame Reports, Ordnerauswahl und Linux-/Windows-Builds
- [V1-Abnahme und Plattformnachweise](ACCEPTANCE.md) – Kriterienmatrix, Linux-Belege und tatsächlicher Stand der Hosted-Windows-CI
- [Lizenzoptionen](LICENSING_OPTIONS.md) – Wiedervorlage zum ersten nutzbaren CLI-Meilenstein, noch keine Auswahl

Die vorhandenen Ausgangsdokumente bleiben unverändert unter `doc/`. Neue Entwicklungsdokumentation liegt gemäß Spezifikation unter `docs/`.

Der Featureabgleich berücksichtigt E01–E06 und den erfolgreichen vollständigen Linux-/Windows-CI-Lauf einschließlich unabhängiger Berichte. Die V1-Kriterien sind innerhalb synthetischer Testgrenzen automatisiert belegt; Laufnachweise und verbleibende Praxisgrenzen stehen in der Abnahmematrix. Weitere Erweiterungen ab E07 sind im Slice-Plan als geplante Arbeit gekennzeichnet.
