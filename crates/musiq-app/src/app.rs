//! `cpui::App`: starts the core, applies its events to `State` and sends the
//! commands produced by drawing.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use cpui::{AppControl, Ui, Window};
use cpui_desktop::SingleInstance;
use musiq_core::api::{Command, Event, Update, UpdateError};
use musiq_core::{Core, Dirs};

use crate::prefs::Prefs;
use crate::state::State;
use crate::view;
use crate::{media, resolve};

/// Size of the regular window.
pub const FULL_SIZE: (f32, f32) = (1280.0, 800.0);
/// Size of the window that only holds the PlayerBar.
pub const MINI_SIZE: (f32, f32) = (800.0, view::MINI_HEIGHT);
/// A file arriving sooner than this belongs to the same selection (same as in core).
const SAME_SELECTION: Duration = Duration::from_secs(1);

pub struct App {
    /// Started on the first `ui` call: the `Waker` only exists there.
    core: Option<(Core, Receiver<Event>)>,
    state: State,
    /// Settings on disk; rewritten when they change.
    saved: Prefs,
    /// `saved` has not been written to the file yet.
    unsaved: bool,
    prefs_file: Option<PathBuf>,
    /// Files to open: they wait here until `core` has started.
    opening: Vec<PathBuf>,
    /// The previous frame was the mini window.
    was_mini: bool,
    /// Switched to the full window, size not applied yet.
    grow: bool,
    /// Last file open: Explorer starts a separate process for each selected file.
    opened: Instant,
    /// An installer is waiting for this process to end.
    quitting: bool,
    /// Must stay the last field: the name is released after `core` has finished
    /// writing its files.
    instance: Option<SingleInstance>,
}

impl App {
    pub fn new(
        prefs: Prefs,
        prefs_file: Option<PathBuf>,
        instance: Option<SingleInstance>,
        opening: Vec<PathBuf>,
        mini: bool,
    ) -> Self {
        Self {
            core: None,
            state: State {
                prefs: prefs.clone(),
                mini,
                ..State::default()
            },
            saved: prefs,
            unsaved: false,
            prefs_file,
            opening,
            was_mini: mini,
            grow: false,
            opened: Instant::now(),
            quitting: false,
            instance,
        }
    }
}

