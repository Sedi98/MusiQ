# MusiQ: tasks

Workflow: `/clear` → `/next`. **Only one** task per session. `[ ]` pending, `[~]` in progress, `[x]` done.
Plan approved on 2026-12-28.

## Accepted decisions
- Windows, macOS, Linux. Formats: MP3, FLAC, AAC, ALAC, OGG Vorbis, Opus, WAV, AIFF. Size: about 10,000 tracks.
- v1 pages: Home (recently added albums), All songs, Albums + detail, Artists + detail, Folders, Search.
- Not in v1: queue screen, playlists, listening history. (Settings was added in task 25.)
- The theme follows the OS light/dark mode.
- No tabs (changed in 2a): a sidebar click opens a page, a detail has "← Back".
- There is no macOS/Linux test machine: Linux is checked in WSL Ubuntu, macOS in CI.

## Already done
- [x] Architecture pattern (`ARCHITECTURE.md`) and its approval
- [x] Design system (`DESIGN.md`)

## Tasks

- [x] **1. Page specification: frame and common states**
  - Read: `DESIGN.md`, `ARCHITECTURE.md` §3 and §6
  - Work: create `docs/pages.md`: window layout, Sidebar, Tabs, Search, PlayerBar, empty library, scan, file error, device error. For each: content, actions, states, which `Command`/`Event` is used
  - Done when: every listed element is in `docs/pages.md`
  - Note: `docs/pages.md` was created (9 elements, each with 4 subheadings); UX choices are marked "Decision:". Shuffle, repeat and cover art, which the design preview lacks, were added to the PlayerBar (take into account in the 2a mockup).
  - `Event::Error(String)` gives neither the error kind nor the track: this and other gaps are in "Missing from the API" at the end of the document (task 2 continues it, task 4 reads it).

- [x] **2. Page specification: pages**
  - Read: `docs/pages.md`, `DESIGN.md`, `ARCHITECTURE.md` §3
  - Work: Home, All songs (virtual list, sorting, double click to play), Albums + detail, Artists + detail, Folders (add, remove, scan progress), Search results. List what is missing from the API at the end
  - Done when: the content, main action and empty state of every page are written
  - Note: §10–§18 and API gaps 8–12 were added to `docs/pages.md`. 2a: there is a "← Back" history (tabs were cancelled later), the track row and columns are in §10 and §12. 4: the album key is in §10; a playing track leaving the library stops playback and clears the queue (§17).
  - Note (continued): a decision beyond the plan: folders are rescanned in the background at application start (task 11 should take this into account).

- [x] **2a. Visual design of the main player screen**
  - Read: `docs/pages.md`, `DESIGN.md`
  - Work: an HTML mockup of the main screen with the design system tokens (`docs/mockup.html`), light and dark theme
  - Done when: the **maintainer** has approved the mockup
  - Note: the maintainer approved `docs/mockup.html` v2: no tabs, thumbnails, equalizer, gradient background + glass panels (no blur, opaque window). The rules are in `DESIGN.md` and `docs/pages.md`.
  - Note: tasks 3 and 14 take the glass tokens from the `DESIGN.md` table. Task 10 should also measure the CPU cost of the equalizer and of drawing a full-window gradient.

- [x] **3. Workspace skeleton and theme**
  - Read: `ARCHITECTURE.md` §2, `TECH.md`, `DESIGN.md`
  - Work: first check Rust and the ALSA/D-Bus dev packages in WSL Ubuntu (if `sudo` asks for a password, ask the maintainer to install); `git init`, `.gitignore`, workspace, `musiq-core`, `musiq-app`, `theme.rs`, empty window; write the Linux system dependencies to `TECH.md`
  - Done when: `cargo build` passes on Windows and in WSL Ubuntu
  - Note: the workspace and `theme.rs` (theme + `GLASS_LIGHT/DARK`, not used yet) are ready; `git init` done, no commit. The build passes on both systems, the ALSA and D-Bus dev packages are installed in WSL, `rust-version` is 1.99. There is no glass value for `surface` in the DESIGN.md table, so it stayed opaque.
  - Note (continued): at the maintainer's request, the sidebar icons in the mockup became colored (approved; colors are in `DESIGN.md`, task 14 should take this into account). WSL nightly shows a "`musiq-core` is unused" warning, which will go away in task 9.

- [x] **4. `api.rs` and queue**
  - Read: `ARCHITECTURE.md` §3, `docs/pages.md` (the API list at the end)
  - Work: `Command`, `Event`, `PlayerSnapshot` (including folder removal, scan progress, cover art); `queue.rs`: repeat, shuffle
  - Done when: `cargo test -p musiq-core` passes, queue rules are covered by tests
  - Note: `api.rs` and `queue.rs` were written (15 tests, Windows and WSL), `ARCHITECTURE.md` §3 was updated. Difference from the plan: cover art is not a fixed path but `Command::LoadCover` → `Event::Cover` (because the cache is bounded); folders and scan progress are in a single `Event::Folders`.
  - Note (continued): 5: `Queue::next` on a file error, `advance` when a track ends by itself, `retain` when the library changes (`false` → Stop). The consecutive error limit is in the controller.
  - Note (11/12): `TrackId` must stay stable across scans and restarts; at startup `Folders` first, then `Library` (even if empty).

