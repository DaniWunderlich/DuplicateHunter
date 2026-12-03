import type { Language } from './types';
const de = {
  tagline: 'Dateien verstehen. Duplikate erkennen.', scan: 'Scan', treemap: 'Treemap', duplicates: 'Duplikate', explorer: 'Speicherexplorer', below_minimum: 'Unter Hash-Mindestgröße', hardlink_alias: 'Hardlink-Fundort ausgelassen', settings: 'Einstellungen',
  local: 'Lokal. Nur lesend.', scanTitle: 'Ein klarer Blick auf deine Dateien.', scanIntro: 'Wähle Verzeichnisse und finde identische Inhalte – unabhängig von Namen und Speicherort.',
  roots: 'Scanverzeichnisse', rootsHint: 'Ein vollständiger Pfad pro Zeile. Zunächst sind ausschließlich künstliche Container-Testdaten zugelassen.',
  nativeRootsHint: 'Ein vollständiger Pfad pro Zeile. Eigene Anwendungsdaten werden vom Scan ausgeschlossen.', chooseDirectories: 'Ordner hinzufügen', choosing: 'Ordnerauswahl geöffnet', database: 'Gespeicherte Reports',
  start: 'Scan starten', cancel: 'Abbrechen', cancelling: 'Abbruch angefordert', load: 'Letzten Scan laden', running: 'Scan läuft', ready: 'Bereit',
  storage: 'Speicherverbrauch', files: 'Dateianzahl', duplicateVolume: 'Duplikatvolumen', savings: 'Theoretisches Einsparpotenzial',
  filesLabel: 'Dateien', groups: 'Gruppen', errors: 'Scanfehler', noScan: 'Noch kein Scan geladen', noScanHint: 'Starte einen Scan oder lade das zuletzt gespeicherte Ergebnis.',
  analysisTitle: 'Dein Dateibestand im Überblick', analysisIntro: 'Fläche zeigt die gewählte Kennzahl, Farbe den Duplikatanteil.',
  low: 'Keine Duplikate', high: 'Hoher Duplikatanteil', mode: 'Visualisierung', up: 'Eine Ebene zurück', all: 'Gesamter Scan', other: 'Weitere',
  entries: 'Einträge', details: 'Details', select: 'Wähle eine Datei oder eine Duplikatgruppe.', showDup: 'Duplikate in diesem Bereich', showPosition: 'In Treemap zeigen',
  search: 'Name oder Pfad', minSize: 'Mindestgröße (Bytes)', extension: 'Dateiendung', extensionHint: 'Alle Endungen', directory: 'Verzeichnisfilter',
  apply: 'Filter anwenden', reset: 'Zurücksetzen', sort: 'Sortierung', size: 'Dateigröße', copies: 'Kopien', asc: 'Aufsteigend',
  noGroups: 'Keine passenden Duplikate', noGroupsHint: 'Passe die Filter an oder wechsle den Verzeichnisbereich.', outside: 'Außerhalb des Bereichs', match: 'Filtertreffer',
  locations: 'Fundorte', hash: 'Vollständiger BLAKE3-Hash', verification: 'Hashbasiert verifiziert', unknown: 'Unbekannt', physical: 'Physisch getrennte Kopien',
  complete: 'Vollständig', partial: 'Teilergebnis', cancelled: 'Abgebrochen', verified: 'Vollhash verifiziert', unique_size: 'Eindeutige Größe', partial_only: 'Nur Teilhash',
  unreadable: 'Nicht lesbar', changed: 'Verändert', discovered: 'Erfasst', language: 'Sprache', theme: 'Darstellung', dark: 'Dunkel', light: 'Hell',
  workers: 'Scan-Worker', openFiles: 'Gleichzeitig geöffnete Dateien', settingsIntro: 'Sprache und Darstellung gelten sofort. Ressourcengrenzen gelten für den nächsten Scan.',
  settingsSaved: 'Einstellungen gespeichert', settingsHint: 'Einstellungen werden nur im lokalen Anwendungsspeicher abgelegt.',
  safeTitle: 'Deine Originale bleiben erhalten', safeBody: 'Die Anwendung liest die Scanquellen. Ergebnisse werden getrennt in SQLite gespeichert.',
  savingsHint: 'Berücksichtigt erkannte Hardlinks. Kein Maß für tatsächlich freigebbare Dateisystemblöcke.', incomplete: 'Bekannter Teilwert; Scan oder Identitäten unvollständig.',
  demo: 'Testbestand verwenden', operationError: 'Vorgang fehlgeschlagen', invalidSize: 'Bitte eine ganze Zahl von 0 bis 18446744073709551615 eingeben.',
  invalidSettings: 'Worker: 1–64; geöffnete Dateien: 1–256.', noRoots: 'Bitte mindestens ein Verzeichnis eingeben.',
  loading: 'Ergebnis laden', scanning: 'Dateien scannen', saving: 'Ergebnis speichern', preparing: 'Analyse aufbereiten',
  discovering: 'Dateien erfassen', partial_hash: 'Teilhash berechnen', full_hash: 'Vollhash berechnen', finalizing: 'Ergebnis prüfen',
  read: 'gelesen', recent: 'Gespeicherte Ergebnisse lassen sich ohne erneutes Lesen der Quellen analysieren.',
  testAdapter: 'Browser-Testadapter · echte Rust-Dienste, keine native Tauri-Verbindung', noArea: 'Keine Fläche in diesem Modus. Alle Einträge bleiben in der Liste erreichbar.',
  filterHint: 'Filter gelten für Duplikatgruppen. Alle Fundorte einer passenden Gruppe bleiben sichtbar.', status: 'Status', path: 'Pfad', close: 'Schließen',
};
type Messages = typeof de;
const en: Messages = {
  tagline: 'Understand files. Find duplicates.', scan: 'Scan', treemap: 'Treemap', duplicates: 'Duplicates', explorer: 'Storage explorer', below_minimum: 'Below hashing minimum', hardlink_alias: 'Hardlink alias omitted', settings: 'Settings',
  local: 'Local. Read only.', scanTitle: 'A clearer view of your files.', scanIntro: 'Choose directories and find identical content, regardless of names or locations.',
  roots: 'Scan directories', rootsHint: 'One absolute path per line. Only synthetic container fixtures are currently permitted.',
  nativeRootsHint: 'One absolute path per line. Application data is excluded from scans.', chooseDirectories: 'Add folders', choosing: 'Choosing folders', database: 'Saved reports',
  start: 'Start scan', cancel: 'Cancel', cancelling: 'Cancellation requested', load: 'Load latest scan', running: 'Scan in progress', ready: 'Ready',
  storage: 'Storage usage', files: 'File count', duplicateVolume: 'Duplicate volume', savings: 'Potential savings',
  filesLabel: 'Files', groups: 'Groups', errors: 'Scan errors', noScan: 'No scan loaded yet', noScanHint: 'Start a scan or load the latest saved result.',
  analysisTitle: 'Your files at a glance', analysisIntro: 'Area shows the selected metric; colour shows the duplicate ratio.',
  low: 'No duplicates', high: 'High duplicate ratio', mode: 'Visualisation', up: 'Up one level', all: 'Entire scan', other: 'Other',
  entries: 'Entries', details: 'Details', select: 'Select a file or duplicate group.', showDup: 'Duplicates in this scope', showPosition: 'Show in treemap',
  search: 'Name or path', minSize: 'Minimum size (bytes)', extension: 'File extension', extensionHint: 'All extensions', directory: 'Directory filter',
  apply: 'Apply filters', reset: 'Reset', sort: 'Sort by', size: 'File size', copies: 'Copies', asc: 'Ascending',
  noGroups: 'No matching duplicates', noGroupsHint: 'Adjust your filters or change the directory scope.', outside: 'Outside this scope', match: 'Filter match',
  locations: 'Locations', hash: 'Full BLAKE3 hash', verification: 'Hash-based verification', unknown: 'Unknown', physical: 'Physically separate copies',
  complete: 'Complete', partial: 'Partial result', cancelled: 'Cancelled', verified: 'Full hash verified', unique_size: 'Unique size', partial_only: 'Partial hash only',
  unreadable: 'Unreadable', changed: 'Changed', discovered: 'Discovered', language: 'Language', theme: 'Appearance', dark: 'Dark', light: 'Light',
  workers: 'Scan workers', openFiles: 'Simultaneously open files', settingsIntro: 'Language and appearance apply immediately. Resource limits apply to the next scan.',
  settingsSaved: 'Settings saved', settingsHint: 'Settings are stored only in local application storage.',
  safeTitle: 'Your originals stay intact', safeBody: 'The application reads scan sources. Results are saved separately in SQLite.',
  savingsHint: 'Accounts for recognised hardlinks. Does not measure reclaimable filesystem blocks.', incomplete: 'Known subtotal; scan or identities incomplete.',
  demo: 'Use fixtures', operationError: 'Operation failed', invalidSize: 'Enter a whole number from 0 to 18446744073709551615.',
  invalidSettings: 'Workers: 1–64; open files: 1–256.', noRoots: 'Enter at least one directory.',
  loading: 'Loading result', scanning: 'Scanning files', saving: 'Saving result', preparing: 'Preparing analysis',
  discovering: 'Discovering files', partial_hash: 'Computing partial hashes', full_hash: 'Computing full hashes', finalizing: 'Validating result',
  read: 'read', recent: 'Saved results can be analysed without reading source files again.',
  testAdapter: 'Browser test adapter · real Rust services, no native Tauri connection', noArea: 'No area in this mode. All entries remain accessible in the list.',
  filterHint: 'Filters apply to duplicate groups. All locations of a matching group stay visible.', status: 'Status', path: 'Path', close: 'Close',
};
export function messages(language: Language) { return language === 'de' ? de : en; }
export function bytes(value: string | null, language: Language): string {
  if (value === null) return language === 'de' ? 'Unbekannt' : 'Unknown';
  const n = BigInt(value);
  const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'];
  let scale = 1n, unit = 0;
  while (n >= scale * 1024n && unit < units.length - 1) { scale *= 1024n; unit++; }
  const whole = n / scale;
  const decimal = unit && whole < 100n ? (language === 'de' ? ',' : '.') + ((n % scale) * 10n / scale) : '';
  return `${whole.toLocaleString(language === 'de' ? 'de-DE' : 'en-GB')}${decimal} ${units[unit]}`;
}