impl cpui::App for App {
    /// Unlike `ui`, this also runs while minimized.
    fn update(&mut self, app: &mut AppControl<'_>) {
        if let Some(instance) = &self.instance {
            instance.wake_with(app.waker());
            for activation in instance.activations() {
                let cwd = activation.cwd();
                let files = activation.args().iter().map(|arg| resolve(cwd, arg));
                let before = self.opening.len();
                self.opening.extend(files);
                if self.opening.len() == before {
                    // Launched without files: the user wants the app itself.
                    self.state.mini = false;
                } else {
                    // Several files selected: full window.
                    let many = self.opening.len() - before > 1;
                    if many || self.opened.elapsed() < SAME_SELECTION {
                        self.state.mini = false;
                    }
                    self.opened = Instant::now();
                }
                app.focus_window_with_token(Window::MAIN, activation.activation_token());
            }
        }
        // `ui` does not run while minimized, so they are sent from here.
        if let Some((core, _)) = &self.core {
            open(core, &mut self.opening);
        }
        // Same as the default `update`: otherwise a windowless process would keep the name.
        // An update quits the same way, so core and the settings are written first.
        if self.quitting || app.windows().is_empty() {
            app.quit();
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let state = &mut self.state;
        let (core, events) = self.core.get_or_insert_with(|| {
            state.reduced_motion = reduced_motion();
            fit_to_screen(ui);
            let waker = ui.waker();
            state.thumbs.set_notify(Arc::new(move || waker.wake()));
            let waker = ui.waker();
            state.arts.set_notify(Arc::new(move || waker.wake()));
            let dirs = Dirs::system();
            let placeholder = dirs.as_ref().and_then(|dirs| placeholder(&dirs.cache));
            // The wake-up is done by the forwarding thread (media.rs).
            let (core, events) = musiq_core::start(dirs, Arc::new(|| {}));
            core.send(crossfade(&state.prefs));
            core.send(device(&state.prefs));
            core.send(equalizer(&state.prefs));
            core.send(Command::SetGapless(state.prefs.gapless));
            core.send(Command::SetReplayGain(state.prefs.replay_gain));
            // A newer version is offered in a dialog; offline, nothing is shown.
            core.send(Command::CheckUpdate);
            let waker = ui.waker();
            let events = media::start(&core, events, window_handle(ui), placeholder, move || {
                waker.wake();
            });
            (core, events)
        });
        open(core, &mut self.opening);
        let now = Instant::now();
        for event in events.try_iter() {
            // Started here, not in core: events are not read while minimized, and an
            // installer must not wait for an app that does not know it has to quit.
            let restart = match &event {
                Event::Update(Update::Ready(release, restart)) => {
                    Some((release.clone(), restart.clone()))
                }
                _ => None,
            };
            if let Some(command) = self.state.apply(event, now) {
                core.send(command);
            }
            if let Some((release, restart)) = restart {
                match restart.launch() {
                    Ok(()) => {
                        self.quitting = true;
                        ui.waker().wake();
                    }
                    Err(error) => {
                        eprintln!("the update did not start: {error}");
                        self.state.update = Some(Update::Failed {
                            release: Some(release),
                            error: UpdateError::Other,
                        });
                    }
                }
            }
        }
        let mut commands = Vec::new();
        view::draw(ui, &mut self.state, &mut commands);
        if std::mem::replace(&mut self.was_mini, self.state.mini) && !self.state.mini {
            self.grow = true;
            ui.request_repaint();
        }
        if self.state.mini {
            hold_mini(ui);
        }
        if std::mem::take(&mut self.grow) {
            #[cfg(windows)]
            set_sizing_frame(ui, true);
            grow(ui);
        }
        for command in commands {
            core.send(command);
        }
        if self.state.prefs != self.saved {
            if self.state.prefs.gapless != self.saved.gapless {
                core.send(Command::SetGapless(self.state.prefs.gapless));
            }
            if self.state.prefs.replay_gain != self.saved.replay_gain {
                core.send(Command::SetReplayGain(self.state.prefs.replay_gain));
            }
            if self.state.prefs.crossfade != self.saved.crossfade {
                core.send(crossfade(&self.state.prefs));
            }
            let prefs = &self.state.prefs;
            if (prefs.equalizer, prefs.bands) != (self.saved.equalizer, self.saved.bands) {
                core.send(equalizer(prefs));
            }
            if self.state.prefs.device != self.saved.device {
                core.send(device(&self.state.prefs));
            }
            self.saved = self.state.prefs.clone();
            self.unsaved = true;
        }
        // Not written on every frame while a slider is being dragged.
        if self.unsaved && !ui.input().down {
            self.unsaved = false;
            if let Some(file) = &self.prefs_file
                && let Err(error) = self.saved.save(file)
            {
                eprintln!("{}: write failed: {error}", file.display());
            }
        }
    }
}

fn open(core: &Core, files: &mut Vec<PathBuf>) {
    if !files.is_empty() {
        core.send(Command::OpenFiles(std::mem::take(files)));
    }
}

fn equalizer(prefs: &Prefs) -> Command {
    Command::SetEqualizer(prefs.equalizer.then_some(prefs.bands))
}

fn device(prefs: &Prefs) -> Command {
    Command::SetOutputDevice(prefs.device.as_ref().map(|d| d.id.clone()))
}

fn crossfade(prefs: &Prefs) -> Command {
    Command::SetCrossfade(Duration::from_secs(prefs.crossfade.into()))
}

/// The mini window cannot be enlarged. cpui cannot lock this while handling a
/// resize (`Options::resizable` is chosen at startup only and cannot be restored).
fn hold_mini(ui: &mut Ui<'_>) {
    // winit rewrites the style on minimize: checked on every frame.
    #[cfg(windows)]
    set_sizing_frame(ui, false);
    // Restore it if it was maximized by double click or an OS shortcut.
    if ui.window_maximized() {
        ui.set_window_maximized(false);
        return;
    }
    let (width, height) = ui.window_size();
    if (width - MINI_SIZE.0).abs() > 1.0 || (height - MINI_SIZE.1).abs() > 1.0 {
        ui.set_window_size(MINI_SIZE.0, MINI_SIZE.1);
    }
}

/// Frame style needed for edge resizing, Snap and maximizing.
#[cfg(windows)]
fn set_sizing_frame(ui: &Ui<'_>, on: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WS_MAXIMIZEBOX, WS_THICKFRAME,
    };
    let Some(handle) = window_handle(ui) else {
        return;
    };
    let window = handle as windows_sys::Win32::Foundation::HWND;
    let frame = (WS_THICKFRAME | WS_MAXIMIZEBOX) as isize;
    // SAFETY: `window` is this frame's own window and the call is made on its thread.
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_STYLE);
        let new = if on { style | frame } else { style & !frame };
        if new != style {
            SetWindowLongPtrW(window, GWL_STYLE, new);
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
            SetWindowPos(window, std::ptr::null_mut(), 0, 0, 0, 0, flags);
        }
    }
}

