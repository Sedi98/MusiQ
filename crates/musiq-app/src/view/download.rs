//! The Download page (§28): a link, its preview, and what has been downloaded.

use std::path::{Path, PathBuf};

use cpui::{FileDialog, FontWeight, IconName, Ui};
use musiq_core::api::{
    Command, Download, DownloadError, DownloadState, Downloader, Track, TrackId,
};

use super::page::heading;
use super::tracks::cover;
use crate::i18n::{message, t, tr};
use crate::link::Found;
use crate::state::{self, State};

/// Key of the folder picker dialog; `view::draw` reads the reply.
pub const DIALOG: &str = "download-folder";
/// Side of the preview cover.
const COVER: f32 = 180.0;
/// In a short window the form must fit under the link.
const SMALL_COVER: f32 = 130.0;
const THUMB: f32 = 32.0;
/// Label column of the form.
const LABEL: f32 = 70.0;
/// A narrower page puts the recent downloads below the preview.
const TWO_COLUMNS: f32 = 860.0;
const ASIDE: f32 = 300.0;
/// Tracks shown under "Recent downloads".
const RECENT: usize = 8;

/// Where downloads are saved: chosen on the page, else `MusiQ` in the Music folder.
pub fn folder(state: &State) -> Option<PathBuf> {
    state.prefs.download_dir.clone().or_else(|| {
        let music = dirs::audio_dir().or_else(|| Some(dirs::home_dir()?.join("Music")))?;
        Some(music.join("MusiQ"))
    })
}

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    heading(ui, state.page.name());
    match state.link.tool {
        // Nothing is shown before the core has answered.
        None => return,
        Some(Downloader::Ready) => {}
        Some(tool) => {
            ui.key("setup", |ui| setup(ui, tool, out));
            return;
        }
    }
    ui.key("link", |ui| field(ui, state, out));
    let wide = ui.available_width() >= TWO_COLUMNS;
    let top = if short(ui) { 8.0 } else { 12.0 };
    let scroll = ui.scroll().w_fill().h_fill().pt(top).gap(16);
    // The scrollbar must not cover the recent list.
    scroll.pr(12).children(|ui| {
        if wide {
            ui.row().w_fill().gap(24).items_start().children(|ui| {
                ui.column().w_fill().min_w(0).gap(12).children(|ui| {
                    found(ui, state, out);
                });
                ui.column().w(ASIDE).gap(8).children(|ui| {
                    recent(ui, state, out);
                });
            });
        } else {
            ui.column().w_fill().gap(12).children(|ui| {
                found(ui, state, out);
            });
            ui.column().w_fill().gap(8).children(|ui| {
                recent(ui, state, out);
            });
        }
    });
}

/// A window near the minimum height.
fn short(ui: &Ui<'_>) -> bool {
    ui.window_size().1 < 640.0
}

/// The program is missing, being installed, or could not be installed.
fn setup(ui: &mut Ui<'_>, tool: Downloader, out: &mut Vec<Command>) {
    if tool == Downloader::Installing {
        ui.empty(t("download-installing"))
            .icon(IconName::Download)
            .description(t("download-tool-description"));
        return;
    }
    let (title, text) = match tool {
        Downloader::Failed(error) => (t("download-install-failed"), reason(error)),
        _ => (t("download-tool-missing"), t("download-tool-description")),
    };
    let empty = ui.empty(title).icon(IconName::Download).description(text);
    empty.children(|ui| {
        let response = ui
            .button(t("download-install"))
            .icon(IconName::Download)
            .primary()
            .response();
        if response.clicked() {
            ui.clear_focus();
            out.push(Command::InstallDownloader);
        }
    });
}

fn field(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let theme = ui.theme();
    // The icon and placeholder say enough when height is scarce.
    if !short(ui) {
        ui.text(t("download-link"))
            .font_weight(FontWeight::SEMIBOLD);
    }
    ui.row().w_fill().gap(8).items_center().children(|ui| {
        let field = ui
            .row()
            .w_fill()
            .h(48)
            .pl(16)
            .pr(8)
            .gap(12)
            .items_center()
            .rounded(24.0)
            .bg(theme.surface)
            .border(1, theme.border_strong)
            .focus_within(|s| s.ring(2, theme.accent));
        let mut submitted = false;
        field.children(|ui| {
            ui.icon(IconName::Link).size(20).text_color(theme.accent);
            let input = ui
                .text_input(&mut state.link.url)
                .placeholder("https://…")
                .w_fill()
                .unframed()
                .response();
            submitted = input.submitted();
            let paste = ui
                .button(t("download-paste"))
                .icon(IconName::Clipboard)
                .outline()
                .response();
            if paste.clicked() {
                ui.clear_focus();
                if let Some(text) = ui.clipboard_text() {
                    state.link.url = text.trim().to_owned();
                    out.extend(state.link.look_up());
                }
            }
        });
        let find = ui.button(t("download-find")).primary().large().response();
        if find.clicked() {
            ui.clear_focus();
            submitted = true;
        }
        if submitted {
            out.extend(state.link.look_up());
        }
    });
    out.extend(state.link.changed());
}

