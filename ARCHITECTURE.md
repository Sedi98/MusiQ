# MusiQ: architecture pattern

Status: **approved**. Last updated: 2026-12-28.

## 1. Pattern: one-way flow + UI-independent core

```
 UI (cpui) ──┐
             ├── Command ──> Controller ──> Event ──> UI
 Media keys ─┘               (sole owner of state)
                              │        │
                           Decoder   Scanner
                              │
                         SPSC ring ──> cpal callback ──> sound card
```

Rules:

- Only the **controller** changes state. The UI sends a `Command` and receives the result as an `Event`.
- The UI keeps a copy of the state and draws the screen from it.
- There is no player state shared between threads behind a `Mutex`, only channels and atomics.

## 2. Crate boundary

```
MusiQ/
  Cargo.toml            # workspace
  crates/
    musiq-core/         # audio, library, queue; NO cpui dependency
    musiq-app/          # cpui UI, souvlaki, main
```

The choice of cpui is provisional, so the compiler must guard the boundary. If we move to GPUI, only `musiq-app` will change. `musiq-core` does not know `cpui::Waker`; it takes a generic notify function:

```rust
pub type Notify = Arc<dyn Fn() + Send + Sync>;
```

Modules:

```
musiq-core/src/
  lib.rs          # export of Notify, `start` and `Core`
  engine.rs       # start(notify) -> (Core, Receiver<Event>); controller thread loop
  api.rs          # Command, Event, PlayerSnapshot, TrackId
  controller.rs   # state machine
  queue.rs        # queue, repeat, shuffle
  library/        # scanning, tags (lofty)
  audio/          # decoder (symphonia), output (cpal), ring
  download/       # yt-dlp: install, look-up, download, tag and move into the library
```

## 3. Core types

```rust
pub struct TrackId(pub u32);

pub enum Command {
    PlayFrom { tracks: Arc<[TrackId]>, index: usize },  // builds the queue and plays
    SetRepeat(Repeat),
    SetShuffle(bool),
    SetSleep(Sleep),                                     // timer, or stop when the track ends
    Toggle,
    Play,                                                // OS media keys: idempotent
    Pause,
    Stop,
    Next,
    Prev,
    Seek(Duration),
    SetVolume(f32),
    ScanFolder(PathBuf),
    RemoveFolder(PathBuf),
    LoadCover(TrackId),                                  // visible covers only
    LoadDetails(TrackId),                                // right panel: lyrics, credits, format
    EditTags { tracks: Arc<[TrackId]>, edit: TagEdit },  // writes to the file; reply: Event::TagsEdited
    DeleteTracks(Arc<[TrackId]>), // to the OS trash; reply: Event::Deleted
    SetOutputDevice(Option<String>),                     // None = system default
    ListOutputDevices,
    SetEqualizer(Option<[i8; 10]>),                      // dB for EQ_BANDS; None = off
    CheckUpdate,                                         // replies: Event::Update
    InstallUpdate,                                       // downloads and verifies the new release
}

pub enum Repeat { Off, All, One }

pub enum Sleep { Off, After(Duration), EndOfTrack }

pub enum PlaybackState { Stopped, Loading, Playing, Paused }

pub struct PlayerSnapshot {
    pub state: PlaybackState,
    pub track: Option<TrackId>,
    pub duration: Duration,
    pub volume: f32,
    pub repeat: Repeat,
    pub shuffle: bool,
    pub sleep: Sleep,
    pub position: Arc<PositionClock>,   // atomic, read without sending events
}

pub enum Event {
    Player(PlayerSnapshot),
    Library(Arc<Library>),              // the list is not cloned; sent once even if empty
    Folders(Arc<[Folder]>),             // folders, status, scan progress; before the first Library
    Cover { track: TrackId, path: Option<Arc<Path>> },
    Details { track: TrackId, details: Arc<Details> },
    OutputDevices(Arc<[OutputDevice]>),                  // { id, name }
    MostPlayed(Arc<[(TrackId, u32)]>),                   // (track, count), most to least
    RecentlyPlayed(Arc<[TrackId]>),                      // last listened first
    Error(PlayerError),
    Update(Update),                                      // new version of MusiQ: state of the update
}
```