- [x] **5. Controller state machine**
  - Read: `ARCHITECTURE.md` §3–4, `crates/musiq-core/src/api.rs`, `queue.rs`
  - Work: `controller.rs`, a fake decoder and audio output
  - Done when: a test passes for every row of the §3 transition table
  - Note: `controller.rs` + `controller/tests.rs` (`row01`–`row15` are the 15 rows of the table); 52 tests pass on Windows and in WSL, `clippy -D warnings` is clean. The decisions on the gaps were written into §3. `mod controller` in `lib.rs` is still `allow(dead_code)`.
  - Note (6/7): the `Output` trait (`open(stream)` must give the producer to the decoder itself) and the `DecoderTask { Play { job, path, position }, Stop }` channel (seek is also `Play`; it does not have to reopen the same file) are ready. `start()` and the thread loop are not written: the loop calls `handle`, and `recv_timeout` + `tick` while `Playing`.
  - Note (6/7, continued): `start()` must send one `Event::Player` at startup (otherwise the UI has no `PositionClock` or volume). The controller also writes `PositionClock`: the callback must not write the position of an old generation, or while paused without reading anything.

- [x] **6. Audio path: playing one file**
  - Read: `ARCHITECTURE.md` §4–5, `controller.rs`, `TECH.md`
  - Work: symphonia decoder, ring (`rtrb`), cpal output, volume, position clock
  - Sample files: generate your own (e.g. a sine tone) or get them from the maintainer; do not add copyrighted music to the repo
  - Done when: a sample program plays MP3, FLAC and AAC files (the maintainer confirms the sound); tests pass
  - Note: the maintainer confirmed the sound. `audio/` (decoder, ring, cpal), `engine.rs` (`musiq_core::start` → `Core` + events; `Core::set_library` until the scanner arrives), `examples/play.rs`, `tests/fixtures/sine.{mp3,m4a,flac}`. 59 tests, clippy and build pass on Windows and in WSL; all three files played without errors on a Windows device. `Output::open` now also takes `clock`.
  - Note (7): there is no generation protocol: on a track change/`Stop` the ring is not drained and the position counter is not reset; the decoder ignores `position`; if the rate differs only a warning is written (the speed is wrong). The ADTS `.aac` file was not checked (AAC only with M4A).
  - Note (10): the cpal `realtime` feature is off; decide when CPU and audio dropouts under load are measured.

- [x] **7. Seek, pause, resampling**
  - Read: `ARCHITECTURE.md` §5, `crates/musiq-core/src/audio/`
  - Work: generation protocol, seek while paused, `rubato`
  - Done when: seek/pause tests and the 44.1→48 kHz test pass
  - Note: the generation protocol, accurate seek and `audio/resample.rs` (rubato 5.2) are ready; 69 tests on Windows and in WSL, clippy clean; on a real Windows device pause, seek while paused and seek to the end were checked with MP3/M4A/FLAC. The clock is protected with `PositionClock::advance` (CAS) (§5).
  - Note (8): seeking to the end gives `Ready` + `Finished`; a `Play` after a device error waits for the generation in the new `Sink` (the callback must acknowledge). The first device open takes 0.5–1 s and blocks the controller thread (measure in 10).

- [x] **8. End of track and errors**
  - Read: `ARCHITECTURE.md` §3 and §5, `controller.rs`, `audio/`
  - Work: next track when the ring drains, skipping on file error, stopping to prevent an infinite loop, recovery from a device error
  - Done when: tests for these cases pass
  - Note: the logic for the four cases was already in the controller; added `Output::close` (the stream is closed immediately on a device error) and `engine/tests.rs` (5 tests with decoder + ring + callback). 74 tests pass on Windows and in WSL; on a real device (volume 0) a track transition and skipping a broken file were checked. Live loss of a device was not checked.
  - Note (still open): when the default device changes on Windows (e.g. headphones plugged in), cpal gives `StreamInvalidated`: per the specification it is an error + pause, and `Toggle` continues on the new device (if automatic resume is wanted, a separate decision). A panic on the decoder thread is not caught: if the library panics on a broken file, the UI stays in `Loading`/`Playing` and nothing plays until the application is restarted.

- [x] **9. Minimal cpui screen**
  - Read: `ARCHITECTURE.md` §7–8, `TECH.md`, `musiq-app/src/`
  - Work: file path argument, play/pause, seek, volume
  - Done when: the application plays a file; no repaint while paused
  - Note: `musiq-app/src/player.rs` (file path argument, play/pause, seek, volume). Checked on Windows: seek and volume with a real mouse, pause/resume via UIA, right arrow with a keyboard message. `ui` calls: Playing ~4/s, 0 while paused and stopped (8 s). Keyboard was added to the seek rule in §7.
  - Note (10): `wake()` while minimized was not checked; RAM/CPU not measured. The cpui slider does not accept UIA `SetValue` (only Increment/Decrement), which can be considered for accessibility in the comparison with GPUI.

- [x] **10. Decision point: cpui or GPUI**
  - Read: `TECH.md`, `musiq-app/src/`
  - Work: a GPUI prototype of the same screen, RAM/CPU measurement on Windows, `wake()` check while minimized
  - Done when: the numbers are in `TECH.md` and the **maintainer** has decided. If GPUI is chosen, add a task before 11 to port `musiq-app` to GPUI, and update 14–21, `ARCHITECTURE.md` §7–8 and the `DESIGN.md` theme code
  - Note: the prototypes are in `prototypes/`, the numbers in `TECH.md` (the measurement was stopped halfway by maintainer decision). The maintainer chose cpui.

