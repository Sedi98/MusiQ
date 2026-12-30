# MusiQ: technology choices

An offline music player written in Rust. Main criteria: low RAM and high speed.

Last updated: 2026-12-28

## Chosen

| Area | Choice | Version | Note |
|---|---|---|---|
| Language | Rust | rustc 1.99.1 (stable) | |
| UI | [cpui](https://github.com/DEEIX-AI/cpui) | 0.4.3 | renders on the CPU; a provisional choice for now |
| Audio decoding | [symphonia](https://github.com/pdeljanov/Symphonia) | 0.6 | features for MP3, AAC etc. must be enabled separately |
| Audio output | cpal | 0.18 | |
| Ring buffer | rtrb | 0.4 | decoder → audio callback, lock-free |
| Tags (metadata) | lofty | 0.26 | |
| Single instance | cpui-desktop | 0.4.3 | same version as cpui; verified on Windows and WSLg, not on macOS |
| Translations | cpui `i18n` feature (Fluent) | 0.4.3 | CLDR plural forms, language switch at run time; one `.ftl` per language, embedded in the binary |
| Media keys | souvlaki | 0.9.3 | verified with SMTC on Windows; build only on Linux, macOS not verified |
| Cover art | [image](https://github.com/image-rs/image) | 0.25 | only `jpeg`, `png`: decode, downscale, JPEG cache (64 MB) |
| Resampling | rubato | 5.2 | FFT resampler, only when the file rate differs from the device rate |
| Disk storage | serde + postcard | 1 / 1 | binary format, version in the header |
| Deletion (OS trash) | trash | 5.4 | returns an error on a disk without a trash, never deletes permanently |
| Downloading from links | [yt-dlp](https://github.com/yt-dlp/yt-dlp) (external program), system `curl` | | not bundled: installed on request; `serde_json` reads its output, `sha2` checks the file |
| OS folders | dirs | 6 | Windows: `%LOCALAPPDATA%` (library), `%APPDATA%` (volume) |

## UI: why cpui and not GPUI

[Measurements by the cpui authors](https://cpui.io/guides/performance/) (macOS, Apple M4 Pro, 800×600):

| | cpui | GPUI 0.2.2 |
|---|---|---|
| RAM, idle | 28 MB | 52–53 MB |
| RAM, while repainting | 42 MB | 167 MB |

**Decision (2026-12-28): cpui.** The measurement against GPUI on Windows is below: cpui is clearly better on RAM. cpui is new (first release 2026-11-28), so the version is pinned (`=0.4.3`).

## Windows measurement: cpui 0.4.3 and GPUI (gpui-kit 1.1.0, gpui 0.3.0)

2026-12-28, release, both on nightly 1.102, screen scale 125%. Code and raw numbers: `prototypes/` (`measure.ps1`, `results.csv`). CPU: percent of one core, 30 s. RAM: private bytes. "Full": gradient background, glass panels, 16 rows, ~30 fps equalizer. The measurement was stopped halfway by maintainer decision: the "full" cases were measured once, the rest twice.

| Case (window) | cpui RAM / CPU | GPUI RAM / CPU | GPUI GPU load |
|---|---|---|---|
| Idle (1280×800) | 3.7 MB / 0% | 68 MB / 1.3% | 0% |
| Playing (1280×800) | 11 MB / 0.9% | 69 MB / 2–5% | 0.3–1% |
| Paused (1280×800) | 4.8 MB / 0.7% | 69 MB / 1.4% | 0% |
| Full (1280×800) | 13 MB / 11.8% | 78 MB / 15.0% | 44% |
| Full (maximized) | 16 MB / 13.6% | 79 MB / 12.7% | 56% |

- cpui's GPU memory and load are 0; GPUI takes an extra 18–58 MB of shared GPU memory.
- gpui 0.3.0 does not build on stable 1.99.1 (`drop_guard`); 1.101 was not checked.
- GPUI has no radial gradient: the background was computed as a bitmap.
- While minimized cpui does not call `ui()` (from the frame log; event delivery was not checked separately). Media keys must call `Core::send` directly from their own thread.
- First device open (`PlayFrom` → `Playing`): 0.4–1.0 s.
- Not verified: audio dropouts under load (cpal `realtime`), UIA behavior of the GPUI slider.

## Library disk measurement

2026-12-28, release, 10,000 synthetic tracks (`cargo test --release -p musiq-core load_10k -- --ignored --nocapture`), one measurement, file in the OS cache.

| | Load | Write (with fsync) | File |
|---|---|---|---|
| Windows | 41 ms | 26 ms | 2.3 MB |
| WSL Ubuntu (`/tmp`) | 9 ms | 7 ms | 2.0 MB |

Writing is done on the controller thread; no separate thread is needed. The time of the rescan at startup (tags of 10,000 files) was not measured.

## Limitations

- symphonia does not read Opus or HE-AAC. For Opus the pure-Rust `symphonia-opus` is used (maintainer decision; output was compared with libopus). The decoder thread applies pre-skip and seek pre-roll itself.
- souvlaki: the HWND is obtained from `ui.window_handle()`. Events arrive on a separate thread; they must be passed through a channel and `waker.wake()` called. In the application `media.rs` does this. Metadata, cover art and play/pause/next/prev (also while minimized) were verified with Windows SMTC; physical keyboard keys and seek were not verified.

## Architecture decisions

Full pattern: [ARCHITECTURE.md](ARCHITECTURE.md).

- `core` (audio, library, queue) will not depend on the UI.
- Decoding on a separate thread with a bounded buffer; no allocation, lock or I/O in the audio callback.
- A file will not be loaded into RAM in full.
- Cover art will be downscaled and kept in a bounded cache.

## Linux system dependencies

Verified on Ubuntu 26.04 (WSL).

| When | Package | What for |
|---|---|---|
| Build (now) | `gcc`, `pkg-config` | linker and `-sys` crates |
| Build (from task 6) | `libasound2-dev` | cpal (ALSA) |
| Build (from task 21) | `libdbus-1-dev` | souvlaki (MPRIS) |

```sh
sudo apt-get install gcc pkg-config libasound2-dev libdbus-1-dev
```

cpui loads the Wayland, X11, xkbcommon and fontconfig libraries at run time with `dlopen`, so their `-dev` packages do not appear to be needed for the build (the binary links only against libc, libm, libgcc; not verified on a clean system without the packages). These libraries must be present on the system at run time; on desktop distributions they usually are.

Rust in WSL is nightly (2026-12-12), on Windows stable 1.99.1.

## Packages

See packaging/ and .github/workflows/release.yml.

## Requirements

- Platforms: Windows, macOS, Linux (according to the cpui README all three have been verified).
- Formats: MP3, FLAC, AAC, ALAC, OGG Vorbis, WAV, AIFF (PCM), Opus. The ReplayGain tag in WAV is not read.
- Library size: about 10,000 tracks.
