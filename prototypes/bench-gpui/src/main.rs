//! GPUI (gpui-kit) prototype: the same screen as bench-cpui.
//!
//! GPUI has no radial gradient: the background is computed once as a small bitmap
//! and stretched to the window.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use bench_common::{Args, FRAME, Log, POSITION_REFRESH, ROWS, bar, clock};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::*;
use gpui_kit::*;
use musiq_core::Core;
use musiq_core::api::{Command, Event, PlaybackState, PlayerSnapshot};

struct Bench {
    args: Args,
    log: Log,
    core: Option<(Arc<Core>, Receiver<Event>)>,
    snapshot: Option<PlayerSnapshot>,
    seek: Entity<SliderState>,
    volume: Entity<SliderState>,
    length: f32,
    backdrop: Option<(bool, Arc<RenderImage>)>,
    frames: u64,
    logged: Duration,
}

impl Bench {
    fn new(
        args: Args,
        log: Log,
        mut woken: UnboundedReceiver<()>,
        core: Option<(Arc<Core>, Receiver<Event>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // Core notification: events are read outside of render.
        cx.spawn_in(window, async move |this, cx| {
            while woken.next().await.is_some() {
                let ok = this.update_in(cx, |this, window, cx| this.apply_events(window, cx));
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
        // Position and equalizer: repainted only while playing.
        // The Windows timer has 15.6 ms steps: 33 ms gives ~21 fps, 30 ms gives ~30 fps.
        let step = if args.full {
            FRAME - Duration::from_millis(3)
        } else {
            POSITION_REFRESH
        };
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(step).await;
                let ok = this.update_in(cx, |this, window, cx| {
                    let playing = this
                        .snapshot
                        .as_ref()
                        .is_some_and(|s| s.state == PlaybackState::Playing);
                    if playing {
                        this.sync_position(window, cx);
                        cx.notify();
                    }
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            args,
            log,
            core,
            snapshot: None,
            seek: cx.new(|_| SliderState::new().min(0.0).max(1.0).step(0.01)),
            volume: cx.new(|_| SliderState::new().min(0.0).max(1.0).step(0.01)),
            length: 0.0,
            backdrop: None,
            frames: 0,
            logged: Duration::ZERO,
        }
    }

    fn apply_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, events)) = &self.core else {
            return;
        };
        for event in events.try_iter() {
            if let Event::Player(snapshot) = event {
                self.log.line(format_args!("event {:?}", snapshot.state));
                self.snapshot = Some(snapshot);
            }
        }
        self.sync_position(window, cx);
        cx.notify();
    }

    fn sync_position(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let length = snapshot.duration.as_secs_f32();
        let at = snapshot.position.get().as_secs_f32().min(length);
        let changed = length != self.length;
        self.length = length;
        self.seek.update(cx, |state, cx| {
            if changed && length > 0.0 {
                state.set_max(length, window, cx);
            }
            state.set_value(at, window, cx);
        });
    }

    fn backdrop(&mut self, dark: bool) -> Arc<RenderImage> {
        if let Some((cached, image)) = &self.backdrop
            && *cached == dark
        {
            return image.clone();
        }
        let (base, glows) = if dark {
            (0x1C1C1C, [0x36180C, 0x1C2648, 0x103530])
        } else {
            (0xF2F2F2, [0xF7B28C, 0xB7C4F2, 0xA9DDD3])
        };
        let places = [
            (0.06, 0.04, 0.60, 0.75),
            (0.96, 0.08, 0.55, 0.70),
            (0.62, 1.08, 0.65, 0.70),
        ];
        let channel = |color: u32, shift: u32| ((color >> shift) & 0xFF) as f32;
        let (width, height) = (320u32, 200u32);
        let pixels = image::RgbaImage::from_fn(width, height, |px, py| {
            let (u, v) = (px as f32 / width as f32, py as f32 / height as f32);
            // RenderImage expects BGRA.
            let mut color = [channel(base, 0), channel(base, 8), channel(base, 16)];
            for ((x, y, rx, ry), glow) in places.into_iter().zip(glows) {
                let distance = (((u - x) / rx).powi(2) + ((v - y) / ry).powi(2)).sqrt();
                let alpha = (1.0 - distance).max(0.0);
                for (i, value) in color.iter_mut().enumerate() {
                    *value += (channel(glow, i as u32 * 8) - *value) * alpha;
                }
            }
            image::Rgba([color[0] as u8, color[1] as u8, color[2] as u8, 255])
        });
        let image = Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
            pixels
        )]));
        self.backdrop = Some((dark, image.clone()));
        image
    }

    fn controls(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let state = self
            .snapshot
            .as_ref()
            .map_or(PlaybackState::Stopped, |s| s.state);
        let at = self
            .snapshot
            .as_ref()
            .map_or(0.0, |s| s.position.get().as_secs_f32().min(self.length));
        let label = match state {
            PlaybackState::Playing | PlaybackState::Loading => "Pause",
            _ => "Play",
        };
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(12.))
            .child("sine")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(Button::new("toggle").label(label).on_click(cx.listener(
                        |this, _, _, _| {
                            if let Some((core, _)) = &this.core {
                                core.send(Command::Toggle);
                            }
                        },
                    )))
                    .child(
                        div().flex_1().child(
                            Slider::new(&self.seek)
                                .accessibility_label("Position")
                                .disabled(self.length == 0.0),
                        ),
                    )
                    .child(format!("{} / {}", clock(at), clock(self.length))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child("Volume")
                    .child(
                        div()
                            .w(px(160.))
                            .child(Slider::new(&self.volume).accessibility_label("Volume")),
                    ),
            )
    }
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frames += 1;
        if self.log.elapsed() - self.logged >= Duration::from_secs(1) {
            self.logged = self.log.elapsed();
            self.log.line(format_args!("frames {}", self.frames));
        }
        let root = div()
            .size_full()
            .relative()
            .text_color(cx.theme().foreground);
        if !self.args.full {
            return root
                .bg(cx.theme().background)
                .p(px(24.))
                .child(self.controls(cx));
        }

        let dark = cx.theme().is_dark();
        let (hi, lo, edge) = if dark {
            (0xFFFF_FF10, 0xFFFF_FF08, 0xFFFF_FF1F)
        } else {
            (0xFFFF_FFC7, 0xFFFF_FF80, 0xFFFF_FFD9)
        };
        let panel = || {
            div()
                .w_full()
                .p(px(12.))
                .rounded(px(8.))
                .bg(linear_gradient(
                    160.,
                    linear_color_stop(rgba(hi), 0.),
                    linear_color_stop(rgba(lo), 1.),
                ))
                .border_1()
                .border_color(rgba(edge))
        };
        let playing = self
            .snapshot
            .as_ref()
            .is_some_and(|s| s.state == PlaybackState::Playing);
        let seconds = if playing {
            self.log.elapsed().as_secs_f32()
        } else {
            0.0
        };
        let accent = rgb(if dark { 0xF08A55 } else { 0xC2410C });
        let rows = (0..ROWS).map(|row| {
            let index = if row == 2 {
                div()
                    .flex()
                    .items_end()
                    .gap(px(2.))
                    .w(px(14.))
                    .h(px(14.))
                    .children((0..3).map(|i| {
                        div()
                            .w(px(3.))
                            .h(px(14. * bar(i, seconds)))
                            .rounded(px(1.))
                            .bg(accent)
                    }))
            } else {
                div().child(format!("{:>2}", row + 1))
            };
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .h(px(40.))
                .gap(px(12.))
                .child(index)
                .child(format!("Sample song title {}", row + 1))
                .child("Artist name, album name")
                .child("3:45")
        });
        root.child(
            img(ImageSource::Render(self.backdrop(dark)))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .object_fit(ObjectFit::Fill),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .flex_col()
                .p(px(8.))
                .gap(px(8.))
                .child(
                    panel()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .children(rows),
                )
                .child(panel().flex_shrink_0().child(self.controls(cx))),
        )
    }
}

fn main() {
    let args = bench_common::args();
    let log = Log::new(args.log.as_ref());
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            Theme::sync_system_appearance(None, cx);
            let (wake, woken) = unbounded();
            let core = bench_common::start(
                &args,
                &log,
                Arc::new(move || {
                    let _ = wake.unbounded_send(());
                }),
            );
            let bounds = Bounds::centered(
                None,
                size(px(args.size.0 as f32), px(args.size.1 as f32)),
                cx,
            );
            let options = WindowOptions {
                window_bounds: Some(if args.maximized {
                    WindowBounds::Maximized(bounds)
                } else {
                    WindowBounds::Windowed(bounds)
                }),
                titlebar: Some(TitlebarOptions {
                    title: Some("MusiQ bench gpui".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Bench::new(args, log, woken, core, window, cx))
            })
            .detach();
        });
}
