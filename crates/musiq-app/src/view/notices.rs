//! File and folder notices (§8, §17) and the device error bar (§9).

use cpui::{IconName, Style, Ui};
use musiq_core::api::Command;

use super::widgets::IconButton;
use super::{GAP, PLAYER_BAR, panel};
use crate::state::{State, Toast, count, plural, title};
use crate::theme::Glass;

pub const DEVICE_BAND: f32 = 56.0;

pub fn device(ui: &mut Ui<'_>, glass: &Glass, out: &mut Vec<Command>) {
    let theme = ui.theme();
    let style = Style::row()
        .w_fill()
        .h(DEVICE_BAND)
        .px(12)
        .gap(12)
        .items_center();
    let style = panel(ui, glass, style);
    ui.container(style).children(|ui| {
        ui.icon(IconName::Warning).size(20).text_color(theme.danger);
        ui.column().w_fill().children(|ui| {
            ui.text("Audio device is not working")
                .font_semibold()
                .text_color(theme.danger);
            ui.text("Playback stopped. Check the device and try again.")
                .text_sm()
                .truncate();
        });
        if ui.button("Try again").clicked() {
            out.push(Command::Toggle);
        }
    });
}

pub fn toast(ui: &mut Ui<'_>, state: &mut State) {
    let Some((toast, _)) = &state.toast else {
        return;
    };
    let (heading, text) = match toast {
        Toast::File { track, skipped } => {
            let name = state
                .library
                .as_ref()
                .and_then(|library| library.track(*track))
                .map(title)
                .unwrap_or_else(|| "Track".into());
            let text = match skipped {
                Some(true) => format!("“{name}”: skipped to the next track."),
                _ => format!("“{name}”"),
            };
            ("Could not read file", text)
        }
        Toast::Imported { found, total } => {
            let heading = if *found > 0 {
                "Playlist imported"
            } else {
                "Playlist not imported"
            };
            let found = count(*found);
            let total = plural(*total, "track");
            (heading, format!("Found {found} of {total}."))
        }
        Toast::Exported(Some(tracks)) => (
            "Playlist exported",
            format!("Exported {}.", plural(*tracks, "track")),
        ),
        Toast::Tags(text) => ("Tags not written", text.clone()),
        Toast::Exported(None) => (
            "Playlist not exported",
            "The file was not written. Choose another name or location.".to_owned(),
        ),
        Toast::AllFailed => (
            "Could not read file",
            "No track could be played. Check the files.".to_owned(),
        ),
        Toast::NotDeleted { failed, total } => {
            let text = if *total == 1 {
                "The file is still there. It cannot be deleted from a drive without a trash or while another program is using it."
                    .to_owned()
            } else {
                let (total, failed) = (count(*total), count(*failed));
                format!("{failed} of {total} files could not be deleted.")
            };
            ("File not deleted", text)
        }
        // The path is on its own line: a long path without spaces does not wrap, it is cut.
        Toast::Nested { .. } => (
            "Folder not added",
            "This folder is inside a folder you already added:".to_owned(),
        ),
    };

    let parent = match toast {
        Toast::Nested { parent } => Some(parent.display().to_string()),
        _ => None,
    };

    let success = matches!(
        toast,
        Toast::Imported { found: 1.., .. } | Toast::Exported(Some(_))
    );
    let theme = ui.theme();
    let (icon, color) = if success {
        (IconName::Heart, theme.accent)
    } else {
        (IconName::Error, theme.danger)
    };
    let mut bottom = GAP + PLAYER_BAR + GAP;
    if state.device_error {
        bottom += DEVICE_BAND + GAP;
    }
    let card = Style::row()
        .absolute()
        .right(GAP * 2.0)
        .bottom(bottom)
        .w(360)
        .p(12)
        .gap(12)
        .items_start()
        .rounded(theme.radius_lg)
        .bg(theme.surface)
        .border(1, theme.border_strong);
    let mut close = false;
    ui.container(card).shadow_md().children(|ui| {
        ui.icon(icon).size(20).text_color(color);
        // `min_w(0)`: a long path must not widen the column and push × off the card.
        ui.column().w_fill().min_w(0).gap(2).children(|ui| {
            ui.text(heading).font_semibold().text_color(color);
            ui.text(text).text_sm();
            if let Some(parent) = &parent {
                ui.text(parent).text_sm().muted().truncate();
            }
        });
        let button = IconButton {
            size: 24.0,
            icon_size: 14.0,
            ..IconButton::plain(theme.muted_foreground)
        };
        close = button.show(ui, IconName::Close, "Close");
    });
    if close {
        state.toast = None;
    }
}
