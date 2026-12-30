//! The section rail (§2) and the scan line (§7).

use crate::i18n::t;
use cpui::{Color, Font, FontWeight, IconName, Rect, Style, Ui, accesskit::Role};

use super::widgets::pressable;
use super::{GAP, PLAYER_BAR, SIDEBAR, notices::DEVICE_BAND, panel, titlebar};
use crate::state::{Page, ScanLine, State, count};
use crate::theme::Glass;

/// Item width and maximum / minimum height.
const WIDTH: f32 = 68.0;
const ITEM: f32 = 56.0;
const ITEM_MIN: f32 = 30.0;
/// A name does not fit a shorter item: icon only.
const LABELLED: f32 = 46.0;
const RADIUS: f32 = 16.0;
const ICON: f32 = 20.0;
const PAD: f32 = 8.0;
const SPACE: f32 = 4.0;
/// Room for the scan line.
const SCAN: f32 = 34.0;

pub fn draw(ui: &mut Ui<'_>, state: &mut State, glass: &Glass) {
    let line = state.scan_line();
    let height = item_height(ui, state.device_error, line.is_some());
    let style = panel(
        ui,
        glass,
        Style::column()
            .w(SIDEBAR)
            .h_fill()
            .p(PAD - 1.0)
            .gap(SPACE)
            .items_center(),
    );
    ui.container(style).children(|ui| {
        // No item is selected while search results are open.
        let current = state.search.is_empty().then_some(state.page);
        for (index, page) in Page::ALL.into_iter().enumerate() {
            let color = glass.nav[index];
            if item(ui, page, height, color, current == Some(page)) {
                state.open_section(page);
            }
        }
        ui.spacer();
        ui.key("scan", |ui| scan(ui, line));
        let color = ui.theme().accent;
        let settings = Page::Settings;
        ui.key("settings", |ui| {
            if item(ui, settings, height, color, current == Some(settings)) {
                state.open_section(settings);
            }
        });
    });
}

/// In a short window nine items are squeezed until they fit the panel.
fn item_height(ui: &Ui<'_>, device_error: bool, scanning: bool) -> f32 {
    let mut free = ui.window_size().1 - titlebar::HEIGHT - PLAYER_BAR - 2.0 * GAP;
    if device_error {
        free -= DEVICE_BAND + GAP;
    }
    let items = (Page::ALL.len() + 1) as f32;
    free -= 2.0 * PAD + (items + 1.0) * SPACE;
    if scanning {
        free -= SCAN;
    }
    (free / items).floor().clamp(ITEM_MIN, ITEM)
}

/// Short name below the item.
fn short(page: Page) -> &'static str {
    match page {
        Page::Songs => t("page-songs-short"),
        Page::Download => t("page-download-short"),
        _ => page.name(),
    }
}

fn item(ui: &mut Ui<'_>, page: Page, height: f32, color: Color, selected: bool) -> bool {
    let name = page.name();
    pressable(ui, WIDTH, height, Role::Link, name, true, |p, hovered| {
        let theme = *p.theme();
        let (w, h) = p.size();
        let area = Rect::new(0.0, 0.0, w, h);
        let radius = RADIUS.min(h / 2.0);
        if selected {
            p.rounded(area, radius, theme.foreground.alpha(0.08));
        } else if hovered {
            p.rounded(area, radius, theme.muted);
        }
        let rest = theme.muted_foreground;
        let color = if selected { color } else { rest };
        let labelled = h >= LABELLED;
        // Icon and name are centred together.
        let content = if labelled { ICON + 4.0 + 13.0 } else { ICON };
        let top = ((h - content) / 2.0).floor();
        let place = Rect::new((w - ICON) / 2.0, top, ICON, ICON);
        match page {
            Page::Home => p.icon(IconName::Home, place, color),
            Page::Songs => p.icon(IconName::Music, place, color),
            Page::Artists => p.icon(IconName::User, place, color),
            Page::Genres => p.icon(IconName::Tag, place, color),
            Page::Folders => p.icon(IconName::Folder, place, color),
            Page::Playlists => p.icon(IconName::Heart, place, color),
            Page::Download => p.icon(IconName::Download, place, color),
            Page::Queue => p.icon(IconName::List, place, color),
            Page::Settings => p.icon(IconName::Gear, place, color),
            // `IconName` has no disc.
            Page::Albums => {
                let center = (place.x + ICON / 2.0, place.y + ICON / 2.0);
                p.circle(center, 8.0, 1.6, color);
                p.circle(center, 2.0, 1.6, color);
            }
        }
        if !labelled {
            return;
        }
        let mut font = Font::ui(11.0);
        let mut text = rest;
        if selected {
            font = font.weight(FontWeight::BOLD);
            text = theme.foreground;
        }
        let label = short(page);
        // A long translation is drawn smaller so it stays inside the item.
        let wide = p.measure(font, label);
        if wide > w - 4.0 {
            font.size = (font.size * (w - 4.0) / wide).floor().max(8.0);
        }
        let x = (w - p.measure(font, label)) / 2.0;
        p.text(font, (x, top + ICON + 3.0), label, text);
    })
}

fn scan(ui: &mut Ui<'_>, line: Option<ScanLine>) {
    let Some(line) = line else { return };
    let theme = ui.theme();
    ui.column()
        .w(WIDTH)
        .h(SCAN)
        .items_center()
        .justify_center()
        .children(|ui| match line {
            ScanLine::Scanning(found) => {
                ui.text(t("scan")).text_size(11).muted();
                let found = match found {
                    0 => "…".to_owned(),
                    found => count(found),
                };
                ui.text(found).text_size(11).muted().tabular_nums(true);
            }
            ScanLine::Unreadable => {
                ui.icon(IconName::Warning).size(14).text_color(theme.danger);
                ui.text(t("scan-failed"))
                    .text_size(11)
                    .text_color(theme.danger);
            }
        });
}
