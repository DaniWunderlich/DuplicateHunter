import { useEffect, useState } from 'react';
import { bytes } from './i18n';
import type { Bridge, ExplorerEntry, ExplorerOptions, ExplorerView, FileQuery, Language, Source } from './types';

const empty: FileQuery = {search: '', extension: null, wildcard: null, min_size: '0', max_size: null, empty_files: false, empty_directories: false, category: null, age: null};
const initial: ExplorerOptions = {directory_id: 'root', sort: 'size', ascending: false, limit: 100, query: empty, as_of: null};
const labels: Record<string, [string, string]> = {
  videos: ['Videos','Videos'], archives: ['Archive','Archives'], images: ['Bilder','Images'], audio: ['Audio','Audio'], documents: ['Dokumente','Documents'], disk_images: ['Datenträgerabbilder','Disk images'], other: ['Sonstige','Other'], no_extension: ['Ohne Endung','No extension'], future: ['Zukünftiges Datum','Future date'], days_0_30: ['0 bis unter 30 Tage','0 to under 30 days'], days_30_365: ['30 bis unter 365 Tage','30 to under 365 days'], years_1_3: ['365 bis unter 1095 Tage','365 to under 1095 days'], years_3_plus: ['Ab 1095 Tagen','1095 days and older'], unknown: ['Unbekannt','Unknown'], local: ['Lokal','Local'], removable: ['Wechseldatenträger','Removable'], network: ['Netzwerk','Network'], optical: ['Optisch','Optical'],
};
function label(key: string, language: Language) { return labels[key]?.[language === 'de' ? 0 : 1] ?? key; }
function evaluationTime(value: string, language: Language) {
  try {
    const milliseconds = BigInt(value) / 1000000n;
    if (milliseconds < -8640000000000000n || milliseconds > 8640000000000000n) return language === 'de' ? 'Unbekannt' : 'Unknown';
    return new Intl.DateTimeFormat(language === 'de' ? 'de-DE' : 'en-GB', {dateStyle:'medium',timeStyle:'medium',timeZone:'UTC'}).format(new Date(Number(milliseconds))) + ' UTC';
  } catch { return language === 'de' ? 'Unbekannt' : 'Unknown'; }
}
function validBytes(value: string) { return /^\d+$/.test(value) && BigInt(value) <= 18446744073709551615n; }
function share(value: string, total: string) { return BigInt(total) === 0n ? 0 : Number(BigInt(value) * 10000n / BigInt(total)) / 100; }

export function FileActions({bridge, fileId, language}: {bridge: Bridge; fileId: string; language: Language}) {
  const [notice, setNotice] = useState('');
  const t = (de: string, en: string) => language === 'de' ? de : en;
  const act = async (action: string) => {
    try { await bridge.invoke('file_path_action', {fileId, action}); setNotice(t('Ausgeführt','Completed')); }
    catch (e) { setNotice(String(e)); }
  };
  return <div className="file-actions"><div className="button-row"><button onClick={() => void act('copy')}>{t('Pfad kopieren','Copy path')}</button><button onClick={() => void act('show_file')}>{t('Im Dateimanager zeigen','Show in file manager')}</button><button onClick={() => void act('show_parent')}>{t('Elternordner öffnen','Open parent folder')}</button></div>{notice && <p role="status">{notice}</p>}</div>;
}

