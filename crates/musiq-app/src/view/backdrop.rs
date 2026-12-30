//! Window background (three radial gradients) and the glass gradient of panels
//! (DESIGN.md). cpui draws on the CPU and these gradients cost ~25 ms per frame,
//! so the bitmap is computed once and afterwards only copied.

use cpui::{Bitmap, Color, Ui};

use super::notices::DEVICE_BAND;
use super::titlebar::HEIGHT as TITLE_BAR;
use super::{GAP, SIDEBAR, player};
use crate::theme::{Glass, PANEL_RADIUS};

/// What the bitmap depends on.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    /// In physical pixels.
    size: (u32, u32),
    scale: f32,
    dark: bool,
    /// Colors fade on theme change: no intermediate color must stay on screen.
    background: Color,
    device_notice: bool,
    /// PlayerBar only: no sidebar or page panel.
    mini: bool,
    /// Width of the right panel; 0 = none.
    aside: f32,
}

#[derive(Default)]
pub struct Backdrop {
    baked: Option<(Look, Bitmap)>,
}

impl Backdrop {
    pub fn get(
        &mut self,
        ui: &Ui<'_>,
        glass: &Glass,
        device_notice: bool,
        mini: bool,
        aside: f32,
    ) -> Option<&Bitmap> {
        let (w, h) = ui.window_size();
        let scale = ui.scale_factor();
        let look = Look {
            size: ((w * scale).round() as u32, (h * scale).round() as u32),
            scale,
            dark: ui.theme().is_dark(),
            background: ui.theme().background,
            device_notice,
            mini,
            aside,
        };
        if self.baked.as_ref().is_none_or(|(old, _)| *old != look) {
            self.baked = bake(look, glass).map(|bitmap| (look, bitmap));
        }
        self.baked.as_ref().map(|(_, bitmap)| bitmap)
    }
}

/// Position and corner of the panels (logical pixels, `view::draw` layout): x, y, width,
/// height, radius.
fn panels(
    w: f32,
    h: f32,
    device_notice: bool,
    mini: bool,
    aside: f32,
) -> impl Iterator<Item = [f32; 5]> {
    let (bar, round) = player(mini);
    let top = h - GAP - bar;
    let device = top - GAP - DEVICE_BAND;
    let bottom = if device_notice { device } else { top } - GAP;
    let page = GAP + SIDEBAR + GAP;
    let full = w - 2.0 * GAP;
    let beside = if aside > 0.0 { aside + GAP } else { 0.0 };
    [
        (!mini).then_some([GAP, TITLE_BAR, SIDEBAR, bottom - TITLE_BAR, PANEL_RADIUS]),
        (!mini).then_some([
            page,
            TITLE_BAR,
            w - GAP - page - beside,
            bottom - TITLE_BAR,
            PANEL_RADIUS,
        ]),
        (aside > 0.0).then_some([
            w - GAP - aside,
            TITLE_BAR,
            aside,
            bottom - TITLE_BAR,
            PANEL_RADIUS,
        ]),
        device_notice.then_some([GAP, device, full, DEVICE_BAND, PANEL_RADIUS]),
        Some([GAP, top, full, bar, round]),
    ]
    .into_iter()
    .flatten()
}

fn over(under: [f32; 3], color: Color, alpha: f32) -> [f32; 3] {
    let top = [color.r, color.g, color.b];
    std::array::from_fn(|i| under[i] + (top[i] - under[i]) * alpha)
}

