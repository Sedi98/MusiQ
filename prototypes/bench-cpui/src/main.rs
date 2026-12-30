//! cpui prototype: the task 9 screen; `--full` adds gradient, panels and equalizer.

#[path = "../../../crates/musiq-app/src/theme.rs"]
mod theme;

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use bench_common::{Args, FRAME, Log, POSITION_REFRESH, ROWS, bar, clock};
use cpui::{App, ColorStop, Gradient, GradientShape, Options, Rect, Sizing, Ui};
use musiq_core::Core;
use musiq_core::api::{Command, Event, PlaybackState, PlayerSnapshot};

struct Bench {
    args: Args,
    log: Log,
    core: Option<(Arc<Core>, Receiver<Event>)>,
    snapshot: Option<PlayerSnapshot>,
    volume: f32,
    frames: u64,
    logged: Duration,
}

impl App for Bench {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.core.is_none() {
            let waker = ui.waker();
            self.core = bench_common::start(&self.args, &self.log, Arc::new(move || waker.wake()));
        }
        if let Some((_, events)) = &self.core {
            for event in events.try_iter() {
                if let Event::Player(snapshot) = event {
                    self.log.line(format_args!("event {:?}", snapshot.state));
                    self.snapshot = Some(snapshot);
                }
            }
        }
        self.frames += 1;
        if self.log.elapsed() - self.logged >= Duration::from_secs(1) {
            self.logged = self.log.elapsed();
            self.log.line(format_args!("frames {}", self.frames));
        }

        let (state, duration, position) = match &self.snapshot {
            Some(s) => (s.state, s.duration, s.position.get()),
            None => (PlaybackState::Stopped, Duration::ZERO, Duration::ZERO),
        };
        let playing = state == PlaybackState::Playing;
        let length = duration.as_secs_f32();
        let mut at = position.as_secs_f32().min(length);

        if !self.args.full {
            ui.column().w_fill().p(24).gap(12).children(|ui| {
                self.controls(ui, state, &mut at, length);
            });
        } else {
            let dark = ui.theme().background == theme::dark().background;
            let glass = if dark {
                &theme::GLASS_DARK
            } else {
                &theme::GLASS_LIGHT
            };
            let seconds = self.log.elapsed().as_secs_f32();
            ui.stack().w_fill().h_fill().children(|ui| {
                ui.canvas(Sizing::FILL, Sizing::FILL).paint(|p| {
                    let (w, h) = p.size();
                    // DESIGN.md: centers and radii are relative to the window.
                    let places = [
                        (0.06, 0.04, 0.60, 0.75),
                        (0.96, 0.08, 0.55, 0.70),
                        (0.62, 1.08, 0.65, 0.70),
                    ];
                    for ((x, y, rx, ry), color) in places.into_iter().zip(glass.glow) {
                        let clear = color.alpha(0.0);
                        let stops = [
                            ColorStop::new(color, 0.0),
                            ColorStop::new(clear, std::f32::consts::FRAC_1_SQRT_2),
                            ColorStop::new(clear, 1.0),
                        ];
                        let rect =
                            Rect::new((x - rx) * w, (y - ry) * h, 2.0 * rx * w, 2.0 * ry * h);
                        p.fill_gradient(rect, 0.0, GradientShape::Radial, &stops);
                    }
                });
                ui.column().w_fill().h_fill().p(8).gap(8).children(|ui| {
                    let panel = Gradient::linear(160.0, glass.hi, glass.lo);
                    ui.column()
                        .w_fill()
                        .h_fill()
                        .p(12)
                        .rounded(8)
                        .bg_gradient(panel)
                        .border(1, glass.edge)
                        .children(|ui| {
                            for row in 0..ROWS {
                                ui.row().w_fill().h(40).gap(12).children(|ui| {
                                    if row == 2 {
                                        ui.canvas(14, 14).paint(|p| {
                                            let accent = p.theme().accent;
                                            for i in 0..3 {
                                                let t = if playing { seconds } else { 0.0 };
                                                let height = 14.0 * bar(i, t);
                                                let x = i as f32 * 5.0;
                                                let rect =
                                                    Rect::new(x, 14.0 - height, 3.0, height);
                                                p.rounded(rect, 1.0, accent);
                                            }
                                        });
                                    } else {
                                        ui.text(format_args!("{:>2}", row + 1));
                                    }
                                    ui.text(format_args!("Sample song title {}", row + 1));
                                    ui.text("Artist name, album name");
                                    ui.text("3:45");
                                });
                            }
                        });
                    ui.column()
                        .w_fill()
                        .p(12)
                        .gap(8)
                        .rounded(8)
                        .bg_gradient(panel)
                        .border(1, glass.edge)
                        .children(|ui| self.controls(ui, state, &mut at, length));
                });
            });
        }

        if playing {
            ui.request_repaint_after(if self.args.full {
                FRAME
            } else {
                POSITION_REFRESH
            });
        }
    }
}

impl Bench {
    fn controls(&mut self, ui: &mut Ui<'_>, state: PlaybackState, at: &mut f32, length: f32) {
        ui.text("sine");
        ui.row().w_fill().gap(12).children(|ui| {
            let label = match state {
                PlaybackState::Playing | PlaybackState::Loading => "Pause",
                _ => "Play",
            };
            if ui.button(label).clicked()
                && let Some((core, _)) = &self.core
            {
                core.send(Command::Toggle);
            }
            ui.slider(at, 0.0..=length).disabled(length == 0.0);
            ui.text(format_args!("{} / {}", clock(*at), clock(length)));
        });
        ui.row().gap(12).children(|ui| {
            ui.text("Volume");
            ui.slider(&mut self.volume, 0.0..=1.0).w(160);
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    let args = bench_common::args();
    let log = Log::new(args.log.as_ref());
    let options = Options::new("MusiQ bench cpui")
        .size(args.size.0, args.size.1)
        .maximized(args.maximized)
        .themes(theme::light(), theme::dark());
    let app = Bench {
        args,
        log,
        core: None,
        snapshot: None,
        volume: 0.0,
        frames: 0,
        logged: Duration::ZERO,
    };
    cpui::run(options, app)
}
