import { useCallback, useEffect, useRef, useState } from 'react';
import { connect } from './bridge';
import Storage, { FileActions, Sources } from './Storage';
import { bytes, messages } from './i18n';
import type { Analysis, Bridge, FileEntry, Group, Language, Mode, Options, Page, Query, Status, Target, TreeNode } from './types';

type Preferences = {language: Language; theme: 'dark' | 'light'; workers: number; maxOpenFiles: number};
const initial: Preferences = {language: 'de', theme: 'dark', workers: 4, maxOpenFiles: 4};
function preferences(): Preferences {
  try {
    const p = JSON.parse(localStorage.getItem('duplicate-hunter.preferences') ?? '{}');
    return {language: p.language === 'en' ? 'en' : 'de', theme: p.theme === 'light' ? 'light' : 'dark',
      workers: Number.isInteger(p.workers) && p.workers >= 1 && p.workers <= 64 ? p.workers : 4,
      maxOpenFiles: Number.isInteger(p.maxOpenFiles) && p.maxOpenFiles >= 1 && p.maxOpenFiles <= 256 ? p.maxOpenFiles : 4};
  } catch { return initial; }
}
const emptyQuery: Query = {search: '', min_size: '0', extension: null, sort: 'savings', ascending: false};
const icons: Record<Page, string> = {scan: '⌕', treemap: '▦', duplicates: '▤', explorer: '▥', settings: '⚙'};