fn found(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    match &mut state.link.found {
        Found::Nothing => {
            ui.text(t("download-hint")).text_sm().muted();
        }
        Found::Looking => {
            ui.text(t("download-looking")).muted();
        }
        Found::Failed(error) => {
            let error = *error;
            failure(ui, error);
            ui.row().gap(8).children(|ui| {
                let retry = ui.button(t("try-again")).outline().response();
                if retry.clicked() {
                    ui.clear_focus();
                    out.extend(state.link.look_up());
                }
                // Sites change often; an old program stops working.
                if matches!(error, DownloadError::Other | DownloadError::Unavailable) {
                    // A running program cannot be replaced.
                    let busy = state
                        .link
                        .downloads
                        .iter()
                        .any(|d| matches!(d.state, DownloadState::Running(_)));
                    let update = ui
                        .button(t("download-update"))
                        .outline()
                        .disabled(busy)
                        .response();
                    if update.clicked() {
                        ui.clear_focus();
                        out.push(Command::InstallDownloader);
                    }
                }
            });
        }
        Found::Ready(_) => ui.key("preview", |ui| preview(ui, state, out)),
    }
}

fn preview(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let target = folder(state);
    let mut start = false;
    let mut cancel = false;
    let Found::Ready(form) = &mut state.link.found else {
        return;
    };
    let theme = ui.theme();
    let (side, gap) = if short(ui) {
        (SMALL_COVER, 4.0)
    } else {
        (COVER, 10.0)
    };
    ui.row().w_fill().gap(20).items_start().children(|ui| {
        ui.column().w(side).gap(8).items_center().children(|ui| {
            match &form.cover {
                Some(bitmap) => {
                    ui.image(bitmap).size(side, side);
                }
                None => {
                    ui.column()
                        .w(side)
                        .h(side)
                        .items_center()
                        .justify_center()
                        .rounded(theme.radius_lg)
                        .bg(theme.muted)
                        .children(|ui| {
                            ui.icon(IconName::Music)
                                .size(48)
                                .text_color(theme.muted_foreground);
                        });
                }
            }
            let preview = &form.preview;
            let mut facts = vec![preview.site.clone()];
            if let Some(duration) = preview.duration {
                let seconds = duration.as_secs();
                facts.push(format!("{}:{:02}", seconds / 60, seconds % 60));
            }
            if let Some(size) = preview.size {
                facts.push(format!("{:.1} MB", size as f64 / 1_000_000.0));
            }
            facts.retain(|fact| !fact.is_empty());
            ui.text(facts.join(" · "))
                .text_sm()
                .muted()
                .tabular_nums(true);
        });
        ui.column().w_fill().min_w(0).gap(gap).children(|ui| {
            // Left out where height is scarce.
            if !short(ui) {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Check).size(16).text_color(theme.accent);
                    ui.row().w_fill().min_w(0).children(|ui| {
                        ui.text(t("download-found")).text_sm().muted();
                    });
                });
            }
            for (index, (label, value)) in [
                (t("tag-title"), &mut form.title),
                (t("tag-artist"), &mut form.artist),
                (t("tag-album"), &mut form.album),
            ]
            .into_iter()
            .enumerate()
            {
                ui.key(index, |ui| {
                    ui.row().w_fill().gap(12).items_center().children(|ui| {
                        ui.row().w(LABEL).children(|ui| {
                            ui.text(label).text_sm().muted();
                        });
                        ui.text_input(value).aria_label(label).w_fill();
                    });
                });
            }
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.row().w(LABEL).children(|ui| {
                    ui.text(t("download-folder")).text_sm().muted();
                });
                ui.row()
                    .w_fill()
                    .min_w(0)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        ui.icon(IconName::Folder)
                            .size(16)
                            .text_color(theme.muted_foreground);
                        if let Some(target) = &target {
                            ui.text(target.display()).text_sm().truncate();
                        }
                    });
                let change = ui.button(t("download-change")).outline().response();
                if change.clicked() {
                    ui.clear_focus();
                    let mut dialog = FileDialog::open_folder().title(t("download-folder"));
                    if let Some(music) = dirs::audio_dir() {
                        dialog = dialog.directory(music);
                    }
                    ui.show_file_dialog(DIALOG, dialog);
                }
            });
            ui.row().gap(8).pt(4).children(|ui| {
                let download = ui
                    .button(t("page-download"))
                    .icon(IconName::Download)
                    .primary()
                    .disabled(target.is_none() || form.title.trim().is_empty())
                    .response();
                if download.clicked() {
                    ui.clear_focus();
                    start = true;
                }
                let back = ui.button(t("cancel")).outline().response();
                if back.clicked() {
                    ui.clear_focus();
                    cancel = true;
                }
            });
        });
    });
    if start && let Some(target) = target {
        out.extend(state.link.start(target));
    } else if cancel {
        state.link.clear();
    }
}

