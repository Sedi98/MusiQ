//! Dialog of the tag editor (§27).

use crate::i18n::t;
use cpui::Ui;
use musiq_core::api::{Command, TagEdit};

use crate::state::State;
use crate::tag_form::{
    ALBUM, ALBUM_ARTIST, ARTIST, DISC, GENRE, LABELS, NUMBER, TITLE, TagForm, YEAR,
};
use crate::theme;

const DIALOG: &str = "tags";
const LABEL: f32 = 112.0;
const SHORT: f32 = 72.0;

pub fn dialog(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(form) = &mut state.editing else {
        return;
    };
    state.menu_open = true;
    if !std::mem::replace(&mut form.opened, true) {
        ui.open_dialog(DIALOG);
    }
    if form.done {
        ui.close_dialog(DIALOG);
        state.editing = None;
        return;
    }
    let title = match form.album {
        true => t("edit-album-tags").trim_end_matches('…'),
        false => t("edit-tags").trim_end_matches('…'),
    };
    let (mut save, mut cancel) = (false, false);
    ui.with_theme(theme::dialog(ui.theme()), |ui| {
        ui.dialog(DIALOG).title(title).children(|ui| {
            ui.text(&form.subtitle).text_sm().muted().truncate();
            ui.column().w_fill().gap(8).children(|ui| {
                let text: &[usize] = match form.album {
                    true => &[ARTIST, ALBUM, ALBUM_ARTIST, GENRE],
                    false => &[TITLE, ARTIST, ALBUM, ALBUM_ARTIST, GENRE],
                };
                for &at in text {
                    save |= row(ui, form, &[at]);
                }
                let numbers: &[usize] = match form.album {
                    true => &[YEAR],
                    false => &[YEAR, NUMBER, DISC],
                };
                save |= row(ui, form, numbers);
            });
            if form.album {
                ui.text(t("tags-only-changed")).text_sm().muted();
            }
            if let Some(error) = &form.error {
                let danger = ui.theme().danger;
                ui.text(error).text_sm().text_color(danger);
            }
            ui.row().w_fill().gap(8).children(|ui| {
                ui.spacer();
                cancel = ui.button(t("cancel")).outline().response().clicked();
                let label = match form.saving {
                    true => t("saving"),
                    false => t("save"),
                };
                save |= ui.button(label).primary().response().clicked();
            });
        });
    });

    if cancel || ui.dialog_dismissed(DIALOG) {
        ui.close_dialog(DIALOG);
        state.editing = None;
    } else if save && !form.saving {
        match form.edit() {
            Ok(edit) if edit == TagEdit::default() => {
                ui.close_dialog(DIALOG);
                state.editing = None;
            }
            Ok(edit) => {
                form.saving = true;
                form.error = None;
                out.push(Command::EditTags {
                    tracks: form.tracks(),
                    edit,
                });
            }
            Err(error) => form.error = Some(error.to_owned()),
        }
        ui.request_repaint();
    }
}

/// One row: the first field's name on the left, the others beside it with their own.
/// Returns: Enter was pressed in a field.
fn row(ui: &mut Ui<'_>, form: &mut TagForm, fields: &[usize]) -> bool {
    let short = fields[0] == YEAR;
    let mut submitted = false;
    ui.key(fields[0], |ui| {
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            for (place, &at) in fields.iter().enumerate() {
                if place == 0 {
                    ui.text(t(LABELS[at])).w(LABEL).text_sm().muted();
                } else {
                    ui.text(t(LABELS[at])).text_sm().muted();
                }
                let field = &mut form.fields[at];
                let input = ui.text_input(&mut field.value);
                let input = match field.mixed {
                    true => input.placeholder(t("tags-mixed")),
                    false => input,
                };
                let input = if short {
                    input.w(SHORT)
                } else {
                    input.w_fill()
                };
                let input = match at == 0 || (form.album && at == ARTIST) {
                    true => input.autofocus(),
                    false => input,
                };
                submitted |= input.response().submitted();
            }
        });
    });
    submitted
}