Full types: `crates/musiq-core/src/api.rs`.

**Temporary tracks** ("Open with"): `OpenFiles(paths)`, with tags read on a separate thread. A file that is in the library plays under its own `id`. The rest go neither into the catalog nor to disk: they are in a separate list of `Library` (`track` finds them, `tracks` does not list them), and their `id`s count down from `u32::MAX`. They cannot be added to Favorites or a playlist; if the current track is temporary, `session.bin` is not written (the previous session is kept). The queue is replaced; if less than 1 s has passed since the previous open, the files are appended (Explorer starts a separate process for each file).

Queue editing: `PlayNext`, `Enqueue`, `JumpTo`, `RemoveFromQueue`, `MoveInQueue`, `ClearUpcoming`. The position-based ones carry `(position, TrackId)` and are dropped if they do not match. When the order changes, `Event::Queue` is sent (in playback order, after `Player`) and the session is written. After a `Join`, the joined track is already the current one, and edits apply to the tracks after it.

During a scan, `Library` is not sent after every batch but sparsely (for example once a second) and once at the end, otherwise the library would be copied many times over.

Scan rules (`library/`):

- `Catalog` (folders, tracks, `TrackId`s) lives on the controller thread; the scanner only walks and reads tags, processing folders in turn. Each scan has a number and a cancel flag: a report with an old number is ignored.
- On a rescan the old tracks stay until the scan finishes, then the ones not found are removed. The `id` and `added` of the same path do not change. Tracks under an unreadable subfolder or file are not removed; if the folder itself cannot be opened, all of them stay (`Unreadable`).
- Paths are normalized with `std::path::absolute` and compared by components; on Windows, case is ignored.
- `._*` (macOS metadata) files and folder symlinks are skipped. Extensions: `mp3`, `flac`, `m4a` (AAC and ALAC), `aac`, `ogg` (Vorbis or Opus), `opus`, `wav`, `aif`, `aiff`.

On-disk storage (`library/store.rs`):

- A third file, `session.bin` (data folder): the queue (in shuffle order), position, path of the current track. Written on close, 1 s after the queue / state changes, and every 30 s during playback. Restored paused at startup; the device is not opened until `Toggle`; if the path does not match or the file cannot be read, it is discarded (the library keeps being written).
- A fifth file, `playlists.bin`: playlists and "Favorites" (`id = 0`), with tracks stored **by path**. A path that is not in the library stays in the file and is not shown. This is user data: if it cannot be read, only its writing is blocked; if it is corrupted, it becomes `.bak`. M3U is read on a separate thread (UTF-8/16 BOM, otherwise UTF-8 or Windows-1254).
- A fourth file, `loudness.bin`: measured loudness (a cache; if unreadable it is measured again).
- A sixth file, `plays.bin`: (path key, count, last listen). User data (protected like `playlists.bin`); paths that leave the library are not removed. Written on every count.
- **The format number belongs to each file.** `library.bin` is 2 (`genre`, `year` added to `Track`); format 1 is read and converted (`store::v1`), and the rescan at startup fills the empty fields. The other files are 1. An old application cannot read format 2 (it turns it into `.bak`).
- Two files, postcard format, with the format number in the header: `library.bin` (folders, tracks, `next_id`; local data folder) and `settings.bin` (volume; configuration folder). No database is used: 10,000 tracks are read and written whole (`TECH.md`).
- `Dirs` provides the folders to `start`; `None` = nothing is stored.
- The library is written when a folder is added or removed and when a scan finishes; the volume when it has not changed for 500 ms. The rest on close (when `Core` is dropped, the controller thread is awaited). Writing is done with a temporary file + rename.
- A file that cannot be parsed or has an unknown format is renamed to `.bak`, and the application starts empty. If the file cannot be read (I/O error) or cannot be set aside, it is left alone and nothing is written in that session.
- **Watching** (`watcher.rs`, `musiq-watcher` thread, `notify`): changes to audio, folder images and `.lrc` are considered, `Access` events are dropped; after 2.5 s of quiet in a folder, `Msg::Changed` → a normal scan. A change that arrives during a scan is repeated after the scan. Every scan is handed to the scanner by the watcher thread, after it has set up or refreshed the watch: a change is found by the scan or reported by the watch.
- At startup the saved library is sent immediately, then every folder is queued for scanning.