export default function App() {
  const [prefs, setPrefs] = useState(preferences);
  const [page, setPage] = useState<Page>('scan');
  const [bridge, setBridge] = useState<Bridge>();
  const [status, setStatus] = useState<Status>({busy: false, revision: '0', has_scan: false, error: null, progress: null});
  const [view, setView] = useState<Analysis>();
  const [error, setError] = useState('');
  const [roots, setRoots] = useState('');
  const [exclusions, setExclusions] = useState('');
  const [hashMinimum, setHashMinimum] = useState('0');
  const [ignoreHardlinks, setIgnoreHardlinks] = useState(false);
  const [expectedSources, setExpectedSources] = useState<{id: string; path: string}[]>([]);
  const [defaultRoots, setDefaultRoots] = useState('');
  const [native, setNative] = useState(false);
  const [database, setDatabase] = useState('');
  const [choosing, setChoosing] = useState(false);
  const [mode, setMode] = useState<Mode>('storage');
  const [options, setOptions] = useState<Options>({mode: 'storage', layout: {width: 900, height: 480, min_area: 0.0002}});
  const [draft, setDraft] = useState<Query>(emptyQuery);
  const [directories, setDirectories] = useState<TreeNode[]>([]);
  const [hover, setHover] = useState<string>('');
  const [cancelled, setCancelled] = useState(false);
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const optionsRef = useRef(options);
  const revision = useRef('');
  const pageRef = useRef(page);
  const treemap = useRef<HTMLDivElement>(null);
  const hasView = !!view;
  optionsRef.current = options;
  pageRef.current = page;
  const t = messages(prefs.language);
  const format = (v: string | null) => bytes(v, prefs.language);
  const label = (key: string) => (t as Record<string, string>)[key] ?? key;

  const serial = useCallback((task: () => Promise<unknown>) => {
    const next = queue.current.then(task);
    queue.current = next.catch(e => setError(String(e instanceof Error ? e.message : e)));
    return next;
  }, []);

  useEffect(() => {
    document.documentElement.lang = prefs.language;
    document.documentElement.dataset.theme = prefs.theme;
    try { localStorage.setItem('duplicate-hunter.preferences', JSON.stringify(prefs)); }
    catch { /* A restricted webview can still use session preferences. */ }
  }, [prefs]);

  useEffect(() => {
    let active = true;
    let unsubscribe: (() => void) | undefined;
    connect().then(async connected => {
      if (!active) return;
      const environment = await connected.invoke<{default_roots: string[]; native: boolean; database: string}>('desktop_environment');
      if (!active) return;
      setRoots(environment.default_roots.join('\n'));
      setDefaultRoots(environment.default_roots.join('\n'));
      setNative(environment.native);
      setDatabase(environment.database);
      const receive = (next: Status) => {
        if (!active) return;
        setStatus(next);
        if (!next.busy) setCancelled(false);
        if (next.has_scan && next.revision !== revision.current) {
          revision.current = next.revision;
          void serial(async () => {
            const analysis = await connected.invoke<Analysis>('analysis_view', {options: optionsRef.current});
            const dirs = await connected.invoke<TreeNode[]>('analysis_directories');
            if (!active) return;
            setView(analysis); setDirectories(dirs);
            if (pageRef.current === 'scan') setPage(analysis.navigation.view);
          });
        }
      };
      unsubscribe = await connected.subscribe(receive);
      if (!active) { unsubscribe(); return; }
      setBridge(connected);
      receive(await connected.invoke<Status>('desktop_status'));
    }).catch(e => { if (active) setError(String(e)); });
    return () => { active = false; unsubscribe?.(); };
  }, [serial]);

  const queryKey = view ? JSON.stringify(view.query) : '';
  useEffect(() => { setDraft(queryKey ? JSON.parse(queryKey) as Query : emptyQuery); }, [queryKey]); // Resize must not discard drafts.

  useEffect(() => {
    const element = treemap.current;
    if (!element) return;
    const observer = new ResizeObserver(entries => {
      const {width, height} = entries[0].contentRect;
      if (width <= 0 || height <= 0) return;
      setOptions(previous => ({...previous, layout: {...previous.layout, width: Math.round(width), height: Math.round(height)}}));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [page, hasView]);

  useEffect(() => {
    if (!bridge || !hasView) return;
    const timer = window.setTimeout(() => { void serial(async () => {
      setView(await bridge.invoke<Analysis>('analysis_view', {options}));
    }); }, 100);
    return () => window.clearTimeout(timer);
  }, [options, bridge, hasView, serial]);

  const change = (change: Record<string, unknown>) => {
    if (!bridge) return;
    setError('');
    void serial(async () => {
      const next = await bridge.invoke<Analysis>('update_analysis', {change, options: optionsRef.current});
      setView(next); setPage(next.navigation.view);
    });
  };
  const navigate = (navigation: Record<string, unknown>) => change({navigation});
  const show = (next: Page) => {
    if ((next === 'treemap' || next === 'duplicates') && view) navigate({action: 'switch_view', view: next});
    else setPage(next);
  };
  const start = () => {
    if (!bridge) return;
    const paths = roots.split('\n').map(p => p.trim()).filter(Boolean);
    if (!paths.length) { setError(t.noRoots); return; }
    if (!/^\d+$/.test(hashMinimum) || BigInt(hashMinimum) > 18446744073709551615n) { setError(t.invalidSize); return; }
    setError('');
    void serial(async () => {
      await bridge.invoke('start_scan', {request: {roots: paths, workers: prefs.workers, max_open_files: prefs.maxOpenFiles, language: prefs.language,
        excluded_paths: exclusions.split('\n').map(p => p.trim()).filter(Boolean), min_duplicate_size: hashMinimum, ignore_hardlink_aliases: ignoreHardlinks, expected_sources: expectedSources}});
      setStatus(await bridge.invoke<Status>('desktop_status'));
    });
  };
  const load = () => {
    if (!bridge) return;
    setError('');
    void serial(async () => { await bridge.invoke('load_report', {language: prefs.language}); setStatus(await bridge.invoke<Status>('desktop_status')); });
  };

  const chooseDirectories = async () => {
    if (!bridge) return;
    setChoosing(true); setError('');
    try {
      const selected = await bridge.invoke<string[]>('choose_scan_directories');
      if (selected.length) setRoots(previous => [...new Set([...previous.split('\n').filter(Boolean), ...selected])].join('\n'));
    } catch (e) { setError(String(e)); }
    finally { setChoosing(false); }
  };
  const cancel = () => {
    if (!bridge) return;
    void serial(async () => { await bridge.invoke('cancel_scan'); setCancelled(true); });
  };
  const openTarget = (target: Target) => {
    if (target.kind === 'other') navigate({action: 'open_other', member_ids: target.member_ids});
    else {
      const node = view?.children.find(n => n.id === target.id);
      if (!node) return;
      navigate(node.kind === 'file' ? {action: 'reveal_file', file_id: node.file_id} : {action: 'open_directory', id: node.id});
    }
  };
  const apply = (event: React.FormEvent) => {
    event.preventDefault();
    if (!/^\d+$/.test(draft.min_size) || BigInt(draft.min_size) > 18446744073709551615n) { setError(t.invalidSize); return; }
    change({query: draft});
  };
  const group = view?.duplicate_groups.find(g => g.group.id === view.navigation.selected_group_id);
  const file = view?.selected_file;
  const node = view?.children.find(n => n.id === hover);
  const busy = status.busy;
  const progress = status.progress;

  function fileDetails(selected: FileEntry) {
    return <dl className="facts"><dt>{t.path}</dt><dd className="path">{selected.path.display}</dd><dt>{t.size}</dt><dd title={`${selected.size} B`}>{format(selected.size)}</dd><dt>{t.status}</dt><dd>{label(selected.status)}</dd><dt>{prefs.language === 'de' ? 'Belegt' : 'Allocated'}</dt><dd>{format(selected.storage?.allocated_size ?? null)}</dd><dt>{t.hash}</dt><dd className="hash">{selected.full_hash ?? '—'}</dd></dl>;
  }
  function groupDetails(selected: Group) {
    return <><dl className="facts"><dt>{t.size}</dt><dd>{format(selected.group.size)}</dd><dt>{t.copies}</dt><dd>{selected.group.copy_count}</dd><dt>{t.physical}</dt><dd>{selected.group.physical_copy_count ?? t.unknown}</dd><dt>{t.savings}</dt><dd>{format(selected.group.potential_savings)}</dd><dt>{t.hash}</dt><dd className="hash">{selected.group.full_hash}</dd></dl><p className="muted small">{t.verification}</p><h3>{t.locations}</h3><ul className="locations">{selected.locations.map(location => <li key={location.file.id}><span className="path">{location.file.path.display}</span><div className="tags">{location.matches_filter && <span>{t.match}</span>}{!location.in_scope && <span className="outside">{t.outside}</span>}</div><button className="text-button" onClick={() => navigate({action: 'reveal_file', file_id: location.file.id})}>{t.showPosition} ↗</button></li>)}</ul></>;
  }

  return <div className="app-shell">
    <aside className="sidebar"><a className="brand" href="#" onClick={e => {e.preventDefault(); show('scan');}}><span className="brand-icon">▥</span><span>Duplicate<br/><strong>Hunter</strong></span></a><p className="brand-tag">{t.tagline}</p><nav aria-label="Navigation">{(['scan', 'treemap', 'duplicates', 'explorer', 'settings'] as Page[]).map(p => <button key={p} aria-current={page === p ? 'page' : undefined} onClick={() => show(p)}><span aria-hidden="true">{icons[p]}</span>{t[p]}</button>)}</nav><div className="sidebar-foot"><span className="status-dot"/>{t.local}</div></aside>
    <div className="workspace"><header className="topbar"><div><span className="eyebrow">DUPLICATE HUNTER</span><span className="topbar-page"> / {t[page]}</span></div><div className="topbar-controls"><span className={`state-pill ${busy ? 'working' : ''}`} role="status">{busy ? t.running : view ? label(view.scan_status) : t.ready}</span><select aria-label={t.language} value={prefs.language} onChange={e => setPrefs({...prefs, language: e.target.value as Language})}><option value="de">Deutsch</option><option value="en">English</option></select></div></header>
    <main>
      {bridge?.test && <div className="test-banner">{t.testAdapter}</div>}
      {(error || status.error) && <div className="error-banner" role="alert"><strong>{t.operationError}</strong><span>{error || status.error}</span><button aria-label={t.close} onClick={() => {setError(''); setStatus({...status, error: null});}}>×</button></div>}
      {busy && <section className="progress-panel" aria-live="polite"><div><span className="spinner"/><strong>{label(progress?.event?.phase ?? progress?.stage ?? 'scanning')}</strong><span>{progress?.event?.files_seen ?? '0'} {t.filesLabel} · {format(progress?.event?.bytes_read ?? '0')} {t.read}</span></div><button onClick={cancel} disabled={cancelled}>{cancelled ? t.cancelling : t.cancel}</button></section>}

      {page === 'scan' && <section className="scan-page"><div className="page-heading"><span className="eyebrow">01 / {t.scan.toLocaleUpperCase(prefs.language)}</span><h1>{t.scanTitle}</h1><p>{t.scanIntro}</p></div><div className="scan-columns"><section className="panel scan-form"><div className="panel-heading"><h2>{t.roots}</h2>{native ? <button className="text-button" disabled={busy || !bridge || choosing} onClick={() => void chooseDirectories()}>{choosing ? t.choosing : t.chooseDirectories} ↗</button> : <button className="text-button" disabled={busy || !bridge} onClick={() => setRoots(defaultRoots)}>{t.demo} ↗</button>}</div><label className="sr-only" htmlFor="roots">{t.roots}</label><textarea id="roots" value={roots} onChange={e => setRoots(e.target.value)} spellCheck={false} rows={6} disabled={busy || !bridge || choosing}/><p className="muted small">{native ? t.nativeRootsHint : t.rootsHint}</p>
      {bridge && !busy && <Sources bridge={bridge} language={prefs.language} onAdd={(paths, selected) => {setRoots(previous => [...new Set([...previous.split('\n').filter(Boolean),...paths])].join('\n')); setExpectedSources(previous => [...previous.filter(s => !selected.some(next => next.path === s.path)),...selected]);}}/>}
      <fieldset className="scan-options" disabled={busy}><legend>{prefs.language === 'de' ? 'Scanoptionen' : 'Scan options'}</legend><label>{prefs.language === 'de' ? 'Verzeichnisse ausschließen (ein Pfad pro Zeile)' : 'Exclude directories (one path per line)'}<textarea aria-label={prefs.language === 'de' ? 'Ausschlüsse' : 'Exclusions'} value={exclusions} onChange={e => setExclusions(e.target.value)} rows={3}/></label><label>{prefs.language === 'de' ? 'Hash-Mindestgröße (Bytes)' : 'Hashing minimum (bytes)'}<input inputMode="numeric" value={hashMinimum} onChange={e => setHashMinimum(e.target.value)}/></label><label><input type="checkbox" checked={ignoreHardlinks} onChange={e => setIgnoreHardlinks(e.target.checked)}/>{prefs.language === 'de' ? 'Hardlink-Aliase bei Duplikatsuche auslassen' : 'Ignore hardlink aliases in duplicate search'}</label><p className="muted small">{prefs.language === 'de' ? 'Unterhalb der Mindestgröße bleiben Dateien in der Speicheranalyse enthalten.' : 'Files below the hashing minimum remain in storage analysis.'}</p></fieldset><div className="button-row"><button className="primary" disabled={!bridge || busy || choosing} onClick={start}>{t.start} <span>↗</span></button><button disabled={!bridge || busy || choosing} onClick={load}>{t.load}</button></div></section><aside className="scan-note"><span className="note-icon">◇</span><h2>{t.safeTitle}</h2><p>{t.safeBody}</p><div className="note-divider"/><p className="small">{t.recent}</p>{native && <p className="small path">{t.database}: {database}</p>}</aside></div></section>}

      {(page === 'treemap' || page === 'duplicates' || page === 'explorer') && !view && <section className="empty-state"><span>▦</span><h1>{t.noScan}</h1><p>{t.noScanHint}</p><button className="primary" onClick={() => setPage('scan')}>{t.scan}</button></section>}

      {bridge && view && <div style={{display: page === 'explorer' ? undefined : 'none'}}><Storage bridge={bridge} language={prefs.language} scanId={view.scan_id} onReveal={id => navigate({action:'reveal_file',file_id:id})}/></div>}
      {(page === 'treemap' || page === 'duplicates') && view && <>
        <div className="page-heading compact"><span className="eyebrow">{page === 'treemap' ? '02' : '03'} / {t[page].toLocaleUpperCase(prefs.language)}</span><h1>{page === 'treemap' ? t.analysisTitle : t.duplicates}</h1><p>{page === 'treemap' ? t.analysisIntro : t.filterHint}</p></div>
        <section className="metrics" aria-label="Scan metrics">{[[t.storage, format(view.scope.total_size)], [t.duplicateVolume, format(view.scope.duplicate_bytes)], [t.savings, format(view.duplicate_summary.known_potential_savings)], [t.filesLabel, view.scope.file_count]].map(([name, value], i) => <div className={`metric metric-${i}`} key={name}><span>{name}</span><strong title={i === 2 ? t.savingsHint : undefined}>{value}{i === 2 && !view.duplicate_summary.savings_complete ? ' *' : ''}</strong></div>)}</section>
        {!view.duplicate_summary.savings_complete && <p className="muted small incomplete">* {t.incomplete}</p>}
        <nav className="breadcrumbs" aria-label="Breadcrumbs"><button aria-label={t.up} onClick={() => navigate({action: 'up'})}>←</button>{view.breadcrumbs.map((crumb, index) => <span key={`${crumb.id}-${index}`}><span aria-hidden="true">/</span><button disabled={crumb.is_other} onClick={() => navigate({action: 'open_directory', id: crumb.id})}>{crumb.is_other ? t.other : index === 0 ? t.all : crumb.label}</button></span>)}</nav>
        {page === 'treemap' ? <div className="analysis-grid"><section className="panel map-panel"><div className="panel-heading"><h2>{t.treemap}</h2><select aria-label={t.mode} value={mode} onChange={e => {const next = e.target.value as Mode; setMode(next); setOptions({...optionsRef.current, mode: next});}}><option value="storage">{t.storage}</option><option value="duplicates">{t.duplicateVolume}</option><option value="files">{t.files}</option></select></div><div className="treemap" ref={treemap}><svg viewBox="0 0 1000 560" preserveAspectRatio="none" role="img" aria-label={t.treemap}>{view.layout.rectangles.map((rect, i) => {
          const target = rect.target; const n = target.kind === 'node' ? view.children.find(n => n.id === target.id) : undefined;
          const name = n?.label ?? t.other; const selected = !!n?.file_id && n.file_id === view.navigation.selected_file_id;
          return <g key={target.kind === 'node' ? target.id : 'other'} role="button" tabIndex={0} aria-label={name} data-testid={`tile-${i}`} className={`tile ${selected ? 'selected' : ''}`} onClick={() => openTarget(target)} onKeyDown={e => {if (e.key === 'Enter' || e.key === ' ') {e.preventDefault(); openTarget(target);}}} onMouseEnter={() => setHover(n?.id ?? '')} onFocus={() => setHover(n?.id ?? '')}><title>{name} · {mode === 'files' ? rect.weight + ' ' + t.filesLabel : format(rect.weight)} · {Math.round(rect.duplicate_ratio * 100)}%</title><rect x={rect.x * 1000} y={rect.y * 560} width={rect.width * 1000} height={rect.height * 560} fill={`hsl(${155 - rect.duplicate_ratio * 140} 33% ${33 + (i % 3) * 4}%)`}/>{rect.width > .08 && rect.height > .075 && <svg x={rect.x * 1000 + 12} y={rect.y * 560 + 12} width={Math.max(0, rect.width * 1000 - 24)} height={Math.max(0, rect.height * 560 - 24)}><text y="18">{name}</text>{rect.height > .15 && <text y="42" className="tile-weight">{mode === 'files' ? rect.weight : format(rect.weight)} · {Math.round(rect.duplicate_ratio * 100)}%</text>}</svg>}</g>;
        })}</svg>{!view.layout.rectangles.length && <p className="map-empty">{t.noArea}</p>}</div><div className="map-legend"><span>{t.low}</span><span className="gradient"/><span>{t.high}</span></div><p className="hover-path">{node?.path?.display ?? t.analysisIntro}</p></section><aside className="panel inspector"><h2>{t.details}</h2>{file ? <>{fileDetails(file)}{bridge && <FileActions bridge={bridge} fileId={file.id} language={prefs.language}/>}<button className="primary full" onClick={() => navigate({action: 'show_duplicates', directory_id: view.navigation.directory_id})}>{t.showDup}</button></> : <><p className="muted">{t.select}</p><button onClick={() => navigate({action: 'show_duplicates', directory_id: view.navigation.directory_id})}>{t.showDup}</button></>}<h3>{t.entries} <span className="count">{view.children.length}</span></h3><ul className="entry-list">{view.children.map(entry => <li key={entry.id}><button onClick={() => openTarget({kind: 'node', id: entry.id})} aria-pressed={entry.file_id !== null && entry.file_id === view.navigation.selected_file_id}><span>{entry.kind === 'file' ? '·' : '▸'} {entry.label}</span><small>{format(entry.total_size)}</small></button></li>)}</ul></aside></div>
        : <><form className="panel filters" onSubmit={apply}><label>{t.search}<input value={draft.search} onChange={e => setDraft({...draft, search: e.target.value})}/></label><label>{t.minSize}<input inputMode="numeric" value={draft.min_size} onChange={e => setDraft({...draft, min_size: e.target.value})}/></label><label>{t.extension}<input placeholder={t.extensionHint} value={draft.extension === '' ? '-' : draft.extension ?? ''} onChange={e => setDraft({...draft, extension: e.target.value === '' ? null : e.target.value === '-' ? '' : e.target.value})}/></label><label>{t.sort}<select value={draft.sort} onChange={e => setDraft({...draft, sort: e.target.value as Query['sort']})}><option value="savings">{t.savings}</option><option value="size">{t.size}</option><option value="copies">{t.copies}</option></select></label><label className="check"><input type="checkbox" checked={draft.ascending} onChange={e => setDraft({...draft, ascending: e.target.checked})}/>{t.asc}</label><div className="button-row"><button className="primary" type="submit">{t.apply}</button><button type="button" onClick={() => {setDraft(emptyQuery); change({query: emptyQuery});}}>{t.reset}</button></div><label className="directory-filter">{t.directory}<select value={view.navigation.directory_id} onChange={e => navigate({action: 'show_duplicates', directory_id: e.target.value})}><option value="root">{t.all}</option>{directories.filter(n => n.id !== 'root').map(n => <option key={n.id} value={n.id}>{n.path?.display ?? n.label}</option>)}</select></label></form><div className="duplicates-grid"><section className="panel groups-panel"><div className="panel-heading"><h2>{t.groups}</h2><span className="count">{view.duplicate_summary.group_count}</span></div>{view.duplicate_groups.length ? <div className="table-scroll"><table><thead><tr><th>{t.duplicates}</th><th>{t.size}</th><th>{t.copies}</th><th>{t.savings}</th></tr></thead><tbody>{view.duplicate_groups.map(g => <tr key={g.group.id} className={g.group.id === group?.group.id ? 'active-row' : ''}><td><button onClick={() => navigate({action: 'select_group', group_id: g.group.id})}>{g.representative_name}</button></td><td>{format(g.group.size)}</td><td>{g.group.copy_count}</td><td>{format(g.group.potential_savings)}</td></tr>)}</tbody></table></div> : <div className="empty-small"><h3>{t.noGroups}</h3><p>{t.noGroupsHint}</p></div>}</section><aside className="panel inspector"><h2>{t.details}</h2>{group ? groupDetails(group) : <p className="muted">{t.select}</p>}</aside></div></>}
        {!!view.scan_errors.length && <details className="panel error-list"><summary>{t.errors} <span className="count">{view.scan_errors.length}</span></summary><ul>{view.scan_errors.map((issue, i) => <li key={i}><strong className="path">{issue.path.display}</strong><span>{issue.detail}</span></li>)}</ul></details>}
        <p className="footnote">{t.savingsHint}</p>
      </>}

      {page === 'settings' && <section className="settings-page"><div className="page-heading"><span className="eyebrow">04 / {t.settings.toLocaleUpperCase(prefs.language)}</span><h1>{t.settings}</h1><p>{t.settingsIntro}</p></div><div className="panel settings-form"><label>{t.language}<select value={prefs.language} onChange={e => setPrefs({...prefs, language: e.target.value as Language})}><option value="de">Deutsch</option><option value="en">English</option></select></label><label>{t.theme}<select value={prefs.theme} onChange={e => setPrefs({...prefs, theme: e.target.value as 'light' | 'dark'})}><option value="dark">{t.dark}</option><option value="light">{t.light}</option></select></label><label>{t.workers}<input type="number" min="1" max="64" value={prefs.workers} onChange={e => {const n = Number(e.target.value); if (Number.isInteger(n) && n >= 1 && n <= 64) {setError(''); setPrefs({...prefs, workers: n});} else setError(t.invalidSettings);}}/></label><label>{t.openFiles}<input type="number" min="1" max="256" value={prefs.maxOpenFiles} onChange={e => {const n = Number(e.target.value); if (Number.isInteger(n) && n >= 1 && n <= 256) {setError(''); setPrefs({...prefs, maxOpenFiles: n});} else setError(t.invalidSettings);}}/></label><p className="muted small">{t.settingsHint}</p></div></section>}
    </main></div>
  </div>;
}