export function Sources({bridge, language, onAdd}: {bridge: Bridge; language: Language; onAdd: (paths: string[], selected: {id: string; path: string}[]) => void}) {
  const [sources, setSources] = useState<Source[]>([]);
  const [selected, setSelected] = useState<string[]>([]);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const t = (de: string, en: string) => language === 'de' ? de : en;
  const refresh = async () => {
    setBusy(true); setError('');
    try { const next = await bridge.invoke<Source[]>('mounted_sources'); setSources(next); setSelected(previous => previous.filter(id => next.some(s => s.id === id))); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  };
  return <section className="sources-picker"><div className="button-row"><button type="button" disabled={busy} onClick={() => void refresh()}>{t('Quellen anzeigen / aktualisieren','Show / refresh sources')}</button><button type="button" disabled={!selected.length} onClick={() => onAdd(sources.filter(s => selected.includes(s.id)).map(s => s.input_path!),sources.filter(s => selected.includes(s.id)).map(s => ({id:s.id,path:s.input_path!})))}>{t('Ausgewählte Pfade hinzufügen','Add selected paths')}</button></div>{error && <p role="alert">{error}</p>}{sources.length > 0 && <ul className="source-list">{sources.map(source => <li key={source.id}><label><input type="checkbox" checked={selected.includes(source.id)} disabled={!source.available || source.input_path === null} onChange={event => setSelected(previous => event.target.checked ? [...previous, source.id] : previous.filter(id => id !== source.id))}/><span className="path">{source.path.display}</span></label><small>{label(source.kind,language)} · {source.available ? t('Verfügbar','Available') : t('Offline','Offline')} · {source.capacity === null ? t('Kapazität unbekannt','Capacity unknown') : bytes(source.capacity,language)} · {source.free_bytes !== null && `${bytes(source.free_bytes,language)} ${t('frei','free')} · `}{source.filesystem && `${source.filesystem} · `}{source.volume_identity ?? t('Geräteidentität unbekannt','Device identity unknown')}{source.input_path === null && ` · ${t('Pfad nur über native CLI-/TUI-Argumente nutzbar','Path requires native CLI/TUI arguments')}`}</small></li>)}</ul>}</section>;
}

type Tab = 'children' | 'tree' | 'largest' | 'search' | 'types' | 'extensions' | 'ages';
export default function Storage({bridge, language, scanId, onReveal}: {bridge: Bridge; language: Language; scanId: string; onReveal: (id: string) => void}) {
  const [options, setOptions] = useState<ExplorerOptions>(initial);
  const [draft, setDraft] = useState<FileQuery>(empty);
  const [view, setView] = useState<ExplorerView>();
  const [tab, setTab] = useState<Tab>('children');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [expanded, setExpanded] = useState<string[]>(['root']);
  const [columns, setColumns] = useState<string[]>(() => {
    try { const saved: unknown = JSON.parse(localStorage.getItem('duplicate-hunter.explorer-columns') ?? '["allocated","files","directories","share"]'); return Array.isArray(saved) ? saved.filter((v): v is string => typeof v === 'string') : []; } catch { return ['allocated','files','directories','share']; }
  });
  const t = (de: string, en: string) => language === 'de' ? de : en;
  useEffect(() => {
    let active = true;
    bridge.invoke<Record<string,boolean>>('explorer_columns').then(next => { if (active) setColumns(Object.keys(next).filter(key => next[key])); }).catch(e => { if (active) setError(String(e)); });
    return () => {active = false;};
  }, [bridge]);
  const saveColumns = (next: string[]) => {
    setColumns(next);
    void bridge.invoke('explorer_columns', {columns:{allocated:next.includes('allocated'),files:next.includes('files'),directories:next.includes('directories'),share:next.includes('share')}}).catch(e => setError(String(e)));
  };
  useEffect(() => {
    let active = true;
    setBusy(true);
    bridge.invoke<ExplorerView>('explorer_view', {options}).then(next => {
      if (active) { setView(next); setError(''); }
    }).catch(e => {
      if (active) { setError(String(e)); if (String(e).includes('UnknownNode') && options.directory_id !== 'root') setOptions(previous => ({...previous,directory_id:'root'})); }
    }).finally(() => { if (active) setBusy(false); });
    return () => {active = false;};
  }, [bridge, scanId, options]);
  const tabs: [Tab, string][] = [['children',t('Verzeichnis','Directory')],['tree',t('Baum','Tree')],['largest',t('Größte Dateien','Largest files')],['search',t('Alle Dateien suchen','Search all files')],['types',t('Dateitypen','File types')],['extensions',t('Endungen','Extensions')],['ages',t('Dateialter','File age')]];
  const stats = tab === 'types' ? view?.by_type : tab === 'extensions' ? view?.by_extension : tab === 'ages' ? view?.by_age : undefined;
  const tree: {entry: ExplorerEntry; depth: number}[] = [];
  if (view && tab === 'tree') {
    const pending = [{id:'root',depth:0}];
    while (pending.length) {
      const {id,depth} = pending.pop()!;
      const entry = view.tree.find(e => e.node.id === id);
      if (!entry) continue;
      tree.push({entry,depth});
      if (expanded.includes(id)) pending.push(...view.tree.filter(e => e.node.parent_id === id).reverse().map(e => ({id:e.node.id,depth:depth+1})));
    }
  }
  const rows = tab === 'tree' ? tree : (tab === 'largest' ? view?.largest : tab === 'search' ? view?.matches : view?.children)?.map(entry => ({entry,depth:0})) ?? [];
  const open = (entry: ExplorerEntry) => {
    if (entry.node.file_id !== null) onReveal(entry.node.file_id);
    else { setOptions(previous => ({...previous,directory_id:entry.node.id})); if (tab === 'tree') setTab('children'); }
  };
  const apply = (event: React.FormEvent) => {
    event.preventDefault();
    if (!validBytes(draft.min_size) || draft.max_size !== null && (!validBytes(draft.max_size) || BigInt(draft.max_size) < BigInt(draft.min_size))) { setError(t('Ungültiges Größenintervall','Invalid size interval')); return; }
    if (draft.empty_files && draft.empty_directories) { setError(t('Nur eine Leer-Suche auswählen','Choose one empty-entry mode')); return; }
    setOptions(previous => ({...previous,query:draft}));
  };
  let offset = 0;
  return <section className="storage-page"><div className="page-heading compact"><h1>{t('Speicherexplorer','Storage explorer')}</h1><p>{t('Alle erfassten Dateien und gespeicherte Statistiken – unabhängig von Duplikaten.','All recorded files and saved statistics, regardless of duplicates.')}</p></div><div className="button-row storage-tabs" role="tablist" aria-label={t('Speicheransicht','Storage view')}>{tabs.map(([key,name]) => <button key={key} role="tab" aria-selected={tab === key} onClick={() => setTab(key)}>{name}</button>)}</div>{error && <p role="alert" className="error-banner">{error}</p>}{busy && <p role="status">{t('Analyse wird geladen','Loading analysis')}</p>}
    {view && <><div className="metrics"><div className="metric"><span>{t('Logisch','Logical')}</span><strong>{bytes(view.directory.node.total_size,language)}</strong></div><div className="metric"><span>{t('Belegt im Bereich','Allocated in scope')}</span><strong>{!view.directory.allocation.complete && '≥ '}{bytes(view.directory.allocation.known_bytes,language)}</strong></div><div className="metric"><span>{t('Dateien / Unterverzeichnisse','Files / subdirectories')}</span><strong>{view.directory.node.file_count} / {view.directory.directory_count}</strong></div></div><p className="small muted">{t('Belegte Bytes werden je Bereich um Hardlinks bereinigt; Geschwisterwerte sind nicht zwingend additiv. Unbekannte Werte ergeben nur eine bekannte Teilsumme. Kein garantierter freigebbarer Speicher.','Allocated bytes deduplicate hardlinks within each scope; sibling totals are not necessarily additive. Unknown values produce a known subtotal. This does not guarantee reclaimable space.')}</p><div className="panel storage-toolbar"><button onClick={() => setOptions(previous => ({...previous,directory_id:view.directory.node.parent_id ?? 'root'}))}>{t('Nach oben','Up')}</button><label>{t('Verzeichnis','Directory')}<select value={options.directory_id} onChange={e => setOptions(previous => ({...previous,directory_id:e.target.value}))}>{view.tree.map(entry => <option key={entry.node.id} value={entry.node.id}>{entry.node.path?.display ?? t('Gesamter Scan','Entire scan')}</option>)}</select></label><label>{t('Sortierung','Sort')}<select value={options.sort} onChange={e => setOptions(previous => ({...previous,sort:e.target.value as ExplorerOptions['sort']}))}>{(['name','size','allocated','files','directories'] as const).map(key => <option key={key} value={key}>{({name:t('Name','Name'),size:t('Größe','Size'),allocated:t('Belegt','Allocated'),files:t('Dateien','Files'),directories:t('Verzeichnisse','Directories')})[key]}</option>)}</select></label><label><input type="checkbox" checked={options.ascending} onChange={e => setOptions(previous => ({...previous,ascending:e.target.checked}))}/>{t('Aufsteigend','Ascending')}</label><label>{t('Ergebnislimit','Result limit')}<input type="number" min="1" max="100000" value={options.limit} onChange={e => {const limit = Number(e.target.value); if (Number.isInteger(limit) && limit > 0 && limit <= 100000) setOptions(previous => ({...previous,limit}));}}/></label><fieldset><legend>{t('Spalten','Columns')}</legend>{(['allocated','files','directories','share'] as const).map(key => <label key={key}><input type="checkbox" checked={columns.includes(key)} onChange={e => saveColumns(e.target.checked ? [...columns,key] : columns.filter(c => c !== key))}/>{({allocated:t('Belegt','Allocated'),files:t('Dateien','Files'),directories:t('Verzeichnisse','Directories'),share:t('Anteil am Bereich','Share of scope')})[key]}</label>)}</fieldset></div>
    {tab === 'search' && <form className="panel file-search" onSubmit={apply}><label>{t('Suchtext für alle Dateien','Search all file names and paths')}<input value={draft.search} onChange={e => setDraft({...draft,search:e.target.value})}/></label><label>{t('Endung (-: ohne)','Extension (-: none)')}<input value={draft.extension === '' ? '-' : draft.extension ?? ''} onChange={e => setDraft({...draft,extension:e.target.value === '' ? null : e.target.value === '-' ? '' : e.target.value})}/></label><label>{t('Wildcard im Dateinamen','Filename wildcard')}<input value={draft.wildcard ?? ''} placeholder="*.txt" onChange={e => setDraft({...draft,wildcard:e.target.value || null})}/></label><label>{t('Dateisuche ab (Bytes)','File search minimum (bytes)')}<input inputMode="numeric" value={draft.min_size} onChange={e => setDraft({...draft,min_size:e.target.value})}/></label><label>{t('Dateisuche bis (Bytes)','File search maximum (bytes)')}<input inputMode="numeric" value={draft.max_size ?? ''} onChange={e => setDraft({...draft,max_size:e.target.value || null})}/></label><label><input type="checkbox" checked={draft.empty_files} onChange={e => setDraft({...draft,empty_files:e.target.checked})}/>{t('Leere Dateien','Empty files')}</label><label><input type="checkbox" checked={draft.empty_directories} onChange={e => setDraft({...draft,empty_directories:e.target.checked})}/>{t('Leere Verzeichnisse','Empty directories')}</label><div className="button-row"><button type="submit">{t('Dateien suchen','Find files')}</button><button type="button" onClick={() => {setDraft(empty); setOptions(previous => ({...previous,query:empty}));}}>{t('Zurücksetzen','Reset')}</button></div><p>{t('Treffer:','Matches:')} {view.match_count} · {view.matches.length} {t('angezeigt','shown')} · {view.options.query.category && label(view.options.query.category,language)} {view.options.query.age && label(view.options.query.age,language)}</p></form>}
    {stats ? <section className="panel statistics"><p>{t('Altersklassen verwenden das Änderungsdatum. Auswertungszeitpunkt:','Age buckets use modification time. Evaluation time:')} {evaluationTime(view.as_of,language)}</p><svg className="storage-pie" viewBox="0 0 42 42" role="img" aria-label={t('Speicheranteile','Storage shares')}>{stats.map((stat,i) => {const percent = share(stat.logical_bytes,view.directory.node.total_size); const start = offset; offset += percent; return <circle key={stat.key} cx="21" cy="21" r="15.915494" fill="none" stroke={`hsl(${i*47%360} 45% 50%)`} strokeWidth="8" strokeDasharray={`${percent} ${100-percent}`} strokeDashoffset={-start} transform="rotate(-90 21 21)"/>;})}</svg><table><thead><tr><th>{t('Gruppe','Group')}</th><th>{t('Dateien','Files')}</th><th>{t('Logisch','Logical')}</th><th>{t('Anteil','Share')}</th></tr></thead><tbody>{stats.map((stat,i) => {const percent = share(stat.logical_bytes,view.directory.node.total_size); return <tr key={stat.key}><td><span className="statistic-key" style={{background:`hsl(${i*47%360} 45% 50%)`}}/><button onClick={() => {const query = {...empty,...(tab === 'ages' ? {age:stat.key} : tab === 'extensions' ? {extension:stat.key === 'no_extension' ? '' : stat.key} : {category:stat.key})}; setDraft(query); setOptions(previous => ({...previous,query})); setTab('search');}}>{label(stat.key,language)}</button></td><td>{stat.file_count}</td><td>{bytes(stat.logical_bytes,language)}</td><td><span className="storage-bar"><i style={{width:`${percent}%`}}/></span>{percent.toFixed(2)}%</td></tr>;})}</tbody></table></section>
    : <section className="panel table-scroll"><table className="storage-table"><thead><tr><th>{t('Eintrag','Entry')}</th><th>{t('Logisch','Logical')}</th>{columns.includes('allocated') && <th>{t('Belegt','Allocated')}</th>}{columns.includes('files') && <th>{t('Dateien','Files')}</th>}{columns.includes('directories') && <th>{t('Unterverzeichnisse','Subdirectories')}</th>}{columns.includes('share') && <th>{t('Anteil am Bereich','Share of scope')}</th>}</tr></thead><tbody>{rows.map(({entry,depth}) => <tr key={entry.node.id}><td><div style={{paddingInlineStart:Math.min(depth,20)*12}}>{tab === 'tree' && <button aria-label={`${t('Aufklappen','Expand')} ${entry.node.label}`} aria-expanded={expanded.includes(entry.node.id)} onClick={() => setExpanded(previous => previous.includes(entry.node.id) ? previous.filter(id => id !== entry.node.id) : [...previous,entry.node.id])}>{expanded.includes(entry.node.id) ? '−' : '+'}</button>}<button className="text-button path" title={entry.node.path?.display} onClick={() => open(entry)}>{entry.node.label}</button></div>{entry.node.file_id !== null && <FileActions bridge={bridge} fileId={entry.node.file_id} language={language}/>}</td><td>{bytes(entry.node.total_size,language)}</td>{columns.includes('allocated') && <td>{!entry.allocation.complete && '≥ '}{bytes(entry.allocation.known_bytes,language)}</td>}{columns.includes('files') && <td>{entry.node.file_count}</td>}{columns.includes('directories') && <td>{entry.directory_count}</td>}{columns.includes('share') && <td><span className="storage-bar"><i style={{width:`${Math.min(100,entry.share*100)}%`}}/></span>{(entry.share*100).toFixed(2)}%</td>}</tr>)}</tbody></table>{!rows.length && <p>{t('Keine passenden Einträge','No matching entries')}</p>}</section>}
    <details className="panel"><summary>{t('Wirksame Scanoptionen','Effective scan options')}</summary><p>{t('Hash-Mindestgröße:','Hash minimum:')} {view.settings.min_duplicate_size} B · {t('Hardlink-Aliase auslassen:','Ignore hardlink aliases:')} {String(view.settings.ignore_hardlink_aliases)}</p><ul>{view.settings.excluded_paths.map(p => <li key={p.display} className="path">{p.display}</li>)}</ul></details></>}
  </section>;
}