fn bake(look: Look, glass: &Glass) -> Option<Bitmap> {
    let background = look.background;
    let (width, height) = look.size;
    let (w, h) = (width as f32 / look.scale, height as f32 / look.scale);
    // Centres and radii are relative to the window.
    let glows = [
        (0.06, 0.04, 0.60, 0.75),
        (0.96, 0.08, 0.55, 0.70),
        (0.62, 1.08, 0.65, 0.70),
    ];
    let panels: Vec<_> = panels(w, h, look.device_notice, look.mini, look.aside).collect();
    // Direction of CSS `linear-gradient(160deg, ...)`.
    let (dx, dy) = {
        let angle = 160f32.to_radians();
        (angle.sin(), -angle.cos())
    };
    // 4×4 Bayer dithering to prevent banding.
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

    let row = |py: u32, out: &mut [u8]| {
        let y = (py as f32 + 0.5) / look.scale;
        for (px, out) in (0..width).zip(out.as_chunks_mut::<4>().0) {
            let x = (px as f32 + 0.5) / look.scale;
            let mut color = [background.r, background.g, background.b];
            for ((cx, cy, rx, ry), glow) in glows.into_iter().zip(glass.glow) {
                let u = (x / w - cx) / rx;
                let v = (y / h - cy) / ry;
                let d = u * u + v * v;
                if d < 1.0 {
                    color = over(color, glow, 1.0 - d.sqrt());
                }
            }
            for &[left, top, pw, ph, radius] in &panels {
                let (ox, oy) = (x - left, y - top);
                if ox < 0.0 || oy < 0.0 || ox > pw || oy > ph {
                    continue;
                }
                // A pixel outside the rounded corner is partially covered.
                let cx = (radius - ox).max(ox - (pw - radius)).max(0.0);
                let cy = (radius - oy).max(oy - (ph - radius)).max(0.0);
                let cover = if cx > 0.0 && cy > 0.0 {
                    ((radius - cx.hypot(cy)) * look.scale + 0.5).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let length = pw * dx.abs() + ph * dy.abs();
                let t = ((ox - pw / 2.0) * dx + (oy - ph / 2.0) * dy) / length + 0.5;
                let glassy = glass.hi.mix(glass.lo, t);
                color = over(color, glassy, glassy.a * cover);
                break;
            }
            let dither = (f32::from(BAYER[(py % 4 * 4 + px % 4) as usize]) + 0.5) / 16.0;
            let [r, g, b] = color.map(|c| (c * 255.0 + dither) as u8);
            *out = [r, g, b, 255];
        }
    };
    // Computed every frame while the window is resized: rows are split across
    // cores.
    let stride = width as usize * 4;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let band = (height as usize).div_ceil(threads).max(1);
    let mut pixels = vec![0; stride * height as usize];
    std::thread::scope(|scope| {
        for (i, rows) in pixels.chunks_mut((stride * band).max(1)).enumerate() {
            let row = &row;
            scope.spawn(move || {
                for (j, out) in rows.chunks_exact_mut(stride).enumerate() {
                    row((i * band + j) as u32, out);
                }
            });
        }
    });
    Bitmap::from_rgba(width, height, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_follow_the_layout() {
        let plain: Vec<_> = panels(1280.0, 800.0, false, false, 0.0).collect();
        assert_eq!(
            plain,
            [
                [8.0, 40.0, 84.0, 668.0, 14.0],
                [100.0, 40.0, 1172.0, 668.0, 14.0],
                [8.0, 716.0, 1264.0, 76.0, 38.0],
            ]
        );
        let notice: Vec<_> = panels(1280.0, 800.0, true, false, 0.0).collect();
        assert_eq!(notice[0][3], 604.0);
        assert_eq!(notice[2], [8.0, 652.0, 1264.0, 56.0, 14.0]);
        let mini: Vec<_> = panels(800.0, super::super::MINI_HEIGHT, false, true, 0.0).collect();
        assert_eq!(mini, [[8.0, 40.0, 784.0, 72.0, 14.0]]);
        let aside: Vec<_> = panels(1280.0, 800.0, false, false, 300.0).collect();
        assert_eq!(aside[1], [100.0, 40.0, 864.0, 668.0, 14.0]);
        assert_eq!(aside[2], [972.0, 40.0, 300.0, 668.0, 14.0]);
    }

    /// `cargo test --release -p musiq-app bake_time -- --ignored --nocapture`
    #[test]
    #[ignore = "timing"]
    fn bake_time() {
        for size in [(1600, 1000), (1920, 1080), (2560, 1440)] {
            let look = Look {
                size,
                scale: 1.25,
                dark: false,
                background: Color::hex(0xF2F2F2),
                device_notice: false,
                mini: false,
                aside: 0.0,
            };
            let start = std::time::Instant::now();
            let baked = bake(look, &crate::theme::GLASS_LIGHT);
            println!("{size:?}: {:?}", start.elapsed());
            assert!(baked.is_some());
        }
    }
}
