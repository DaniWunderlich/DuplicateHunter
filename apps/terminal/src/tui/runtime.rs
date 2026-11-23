use super::console::ConsoleModes;
use super::{render::map_size, *};
use crate::{
    sandbox,
    ui::{Language, text},
};
use crossterm::{
    cursor::{Hide, Show},
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event},
    execute,
    style::ResetColor,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io::{self, IsTerminal},
    panic::PanicHookInfo,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

type Hook = Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync>;
struct TerminalGuard {
    previous_hook: Hook,
    console: ConsoleModes,
}

fn restore(console: ConsoleModes) {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, DisableBracketedPaste);
    let _ = execute!(stdout, ResetColor, Show, LeaveAlternateScreen);
    console.restore();
}

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        let console = ConsoleModes::capture()?;
        enable_raw_mode()?;
        let previous_hook: Hook = Arc::from(std::panic::take_hook());
        let previous = previous_hook.clone();
        let terminal_thread = std::thread::current().id();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().id() == terminal_thread {
                restore(console);
            }
            previous(info);
        }));
        let guard = Self {
            previous_hook,
            console,
        };
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            EnableBracketedPaste,
            Hide
        )?;
        Ok(guard)
    }
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore(self.console);
        if !std::thread::panicking() {
            let previous = self.previous_hook.clone();
            std::panic::set_hook(Box::new(move |info| previous(info)));
        }
    }
}

pub fn run(
    config: TuiConfig,
    language: Language,
    no_color: bool,
    scan_id: Option<String>,
    auto_scan: bool,
) -> sandbox::PolicyResult<u8> {
    sandbox::ensure(language)?;
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(text(
            language,
            if dh_runtime::native::enabled() {
                "Die TUI benötigt ein interaktives Terminal."
            } else {
                "Die TUI benötigt ein interaktives Terminal. Docker ohne -T starten."
            },
            if dh_runtime::native::enabled() {
                "The TUI requires an interactive terminal."
            } else {
                "The TUI requires an interactive terminal. Start Docker without -T."
            },
        )
        .into());
    }
    let exit_signal = Arc::new(AtomicBool::new(false));
    let signal = exit_signal.clone();
    ctrlc::set_handler(move || signal.store(true, Ordering::Relaxed))?;
    let _guard = TerminalGuard::enter()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let no_color = no_color
        || std::env::var_os("NO_COLOR").is_some()
        || std::env::var("TERM").as_deref() == Ok("dumb");
    let mut app = TuiApp::new(config.clone(), language, no_color);
    let task = if auto_scan {
        Task::Scan(config)
    } else {
        Task::Load {
            database: config.database,
            id: scan_id,
        }
    };
    let mut job = Some(Job::start(task, language)?);
    app.busy = true;
    let mut dirty = true;
    let mut rebuild = true;
    loop {
        if exit_signal.swap(false, Ordering::Relaxed) {
            app.quitting = true;
            if let Some(job) = &job {
                job.cancel();
            } else {
                break;
            }
            dirty = true;
        }
        if let Some(active) = &mut job {
            app.progress = Some(active.progress());
            dirty = true;
            if let Some(result) = active.poll() {
                let loaded = active.is_load();
                app.busy = false;
                app.progress = None;
                match result {
                    Ok(Some(result)) => {
                        let index = active.take_index().ok_or("background analysis missing")?;
                        if let Err(error) = app.install_ready(result, index) {
                            app.notice = format!(
                                "{}: {error}",
                                text(
                                    language,
                                    "Scan kann nicht angezeigt werden",
                                    "Cannot display scan"
                                )
                            );
                        } else if loaded {
                            app.notice = text(
                                language,
                                "Gespeicherter Scan geladen.",
                                "Saved scan loaded.",
                            )
                            .into();
                        }
                    }
                    Ok(None) => {
                        app.notice = text(
                            language,
                            "Kein gespeicherter Scan. n: Verzeichnisse wählen.",
                            "No saved scan. n: choose directories.",
                        )
                        .into()
                    }
                    Err(error) => {
                        app.notice = format!(
                            "{}: {error}",
                            text(language, "Vorgang fehlgeschlagen", "Operation failed")
                        )
                    }
                }
                job = None;
                rebuild = true;
                if app.quitting {
                    break;
                }
            }
        }
        if rebuild {
            let size = terminal.size()?;
            let (width, height) = map_size(size.width, size.height);
            if let Err(error) = app.rebuild(width, height) {
                app.notice = format!(
                    "{}: {error}",
                    text(
                        language,
                        "Ansicht kann nicht aufgebaut werden",
                        "Cannot build view"
                    )
                );
            }
            rebuild = false;
        }
        if dirty {
            terminal.draw(|frame| draw(frame, &app))?;
            dirty = false;
        }
        if event::poll(Duration::from_millis(50))? {
            let effect = match event::read()? {
                Event::Key(key) => app.handle_key(key),
                Event::Paste(value) => {
                    app.paste(&value);
                    Effect::None
                }
                Event::Resize(_, _) => Effect::None,
                _ => continue,
            };
            match effect {
                Effect::None => {}
                Effect::Cancel => {
                    if let Some(job) = &job {
                        job.cancel();
                        app.notice = text(
                            language,
                            "Abbruch angefordert; Ergebnis wird gespeichert.",
                            "Cancellation requested; result will be saved.",
                        )
                        .into();
                    }
                }
                Effect::Quit => {
                    if let Some(job) = &job {
                        app.quitting = true;
                        job.cancel();
                    } else {
                        break;
                    }
                }
                Effect::StartScan(config) => {
                    if job.is_none() {
                        job = Some(Job::start(Task::Scan(config), language)?);
                        app.busy = true;
                        app.notice.clear();
                    }
                }
            }
            dirty = true;
            rebuild = true;
        }
    }
    Ok(0)
}
