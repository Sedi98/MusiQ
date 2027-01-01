//! Downloading music from a link with `yt-dlp`, and MusiQ's own updates. This thread
//! owns the list of downloads; looking a link up, installing the program, downloading
//! and updating run on their own threads, so one does not wait for another.

mod files;
mod install;
mod process;
mod update;
mod ytdlp;

use std::collections::VecDeque;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::api::{
    Download, DownloadError, DownloadRequest, DownloadState, Downloader, Event, Preview, Release,
    Update,
};
use crate::controller::Msg;
use process::Failure;

/// Pause between progress reports.
const PROGRESS_STEP: Duration = Duration::from_millis(250);

#[derive(Debug)]
pub(crate) enum Task {
    /// Report the current state (startup).
    Announce,
    Install,
    Resolve {
        request: u64,
        url: String,
    },
    Start(Arc<DownloadRequest>),
    /// Stops and removes; also removes a failed one.
    Cancel(u64),
    Installed(Result<PathBuf, DownloadError>),
    CheckUpdate,
    InstallUpdate,
    /// From the worker of one of the two above.
    Updated(Update),
    Resolved {
        request: u64,
        result: Result<Preview, DownloadError>,
    },
    Progress {
        id: u64,
        percent: u8,
    },
    Finished {
        id: u64,
        result: Result<PathBuf, DownloadError>,
    },
    Shutdown,
}

