//! The window's own title bar (§1). The OS frame is disabled
//! (`main.rs`): dragging, double-click maximize and window buttons live here.

use crate::i18n::t;
use cpui::{Color, IconName, Rect, Response, Ui, Widget, accesskit::Role};

pub const HEIGHT: f32 = 40.0;
const BUTTON: f32 = 46.0;
const ICON: f32 = 14.0;

pub fn draw(ui: &mut Ui<'_>, mini: bool) {
    let theme = ui.theme();
    let bar = ui.row().w_fill().h(HEIGHT).pl(16).items_center();
    bar.drag_window().children(|ui| {
        ui.row().gap(8).items_center().children(|ui| {
            ui.icon(IconName::Music).size(16).text_color(theme.accent);
            ui.text("MusiQ").text_sm().font_semibold();
        });
        ui.spacer();
        buttons(ui, mini);
    });
}

/// Order: minimize, maximize/restore, close. Tab does not stop on them:
/// with the keyboard, Alt+F4 and OS shortcuts work.
fn buttons(ui: &mut Ui<'_>, mini: bool) {
    let theme = ui.theme();
    let button = |label, icon| WindowButton {
        label,
        icon,
        hover: (theme.muted, theme.foreground),
    };
    let minimize = ui.add(button(t("minimize"), IconName::Minus));
    if minimize.tab_stop(false).clicked() {
        ui.clear_focus();
        ui.minimize_window();
    }
    // The mini window cannot be enlarged.
    if !mini {
        let maximized = ui.window_maximized();
        let (label, icon) = if maximized {
            (t("restore"), IconName::WindowRestore)
        } else {
            (t("maximize"), IconName::WindowMaximize)
        };
        // On Windows 11, hovering it opens Snap Layouts.
        let maximize = ui.add(button(label, icon)).maximize_button();
        if maximize.tab_stop(false).clicked() {
            ui.clear_focus();
            ui.set_window_maximized(!maximized);
        }
    }
    let close = WindowButton {
        hover: (theme.danger, theme.danger_foreground),
        ..button(t("close"), IconName::Close)
    };
    if ui.add(close).tab_stop(false).clicked() {
        ui.request_close();
    }
}

/// A button filling the whole height of the bar (cpui's `button` is shorter).
struct WindowButton {
    label: &'static str,
    icon: IconName,
    /// Background and icon color on hover.
    hover: (Color, Color),
}

impl Widget for WindowButton {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.canvas(BUTTON, HEIGHT)
            .aria_role(Role::Button)
            .aria_label(self.label)
            .paint(|p| {
                let mut color = p.theme().foreground;
                if p.response().hovered() {
                    let (w, h) = p.size();
                    p.rounded(Rect::new(0.0, 0.0, w, h), 0.0, self.hover.0);
                    color = self.hover.1;
                }
                let place = Rect::new((BUTTON - ICON) / 2.0, (HEIGHT - ICON) / 2.0, ICON, ICON);
                p.icon(self.icon, place, color);
            })
    }
}
