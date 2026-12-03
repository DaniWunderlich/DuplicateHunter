use crate::{
    locale::{Language, text},
    sandbox,
};
use dh_app::ScanIndex;
use dh_core::{ScanControl, ScanEvent, ScanOptions, ScanResult, scan};
use dh_data::Database;
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread::{self, JoinHandle},
};

#[derive(Clone, Debug)]
pub struct TaskConfig {
    pub roots: Vec<PathBuf>,
    pub database: PathBuf,
    pub workers: usize,
    pub max_open_files: usize,
    pub excluded_paths: Vec<PathBuf>,
    pub min_duplicate_size: u64,
    pub ignore_hardlink_aliases: bool,
    pub expected_sources: Vec<crate::paths::SourceSelection>,
}

#[derive(Clone, Debug)]
pub enum Task {
    Scan(TaskConfig),
    Load {
        database: PathBuf,
        id: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Loading,
    Scanning,
    Saving,
    Preparing,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Progress {
    pub stage: Stage,
    pub event: Option<ScanEvent>,
}

pub struct Job {
    control: ScanControl,
    progress: Arc<Mutex<Progress>>,
    result: Receiver<Result<Option<ScanResult>, String>>,
    thread: Option<JoinHandle<()>>,
    prepared: Arc<Mutex<Option<ScanIndex>>>,
    load: bool,
}

impl Job {
    pub fn start(task: Task, language: Language) -> std::io::Result<Self> {
        let stage = if matches!(task, Task::Scan(_)) {
            Stage::Scanning
        } else {
            Stage::Loading
        };
        let progress = Arc::new(Mutex::new(Progress { stage, event: None }));
        let updates = progress.clone();
        let control = ScanControl::with_observer(move |event| {
            *updates.lock().unwrap_or_else(|e| e.into_inner()) = Progress {
                stage: Stage::Scanning,
                event: Some(event),
            };
        });
        let token = control.clone();
        let updates = progress.clone();
        let (sender, result) = mpsc::sync_channel(1);
        let prepared = Arc::new(Mutex::new(None));
        let ready = prepared.clone();
        let load = matches!(task, Task::Load { .. });
        let thread = thread::Builder::new()
            .name("duplicate-hunter-task".into())
            .spawn(move || {
                let result = execute(task, &token, &updates, language)
                    .and_then(|result| {
                        if let Some(scan) = &result {
                            updates.lock().unwrap_or_else(|e| e.into_inner()).stage =
                                Stage::Preparing;
                            let index = ScanIndex::new(scan)?;
                            *ready.lock().unwrap_or_else(|e| e.into_inner()) = Some(index);
                        }
                        Ok(result)
                    })
                    .map_err(|error| error.to_string());
                let _ = sender.send(result);
            })?;
        Ok(Self {
            control,
            progress,
            result,
            thread: Some(thread),
            prepared,
            load,
        })
    }
    pub fn cancel(&self) {
        self.control.cancel();
    }
    pub fn is_load(&self) -> bool {
        self.load
    }
    pub fn take_index(&self) -> Option<ScanIndex> {
        self.prepared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
    }
    pub fn progress(&self) -> Progress {
        self.progress
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    pub fn poll(&mut self) -> Option<Result<Option<ScanResult>, String>> {
        match self.result.try_recv() {
            Ok(result) => {
                if let Some(thread) = self.thread.take() {
                    let _ = thread.join();
                }
                Some(result)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                if let Some(thread) = self.thread.take() {
                    let _ = thread.join();
                }
                Some(Err("background task stopped unexpectedly".into()))
            }
        }
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.control.cancel();
    }
}

fn execute(
    task: Task,
    token: &ScanControl,
    progress: &Mutex<Progress>,
    language: Language,
) -> sandbox::PolicyResult<Option<ScanResult>> {
    sandbox::ensure(language)?;
    match task {
        Task::Load { database, id } => {
            let path = sandbox::database_path(&database, false, language)?;
            if !path.exists() {
                return Ok(None);
            }
            Database::read_only(&path)?.load(id.as_deref())
        }
        Task::Scan(config) => {
            sandbox::validate_roots(&config.roots, language)?;
            crate::paths::verify_sources(&config.expected_sources, &config.roots)?;
            if !config.excluded_paths.is_empty() {
                sandbox::validate_roots(&config.excluded_paths, language)?;
            }
            if !(1..=64).contains(&config.workers) || !(1..=256).contains(&config.max_open_files) {
                return Err(text(
                    language,
                    "Ungültige Worker-/Dateigrenze.",
                    "Invalid worker/file limit.",
                )
                .into());
            }
            let path = sandbox::database_path(&config.database, true, language)?;
            let result = scan(
                &ScanOptions {
                    roots: config.roots,
                    workers: config.workers,
                    max_open_files: config.max_open_files,
                    excluded_paths: sandbox::scan_exclusions()?
                        .into_iter()
                        .chain(config.excluded_paths)
                        .collect(),
                    min_duplicate_size: config.min_duplicate_size,
                    ignore_hardlink_aliases: config.ignore_hardlink_aliases,
                },
                token,
            )?;
            progress.lock().unwrap_or_else(|e| e.into_inner()).stage = Stage::Saving;
            Database::open(&path)?.save(&result)?;
            Ok(Some(result))
        }
    }
}
