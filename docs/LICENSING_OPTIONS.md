# Lizenzoptionen zum ersten CLI-Meilenstein

Stand: 22. November 2026. Auf Wunsch bleibt die Lizenz offen. Der erste nutzbare Engine-/CLI-Schritt ist erreicht; damit ist dies die vereinbarte Wiedervorlage, keine angewendete Lizenz und kein Veröffentlichungsschritt.

| Option | Passt, wenn … | Wesentliche Folge |
|---|---|---|
| [MIT](https://opensource.org/license/mit) | Duplicate Hunter als Portfolio- und Werkzeugprojekt möglichst einfach weiterverwendbar sein soll. | Breite Nutzung, Änderung und kommerzielle Weitergabe erlaubt; Copyright- und Lizenzhinweise bleiben erforderlich. |
| [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0) | Eine freizügige Lizenz mit ausdrücklicher Patentlizenz der Beitragenden gewünscht ist. | Weiterverwendung auch in geschlossenen Produkten; zusätzliche Vorgaben zu Lizenz-/Änderungshinweisen und gegebenenfalls NOTICE-Dateien. |
| [GPL-3.0](https://opensource.org/license/gpl-3.0) | Weitergegebene abgeleitete Programme ebenfalls unter den Bedingungen der GPL verfügbar bleiben sollen. | Bei Weitergabe gelten Copyleft- und Quellcodepflichten; kommerzielle Nutzung bleibt möglich. |

Mein vorläufiger Vorschlag für das beschriebene Portfolio-Projekt ist **MIT**, wenn einfache Weiterverwendung das Ziel ist. **Apache-2.0** wäre die Alternative bei gewünschter ausdrücklicher Patentregelung; **GPLv3** bei bewusst gewünschtem Copyleft. Das ist eine Empfehlung anhand der Produktziele, keine aus dem technischen Stack folgende Pflicht.

Bis zur Auswahl wird weder eine `LICENSE`-Datei noch ein Lizenzfeld in den Cargo-Paketen gesetzt. Die Workspace-Pakete sind mit `publish = false` versehen. Vor einer späteren Veröffentlichung sind außerdem die Hinweise der tatsächlich ausgelieferten Abhängigkeiten zu berücksichtigen; diese Notiz behauptet noch keine vollständige Lizenzprüfung des fertigen Produkts.