- [x] **11. Scan and tags**
  - Read: `ARCHITECTURE.md` §3–4, `api.rs`, `controller.rs`
  - Work: `library/`: folder walking, lofty, sending in batches, progress, folder removal
  - Done when: tests pass with a test folder
  - Note: `library/` (`Catalog` + scanner thread) is ready, `ScanFolder`/`RemoveFolder` work; 87 tests on Windows, 86 in WSL (one is Windows-only), `clippy -D warnings` clean. The rules are in `ARCHITECTURE.md` §3. Not tried with a real music folder (there is no UI yet).
  - Note (12): the `tracks` (including `added`), `next_id` and folders of `Catalog` must be saved and restored, then a scan queued for each folder (the `Folders` → `Library` order is in `announce`). `Core::set_library` stays for the single-file screen until 14. The `.aac` (ADTS) extension is accepted, but neither its scan nor playback was checked (no ffmpeg, no sample).

- [x] **12. Disk storage and platform folders**
  - Read: `crates/musiq-core/src/library/`, `TECH.md`
  - Work: library, folders, added date, volume; OS-appropriate configuration/cache folders
  - Done when: data survives a restart (test); load time of 10,000 tracks is measured and written down
  - Note: `library/store.rs` (serde + postcard, `dirs`); 10,000 tracks load in 41 ms on Windows (`TECH.md`). 92 tests on Windows and in WSL, clippy clean. `start` now takes `(Option<Dirs>, notify)` and waits for the controller thread when `Core` is dropped.
  - Note (13): `Dirs::cache` is ready, not used yet. (14): the rescan at startup replaces the single track of `set_library` with the catalog; not a problem now because there is no saved folder, remove it together with the single-file screen. Shuffle/repeat/queue are not stored. The startup scan rereads all tags (no mtime check, its time not measured).
  - Note (format): postcard is not self-describing and there is no migration: if `VERSION` increases, the old library and volume become `.bak` (folders and `added` are lost). If `Track` or `LibraryFile` changes after real use, a v1 reader must be written; 13 should not put cover data into `Track`.

- [x] **13. Cover art cache**
  - Read: `library/`, `api.rs`, `TECH.md`
  - Work: extraction from tags, downscaling, bounded cache
  - Done when: tests pass, the cache limit is not exceeded
  - Note: `library/covers.rs` (separate thread, `cache/covers/`, 320 px square JPEG, 64 MB LRU), the `image` crate was added; rules in `ARCHITECTURE.md` §3. 104 tests and `clippy -D warnings` are clean on Windows and in WSL. Only the picture in the tag is read (no `folder.jpg`); not tried with real music.
  - Note (14/17): the cpui `jpeg` feature must be enabled in `musiq-app` (`Bitmap::from_jpeg`). A decoded cover is ~410 KB: the UI should keep only the visible ones; if the path in `Event::Cover` does not open, `LoadCover` should be sent again. Cache `Bitmap`s by path, not by `TrackId`: the tracks of an album share one file.

- [x] **14. UI frame and common states**
  - Read: `docs/pages.md` (frame), `DESIGN.md`, `musiq-app/src/`
  - Work: Sidebar, Search field, PlayerBar, empty/scan/error states
  - Done when: the application opens and the states in the specification are visible
  - Note: `state.rs` (event → UI state) and `view/` are ready; 18 UI tests (+1 ignored) pass on Windows and in WSL, `clippy -D warnings` clean, a real window opens, CPU 0 when empty. States were rendered to PNG with `view/shots.rs` and checked by eye (`MUSIQ_SHOTS=<folder> cargo test -p musiq-app shots -- --ignored`). The file argument was removed: playing a track from the UI is not possible until task 15. Difference from the mockup: icons are cpui's line set (filled in the mockup), the album disc is drawn on a canvas; in the nested folder notice the path is on its own line (a long path did not wrap).
  - Note (15–20): pages in `view/page.rs` are only headings; use `view/widgets.rs::pressable` for buttons/rows (focus, Enter/Space, focus cleared after click), interaction tests in `view/tests.rs`. The cover cache is for the playing track only for now (`state::Cover`); lists need a path-based cache. Real folder picking and scanning from the UI was not tried by hand (16). The Folders page has no "Add folder" yet.

- [x] **15. All songs** — Read: `docs/pages.md`, `musiq-app/src/`. Track row 48 px. Done when: 10,000 rows scroll smoothly, double click plays
  - Note: "All songs" is on the cpui `table` (`view/tracks.rs`, `songs.rs`, `thumbs.rs`, `collate.rs`). 10,000 tracks, real covers, 125% scale: frame median 4–7 ms, p95 ≤ 9 ms (offscreen; `ten_thousand` test). Scrolling and double click were checked only offscreen, not by hand with a real library. Tests and clippy are clean on Windows and in WSL.
  - Note (beyond the plan): gradients took ~25 ms every frame; now `view/backdrop.rs` computes them as a bitmap (it repeats the panel layout). The selected row is not the `selected` token (~9%) but `foreground` 14%; cpui keys rows by index, not `TrackId`. The equalizer reads the OS animation setting only on Windows.
  - Note (16–20): do the new layout and visual check with `MUSIQ_SCALE=1.25` too (there was a bug invisible at 100%). cpui `alpha(x)` replaces the transparency: in `table_theme` `muted` is opaque; the hover of cpui's built-in widgets must be checked too (the "Try again" button of §9 was not checked). During a scan, if the selected row is off screen, each library batch jumps to it for one frame and back (cpui scrolls inside the table). Recomputing the background (on window resize) takes 8–17 ms.