/// From the bar to the full window: sized to fit the screen, centred in the work area.
fn grow(ui: &mut Ui<'_>) {
    let (mut width, mut height) = FULL_SIZE;
    if let Some(monitor) = ui.window_monitor() {
        let area = monitor.work_area;
        width = width.min(area.w - FRAME);
        height = height.min(area.h - FRAME);
        ui.set_window_position(
            area.x + (area.w - width) / 2.0,
            area.y + (area.h - FRAME - height) / 2.0,
        );
    }
    ui.set_window_size(width, height);
}

/// Invisible side and bottom frame of the window (Windows).
const FRAME: f32 = 16.0;

/// On a small screen (e.g. 1080p at 150%) 1280×800 does not fit: the PlayerBar would be cut off.
fn fit_to_screen(ui: &mut Ui<'_>) {
    let Some(monitor) = ui.window_monitor() else {
        return;
    };
    let area = monitor.work_area;
    let (width, height) = ui.window_size();
    let fit = (width.min(area.w - FRAME), height.min(area.h - FRAME));
    if fit != (width, height) {
        ui.set_window_size(fit.0, fit.1);
        ui.set_window_position(area.x + (area.w - fit.0) / 2.0, area.y);
    }
}

/// Windows media keys are bound to a window.
#[cfg(windows)]
fn window_handle(ui: &Ui<'_>) -> Option<isize> {
    use cpui::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match ui.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(not(windows))]
fn window_handle(_: &Ui<'_>) -> Option<isize> {
    None
}

/// Artwork in the OS media panel for a track without a cover.
fn placeholder(cache: &Path) -> Option<PathBuf> {
    let path = cache.join("placeholder.jpg");
    if !path.exists() {
        std::fs::create_dir_all(cache).ok()?;
        image::RgbImage::from_pixel(96, 96, image::Rgb([72, 72, 72]))
            .save(&path)
            .ok()?;
    }
    Some(path)
}

/// cpui does not read this OS setting.
#[cfg(windows)]
fn reduced_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut animations: i32 = 1;
    // SAFETY: for this parameter the OS writes to the given `BOOL`.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&raw mut animations).cast(),
            0,
        )
    };
    read != 0 && animations == 0
}

/// Not read yet on macOS and Linux.
#[cfg(not(windows))]
fn reduced_motion() -> bool {
    false
}