/// A running worker thread and the flag that stops it.
struct Job {
    cancel: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Job {
    fn spawn(body: impl FnOnce(&AtomicBool) + Send + 'static) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let thread = thread::spawn(move || body(&flag));
        Self { cancel, thread }
    }

    fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

struct Manager {
    /// The installed program.
    tools: PathBuf,
    /// Files being downloaded.
    staging: PathBuf,
    own: Sender<Task>,
    msgs: Sender<Msg>,
    program: Option<PathBuf>,
    list: Vec<Download>,
    /// Waiting ids, oldest first.
    queue: VecDeque<u64>,
    next_id: u64,
    running: Option<(u64, Job)>,
    resolving: Option<Job>,
    installing: Option<Job>,
    /// Checking for a new version of MusiQ, or downloading it.
    updating: Option<Job>,
    /// The newer version last found.
    release: Option<Arc<Release>>,
    /// Cancelled workers that have not exited yet.
    stopping: Vec<JoinHandle<()>>,
}

/// `own` = the sender of `tasks`. Returns after `Shutdown`, with every process ended.
pub(crate) fn run(
    tasks: Receiver<Task>,
    own: Sender<Task>,
    msgs: Sender<Msg>,
    tools: PathBuf,
    staging: PathBuf,
) {
    // Left over from a crash.
    let _ = fs::remove_dir_all(&staging);
    let mut manager = Manager {
        program: find(&tools),
        tools,
        staging,
        own,
        msgs,
        list: Vec::new(),
        queue: VecDeque::new(),
        next_id: 0,
        running: None,
        resolving: None,
        installing: None,
        updating: None,
        release: None,
        stopping: Vec::new(),
    };
    while let Ok(task) = tasks.recv() {
        if matches!(task, Task::Shutdown) {
            break;
        }
        manager.handle(task);
    }
    manager.stop();
}

/// The installed program, else one on `PATH`.
fn find(tools: &Path) -> Option<PathBuf> {
    let own = tools.join(install::PROGRAM);
    if own.is_file() {
        return Some(own);
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        // A relative entry would run a file from the current directory.
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(install::PROGRAM))
        .find(|path| path.is_file())
}

impl Manager {
    fn handle(&mut self, task: Task) {
        match task {
            Task::Announce => {
                self.report_tool();
                self.report_list();
            }
            Task::Install => self.install(),
            Task::Installed(result) => {
                self.installing = None;
                match result {
                    Ok(program) => {
                        self.program = Some(program);
                        self.report_tool();
                    }
                    Err(error) => {
                        self.emit(Event::Downloader(Downloader::Failed(error)));
                        // A failed update leaves the old program, which still works.
                        if self.program.is_some() {
                            self.report_tool();
                        }
                    }
                }
            }
            Task::CheckUpdate => self.check_update(),
            Task::InstallUpdate => self.install_update(),
            Task::Updated(state) => {
                self.updating = None;
                if let Update::Available(release) = &state {
                    self.release = Some(release.clone());
                }
                self.emit(Event::Update(state));
            }
            Task::Resolve { request, url } => self.resolve(request, url),
            Task::Resolved { request, result } => {
                self.emit(Event::Resolved { request, result });
            }
            Task::Start(request) => {
                self.next_id += 1;
                self.list.push(Download {
                    id: self.next_id,
                    request,
                    state: DownloadState::Queued,
                });
                self.queue.push_back(self.next_id);
                self.advance();
                self.report_list();
            }
            Task::Cancel(id) => {
                self.queue.retain(|queued| *queued != id);
                if let Some((_, job)) = self.running.take_if(|(running, _)| *running == id) {
                    job.cancel();
                    self.stopping.push(job.thread);
                }
                self.list.retain(|download| download.id != id);
                self.advance();
                self.report_list();
            }
            Task::Progress { id, percent } => {
                if self.set_state(id, DownloadState::Running(percent)) {
                    self.report_list();
                }
            }
            Task::Finished { id, result } => {
                if self
                    .running
                    .take_if(|(running, _)| *running == id)
                    .is_none()
                {
                    return;
                }
                match result {
                    Ok(path) => {
                        self.list.retain(|download| download.id != id);
                        if let Some(folder) = path.parent() {
                            let folder = folder.to_path_buf();
                            let _ = self.msgs.send(Msg::Downloaded(folder));
                        }
                    }
                    Err(error) => {
                        self.set_state(id, DownloadState::Failed(error));
                    }
                }
                self.advance();
                self.report_list();
            }
            Task::Shutdown => {}
        }
    }

    fn emit(&self, event: Event) {
        // The controller is gone only on shutdown.
        let _ = self.msgs.send(Msg::Download(Box::new(event)));
    }

    fn report_tool(&self) {
        let state = match (&self.installing, &self.program) {
            (Some(_), _) => Downloader::Installing,
            (None, Some(_)) => Downloader::Ready,
            (None, None) => Downloader::Missing,
        };
        self.emit(Event::Downloader(state));
    }

    fn report_list(&self) {
        self.emit(Event::Downloads(self.list.clone().into()));
    }

    fn set_state(&mut self, id: u64, state: DownloadState) -> bool {
        let found = self.list.iter_mut().find(|download| download.id == id);
        found.map(|download| download.state = state).is_some()
    }

    fn install(&mut self) {
        // A running program cannot be replaced on Windows.
        if self.installing.is_some() || self.running.is_some() || self.resolving_now() {
            return;
        }
        let (tools, own) = (self.tools.clone(), self.own.clone());
        self.installing = Some(Job::spawn(move |cancel| {
            let _ = own.send(Task::Installed(install::install(&tools, cancel)));
        }));
        self.report_tool();
    }

    fn check_update(&mut self) {
        if self.updating.is_some() {
            return;
        }
        let (dir, own) = (self.staging.join("update"), self.own.clone());
        self.updating = Some(Job::spawn(move |cancel| {
            let state = match update::check(&dir, cancel) {
                Ok(Some(release)) => Update::Available(Arc::new(release)),
                Ok(None) => Update::Current,
                Err(error) => Update::Failed {
                    release: None,
                    error,
                },
            };
            let _ = own.send(Task::Updated(state));
        }));
        self.emit(Event::Update(Update::Checking));
    }

    fn install_update(&mut self) {
        if self.updating.is_some() {
            return;
        }
        let Some(release) = self.release.clone().filter(|release| release.automatic) else {
            return;
        };
        let (dir, own) = (self.staging.join("update"), self.own.clone());
        self.emit(Event::Update(Update::Downloading(release.clone())));
        self.updating = Some(Job::spawn(move |cancel| {
            let state = match update::download(&release, &dir, cancel) {
                Ok(restart) => Update::Ready(release, restart),
                Err(error) => Update::Failed {
                    release: Some(release),
                    error,
                },
            };
            let _ = own.send(Task::Updated(state));
        }));
    }

    fn resolving_now(&self) -> bool {
        self.resolving
            .as_ref()
            .is_some_and(|job| !job.thread.is_finished())
    }

    /// A new look-up replaces the previous one.
    fn resolve(&mut self, request: u64, url: String) {
        if let Some(job) = self.resolving.take() {
            job.cancel();
            self.stopping.push(job.thread);
        }
        let Some(program) = self.program.clone() else {
            let result = Err(DownloadError::Tool);
            self.emit(Event::Resolved { request, result });
            return;
        };
        let own = self.own.clone();
        self.resolving = Some(Job::spawn(move |cancel| {
            if let Some(result) = guarded(|| look_up(&program, &url, cancel)) {
                let _ = own.send(Task::Resolved { request, result });
            }
        }));
    }

    /// Starts the next waiting download if none is running.
    fn advance(&mut self) {
        self.stopping.retain(|thread| !thread.is_finished());
        if self.running.is_some() {
            return;
        }
        let Some(id) = self.queue.pop_front() else {
            return;
        };
        let Some(request) = self
            .list
            .iter()
            .find(|download| download.id == id)
            .map(|download| download.request.clone())
        else {
            return;
        };
        let Some(program) = self.program.clone() else {
            self.set_state(id, DownloadState::Failed(DownloadError::Tool));
            return;
        };
        self.set_state(id, DownloadState::Running(0));
        let (own, dir) = (self.own.clone(), self.staging.join(id.to_string()));
        let job = Job::spawn(move |cancel| {
            let result = guarded(|| {
                fetch(&program, &request, &dir, cancel, |percent| {
                    let _ = own.send(Task::Progress { id, percent });
                })
            });
            let _ = fs::remove_dir_all(&dir);
            if let Some(result) = result {
                let _ = own.send(Task::Finished { id, result });
            }
        });
        self.running = Some((id, job));
    }

    fn stop(mut self) {
        let jobs = [
            self.running.take().map(|(_, job)| job),
            self.resolving.take(),
            self.installing.take(),
            self.updating.take(),
        ];
        for job in jobs.into_iter().flatten() {
            job.cancel();
            self.stopping.push(job.thread);
        }
        for thread in self.stopping {
            let _ = thread.join();
        }
    }
}

/// A panic on a broken file or picture is a failed job, not a silent one.
fn guarded<T>(
    work: impl FnOnce() -> Option<Result<T, DownloadError>>,
) -> Option<Result<T, DownloadError>> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or(Some(Err(DownloadError::Other)))
}

/// `None` = cancelled.
fn failed(failure: Failure) -> Option<DownloadError> {
    match failure {
        Failure::Cancelled => None,
        Failure::Spawn(error) => {
            eprintln!("yt-dlp did not start: {error}");
            Some(DownloadError::Tool)
        }
        Failure::Exit(text) => {
            eprintln!("yt-dlp: {text}");
            Some(ytdlp::error(&text))
        }
    }
}

/// What the link points to, with its picture. `None` = cancelled.
fn look_up(
    program: &Path,
    url: &str,
    cancel: &AtomicBool,
) -> Option<Result<Preview, DownloadError>> {
    if !ytdlp::is_web(url) {
        return Some(Err(DownloadError::Unsupported));
    }
    let mut json = String::new();
    let command = ytdlp::resolve(program, url);
    if let Err(failure) = process::run(command, cancel, |line| json.push_str(line)) {
        return failed(failure).map(Err);
    }
    let info = match ytdlp::info(&json) {
        Ok(info) => info,
        Err(error) => return Some(Err(error)),
    };
    // The best picture is sometimes missing on the server.
    let cover = info.pictures.iter().take(3).find_map(|url| {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("musiq-cover-{}-{number}", std::process::id());
        let file = std::env::temp_dir().join(name);
        let mut curl = install::curl();
        curl.args(["--max-filesize", "10000000", "-o"]);
        curl.arg(&file).arg("--").arg(url);
        let fetched = process::run(curl, cancel, |_| {}).is_ok();
        let bytes = fetched.then(|| fs::read(&file).ok()).flatten();
        let _ = fs::remove_file(&file);
        files::cover(&bytes?)
    });
    Some(Ok(Preview {
        url: url.to_owned(),
        title: info.title,
        artist: info.artist,
        album: info.album,
        duration: info.duration,
        site: info.site,
        size: info.size,
        cover: cover.map(Arc::from),
    }))
}

/// Downloads, tags and moves into the library. `None` = cancelled.
fn fetch(
    program: &Path,
    request: &DownloadRequest,
    dir: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u8),
) -> Option<Result<PathBuf, DownloadError>> {
    if !ytdlp::is_web(&request.url) {
        return Some(Err(DownloadError::Unsupported));
    }
    if let Err(error) = fs::create_dir_all(dir) {
        eprintln!("no staging folder: {error}");
        return Some(Err(DownloadError::Disk));
    }
    let mut sent = (Instant::now(), 0);
    let command = ytdlp::download(program, &request.url, dir);
    let outcome = process::run(command, cancel, |line| {
        if let Some(percent) = ytdlp::percent(line)
            && percent != sent.1
            && sent.0.elapsed() >= PROGRESS_STEP
        {
            sent = (Instant::now(), percent);
            progress(percent);
        }
    });
    if let Err(failure) = outcome {
        return failed(failure).map(Err);
    }
    let staged = ["m4a", "mp3"]
        .iter()
        .map(|extension| dir.join(format!("audio.{extension}")))
        .find(|path| path.is_file());
    Some(match staged {
        Some(staged) => files::finish(&staged, request),
        None => Err(DownloadError::NoAudio),
    })
}

#[cfg(test)]
mod tests;
