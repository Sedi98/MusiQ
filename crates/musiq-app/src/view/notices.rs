//! File and folder notices (§8, §17) and the device error bar (§9).

use crate::i18n::{message, t, tr};
use cpui::{IconName, Style, Ui};
use musiq_core::api::Command;

use super::widgets::IconButton;
use super::{GAP, PLAYER_BAR, panel};
use crate::state::{State, Toast, count, counted, title};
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
            ui.text(t("audio-device-failed"))
                .font_semibold()
                .text_color(theme.danger);
            ui.text(t("audio-device-failed-description"))
                .text_sm()
                .truncate();
        });
        if ui.button(t("try-again")).clicked() {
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
                .unwrap_or_else(|| t("track-fallback").into());
            let text = match skipped {
                Some(true) => tr!("file-skipped", name = name.to_string()),
                _ => format!("“{name}”"),
            };
            (t("file-unreadable"), text)
        }
        Toast::Imported { found, total } => {
            let heading = if *found > 0 {
                t("playlist-imported")
            } else {
                t("playlist-not-imported")
            };
            let text = message("found-tracks")
                .arg("count", *total)
                .arg("n", count(*total))
                .arg("found", count(*found))
                .to_string();
            (heading, text)
        }
        Toast::Exported(Some(tracks)) => {
            (t("playlist-exported"), counted("exported-tracks", *tracks))
        }
        Toast::Tags(text) => (t("tags-not-written"), text.clone()),
        Toast::Exported(None) => (
            t("playlist-not-exported"),
            t("playlist-not-exported-description").to_owned(),
        ),
        Toast::AllFailed => (t("file-unreadable"), t("all-failed").to_owned()),
        Toast::NotUpdated => (
            t("download-not-updated"),
            t("download-not-updated-description").to_owned(),
        ),
        Toast::NotDeleted { failed, total } => {
            let text = if *total == 1 {
                t("file-not-deleted-description").to_owned()
            } else {
                message("files-not-deleted")
                    .arg("count", *total)
                    .arg("n", count(*total))
                    .arg("failed", count(*failed))
                    .to_string()
            };
            (t("file-not-deleted"), text)
        }
        // The path is on its own line: a long path without spaces does not wrap, it is cut.
        Toast::Nested { .. } => (t("folder-not-added"), t("folder-nested").to_owned()),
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
        close = button.show(ui, IconName::Close, t("close"));
    });
    if close {
        state.toast = None;
    }
}
