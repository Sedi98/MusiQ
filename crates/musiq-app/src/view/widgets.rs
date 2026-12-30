//! Buttons painted on a canvas: cpui's ready-made widgets give no separate icon
//! color, round background or `selected` row.

use crate::i18n::t;
use std::fmt::Display;
use std::hash::Hash;
use std::ops::RangeInclusive;

use cpui::{
    Color, CursorIcon, FillRule, Font, IconName, Key, Motion, Num, Painter, Path, Rect, Response,
    Sizing, StrokeStyle, Style, Theme, Ui, accesskit::Role,
};

/// A focusable canvas. `true` = pressed with the mouse or Enter/Space.
pub fn pressable(
    ui: &mut Ui<'_>,
    width: impl Into<Sizing>,
    height: f32,
    role: Role,
    label: &str,
    enabled: bool,
    paint: impl FnOnce(&mut Painter<'_>, bool),
) -> bool {
    pressable_response(ui, width, height, role, label, enabled, paint).0
}

/// `pressable`, together with the widget response for closing menus.
pub fn pressable_response(
    ui: &mut Ui<'_>,
    width: impl Into<Sizing>,
    height: f32,
    role: Role,
    label: &str,
    enabled: bool,
    paint: impl FnOnce(&mut Painter<'_>, bool),
) -> (bool, Response) {
    let radius = ui.theme().radius;
    let mut canvas = ui
        .canvas(width, height)
        .aria_role(role)
        .aria_label(label)
        .rounded(radius);
    if enabled {
        canvas = canvas.focusable().keys(&[Key::Enter, Key::Space]);
    }
    let response: Response = canvas.paint(|p| {
        let hovered = enabled && p.response().hovered();
        paint(p, hovered);
    });
    if !enabled {
        return (false, response);
    }
    if response.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    let keyed =
        ui.key_pressed_on(&response, Key::Enter) || ui.key_pressed_on(&response, Key::Space);
    if response.clicked() {
        // If focus stayed, the next Space would press this button instead of play/pause.
        ui.clear_focus();
    }
    (response.clicked() || keyed, response)
}

pub struct IconButton {
    pub size: f32,
    pub icon_size: f32,
    pub color: Color,
    /// Background and hover background of a filled button; `None` = `muted` on hover only.
    pub fill: Option<(Color, Color)>,
    pub radius: f32,
    pub enabled: bool,
    /// Small badge at the bottom right.
    pub badge: Option<&'static str>,
}

impl IconButton {
    pub fn plain(color: Color) -> Self {
        Self {
            size: 32.0,
            icon_size: 16.0,
            color,
            fill: None,
            radius: 6.0,
            enabled: true,
            badge: None,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui<'_>, icon: IconName, label: &str) -> bool {
        self.show_response(ui, icon, label).0
    }

    /// `show`, together with the widget response for closing menus.
    pub fn show_response(self, ui: &mut Ui<'_>, icon: IconName, label: &str) -> (bool, Response) {
        let Self {
            size,
            icon_size,
            color,
            fill,
            radius,
            enabled,
            badge,
        } = self;
        pressable_response(
            ui,
            size,
            size,
            Role::Button,
            label,
            enabled,
            |p, hovered| {
                let theme = *p.theme();
                let fade = |c: Color| match enabled {
                    true => c,
                    false => c.mix(theme.background, 1.0 - theme.disabled_opacity),
                };
                let area = Rect::new(0.0, 0.0, size, size);
                match fill {
                    Some((base, over)) => {
                        p.rounded(area, radius, fade(if hovered { over } else { base }));
                    }
                    None if hovered => p.rounded(area, radius, theme.muted),
                    None => {}
                }
                let offset = (size - icon_size) / 2.0;
                let place = Rect::new(offset, offset, icon_size, icon_size);
                // Play/pause is drawn filled on a filled button.
                match icon {
                    IconName::Play if fill.is_some() => play(p, place, fade(color)),
                    IconName::Pause if fill.is_some() => pause(p, place, fade(color)),
                    _ => p.icon(icon, place, fade(color)),
                }
                if let Some(badge) = badge {
                    let font = Font::ui(9.0).bold();
                    p.text(font, (size - 9.0, size - 13.0), badge, fade(color));
                }
            },
        )
    }
}

fn play(p: &mut Painter<'_>, place: Rect, color: Color) {
    let (x, y, side) = (place.x, place.y, place.w);
    let mut path = Path::new();
    path.move_to(x + side * 0.22, y + side * 0.1);
    path.line_to(x + side * 0.92, y + side * 0.5);
    path.line_to(x + side * 0.22, y + side * 0.9);
    path.close();
    p.fill_path(&path, FillRule::NonZero, color);
}

fn pause(p: &mut Painter<'_>, place: Rect, color: Color) {
    let bar = place.w * 0.24;
    for left in [0.16, 0.6] {
        let area = Rect::new(place.x + place.w * left, place.y + 2.0, bar, place.h - 4.0);
        p.rounded(area, 1.0, color);
    }
}

/// A switch without text: its description is on the left of the row, `label` is only for screen readers.
pub fn toggle(ui: &mut Ui<'_>, on: &mut bool, label: &str) -> bool {
    let state = *on;
    let clicked = pressable(ui, 36.0, 20.0, Role::Switch, label, true, |p, _| {
        let theme = *p.theme();
        let track = if state {
            theme.accent
        } else {
            theme.border_strong
        };
        p.rounded(Rect::new(0.0, 0.0, 36.0, 20.0), 10.0, track);
        let x = if state { 18.0 } else { 2.0 };
        p.rounded(Rect::new(x, 2.0, 16.0, 16.0), 8.0, Color::hex(0xFFFFFF));
    });
    if clicked {
        *on = !state;
        ui.request_repaint();
    }
    clicked
}

/// Vertical slider (equalizer): cpui only has a horizontal one. `true` = mouse released.
pub fn vslider(ui: &mut Ui<'_>, value: &mut i32, max: i32, height: f32, label: &str) -> bool {
    const KNOB: f32 = 12.0;
    let shown = *value;
    let response = ui
        .canvas(Sizing::FILL, height)
        .aria_role(Role::Slider)
        .aria_label(label)
        .aria_value(shown)
        .aria_range(f64::from(shown), f64::from(-max), f64::from(max))
        .focusable()
        .keys(&[Key::Up, Key::Down, Key::Home, Key::End])
        .paint(|p| {
            let theme = *p.theme();
            let (w, h) = p.size();
            let middle = (w / 2.0).floor();
            p.rounded(
                Rect::new(middle - 2.0, 0.0, 4.0, h),
                2.0,
                theme.border_strong,
            );
            let t = (max - shown) as f32 / (2 * max) as f32;
            let top = (t * (h - KNOB)).round();
            p.rounded(
                Rect::new(middle - KNOB / 2.0, top, KNOB, KNOB),
                KNOB / 2.0,
                theme.accent,
            );
        });
    if response.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    let area = response.rect();
    if response.pressed()
        && let Some((_, y)) = ui.pointer()
    {
        let t = ((y - area.y - KNOB / 2.0) / (area.h - KNOB)).clamp(0.0, 1.0);
        *value = max - (t * (2 * max) as f32).round() as i32;
    }
    for (key, next) in [
        (Key::Up, shown + 1),
        (Key::Down, shown - 1),
        (Key::Home, -max),
        (Key::End, max),
    ] {
        if ui.key_pressed_on(&response, key) {
            *value = next.clamp(-max, max);
        }
    }
    if *value != shown {
        ui.request_repaint();
    }
    response.released()
}

/// "Favorites" button: the heart fills with an animation when selected.
pub struct Heart {
    pub on: bool,
    /// Colors of the empty and filled states.
    pub color: Color,
    pub accent: Color,
    pub enabled: bool,
    /// When disabled, the state changes instantly.
    pub motion: bool,
}

impl Heart {
    /// `key` belongs to the track: no animation when the track changes or the list scrolls.
    pub fn show(self, ui: &mut Ui<'_>, key: impl Hash) -> bool {
        let target = if self.on { 1.0 } else { 0.0 };
        let fill = ui.animate_with(("heart", key), target, Motion::new(0.35));
        let fill = if self.motion { fill } else { target };
        let label = if self.on {
            t("favorite-remove")
        } else {
            t("favorite-add")
        };
        let theme = ui.theme();
        let color = if self.enabled {
            self.color
        } else {
            theme.muted_foreground.alpha(0.5)
        };
        pressable(
            ui,
            32.0,
            32.0,
            Role::Button,
            label,
            self.enabled,
            |p, hovered| {
                let (w, h) = p.size();
                if hovered {
                    p.rounded(Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
                }
                let center = (w / 2.0, h / 2.0);
                if fill < 1.0 {
                    let outline = heart(center, 1.0);
                    p.stroke_path(&outline, StrokeStyle::new(1.5), color);
                }
                if fill > 0.0 {
                    // Grows from the middle, overshoots a little and settles.
                    let scale = fill * (1.0 + 0.45 * (fill * std::f32::consts::PI).sin());
                    p.fill_path(&heart(center, scale), FillRule::NonZero, self.accent);
                }
            },
        )
    }
}

/// An 18 px heart centred at `center`.
fn heart(center: (f32, f32), scale: f32) -> Path {
    // On a 24-unit grid.
    let at = |x: f32, y: f32| {
        let unit = 0.75 * scale;
        (center.0 + (x - 12.0) * unit, center.1 + (y - 12.0) * unit)
    };
    let mut path = Path::new();
    let start = at(12.0, 21.0);
    path.move_to(start.0, start.1);
    for [a, b, end] in [
        [at(5.0, 16.0), at(2.0, 12.5), at(2.0, 8.5)],
        [at(2.0, 5.5), at(4.4, 3.5), at(7.2, 3.5)],
        [at(9.3, 3.5), at(11.0, 4.7), at(12.0, 6.6)],
        [at(13.0, 4.7), at(14.7, 3.5), at(16.8, 3.5)],
        [at(19.6, 3.5), at(22.0, 5.5), at(22.0, 8.5)],
        [at(22.0, 12.5), at(19.0, 16.0), at(12.0, 21.0)],
    ] {
        path.cubic_to(a.0, a.1, b.0, b.1, end.0, end.1);
    }
    path.close();
    path
}

/// "…" button: the dots of cpui's `More` icon are too tiny.
pub fn more_button(ui: &mut Ui<'_>) -> (bool, Response) {
    let theme = ui.theme();
    pressable_response(
        ui,
        32.0,
        32.0,
        Role::Button,
        t("actions"),
        true,
        |p, hovered| {
            let (w, h) = p.size();
            if hovered {
                p.rounded(Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
            }
            for dot in [-7.0, 0.0, 7.0] {
                let place = Rect::new(w / 2.0 + dot - 2.0, h / 2.0 - 2.0, 4.0, 4.0);
                p.rounded(place, 2.0, theme.foreground);
            }
        },
    )
}

// cpui rounds each edge of a circle to physical pixels separately: with a fractional
// size or position the inner circle is off by a pixel. The two functions below leave
// behaviour to cpui's widget (made invisible) and paint the picture on whole pixels.

const CLEAR: Color = Color::hex(0).alpha(0.0);
const THUMB: f32 = 16.0;
const TRACK: f32 = 6.0;

/// Snaps the size to a whole number of physical pixels.
fn whole(length: f32, scale: f32) -> f32 {
    (length * scale).round() / scale
}

/// For a circle of about `size` centred in a circle of diameter `outer`:
/// (distance from the edge, diameter), with the same number of pixels on each side.
fn centered(outer: f32, size: f32, scale: f32) -> (f32, f32) {
    let inset = whole((outer - size) / 2.0, scale);
    (inset, outer - 2.0 * inset)
}

fn disc(p: &mut Painter<'_>, x: f32, y: f32, size: f32, color: Color) {
    p.rounded(Rect::new(x, y, size, size), size / 2.0, color);
}

/// `ui.slider` with a thumb that is symmetric at every position.
pub fn slider<N: Num>(
    ui: &mut Ui<'_>,
    value: &mut N,
    range: RangeInclusive<N>,
    width: impl Into<Sizing>,
    disabled: bool,
) -> Response {
    let theme = ui.theme();
    let scale = ui.scale_factor();
    let width = width.into();
    let (lo, hi) = (*range.start(), *range.end());
    let hidden = Theme {
        accent: CLEAR,
        muted: CLEAR,
        surface: CLEAR,
        border_strong: CLEAR,
        ..theme
    };
    let mut response = None;
    ui.stack().w(width).h(THUMB).children(|ui| {
        let inner = ui.with_theme(hidden, |ui| {
            ui.slider(value, range)
                .w_fill()
                .disabled(disabled)
                .response()
        });
        let t = value.fraction(lo, hi);
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let grown = inner.hovered() || inner.pressed();
        response = Some(inner);
        let canvas = ui.canvas(Sizing::FILL, THUMB).pointer_events_none();
        canvas.paint(|p| {
            let (w, _) = p.size();
            let knob = whole(THUMB, scale);
            let x = t * (w - THUMB) + THUMB / 2.0;
            let fill = if disabled {
                theme.border_strong
            } else {
                theme.accent
            };
            let (top, height) = centered(knob, TRACK, scale);
            let track = Rect::new(0.0, top, w, height);
            p.rounded(track, height / 2.0, theme.muted);
            p.rounded(Rect { w: x, ..track }, height / 2.0, fill);
            let left = whole(x - knob / 2.0, scale);
            let size = if grown && !disabled { 14.0 } else { 12.0 };
            let (inset, dot) = centered(knob, size, scale);
            disc(p, left + inset, inset, dot, fill);
        });
    });
    response.expect("stack draws its children immediately")
}

/// `ui.radio` with a symmetric centre dot.
pub fn radio<V: PartialEq>(
    ui: &mut Ui<'_>,
    current: &mut V,
    value: V,
    text: impl Display,
) -> Response {
    let theme = ui.theme();
    let scale = ui.scale_factor();
    let hidden = Theme {
        accent: CLEAR,
        accent_hover: CLEAR,
        accent_foreground: CLEAR,
        surface: CLEAR,
        border_strong: CLEAR,
        muted_foreground: CLEAR,
        ..theme
    };
    let size = theme.font_size + 2.0;
    let selected = *current == value;
    let mut response = None;
    ui.stack().children(|ui| {
        let inner = ui.with_theme(hidden, |ui| ui.radio(current, value, text).response());
        let hovered = inner.hovered();
        let selected = selected || inner.changed();
        response = Some(inner);
        let place = Style::row()
            .absolute()
            .left(0.0)
            .top(0.0)
            .bottom(0.0)
            .items_center();
        ui.container(place).children(|ui| {
            let canvas = ui.canvas(size, size).pointer_events_none();
            canvas.paint(|p| {
                let outer = whole(size, scale);
                let accent = if hovered {
                    theme.accent_hover
                } else {
                    theme.accent
                };
                let edge = if selected {
                    accent
                } else if hovered {
                    theme.border_strong.mix(theme.muted_foreground, 0.5)
                } else {
                    theme.border_strong
                };
                disc(p, 0.0, 0.0, outer, edge);
                let (inset, fill) = centered(outer, outer - 2.0, scale);
                let color = if selected { accent } else { theme.surface };
                disc(p, inset, inset, fill, color);
                if selected {
                    let (inset, dot) = centered(outer, size * 0.38, scale);
                    disc(p, inset, inset, dot, theme.accent_foreground);
                }
            });
        });
    });
    response.expect("stack draws its children immediately")
}
