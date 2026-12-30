//! The core's external entry point: starts the controller, decoder, scanner and cover threads.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::Notify;
use crate::api::{Command, Event, Library};
use crate::audio::decoder;
use crate::audio::output::CpalOutput;
use crate::controller::{Controller, Msg};
use crate::library::store::Dirs;
use crate::library::{covers, scan};

/// Interval for checking the end of the track during playback.
const TICK: Duration = Duration::from_millis(50);

/// The handle of the core. Dropping it stops the threads and saves unwritten data.
pub struct Core {
    msgs: Sender<Msg>,
    controller: Option<JoinHandle<()>>,
}

impl Core {
    pub fn send(&self, command: Command) {
        // The controller only stops when `Core` is dropped.
        let _ = self.msgs.send(Msg::Command(command));
    }

    pub fn remote(&self) -> Remote {
        Remote {
            msgs: self.msgs.clone(),
        }
    }

    /// Replaces the library without scanning: for the example program and tests. The
    /// next scan replaces it with the catalog.
    pub fn set_library(&self, library: Arc<Library>) {
        let _ = self.msgs.send(Msg::Library(library));
    }
}

/// For sending commands from another thread (media keys). Commands sent after
/// `Core` is dropped are lost.
#[derive(Clone)]
pub struct Remote {
    msgs: Sender<Msg>,
}

impl Remote {
    pub fn send(&self, command: Command) {
        let _ = self.msgs.send(Msg::Command(command));
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        // The decoder and audio callback send `Msg` too, so the channel does not close by itself.
        let _ = self.msgs.send(Msg::Shutdown);
        // Do not let the process exit before the last write.
        if let Some(controller) = self.controller.take() {
            let _ = controller.join();
        }
    }
}

/// Starts the controller, decoder, scanner and cover threads. `notify` is called
/// from the controller thread when new events are sent. If `dirs` is `None`,
/// nothing is saved.
pub fn start(dirs: Option<Dirs>, notify: Notify) -> (Core, Receiver<Event>) {
    let (msgs, inbox) = channel();
    let (events, outbox) = channel();
    let (tasks, decoder_tasks) = channel();
    let (sinks, decoder_sinks) = channel();
    let (scans, scan_tasks) = channel();

    let scan_msgs = msgs.clone();
    spawn("musiq-scanner", move || scan::run(scan_tasks, scan_msgs));

    let decoder_msgs = msgs.clone();
    spawn("musiq-decoder", move || {
        decoder::run(decoder_tasks, decoder_sinks, decoder_msgs);
    });

    let covers = dirs.as_ref().map(|dirs| {
        let (tasks, inbox) = channel();
        let dir = dirs.cache.join("covers");
        let msgs = msgs.clone();
        spawn("musiq-covers", move || {
            covers::run(dir, covers::LIMIT, inbox, msgs);
        });
        tasks
    });

    let (details, details_tasks) = channel();
    let details_msgs = msgs.clone();
    spawn("musiq-details", move || {
        crate::library::details::run(details_tasks, details_msgs);
    });

    let (tags, tag_tasks) = channel();
    let tag_msgs = msgs.clone();
    spawn("musiq-tags", move || {
        crate::library::tags::run(tag_tasks, tag_msgs);
    });

    let (trash, trash_tasks) = channel();
    let trash_msgs = msgs.clone();
    spawn("musiq-trash", move || {
        crate::library::trash::run(trash_tasks, trash_msgs);
    });

    let (loudness, loudness_jobs) = channel();
    let loudness_msgs = msgs.clone();
    spawn("musiq-loudness", move || {
        crate::loudness::run(loudness_jobs, loudness_msgs);
    });

    let (watches, watch_tasks) = channel();
    let (watch_own, watch_msgs) = (watches.clone(), msgs.clone());
    let watch_scans = scans.clone();
    spawn("musiq-watcher", move || {
        crate::watcher::run(watch_tasks, watch_own, watch_msgs, watch_scans);
    });

    let downloads = dirs.as_ref().map(|dirs| {
        let (tasks, inbox) = channel();
        let (own, msgs) = (tasks.clone(), msgs.clone());
        let (tools, staging) = (dirs.data.join("bin"), dirs.cache.join("downloads"));
        let thread = spawn("musiq-downloads", move || {
            crate::download::run(inbox, own, msgs, tools, staging);
        });
        (tasks, thread)
    });

    let output_msgs = msgs.clone();
    let import_msgs = msgs.clone();
    let controller = spawn("musiq-controller", move || {
        // The `Stream` is created on this thread and never handed elsewhere.
        let output = CpalOutput::new(sinks, output_msgs);
        let mut controller = Controller::new(output, tasks, scans, events, notify);
        controller.set_loudness(loudness);
        controller.set_details(details);
        controller.set_tags(tags);
        controller.set_trash(trash);
        controller.set_inbox(import_msgs);
        controller.set_watcher(watches);
        if let Some(covers) = covers {
            controller.set_covers(covers);
        }
        if let Some((tasks, _)) = &downloads {
            controller.set_downloads(tasks.clone());
        }
        if let Some(dirs) = dirs {
            controller.restore(dirs);
        }
        controller.announce();
        loop {
            // Nothing to wait for: sleep until a message arrives.
            let tick = controller.is_playing().then_some(TICK);
            let msg = match tick.into_iter().chain(controller.due_in()).min() {
                Some(wait) => match inbox.recv_timeout(wait) {
                    Ok(msg) => Some(msg),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                None => match inbox.recv() {
                    Ok(msg) => Some(msg),
                    Err(_) => break,
                },
            };
            match msg {
                Some(Msg::Shutdown) => break,
                Some(msg) => controller.handle(msg),
                None => {}
            }
            // The end of the track is checked even when messages arrive in quick succession.
            controller.tick();
            controller.save_if_due();
        }
        controller.flush();
        // No download process may outlive the app.
        if let Some((tasks, thread)) = downloads {
            let _ = tasks.send(crate::download::Task::Shutdown);
            let _ = thread.join();
        }
    });

    let core = Core {
        msgs,
        controller: Some(controller),
    };
    (core, outbox)
}

fn spawn(name: &str, body: impl FnOnce() + Send + 'static) -> JoinHandle<()> {
    thread::Builder::new()
        .name(name.into())
        .spawn(body)
        .expect("failed to spawn thread")
}

#[cfg(test)]
mod tests;