fn failure(ui: &mut Ui<'_>, error: DownloadError) {
    let danger = ui.theme().danger;
    ui.row().w_fill().gap(8).items_center().children(|ui| {
        ui.icon(IconName::Warning).size(16).text_color(danger);
        ui.row().w_fill().min_w(0).children(|ui| {
            ui.text(reason(error)).text_color(danger);
        });
    });
}

fn reason(error: DownloadError) -> &'static str {
    t(match error {
        DownloadError::Unsupported => "download-error-unsupported",
        DownloadError::NoAudio => "download-error-no-audio",
        DownloadError::Playlist => "download-error-playlist",
        DownloadError::Live => "download-error-live",
        DownloadError::Unavailable => "download-error-unavailable",
        DownloadError::Network => "download-error-network",
        DownloadError::Tool => "download-error-tool",
        DownloadError::Disk => "download-error-disk",
        DownloadError::Other => "download-error-other",
    })
}

/// Running downloads first, then the newest tracks of the download folder.
fn recent(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let downloads = state.link.downloads.clone();
    let library = state.library.clone();
    let tracks = match (&library, folder(state)) {
        (Some(library), Some(folder)) => newest(library.tracks(), &folder),
        _ => Vec::new(),
    };
    if downloads.is_empty() && tracks.is_empty() {
        return;
    }
    ui.text(t("download-recent"))
        .text_size(16)
        .font_weight(FontWeight::BOLD);
    for download in downloads.iter() {
        ui.key(("download", download.id), |ui| active(ui, download, out));
        ui.separator();
    }
    for track in tracks {
        ui.key(("track", track.id), |ui| done(ui, state, track, out));
    }
}

/// Newest first.
pub fn newest<'a>(tracks: &'a [Track], folder: &Path) -> Vec<&'a Track> {
    let mut found: Vec<_> = tracks
        .iter()
        .filter(|track| track.path.starts_with(folder))
        .collect();
    found.sort_unstable_by_key(|track| std::cmp::Reverse((track.added, track.id)));
    found.truncate(RECENT);
    found
}

fn active(ui: &mut Ui<'_>, download: &Download, out: &mut Vec<Command>) {
    let request = &download.request;
    let mut cancel = false;
    ui.column().w_fill().gap(6).py(4).children(|ui| {
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            ui.row().w_fill().min_w(0).children(|ui| {
                ui.text(&request.title)
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate();
            });
            let close = ui
                .button(t("cancel"))
                .icon(IconName::Close)
                .icon_only()
                .ghost()
                .tooltip(tr!("download-cancel", name = request.title.as_str()))
                .response();
            if close.clicked() {
                ui.clear_focus();
                cancel = true;
            }
        });
        match download.state {
            DownloadState::Queued => {
                ui.text(t("queued")).text_sm().muted();
            }
            DownloadState::Running(percent) => {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.row().w_fill().children(|ui| {
                        ui.progress(f64::from(percent) / 100.0);
                    });
                    ui.text(format!("{percent}%"))
                        .text_sm()
                        .muted()
                        .tabular_nums(true);
                });
            }
            DownloadState::Failed(error) => {
                failure(ui, error);
                ui.row().children(|ui| {
                    let retry = ui.button(t("try-again")).outline().response();
                    if retry.clicked() {
                        ui.clear_focus();
                        out.push(Command::Download(request.clone()));
                        cancel = true;
                    }
                });
            }
        }
    });
    if cancel {
        out.push(Command::CancelDownload(download.id));
    }
}

fn done(ui: &mut Ui<'_>, state: &mut State, track: &Track, out: &mut Vec<Command>) {
    let title = state::title(track);
    let row = ui.row().w_fill().h(48).gap(10).items_center();
    row.children(|ui| {
        cover(ui, state.thumbs.get(track.id, out).as_ref(), THUMB);
        ui.column().w_fill().min_w(0).gap(2).children(|ui| {
            ui.text(&*title)
                .font_weight(FontWeight::SEMIBOLD)
                .truncate();
            ui.text(state::artist(track)).text_sm().muted().truncate();
        });
        let play = ui
            .button(t("play"))
            .icon(IconName::Play)
            .icon_only()
            .ghost()
            .tooltip(message("play-track").arg("title", &*title).to_string())
            .response();
        if play.clicked() {
            ui.clear_focus();
            let tracks: [TrackId; 1] = [track.id];
            out.push(Command::PlayFrom {
                tracks: tracks.into(),
                index: 0,
            });
        }
    });
}