**Play count** (`plays.rs`): during playback `tick` accumulates the advance of the clock (a jump larger than 2 s and a position written by the controller itself are not counted). A track is counted once when the heard duration reaches half of the track (at most 4 min; 4 min if the duration is unknown). In a gapless / crossfade join, the part remaining in the ring and in the crossfade is also considered heard. A temporary track is not counted. `Event::MostPlayed` and `Event::RecentlyPlayed` (by last listen time), at most 100 tracks each.

**Tag writing** (`library/tags.rs`, `musiq-tags` thread): `EditTags` → each file is written to a copy (with the format's own tag type), read back and verified, then replaces the original by rename → `Msg::Tags` → `Catalog` is updated (`id` and `added` are kept by path), `library.bin` is written, loudness is measured again → `Event::Library`, `Event::TagsEdited`. Vorbis comments are modified directly: lofty's conversion to the generic `Tag` drops pictures that are not PNG/JPEG.

**Deletion** (`library/trash.rs`, `musiq-trash` thread): `DeleteTracks` → each file goes to the OS trash via `trash` → `Msg::Trashed` (only the ones that are actually gone) → removed from `Catalog`, `library.bin` is written → `Event::Folders`, `Event::Library`, `Event::Deleted`.

**Track details** (`library/details.rs`, `musiq-details` thread): `LoadDetails` → the file is read again → `Event::Details`. Nothing is written to `library.bin`, so the format does not change. Lyrics: `<name>.lrc` (at most 512 KB; BOM / UTF-8 / Windows-1254), otherwise the tag. Local files only, no network requests.

Cover art cache (`library/covers.rs`):

- `LoadCover` → the controller gives the track's path to the cover thread → `Event::Cover`. Every request gets a reply: `None` if there is no track, picture or cache. The newest request is handled first.
- The picture in the tag (front cover first); if the tag has none or it is broken, `folder.jpg`, `cover.jpg`, `folder.png`, `cover.png` in the track's folder (in this order, case-insensitive, at most 32 MB; searched again on every request). The picture is center-cropped to a square, shrunk to at most 320 px (never enlarged), saved as JPEG at `<cache>/covers/<hash>.jpg`. The hash is of the picture bytes: an album shares one file, and the path changes when the tag changes.
- Limit 64 MB; before writing, the least recently used (mtime) are deleted. It only touches files with its own names.

`Event` carries the full value, not a delta. That makes applying it simple and safe.

Transitions:

| From | What happens | To |
|---|---|---|
| any | `PlayFrom` | Loading |
| Stopped | `Toggle` | Loading for the current track in the queue; nothing if the queue is empty |
| Loading | decoder is ready | Playing |
| Loading | `Toggle` | Paused (does not start when ready) |
| Playing / Paused | `Toggle` | Paused / Playing |
| any | `Next` / `Prev` | Loading for the neighboring track (stays Paused if it was Paused) |
| Playing | decoder has finished **and** the ring has drained | Loading (next) or Stopped |
| Playing / Paused | `Seek` | same state |
| Stopped | `Seek` | ignored |
| Loading / Playing / Paused | file error | `Error`, skip to the next |
| any | device error | `Error`, Paused |
| Paused (after a device error) | `Toggle` | stream and ring are recreated, Playing |
| any | current track leaves the library | Stopped, queue is cleared |
| any | other tracks leave the library | same state, they are dropped from the queue |
| any | `Stop` | Stopped |
| Playing / Loading | timer expires (`Sleep::After`) | Paused; `sleep = Off`. In Paused / Stopped only `sleep = Off` |
| Playing / Loading / Paused | with `EndOfTrack`, the track ends or fails | Paused for the next track; Stopped if the queue has ended; `sleep = Off` |

At the end of the queue: `Repeat::All` wraps to the start, `Off` becomes Stopped. `Repeat::One` repeats the same track only when the track ends by itself; `Next` / `Prev` and a file error still move to the neighbor, behaving like `Off` at the edges of the queue. At the start of the queue, `Prev` (`All`) goes to the end. At the start of the queue, `Prev` (`Off`) plays the current track from the beginning.

If all tracks in a row fail, the controller stops (to avoid an infinite loop): when the number of consecutive errors reaches the queue length, `AllFailed` is sent instead of `File`. The counter is reset by a track finishing normally and by a user play command, not by the decoder's "ready" reply.

Rules that complete the table (`controller.rs`):

- `Seek` is ignored in `Loading`. If the track is still loading in `Paused`, `Seek` restarts the load from that position.
- If a device error arrives with an empty queue, the state stays `Stopped`.
- While the device is not working, `Next` / `Prev` stays `Paused` and defers loading until `Toggle`, `Seek` only changes the position, and `PlayFrom` tries to reopen the device.
- Every decoder task has a `job` number and every stream a `stream` number: replies and errors with an old number are ignored.

**Downloads** (`download/`, `musiq-downloads` thread): with the updates below, the only part that uses the network, and only on a command of the user (the update check at startup is the exception). `yt-dlp` is the file in `<data>/bin` (installed from the GitHub release with the system `curl`, SHA-256 checked against the same release) or else one on `PATH`. It gets `--ignore-config --no-playlist`, `--` before the URL, and a format list that needs no `ffmpeg` (M4A over plain HTTP, or MP3): joined HLS AAC is a broken file. Each file is written to `<cache>/downloads/<id>`, checked (a file much shorter than announced is refused), tagged, copied next to its target as `.musiq-tmp` and renamed. Cancel and exit kill the whole process tree.

**Updates of MusiQ** (`download/update.rs`, same thread): `CheckUpdate` is sent at startup and by the button in Settings; a newer version is offered in a dialog, and a failed check is silent. The latest tag comes from where `releases/latest` redirects to, the notes are the sections of that tag's `CHANGELOG.md` newer than the running version. `InstallUpdate` downloads the file and checks it against the release's `SHA256SUMS.txt`. Only a copy with `uninstall.exe` next to it (Windows installer) and an AppImage update themselves; the others open the release page. On `Update::Ready` the UI starts the installer (`/S /UPDATE`, which waits for the executable to be free and starts it again) or, for the already replaced AppImage, a shell that waits for the process to end, and then quits as usual.

## 4. Threads

| Thread | Owns | Communication |
|---|---|---|
| UI | screen state | sends `Command`, receives `Event` (from the media thread) |
| Media (`musiq-app/src/media.rs`) | souvlaki `MediaControls` | receives core events, updates the OS, forwards to the UI and wakes it |
| Controller | player state, queue, library, cpal `Stream` | single input channel: command, decoder and scanner messages |
| Decoder | open file, symphonia, ring producer | receives tasks from the controller |
| cpal callback | ring consumer | only the ring and atomics |
| Loudness | measurement (symphonia + ebur128) | gets work from the controller, returns results in batches |
| Scanner | folder walking, lofty | sends results to the controller in batches |
| Tag writing | file copy, lofty | gets paths and changes from the controller, returns the new tags |
| Downloads | download list and queue; runs `yt-dlp` / `curl` on worker threads | gets commands from the controller, sends events and the finished folder back |
| Cover | cover cache | receives requests from the controller, sends the path back |
| souvlaki callback | nothing | only sends `Command` (`Core::remote`) |
| Single instance (`cpui-desktop`) | named pipe (Windows), Unix socket (macOS, Linux) | stores the arguments of the next launch and wakes the UI |

**Single instance:** before anything else, `main` claims the name `app.musiq.player`; if the name is taken, the arguments and working directory are handed to the running instance and the process exits. The running instance reads them in `App::update` (works when minimized too) and brings the window to the front. If the instance does not respond, the application opens anyway. The name is released after `core` has finished writing its files.

The controller thread creates and keeps the `Stream`; it is not passed to another thread.

## 5. Audio path

- The ring is lock-free and bounded (for example `rtrb`, roughly 200–500 ms).
- In the callback there is no allocation, **no deallocation**, no lock, no I/O and no logging.
- Volume and pause are atomics. While paused, the callback writes silence.
- Position = seek point + frames counted by the callback.

**Discarding old audio on seek and track change:**

1. The controller sends a new task to the decoder.
2. The decoder drops the old task, stops writing to the ring, and **then** publishes the new `generation`.
3. The callback sees the new generation, drains the ring, resets the position base and frame counter, and acknowledges (atomically).
4. The decoder writes new samples only after the acknowledgment.

- The callback checks the generation **before** the pause check, otherwise a seek during pause would not be acknowledged and the decoder would hang.
- The controller also writes to `PositionClock`, so the callback changes the clock only if the value it wrote last (or the base of the new generation) is still in place. Draining changes the clock only to correct the callback's own last write with the new base; on a `Stop` generation it does not touch it at all: the position left after a device error must not be lost.
- The decoder publishes the generation on every task (`Play` and `Stop`), and waits for the acknowledgment before writing the first sample.
- Seek: `SeekMode::Accurate`, then frames before the target are dropped by packet timestamp. Seeking to the end of a track is not an error: `Ready` + `Finished`.
- The decoder's waits (acknowledgment, free space in the ring) must be interruptible by a new task or by shutdown.
- After a device error the callback does not run: no acknowledgment is awaited, and the stream and ring are recreated. A failed stream is closed immediately (`Output::close`) without waiting for `Toggle`.

**Output device:** `SetOutputDevice` closes the open stream; if it was playing (`Loading` / `Playing`), it loads from the same position on the new device, while in pause the device is not opened until `Toggle`. If the selected device does not exist, there is no fallback to the default: it is the device error in §9 (Paused). "System default" follows the OS default on Windows, while a selected device stays put. The list is read on a separate thread (every device is probed). The choice is in the UI's `ui.conf` (id + name).

**Equalizer** (off by default): 10 peaking biquads (31 Hz – 16 kHz, Q ≈ 1.41, ±12 dB), `audio/equalizer.rs`. The decoder applies it while writing from `held` to the ring: after ReplayGain, resampling and crossfade, so a track boundary does not cut the filter and a change is heard after roughly the ring length (≤ 300 ms); there is no reload. To avoid clipping, the level is lowered by the peak of the overall curve. Bands above 0.45 of the device rate are dropped. A change is applied with a 20 ms transition; when off, samples pass bit for bit. The setting is a single `AtomicU64` in `Shared`.

**Sample rate:** the decoder always outputs at the device's rate and channel count, resampling if needed. `rubato` is suggested.

**End of track:** during playback the controller checks with a short `recv_timeout` whether the ring has drained.

**Gapless** (on by default, can be turned off in Settings; crossfade takes precedence if enabled). When off, the controller answers `Ending` with `Drain` and the next track is opened after the ring drains.

- When a track ends by itself, the same path as crossfade is used (`Ending` → `Join` / `Drain`), with an empty held tail: the ring is not drained and the stream stays open.
- The resampler carries over to the next file with the same rate (no `finish`), so the filter is not cut at the boundary.
- Codec silence: in MP3, `symphonia` trims it using the LAME tag; in M4A the decoder does it itself using the `iTunSMPB` tag. FLAC has no silence.
- In MP3 / M4A without the tag, and in M4A with only `elst` (e.g. ffmpeg output), tens of milliseconds of silence remain at the boundary. Silence is not trimmed by guesswork.
- `Next` / `Prev` / `PlayFrom` / `Seek` drain the ring; they are not gapless.

**Sleep** (`Command::SetSleep`, not stored): with `EndOfTrack`, `Ending` is answered with `Drain` instead of `Join`, and the held tail is played as it is. When the ring drains, `tick` **first** silences the output, then loads the next track paused. The timer deadline is included in the controller thread's wait timeout (`due_in`), so it fires on time even while paused.

**Measurement** (`loudness.rs`, `musiq-loudness` thread): only when the mode is not "Off"; it starts when the mode is turned on and when a scan finishes, and is cancelled when turned off. EBU R128, target −18 LUFS, peak = sample peak, mono = DualMono. Measured album by album (the current track's album first); for album gain, track states are kept until the album finishes. The result is in `loudness.bin` (data folder): path + size + mtime + hash of the album members. Nothing is written to music files. Tag gain takes precedence over measured; a track's value is taken when it starts and does not change on seek.

**ReplayGain** (off by default): the decoder reads the tag from symphonia metadata and scales samples before the resampler (the ring may hold two tracks). `10^(dB/20)`, limited by `1/peak`; without a peak there is no amplification. Opus `R128_*` tags are brought to our level with +5 dB. When the mode changes, it reloads from the current position.

**Crossfade** (off by default, 3–12 s):

- Only when a track ends by itself. `Next` / `Prev` / `PlayFrom` / `Seek` switch immediately the normal way (ring drained).
- Mixed on the decoder thread: one ring, one stream. The decoder holds back the last N seconds of audio in device format instead of writing it to the ring (if the ring has room, it writes: the start is not delayed). Duration does not rely on tags: whatever is held when the file ends is the tail.
- When the file ends, `Ending` is sent (also when crossfade is off). The controller advances the queue and returns `Join` (or `Drain` if there is no next track). `Join` does not publish a generation: the ring is not drained. The new track becomes current in the UI immediately (at most the ring length, 300 ms, before it is heard).
- The curve is equal-power (sin / cos), and the sum is clipped to ±1. N is never more than half of either track.
- Clock: the decoder sets `switch_at` (number of samples written to the ring), and the callback resets the position when it gets there.
- If the joined file cannot be opened, the held tail is written as it is, then `Failed`.
- Consecutive tracks of an album are also played with a crossfade.

## 6. State split

| `musiq-core` | UI |
|---|---|
| playback, queue, library, volume | search text, selection, open page and back history, slider drag value |

## 7. cpui rules

cpui is immediate mode and `ui` may run twice in one frame ([documentation](https://cpui.io/guides/guide/)).

- At the start of `ui`, all events are applied with `events.try_iter()`.
- A `Command` is sent only from a widget result (`clicked()`, `released()`).
- Seek is sent when the drag is released (`released()`), not on every `changed()`; a keyboard change (`changed() && !pressed()`) is sent immediately. The slider keeps the sent value until the reply arrives.
- Track rows are keyed with `ui.key(track.id, …)`. A long list is drawn with a virtual list.

## 8. Repaint policy

- `notify` is called only when state changes, not for every audio buffer.
- During playback the UI updates the position with `request_repaint_after` (2–4 times a second).
- Exception: the equalizer in the playing track row (maintainer decision) requests a repaint about 10 times a second while Playing. It does not if the row is not visible, the window is minimized, or animation is disabled in the OS. Such a frame is ~0.7 ms in an offscreen measurement (~1% of one core).
- cpui draws on the CPU: full-window gradients took ~25 ms every frame. The background and panel gradients are computed as a single bitmap in `view/backdrop.rs` (again when window size, theme or device banner changes); panel positions are recomputed there: if the layout changes, that must change too.
- Nothing is requested while paused or stopped.

## 9. What we do not do

- Traits only at real points of variation: audio output (a fake output in tests) and decoder (Opus: `symphonia-opus`, `audio::CODECS`).
- No repository layer, DI or general event bus.

## 10. To be verified

- `ui` does not run while minimized (verified), so media status does not depend on the UI thread (§4).
