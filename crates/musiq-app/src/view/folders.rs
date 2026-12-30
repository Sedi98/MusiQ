//! Folders page (§17): the list, rescan, removal with confirmation.

use crate::i18n::{t, tr};
use cpui::{FileDialog, IconName, Response, Ui};
use musiq_core::api::{Command, Folder, FolderStatus};

use crate::state::{State, plural};
use crate::theme;

/// Key of the folder picker dialog; `view::draw` reads the reply.
pub const FOLDER_DIALOG: &str = "folder";
const REMOVE_DIALOG: &str = "remove-folder";

/// The "Add folder" button; the dialog opens in the OS Music folder.
pub fn add_button(ui: &mut Ui<'_>) {
    let response = ui
        .button(t("add-folder"))
        .icon(IconName::Plus)
        .primary()
        .response();
    if clicked(ui, &response) {
        let mut dialog = FileDialog::open_folder().title(t("add-folder"));
        if let Some(music) = dirs::audio_dir() {
            dialog = dialog.directory(music);
        }
        ui.show_file_dialog(FOLDER_DIALOG, dialog);
    }
}

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    // The empty state must not flash before the list arrives at startup.
    if state.library.is_none() && state.folders.is_empty() {
        return;
    }
    let folders = state.folders.clone();
    if folders.is_empty() {
        super::page::heading(ui, state.page.name());
        let empty = ui
            .empty(t("no-folders"))
            .icon(IconName::FolderPlus)
            .description(t("no-folders-description"));
        empty.children(add_button);
    } else {
        ui.row().w_fill().items_center().children(|ui| {
            super::page::heading(ui, state.page.name());
            add_button(ui);
        });
        ui.scroll().w_fill().h_fill().gap(4).children(|ui| {
            for folder in folders.iter() {
                ui.key(&folder.path, |ui| row(ui, state, folder, out));
            }
        });
    }
    confirm(ui, state, out);
}

fn row(ui: &mut Ui<'_>, state: &mut State, folder: &Folder, out: &mut Vec<Command>) {
    let theme = ui.theme();
    let line = ui
        .row()
        .w_fill()
        .px(12)
        .py(8)
        .gap(12)
        .items_center()
        .rounded(theme.radius_lg)
        .bg(theme.muted);
    line.children(|ui| {
        ui.icon(IconName::Folder)
            .size(20)
            .text_color(theme.muted_foreground);
        // `min_w(0)`: a long path must not push the buttons off the row.
        ui.column().w_fill().min_w(0).gap(2).children(|ui| {
            ui.text(folder.path.display()).truncate();
            status(ui, folder);
        });
        // Core already ignores a rescan while scanning or queued.
        let idle = matches!(folder.status, FolderStatus::Idle | FolderStatus::Unreadable);
        let rescan = ui
            .button(t("rescan"))
            .icon(IconName::Refresh)
            .outline()
            .disabled(!idle)
            .response();
        if clicked(ui, &rescan) {
            out.push(Command::ScanFolder(folder.path.clone()));
        }
        let remove = ui
            .button(t("remove"))
            .icon(IconName::Trash)
            .outline()
            .response();
        if clicked(ui, &remove) {
            state.removing = Some(folder.path.clone());
            ui.open_dialog(REMOVE_DIALOG);
        }
    });
}

fn status(ui: &mut Ui<'_>, folder: &Folder) {
    let text = match folder.status {
        FolderStatus::Idle => plural(folder.tracks, "track"),
        FolderStatus::Queued => t("queued").to_owned(),
        FolderStatus::Scanning { found } => tr!("scanning-count", tracks = plural(found, "track")),
        FolderStatus::Unreadable => {
            let danger = ui.theme().danger;
            ui.row().gap(4).items_center().children(|ui| {
                ui.icon(IconName::Warning).size(14).text_color(danger);
                ui.text(t("folder-unreadable")).text_sm().text_color(danger);
            });
            return;
        }
    };
    ui.text(text).text_sm().muted().tabular_nums(true);
}

fn confirm(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let confirmed = ui.with_theme(theme::dialog(ui.theme()), |ui| {
        ui.alert_dialog(REMOVE_DIALOG, t("remove-folder-title"))
            .description(t("remove-folder-description"))
            .cancel(t("cancel"))
            .confirm(t("remove"))
            .danger()
            .confirmed()
    });
    if confirmed && let Some(path) = state.removing.take() {
        out.push(Command::RemoveFolder(path));
    }
}

/// `true` if pressed; focus does not stay, or the next Space would press the
/// button instead of play/pause.
fn clicked(ui: &mut Ui<'_>, response: &Response) -> bool {
    if response.clicked() {
        ui.clear_focus();
    }
    response.clicked()
}