- [x] **16. Folders** — Read: `docs/pages.md`, `musiq-app/src/`. Folder picker dialog. Done when: add, remove and scan progress work
  - Note (maintainer decision): the folder picker dialog should open in the OS Music folder (`dirs::audio_dir()` → the `directory` field of `FileDialog`); including the empty library button (`view/page.rs`). It is not added to the library by itself.
  - Note: `view/folders.rs` (list, rescan, removal confirmation, dialog opening in the Music folder; `dirs` is now in app too, `danger_hover/active` in `theme.rs`). Checked in a real window on Windows: add, scan progress (21,000 files), rescan, removal; tests and clippy are clean on Windows and in WSL.
  - Note (17–20): in tests the click coordinate must land on the same button on Windows and Linux (font size differs, rows shift). Beyond the plan, not fixed: the window opens at a position where its bottom (PlayerBar) goes off screen; the 1280×800 size fits at 125%, the problem is the position.
  - Note (dialog): on Windows the cpui "Browse For Folder" window opens with Music selected, but the list is scrolled so that the selection is not visible; an immediate OK would add the whole Music folder.
- [x] **17. Albums + detail** — Read: `docs/pages.md`, `musiq-app/src/`. Done when: grid, covers, playing an album work
- [x] **18. Artists + detail** — Read: `docs/pages.md`, `musiq-app/src/`. Done when: the list and the artist's tracks work
- [x] **19. Search results** — Read: `docs/pages.md`, `musiq-app/src/`. Done when: it finds by title, artist, album (including `ə, ı, İ`, with a test)
- [x] **20. Home page** — Read: `docs/pages.md`, `musiq-app/src/`. Done when: recently added albums are shown
  - Note (17–20 together): `index.rs` (album, artist, search; once per `Event::Library`), `nav.rs` (detail, "back" history), `view/browse.rs` (Home, Albums, Artists, details, results: one virtual `list` of mixed rows). Card covers have a separate `Thumbs` (256 px, 96 entries). In a Stack the canvas must be declared after the content, otherwise it captures the text click. A track without a disc tag counts as disc 1 on the album page. 10,000 tracks: index 27 ms, frame median ≤ 3 ms. 44 UI tests and light/dark/800×500/125% screenshots were checked; a manual test with real music is in 23.

- [x] **21. Media keys**
  - Note (from 10): cpui does not call `ui()` while minimized: media keys should call `Core::send` directly from their own thread, and metadata updates should not depend on `ui()` either.
  - Read: `TECH.md`, `musiq-app/src/`
  - Work: souvlaki: Windows (HWND), macOS (Now Playing), Linux (MPRIS)
  - Done when: the keys work on Windows (the maintainer confirms), the Linux build passes
  - Note: `media.rs` is ready. Title/artist/album/cover appear in Windows SMTC, play/pause/next/prev work even while minimized; the Linux build and tests pass. The maintainer confirmed on Windows (2026-12-29). MPRIS and macOS Now Playing were not checked live.

- [~] **22. CI and macOS check**
  - Read: `TECH.md`, `Cargo.toml`
  - Work: GitHub Actions (Windows, Linux, macOS). **Get the maintainer's permission before creating a GitHub repo and pushing**
  - Done when: build and tests are green on all three OSes
  - Note: `.github/workflows/ci.yml` and `release.yml` are written but have never run: creating a repo and pushing need the maintainer's permission. Neither build nor test was done for macOS.

- [x] **23. Final check**
  - Read: `TECH.md`, `DESIGN.md`, `docs/pages.md`
  - Work: tests, audio output, RAM/CPU, light/dark theme; state clearly what was not checked by hand on macOS
  - Done when: the results are in the "Verification" section at the end of this file
  - Note: the results are below, in the "Verification" section. Fixed: the window opened off screen (now centered, fits the screen); a decoder panic on a broken file stopped the audio (now counted as a file error).

- [~] **24. Release packages**
  - Read: `TECH.md`, `.github/workflows/`
  - Work: Windows installer, macOS `.app` (the signing certificate is asked from the maintainer), Linux AppImage
  - Done when: the packages build and the Windows package installs and opens
  - Note: the Windows installer (3.3 MB) was installed, opened, uninstalled; the Linux AppImage (9.6 MB) was built and opened in WSLg (requires glibc 2.43). The macOS script is written but not run. Remaining: the macOS build and the **signing certificate (from the maintainer)**.

- [x] **25. Single click, own window frame, Settings** (maintainer decision, 2026-12-29)
  - Note: `view/titlebar.rs`, `view/settings.rs`, `prefs.rs`. 52 UI + 106 core tests pass on Windows and in WSL, `clippy -D warnings` clean. In a real Windows window (with a separate data folder): drag, maximize on double click, restore, resize from the edge, minimize, close, stored theme. Snap Layouts, and window behavior on Linux and macOS, were not checked live.

- [x] **26. Crossfade** (maintainer decision, 2026-12-29)
  - Decision: only when a track ends by itself; `Next`/`Prev`/seek cut immediately. Off by default (0/3/6/9/12 s), equal-power.
  - [x] Decoder: hold the tail of the track and mix it with the start of the next (single ring)
  - [x] Controller: `Ending` → next track; the callback resets the clock by the marker
  - [x] Settings + `ui.conf`, documentation
  - [x] Tests and clippy (Windows, WSL)
  - Note: 118 core + 52 UI tests and `clippy -D warnings` are clean on Windows and in WSL; on a real Windows device (volume 0) two tracks played with a 1 s crossfade. The maintainer listened to the transition in a real window and confirmed. Consecutive tracks of an album are also crossfaded.

- [x] **27. Gapless** (maintainer decision, 2026-12-29)
  - Note: there is a switch in Settings (on by default, at the maintainer's request); crossfade takes precedence if on (`ARCHITECTURE.md` §5). 123 core + 52 UI tests and `clippy -D warnings` are clean on Windows and in WSL; the trimming is exact on 4 real LAME MP3s. Elst-only M4A is not trimmed. The maintainer confirmed on Windows (2026-12-29).

- [x] **28. Resume where you left off** — queue, position, shuffle, repeat in `session.bin`; restored paused at startup (maintainer decision, 2026-12-29)
- [x] **29. Keyboard shortcuts** — next/previous, volume, seek, mute, shuffle, repeat
- [x] **30. ReplayGain** — read from tags (Off / Track / Album, default Off)
  - Note (28–30): 129 core + 56 UI tests and `clippy -D warnings` are clean on Windows and in WSL. Close-and-reopen with the real core (temporary data folder) and writing `session.bin` on window close were checked. The local test music had no ReplayGain-tagged files. The maintainer confirmed 28 (2026-12-29). 29: Ctrl+↑/↓ did not work when a clicked list had focus (the table captured the keys); fixed (`shortcuts::take_volume`), the rest confirmed. 29 confirmed by the maintainer (2026-12-30). 30 confirmed by the maintainer (2026-12-30).

- [~] **31. Loudness measurement** — untagged files in the background, `loudness.bin` (maintainer decision, 2026-12-29)
  - Note: 137 core + 56 UI tests and `clippy -D warnings` are clean on Windows and in WSL. Release: 4 real files (649 s) were measured in 1.8 s (~0.45 s/track, 10,000 tracks ≈ 75 min, one core), playback did not stutter. Remaining: **the maintainer must confirm by ear**.

- [x] **32. Right-click menu and queue screen** — Play / Play next / Add to queue / go to album and artist / show in folder; "Queue" page (maintainer decision, 2026-12-29)
  - Note: 142 core + 59 UI tests and `clippy -D warnings` clean (Windows, WSL). The menu is cpui `context_menu`; an open menu captures the keyboard (`menu_was_open`). "Show in folder" was not checked automatically. The maintainer confirmed on Windows (2026-12-29).
- [x] **33. Playlists and favorites** — `playlists.bin` (by path), M3U import
  - Note: create, rename, delete, add, remove, reorder, heart button, M3U import; tests pass. Tree: `playlists.rs`, `view/playlists.rs`. The maintainer confirmed (2026-12-30).
- [x] **34. Automatic folder watching** — `notify`, quiet-period wait, the existing scan path
  - Note: in release with 10,000 files: rescan after adding one file ~0.6 s (+2.5 s quiet period; small files that are in the cache, the first scan of the same files took 73 s). macOS not checked. 149 core + 69 UI tests on Windows and in WSL. The maintainer confirmed (2026-12-30).

- [x] **35. Single instance** (maintainer decision, 2026-12-29)
  - Read: `musiq-app/src/main.rs`, `app.rs`, `ARCHITECTURE.md` §2 and §4
  - Work: on a second launch the new process hands its arguments to the running instance and exits; the existing window (even if minimized) comes to the front
  - Done when: on Windows a second launch does not create a new window (the maintainer confirms); the Linux build and tests pass
  - Note: `cpui-desktop` `SingleInstance` (`main.rs`, `App::update`); 149 core + 69 UI tests and `clippy -D warnings` on Windows and in WSL, `fmt` clean on Windows. With a real `.exe` on Windows: in normal, minimized and maximized state a second launch exits with code 0 and the window comes to the front (maximized is kept), no process remains after closing, and of two simultaneous launches one remains. In WSLg the second launch exits; bringing the window to the front on Linux, and macOS altogether, were not checked. The maintainer confirmed on Windows (2026-12-29).
  - Note (36): the arguments already arrive via `Activation::args()` / `cwd()`, not used yet.

- [x] **36. "Open with"** (maintainer decision, 2026-12-29; after 35)
  - Read: `api.rs`, `controller.rs`, `library/`, `packaging/`, `docs/pages.md`
  - Decision (maintainer, 2026-12-29): a file that is not in the library is played **temporarily** and not added to the library. Right now `PlayFrom` only accepts `TrackId`s from the library; this must be extended in core
  - Work: file path arguments; "Open with" registration for MP3/FLAC/M4A/AAC in the Windows installer (the default player is not forcibly changed, the registration is removed on uninstall); Linux `.desktop` `MimeType`; macOS document types
  - Done when: tests pass; on Windows a file opened from Explorer plays, in the same window if the application is already open (the maintainer confirms); what is not checked on macOS is stated clearly
  - Note: `Command::OpenFiles`, the temporary list of `Library`, NSIS registrations, Linux `.desktop` `MimeType`. 156 core + 70 UI tests and `clippy -D warnings` are clean on Windows and in WSL. With a real `.exe` on Windows (volume 0): cold start, opening while open and minimized, a path with `ə/ş` and spaces, a broken file, several simultaneous opens; the installer writes the registrations and removes them on uninstall. "Open with" from Explorer, the `.desktop` association on Linux and playing a raw `.aac` (ADTS) file were not checked (the installer registers `.aac` too). The maintainer confirmed on Windows (2026-12-29).
  - **macOS not done:** Finder passes a file not as an argument but as an Apple event; cpui 0.4.3 / winit does not receive it. Document types were not added (it would offer MusiQ and open nothing).

- [x] **37. Additional formats: OGG Vorbis, WAV, AIFF, ALAC** (maintainer decision, 2026-12-29)
  - Read: `TECH.md`, `library/scan.rs`, `audio/decoder.rs`, `packaging/`
  - Work: symphonia features, scan extensions, tags, "Open with" registrations in `packaging/`; generate sample files yourself
  - Done when: a scan and decode test passes for every format; the **maintainer** confirms real files by ear on Windows
  - Note: symphonia `aiff`, `alac`, `ogg`, `pcm`, `vorbis`, `wav`; decode, seek, gapless and tag tests for each format (`testing.rs`; WAV/AIFF are created in the test). `clippy -D warnings` and tests are clean on Windows and in WSL; OGG, ALAC, 24-bit mono WAV played without errors on a real Windows device (volume 0). The ID3 ReplayGain tag in WAV is not read (the measured value is applied). Opus inside `.ogg` landed in the library but did not play (resolved in 38). The maintainer confirmed on Windows (2026-12-29).

- [x] **38. Opus** (maintainer decision, 2026-12-29; after 37)
  - Read: `TECH.md` "Limitations", `ARCHITECTURE.md` §9, `audio/decoder.rs`
  - Work: symphonia does not read Opus: a libopus adapter. **Agree the choice of a new C dependency with the maintainer first**
  - Done when: scan, seek and decode tests pass on Windows and in WSL; the maintainer confirms
  - Note: the maintainer chose pure Rust: `symphonia-opus` 0.1.3 (no C dependency). The Ogg demuxer does not trim pre-skip and the decoder ignores packet trim: the `delay`/`end` mechanism from M4A is used; 80 ms pre-roll on seek. On music (64, 128 kbps) and speech (12–24 kbps) samples the output is identical to libopus (>135 dB SNR, length to the frame). `R128_*` tags are read. Tests and `clippy` are clean on Windows and in WSL. The maintainer confirmed on Windows (2026-12-29).

- [x] **39. `folder.jpg` / `cover.jpg`** (maintainer decision, 2026-12-29)
  - Read: `library/covers.rs`, `ARCHITECTURE.md` §3
  - Work: if the tag has no picture, use `folder.jpg` / `cover.jpg` / `.png` in the file's folder; the cache limit stays
  - Done when: tests pass; the maintainer confirms
  - Note: if the tag has no working picture, `folder.jpg`, `cover.jpg`, `folder.png`, `cover.png` (case-insensitive, at most 32 MB); the watcher also sees these names, so a picture added while the application is open appears. In a folder with mixed tracks one picture applies to all of them without a tag. Tests and `clippy` are clean on Windows and in WSL. The maintainer confirmed on Windows (2026-12-29).

- [x] **40. Audio output device selection** (maintainer decision, 2026-12-29)
  - Read: `ARCHITECTURE.md` §4–5, `audio/output.rs`, `docs/pages.md` §9 and §19
  - Work: a device list in Settings, including "System default"; the choice is stored; the §9 behavior when the device is lost
  - Done when: tests pass; the maintainer confirms changing the device during playback on Windows
  - Note: an "Audio output" list in Settings, the choice in `ui.conf`. If the selected device is missing there is no fallback to the default (§9). Tests and `clippy` are clean on Windows and in WSL; on a real device (volume 0) switching by id kept the position, a non-existent id gave pause + error. The test machine has one output device; device switching on Linux/macOS was not checked. There is also a headphones button on the PlayerBar: a device can be picked from the popover (maintainer decision, 2026-12-29). The maintainer confirmed (2026-12-30).

- [x] **41. Equalizer** (maintainer decision, 2026-12-29)
  - Read: `ARCHITECTURE.md` §5, `audio/`, `docs/pages.md` §19
  - Work: a 10-band EQ, presets, an on/off switch (off by default); processing on the decoder thread, not in the callback
  - Done when: the frequency response is verified by a test; CPU cost measured; the maintainer confirms by ear
  - Note: `audio/equalizer.rs`, a switch in Settings, 8 presets and 10 sliders. The frequency response is verified by a test at 44.1 / 48 / 192 kHz (±0.2 dB at the center). CPU (release, stereo, all bands): 0.19% of one core (48 kHz), 0.76% (192 kHz). Tests and `clippy` are clean on Windows and in WSL. The maintainer confirmed by ear on Windows (2026-12-29).

- [x] **42. Genre and year** (maintainer decision, 2026-12-29)
  - Read: `library/store.rs`, `api.rs`, `library/scan.rs`, `docs/pages.md` §10–§18
  - Work: **first a migration for `library.bin` that reads the old format** (otherwise folders and `added` are lost), then reading the tags, sorting by year and a genre view
  - Done when: the migration test from the old file passes; the maintainer confirms
  - Note: `library.bin` is format 2, format 1 is read and converted (Windows and Linux samples `tests/fixtures/library-v1-*.bin`; a copy of a real library was also read). "Genres" page, "Year" column, year in the album header (`docs/pages.md` §24). 186 core + 80 UI tests and `clippy -D warnings` are clean on Windows and in WSL; with light/dark, 800×500, 125% screenshots. An old installed version cannot read the new `library.bin` (it becomes `.bak`). The maintainer confirmed on Windows (2026-12-29).

- [x] **43. Play count** (maintainer decision, 2026-12-29)
  - Read: `controller.rs`, `library/store.rs`, `docs/pages.md`
  - Work: listen count and last listen time (in a separate file, by path); a "Most played" view
  - Done when: the counting rule is verified by a test; the maintainer confirms
  - Note: `plays.rs`, `plays.bin`; "Most played" in "Playlists" (`docs/pages.md` §25). The rule tests and gapless and crossfade tests with a real decoder + callback pass on Windows and in WSL. The maintainer confirmed on Windows (2026-12-29).

- [x] **44. Recently played** (maintainer decision, 2026-12-29)
  - Read: `crates/musiq-core/src/plays.rs`, `api.rs`, `view/playlists.rs`, `docs/pages.md` §22 and §25
  - Work: in "Playlists" a "Recently played" row and page next to "Most played" (newest to oldest, at most 100 tracks); the last listen time already stored in `plays.bin` is used, the counting rule does not change
  - Done when: the ordering is verified by a test, the empty state has text; the maintainer confirms
  - Note: a "Recently played" row and page in "Playlists"; `Plays::recent`, `Event::RecentlyPlayed`, `plays.bin` unchanged (`docs/pages.md` §25). 191 core + 89 UI tests and `clippy -D warnings` are clean on Windows and in WSL; screenshots at 100% and 125%. Selection on the open page is by row number: when the list is reordered it may move to another track (the same in "Most played"). The maintainer confirmed on Windows (2026-12-29).

- [x] **45. M3U export** (maintainer decision, 2026-12-29)
  - Read: `crates/musiq-core/src/playlists.rs`, `api.rs`, `view/playlists.rs`, `docs/pages.md` §22
  - Work: "Export M3U" on a playlist page (including "Favorites"): UTF-8 `.m3u8`, save dialog; paths of tracks not found in the library are written too
  - Done when: the exported file is read back with the existing import (test; including a path with `ə/ş` and spaces); the maintainer confirms
  - Note: `Command::ExportPlaylist` → `Event::Exported`; a button on the playlist and "Favorites" pages, a save dialog (name from the playlist, `docs/pages.md` §22). The write-and-read-back test and an export test with the real core, and `clippy -D warnings`, pass on Windows and in WSL. `.m3u8` is added to a name without an extension, an existing file is not overwritten. The button is on the playlist's own page (not in the list) and is not shown for an empty playlist. The maintainer confirmed export and re-import on Windows (2026-12-29).

- [x] **46. Sleep timer and "stop after this track"** (maintainer decision, 2026-12-29)
  - Read: `controller.rs`, `api.rs`, `view/player_bar.rs`, `ARCHITECTURE.md` §3 and §5
  - Work: a timer (15 / 30 / 45 / 60 min, off) and "stop when the current track ends"; pause when the time is up; the next track must not be heard even with gapless and crossfade on; the choice is not stored
  - Done when: both rules are verified by tests with a fake clock/output (including gapless and crossfade); the maintainer confirms
  - Note: `Command::SetSleep(Sleep)` (Off / After / EndOfTrack), a moon button and popover on the PlayerBar. 203 core + 92 UI tests and `clippy -D warnings` are clean on Windows and in WSL; gapless and crossfade checked with a real decoder + callback. Beyond the plan: to make room for the right column, the PlayerBar columns changed (`COMPACT` 1210, `NARROW` 920). The maintainer confirmed on Windows (2026-12-29).

- [x] **47. Tag editor** (maintainer decision, 2026-12-29)
  - Read: `library/scan.rs`, `library/details.rs`, `watcher.rs`, `controller.rs`, `view/menu.rs`, `docs/pages.md`
  - Work: **first** agree the scope (one track / several tracks, cover art) with the maintainer and show a mockup; then edit title, artist, album artist, album, genre, year, disc and track number from the track menu and write them to the file with `lofty`
  - Attention: the user's files are modified: a failed write must not damage the file; writing to the playing track (Windows file lock) must be checked separately; `TrackId`, `added`, playlists and play counts must survive
  - Done when: a write-read test passes for every supported format (if a format is not written, state it clearly); the maintainer confirms on copied files
  - Decision (maintainer, 2026-12-30): single track + album (from the album menu); no cover art in the first version
  - [x] Only changed fields are written; a full parse (the `read_cover_art(false)` option of `read_tags` is not used when writing): cover art, lyrics, ReplayGain and unrecognized fields must be kept (test)
  - [x] The tag that was read is modified (`primary_tag`, else `first_tag`); writing `.aac`, `.wav`, `.aiff`, `.opus` is verified by test
  - [x] Not written in place: a copy with a non-audio extension in the same folder → tag → read back and verify → rename; on failure the original is untouched and the error is clear
  - [x] Rename checked on Windows for a playing track and a track opened ahead for gapless
  - [x] The library is updated with `upsert` (`id`, `added` kept); the scan must not consider the file missing in between; since mtime changes, loudness is measured again
  - [x] A temporary (guest) track has no menu item; tests only on generated or copied files
  - Note: `library/tags.rs`, `view/tags.rs`, `tag_form.rs`, `docs/pages.md` §27. 215 core (214 in WSL: one is Windows-only) + 96 UI tests on Windows and in WSL, `clippy -D warnings` clean; 9 fixtures (MP3, FLAC, AAC/ALAC M4A, OGG, Opus, WAV, AIFF, ADTS AAC) pass the write-read test; on copies of real MP3 files the cover, the tag's own fields and the duration are preserved (only the text encoding may change from Latin-1 to UTF-16); screenshots at 100% and 125%. Not checked: macOS. The maintainer confirmed on Windows (2026-12-30).

## Verification (2026-12-29)

| What | Result |
|---|---|
| Tests, Windows (stable 1.99.1) | 46 UI + 106 core passed; `fmt`, `clippy -D warnings` clean |
| Tests, Linux (WSL Ubuntu, nightly) | 46 UI + 106 core passed; `clippy -D warnings` clean |
| Audio output, Windows | playback advanced on a real WASAPI device at volume 0; **not heard by ear** |
| Audio output, Linux | not checked on a real device |
| Memory / CPU (release, 3 tracks) | playing 21 MB private, 1.7% of one core (screen was locked, CPU may be higher with the screen on); pause 15 MB, 0.5%; minimized 15 MB, 0.6% |
| 10,000 tracks | index 27 ms, search 0.2 ms, frame median ≤ 3 ms (first frame ~31 ms) |
| macOS (`aarch64-apple-darwin` from Windows) | only `clippy` type-check clean; no link, test or run |
| Light/dark theme, 800×500, 125% | checked with offscreen screenshots |
| Real window (Windows) | folder scan, tags, cover, playing an album with the keyboard |

Not checked:
- Mouse clicks in a real window (the screen was locked); mouse behavior is only in the UI tests.
- Manual test with a large real music library; long playback, audio dropouts under load, device changes.
- macOS: build (link), test, media, package.
- Linux: MPRIS, file dialog, another distribution and a clean system.
- Physical media keys.

# "Open with" a single file: PlayerBar only

- [x] `main.rs`: single file → 800×120 window
- [x] In small mode the sidebar/page and background panels are not drawn
- [x] Switching to the full window (device error, notice, launch without a file, multiple selection)
- [x] The small window does not grow: buttons hidden, frame style disabled (Windows)
- [x] UI tests, offscreen screenshot, docs/pages.md §23
- [x] Real window (from the command line): single file 800×120, two files and relaunch without a file 1280×800
- [x] Check from Explorer and with the mouse (maintainer confirmed, 2026-12-30)

- [x] **42. Right panel: "Now playing"** (maintainer decision, 2026-12-29)
  - Model: Spotify "Now Playing View" (large cover, title / artist, lyrics, info, up next)
  - [x] Core: `LoadDetails` → `Event::Details` (separate thread; `library.bin` format unchanged): lyrics (`.lrc`, tag), credits, format
  - [x] UI: panel, PlayerBar button, open/closed in `ui.conf`; hidden in narrow and mini windows
  - [x] Redesign: variant C (mockup, maintainer decision): cover and title fixed, "Lyrics / About / Queue" tabs
  - Note: there is no online lyrics search (the application is offline). Tests and `clippy` are clean on Windows, redesign screenshots checked at 100% and 125% (the last small fixes at 100%); WSL not checked. ID3 `SYLT` is not read. The maintainer confirmed on Windows (2026-12-30).
  - Done when: tests and `clippy` are clean, screenshots checked; the maintainer confirms

## Redesign: 3 variants (mockup)

- [x] Variants A (Glass), B (Notebook), C (Stage) as mockups: all pages, components, dialogs (maintainer decision, 2026-12-30). The first B ("Notebook") was not liked; the new B = the look of A + a C-type left sidebar + a C-design player at the bottom
- [ ] The maintainer chooses component by component
- [ ] The chosen ones are moved into code (`DESIGN.md`, `docs/pages.md` are updated; the chosen font must be embedded in the application)

## Applying variant B (2026-12-30)

- [x] Onest font, B colors, corners, dialog shape
- [x] 84 px left strip, capsule PlayerBar, mini window
- [x] "Now playing" panel, round "Play", "Shuffle", one-row headers, Settings rows
- [x] Click coordinates in tests adapted to the new layout (assertions unchanged)
- [x] fmt, clippy -D warnings, `cargo test --workspace`; `shots` screenshots checked by eye
- [x] DESIGN.md, docs/pages.md

Notes:
- At 800×500, the audio device notice + empty state together clip ~10 px off the bottom of the PlayerBar. It was like that before the design too and was not touched.
- The cpui table gives no row background: the light `accent` background of the playing row exists only in our own rows (details and lists).
- A new test was added for "Shuffle".
- [x] Maintainer review: some pages were incomplete; each B board was compared side by side with the application and the differences were fixed.
- Remaining difference: "All songs" is a cpui table; it has no line under the header and no background for the playing row.
- [x] Cover art: borders inside the picture (white/black strips) are cropped, then a center square (object-cover). `covers.rs::trim`, cache VERSION 4.

## Deleting songs (2026-12-30)

- [x] Core: `DeleteTracks` → OS trash (`trash` crate, separate thread), `Event::Deleted`
- [x] UI: "Delete from computer…" in the track and album menus, confirmation dialog, error notice
- [x] When the playing track is deleted it moves to the next one and the queue stays (maintainer decision)
- [x] Tests (100 UI + 229 core), fmt, clippy -D warnings (Windows); moving an open file to the Recycle Bin was checked for real
- [ ] Check in a real window (maintainer); Linux/macOS not checked

Note: `real_scan_events_end_ready_without_a_scan_line` was flaky (5/6, then 1/6 tracks on macOS CI): the end of a scan sent the folder status before the library. Fixed 2026-12-31.

## Download from a link (2026-12-31)

- [x] Mockups (3 variants); maintainer chose "B, preview first"
- [x] Maintainer decisions: MusiQ installs `yt-dlp` itself; original M4A / MP3 only, no `ffmpeg`
- [x] Core `download/`, UI page, 21 languages, docs, packaging (`curl`, snap `network`)
- [x] Network tests (`cargo test -p musiq-core real_download -- --ignored`): install, look-up, download, cancel, library (Windows)
- [ ] Check in a real window (maintainer); Linux, macOS and the snap not checked
