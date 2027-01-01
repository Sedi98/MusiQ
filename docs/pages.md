# MusiQ: page specification

Visual rules: `DESIGN.md`. `Command`, `Event`, `PlaybackState`: `ARCHITECTURE.md` §3. UI state: ARCH §6.
`§n` is a section of this document, `ARCH §n` one of `ARCHITECTURE.md`.

"Decision:" is a UX choice adopted in this document. API names are in `crates/musiq-core/src/api.rs`.

---

# Frame

## 1. Window layout

```
┌───────────────────────────────────────────────────┐
│ Title bar, 40 px: MusiQ           —  □  ✕         │
├──────────┬────────────────────────────────────────┤
│ Strip    │ Search                                 │
│ 84 px    │ Page (only this part scrolls)          │
│          │                                        │
├──────────┴────────────────────────────────────────┤
│ PlayerBar, 76 px capsule, full width              │
└───────────────────────────────────────────────────┘
```

### Content
- Decision: the OS window frame is disabled; the application draws the title bar itself (same on all OSes).
- Title bar: 40 px, without a panel, over the gradient background. On the left the icon and "MusiQ", on the right Minimize, Maximize/Restore, Close (46 × 40 px; `danger` on Close hover).
- Sidebar: left, an 84 px icon strip, glass panel.
- The window background is a gradient; the Sidebar, right column and PlayerBar are separate glass panels on top of it, 8 px from the edges and from each other (`DESIGN.md` "Glass look").
- Right column: Search at the top, the rest is the open page. No tabs.
- PlayerBar: at the bottom, full width, 76 px, capsule glass panel.
- Decision: the device error banner and the scan line appear in their own places (§9, §7); there is no separate status panel.
- Decision: minimum window size 800 × 500. When the window shrinks, only the page area narrows.

### Actions
- Resizing the window from its edges. The Sidebar width does not change and it does not hide.
- Empty area of the bar: dragging moves the window, double click maximizes/restores, right click (Windows) opens the window menu.
- On Windows 11, Snap Layouts opens over the Maximize button.
- Tab does not stop on the window buttons (Alt+F4 and OS shortcuts work).

### States
- The light and dark themes follow the OS mode by default; a fixed theme can be chosen in §19.

### `Command` / `Event`
- None, UI state (ARCH §6).

## 2. Sidebar

### Content
- In order: Home, All songs, Albums, Artists, Genres, Folders, Playlists. Each item has an icon and a short label below it ("Home", "Songs"); only the icon in a short window.
- There is no track count here; it is in the page header.
- Search is not a sidebar item (§4).
- At the bottom the scan line (§7), only during a scan, and below it "Settings" (§19).

### Actions
- Click: opens the page.

### States
- Normal (gray icon), hover (`muted`), selected (`foreground` 8% background, icon in the section color, bold label; no `accent` background).
- The selected item is the open page. On a detail page the parent section stays selected (album detail → Albums).
- When search results are open, no item is selected.

### `Command` / `Event`
- No command, UI state (ARCH §6).

## 3. Tabs

Cancelled (maintainer decision, 2a): the application has no tabs, one page and one navigation history. The section number is kept so references do not break.

## 4. Search

### Content
- An icon, a field with the text "Search songs, albums, artists" (`muted` background), and on its right the "Library" chip (`accent-soft` background).
- Decision: the chip is only a label showing the search scope; it is not clickable. v1 has no other scope.

### Actions
- Typing: search results open in place of the page and update on every change.
- Esc or clearing the text: returns to the previous page.
- Decision: Ctrl/Cmd+F focuses the field.

### States
- Empty text: there is no results page, the open page is shown.
- A sidebar click clears the search text.
- Content of the results page and matching rule: §18.

### `Command` / `Event`
- No command, UI state (ARCH §6). Search runs in the UI over the copy from `Event::Library`.

## 5. PlayerBar

### Content
- Left: round cover (`LoadCover` / `Event::Cover`), track title, artist below (`note`). Long text is cut with "…".
- Middle: shuffle, previous, 48 px round play/pause, next, repeat; then elapsed time, seek slider, total duration. In a window wider than 1000 px everything is in one row, in a narrow one and in the mini window seek is below the buttons.
- Right: sleep timer, audio output, favorite, queue, "Now playing" and volume buttons, volume slider. In a window narrower than 1210 px the slider is shortened.
- Difference from the design preview: the preview has no shuffle, repeat or cover; they were added here.
- Progress track `border_strong`, fill `accent`.
- Background: glass panel (§1), not `surface`.

### Actions

| Element | Action | `Command` |
|---|---|---|
| play/pause | click | `Toggle` |
| previous / next | click | `Prev` / `Next` |
| shuffle | click | `SetShuffle(!shuffle)` |
| repeat | click: Off → All → One → Off | `SetRepeat(..)` |
| seek | only `released()` | `Seek(..)` |
| volume | `released()` or click | `SetVolume(..)` |
| volume icon | click: mute / return to the previous volume | `SetVolume(..)` |
| audio output (headphones icon) | click: popover, "System default" and devices; closes on selection. The icon is `accent` if a device is selected | `ListOutputDevices`, `SetOutputDevice(..)` |
| sleep timer (moon icon) | click: popover, "Off" / 15 / 30 / 45 / 60 minutes / "End of this track"; closes on selection. The icon is `accent` when active | `SetSleep(..)` |

- Decision: Space plays/pauses (if the search field is not focused).
- Decision: volume is also sent only on release, per ARCH §7. If changing the volume live while dragging is wanted, that would be a departure from ARCH §7.
- Decision: the volume level before muting is UI state.
- There is no UI button for `Stop`.

### Sleep timer
- One option is active: either a timer or "End of this track". Not stored: it is off when the application starts.
- The timer runs on real time (pause does not stop it); choosing the same duration again restarts it. When the time is up, playback pauses and the option turns off; if already paused or stopped, it only turns off.
- "End of this track": the current track plays to the end (the next one is not heard, even with gapless and crossfade on), and the next track is ready, paused. At the end of the queue, a normal stop.
- The "current track" is whichever is current at the moment it ends: `Next` / `Prev` / choosing a new list do not turn it off. In a crossfade, if chosen after the UI has started showing the new track, it applies to the new track.
- The remaining time is not shown. The small (single file) window has no button.

### States

| State | play/pause | seek | rest |
|---|---|---|---|
| No track (`track = None`) | play icon, disabled | disabled, `0:00` | title and cover empty, previous/next disabled |
| Stopped, has a track | play icon | disabled (`Seek` is ignored), `0:00` | enabled |
| Loading | pause icon (click makes it Paused) | disabled, `0:00` | enabled |
| Playing | pause icon | enabled | enabled |
| Paused | play icon | enabled | enabled |

- Shuffle active: icon `accent`. Repeat All: icon `accent`. Repeat One: `accent` and a "1" badge.
- Volume, shuffle and repeat are enabled in all states.
- While seek is being dragged, the slider and elapsed time show the drag value in the UI (ARCH §6).
- During playback the position is read from `PlayerSnapshot.position` (`PositionClock`), repainting 2–4 times a second. No repaint while paused or stopped (ARCH §8).

### `Command` / `Event`
- Sends: `Toggle`, `Prev`, `Next`, `Seek`, `SetVolume`, `SetShuffle`, `SetRepeat`, `ListOutputDevices`, `SetOutputDevice`, `SetSleep`.
- Receives: `Event::Player` (`state`, `track`, `duration`, `volume`, `repeat`, `shuffle`, `sleep`, `position`), `Event::Library` for title and artist.

---

# Common states

## 6. Empty library

### Content
On Home, All songs, Albums, Artists and Search, an icon, heading, explanation and button in the center of the page area.

| State | Heading | Explanation | Button |
|---|---|---|---|
| No folder | Your library is empty | Add a folder that contains music. | Add folder |
| Scanning, no tracks yet | Scanning folder | Songs will appear as they are found. | none |
| Has a folder, no tracks found | No songs found | Add a folder with MP3, FLAC, AAC, OGG, Opus, WAV or AIFF files. | Add folder |

The Folders page's own empty state is in §17.

### Actions
- "Add folder": opens the OS folder picker (in the OS Music folder; it is not added to the library by itself). If cancelled, nothing happens.

### States
- The three states in the table. "Your library is empty" is not shown during a scan.
- As soon as the first track arrives, the normal page is shown.
- Decision: if the saved library has not yet arrived at application start, the page area stays empty (so the empty state does not flash).

### `Command` / `Event`
- Sends: `ScanFolder(path)`.
- Receives: `Event::Library`; `Event::Folders` (folder list and scan progress).

## 7. Scan

### Content
- A line at the bottom of the sidebar: "Scan" and, below it, the number of tracks found ("…" while it is still 0).
- There is no spinner or continuously animated indicator; only the number updates.

### Actions
- The whole application works during a scan: browsing, searching and playing are possible.
- Decision: v1 has no button to stop a scan.

### States
- Running: the line is visible, lists update as `Event::Library` arrives (sparsely, about once a second). Selection and scroll position are kept.
- Finished: the line disappears.
- Unreadable files are skipped during the scan; no error is shown for each.
- Decision: if the folder itself cannot be opened, a warning icon and "Failed" are shown in place of the line (`PlayerError::Folder`).
- Decision: a new folder can be picked during a scan; it is queued.

### `Command` / `Event`
- Sends: `ScanFolder(path)`.
- Receives: `Event::Library`; `Event::Folders` (scan progress and end), `Event::Error`.

## 8. File error

### Content
- A notice above the PlayerBar, bottom right: error icon, "Could not read file", "“{track name}”: skipped to the next track." Color `danger`, always with icon and heading.

### Actions
- ×: closes the notice.
- The controller skips to the next track itself; no action is required from the user.

### States
- Decision: the notice disappears after 8 seconds or with ×. A following `Event::Player` does not remove it (the next track loads immediately).
- Decision: a new error replaces the old one; notices do not stack.
- When all tracks in a row fail: state Stopped, text "No track could be played. Check the files.", dismissed only with ×.
- If the queue has ended (Repeat Off): the text does not say "skipped to the next track".

### `Command` / `Event`
- No command.
- Receives: `Event::Error` (`PlayerError::File` or `AllFailed`), followed by `Event::Player`.

## 9. Device error

### Content
- A full-width banner above the PlayerBar: error icon, "Audio device is not working", "Playback stopped. Check the device and try again.", a "Try again" button.

### Actions
- "Try again" or play/pause: `Toggle`. The controller recreates the stream and ring (ARCH §5).

### States
- The state becomes Paused, it does not skip to the next track, the track does not change.
- The banner stays until a `Playing` snapshot arrives. If the attempt fails, a new `Event::Error` arrives and the banner stays.
- Decision: playback does not start by itself when the device comes back.
- It is the same when the device selected in Settings is missing: it does not switch to another device by itself. The user connects it and tries again, or picks another (picking does not start playback by itself).

### `Command` / `Event`
- Sends: `Toggle`.
- Receives: `Event::Error` (`PlayerError::Device`), `Event::Player`.

---

# Pages

## 10. General rules

### Track row
All songs, Album detail, Artist detail and Search use the same row. Height 48 px. Columns vary by page.

- Without a tag: the file name (without extension) instead of the title, artist "Unknown artist", album "—". If the duration is unknown, "—".
- Long text is cut with "…".
- Every place that shows a cover (including the PlayerBar) sends `LoadCover` and receives `Event::Cover`.
- Decision: a single click selects the row and plays it; the second click of a double click does not restart the track. ↑/↓ changes the selection, Enter plays the selected track. There is no multi-selection.
- States: normal, hover (`muted`), selected (`selected`), playing track (bold title, `accent` equalizer in the number column). The playing track is marked in whatever list it appears in.
- In the "Title" column the track's 32 px cover is to the left of the title (`LoadCover`); a placeholder icon if there is no cover.
- The equalizer moves only while Playing; it freezes when paused. It is not repainted when the window is minimized or when animation is disabled in the OS.
- Selection is UI state (ARCH §6). The row is keyed by `TrackId` (ARCH §7).

### Playing a track
- Sends: `PlayFrom { tracks, index }`.
- `tracks` is the whole track list of the page, in the displayed order (not just the visible rows). `index` is the selected row.
- Changing the sort or search text afterwards does not change the active queue.
- If shuffle is on, shuffling is the job of `queue.rs`; the UI sends the list as it is.

### Navigation
- Clicking an album or artist: the detail opens.
- Decision: there is one "back" history. A "← Back" button at the top of a detail page; shortcut Alt+← (Cmd+[ on macOS). On return the scroll position, selection and search text are restored.
- A sidebar click clears the history.
- When a detail is opened from a search result, the search field on the detail is empty and "← Back" returns to the results.

### What an album and an artist are
- Decision: album = (album artist tag, album name). Without an album artist tag = (album name, file's folder); the artist shown is that artist if it is the same on all tracks, or "Various artists" if different. This way an untagged compilation is not split, but CD1/CD2 subfolders appear as two albums.
- Decision: tracks without an album tag do not appear in Albums or on Home.
- Order within an album: disc number, track number, file name. Unnumbered ones after numbered ones.
- Decision: artist = the track's artist tag (not the album artist). "A feat. B" is not split. Untagged ones go under "Unknown artist", at the end of the list.

### Sorting rule
- Decision: the Azerbaijani alphabet, case-insensitive: a b c ç d e ə f g ğ h x ı i j k q l m n o ö p r s ş t u ü v w y z. `I` → `ı`, `İ` → `i`. Digits and symbols come before letters, other alphabets after.

## 11. Home page

### Content
- Heading "Recently added", below it an album grid: cover, album name, artist (`note`).
- Decision: at most 24 albums.
- Decision: an album's date is the date of its most recently added track. Ones added on the same day are sorted by artist, then album name (on the first scan they are all the same day).

### Actions
- Main action: clicking a card opens the album detail (§10).
- A play button on card hover: plays the album from the first track.

### States
- Empty library: §6.
- There are tracks but none with an album tag: "No albums", "Your songs have no album tags.", button "All songs".
- No cover: placeholder icon.
- The grid updates during a scan; the scroll position is kept.

### `Command` / `Event`
- Sends: `PlayFrom` (play button), `LoadCover`.
- Receives: `Event::Library` (`Track::added`), `Event::Cover`.

## 12. All songs

### Content
- Heading and track count.
- Column headers: #, Title, Artist, Album, Year, Duration. # is the number in the displayed order.
- Virtual list (10,000 tracks), track row §10.
- Decision: in a narrow window the Album and Year columns are hidden.

### Actions
- Main action: click plays the track (§10).
- Clicking a column header (Title, Artist, Album, Year, Duration): sorts by that column; a second click reverses the direction.
- Decision: initial order is Title, ascending. By artist: artist, album, disc, track. By album: album, disc, track. By year: year, album, disc, track. Empty values go last in both directions.

### States
- An arrow icon on the active sort column.
- The sort is not stored.
- Empty library: §6.

### `Command` / `Event`
- Sends: `PlayFrom`.
- Receives: `Event::Library`, `Event::Player` (mark of the playing track).

## 13. Albums

### Content
- Heading and album count. Album grid, card the same as §11.
- Decision: ordered by album name, then artist (§10). There is no sort choice.
- The grid is virtual (row by row); covers are loaded only when visible.

### Actions
- Main action: clicking a card opens the album detail.
- The play button on hover: plays the album.

### States
- Empty library: §6. No tracks with an album tag: as in §11.

### `Command` / `Event`
- Sends: `PlayFrom`.
- Sends: `LoadCover`. Receives: `Event::Library`, `Event::Cover`.

## 14. Album detail

### Content
- "← Back", large cover, album name, artist, year (if any), track count and total duration, round "Play" and "Shuffle" buttons (the latter turns shuffle on and starts from a random track).
- Track list: track number, Title, Duration. The Artist column only if the tracks' artists differ.
- If there is more than one disc, "Disc 1", "Disc 2" subheadings.

### Actions
- Main action: "Play", plays the album from the first track.
- Clicking a row: plays from that track; `tracks` is all the tracks of the album.
- Clicking the artist name: artist detail. It is clickable only if an artist with this name exists in the Artists list, otherwise it is plain text ("Various artists" too).

### States
- The album has left the library (folder removed): "This album is not in the library" and "← Back".

### `Command` / `Event`
- Sends: `PlayFrom`.
- Receives: `Event::Library`, `Event::Player`.

## 15. Artists

### Content
- Heading and artist count. List: icon, name, album and track count. Row 48 px, virtual list.
- Ordered by name (§10). Decision: there are no artist pictures.

### Actions
- Main action: click opens the artist detail.

### States
- Normal, hover. Empty library: §6.

### `Command` / `Event`
- No command.
- Receives: `Event::Library`.

## 16. Artist detail

### Content
- "← Back", artist name, album and track count, "Play" button.
- "Albums": a grid of the albums that have the artist's tracks.
- "Songs": all of the artist's tracks. Columns: #, Title, Album, Duration. Order: album, disc, track; those without an album last.
- The page scrolls as a whole; the track list is virtual.

### Actions
- Main action: "Play", plays the artist's tracks in the order above.
- Clicking a row: plays from that track; `tracks` is all the artist's tracks.
- Album card: same as §11. The play on hover plays the whole album.

### States
- If there are no albums, the "Albums" section is not shown.
- The artist has left the library: "This artist is not in the library" and "← Back".

### `Command` / `Event`
- Sends: `PlayFrom`.
- Receives: `Event::Library`, `Event::Player`.

## 17. Folders

### Content
- Heading and "Add folder" button.
- A row per folder: full path, track count or scan status, "Rescan" and "Remove" buttons.

### Actions
- Main action: "Add folder", OS dialog (§6), then `ScanFolder(path)`.
- "Rescan" is grayed out for a folder that is being scanned or queued.
- "Rescan": `ScanFolder(path)`. New files are added, deleted ones drop out, changed tags are updated, the earlier added date is kept.
- "Remove": confirmation dialog "Remove folder from library?", "Files on disk are not deleted." Buttons: "Cancel", "Remove". On confirmation, `RemoveFolder(path)`.
- Folders are watched live: after 2.5 s of quiet a changed folder is rescanned. At application start all folders are rescanned in the background.

### States
- No folder: "No folders added", "Add a folder that contains music.", "Add folder".
- Scanning: the row shows "Scanning: N tracks"; a queued one shows "Queued" (`FolderStatus`).
- Folder unreadable (for example the disk was removed): error icon and "Could not read folder". Decision: its tracks stay in the library; if you try to play one, a file error appears (§8).
- Decision: picking an already added folder again is a rescan.
- Decision: a subfolder of an added folder is not added separately: "This folder is inside a folder you already added:" followed by the path. If a parent folder is picked, it replaces the subfolder rows and no track appears twice.
- Decision: removing a folder that is being scanned or queued cancels its scan.
- Decision: if the playing track leaves the library (removing the folder or rescanning; deleting from the application is an exception, §21), playback stops and the whole queue is cleared (Stopped, `track = None`, PlayerBar "no track"). If only other tracks leave, they are dropped from the queue and playback continues.

### `Command` / `Event`
- Sends: `ScanFolder(path)`, `RemoveFolder(path)`.
- Receives: `Event::Library`; `Event::Folders` (list, status, scan progress), `Event::Error` (`NestedFolder`).

## 18. Search results

Field behavior: §4.

### Content
- Three sections in this order: Artists, Albums, Songs. The result count is in each heading. An empty section is not shown.
- Artists (the row in §15) and Albums (the card in §11): first 6 results, the rest open in place with "Show all".
- Songs: all results, virtual list. Columns: #, Title, Artist, Album, Duration.
- Each section is ordered by name (§10). There is no sort choice.

### Matching rule
- Fields searched: title, artist, album for songs; album name and artist for albums; name for artists.
- The query is split into words by spaces. Each word must be found as a substring in at least one of the fields.
- Decision: the query and the text are simplified by the same rule: lowercase; `ə→e`, `ı, İ, I→i`, `ö→o`, `ü→u`, `ğ→g`, `ş→s`, `ç→c`; combining diacritical marks are dropped.
- Examples (Azerbaijani): "gece" → "Gecə" (night); "isiq" → "İşıq" (light); "İŞIQ" → "işıq"; "sevgi gece" → a track titled "Gecə" from the album "Sevgi" (love).

### Actions
- Main action: clicking a song. `tracks` is all the song results.
- Clicking an artist or album: detail (§10). The play button of an album card plays the album.

### States
- No results: "Nothing found", "No results for “{text}”."
- Empty library: §6.
- When the text changes, the list starts from the top and the selection is cleared.

### `Command` / `Event`
- Sends: `PlayFrom`.
- Receives: `Event::Library`, `Event::Player`.

---

# Missing from the API (resolved in task 4)

Types are in `api.rs`, queue rules in `queue.rs`. The behavior is written by later tasks: 7, 12 → controller (5); 3, 9, 10, 11 → scan (11); 6 and persisting `TrackId` → 12; 4 → cover art cache (13).

1. **Error kind and track.** `Event::Error(String)` does not separate file and device errors and does not say which track. §8 and §9 cannot be built without it. An unreadable folder is also a third kind (§7). The "all tracks failed, stopped" case must also be a separate kind: at present it cannot be told apart from the error of the last track in the queue (§8).
2. **Folder removal command** (noted in ARCH §3).
3. **Scan progress and end** event, with the number of tracks found (noted in ARCH §3).
4. **Cover art path** (noted in ARCH §3).
5. **Folder list** to the UI: to tell the "no folder" and "no tracks found" states apart.
6. **End of the library's first load:** the UI must tell "not yet arrived" and "empty" apart (§6). Sending the first `Event::Library` even if it is empty is enough.
7. **`Toggle` after a device error:** the ARCH §3 transition table does not explicitly state that the stream is recreated on Paused → Playing (§9).
8. **`Library` and track fields** are not defined in ARCH §3: file path, title, artist, album artist, album, disc and track number, duration, added date (§10–§11).
9. **Stable keys:** a key for album and artist (back history, `ui.key`); `TrackId` must not change on rescan.
10. **Folder status:** track count and status (scanning, queued, unreadable) for each folder (§17).
11. **Rescan:** `ScanFolder` on an existing folder means a rescan; the scan at startup is core's job; the subfolder and parent folder rule (§17).
12. **Track leaving the library:** if the current track leaves, the controller stops and clears the queue; if only others leave, it drops them from the queue (§17). This row is not in the ARCH §3 transition table.

## 19. Settings

Opened from the bottom of the sidebar. Works with an empty library too.

### Content
- Appearance: System / Light / Dark.
- Language: "System default" or one of 21 languages, each under its own name. The default is the system's first preferred language that is built in, else English. A change applies at once, without a restart. Arabic text reads right to left, but the layout is not mirrored.
- Animations: the motion of the playing indicator. If the OS has disabled animation, there is no motion even when on.
- Gapless playback: a switch, on by default. It has no effect if crossfade is on (label "Crossfade is on"). `Command::SetGapless`.
- Volume normalization (ReplayGain): Off / Track / Album, default "Off". Files without a tag are measured in the background in any mode other than "Off" (the card shows "Analyzing: x / y", `Event::Analysis`); the files are not modified. `Command::SetReplayGain`.
- Audio output: a dropdown list, "System default" (default) and connected devices. If the selected device is not connected, "<name> (not found)". The choice is stored; changing it during playback continues from the same place. The list is refreshed when the page opens and when the list is clicked (`Command::ListOutputDevices` / `Event::OutputDevices`, `Command::SetOutputDevice`).
- Equalizer: a switch (off by default); when on, a preset list (Flat, Bass, Treble, Vocal, Rock, Pop, Classical, Jazz; "Custom" when none matches) and sliders for 10 bands (±12 dB). Turning it off keeps the curve. A change is heard immediately and written to the file when the mouse is released. `Command::SetEqualizer`.
- Keyboard shortcuts: a list (§20).
- Crossfade: Off / 3 / 6 / 9 / 12 s, default "Off". Only when a track ends by itself; `Command::SetCrossfade` is sent at startup and on change.
- Library: folder and track count, "Manage folders" (§17).
- About: version and "Check for updates" (the result is its note: checking, up to date, or the error).
- A newer version found at startup (or by the button): a dialog over any page, once per run, with the changes, "Later" and "Download and install" / "Open release page". It waits while the window is mini or another dialog is open.
- A newer version: also a card at the top with "MusiQ x.y.z is available", "Download and install" (or "Open release page" for a copy that cannot update itself) and "What's new" from the changelog. While downloading and installing there is no button; after a failure it returns.

### Actions
- A change applies immediately and is stored; there is no separate "Save".

### States
- If the file is missing or unreadable: System, animation on, gapless on, no crossfade, no ReplayGain, audio output system default, equalizer off.

### `Command` / `Event`
- `Command::CheckUpdate` (at startup, and the button), `Command::InstallUpdate`; `Event::Update`.
- UI settings are in the `config/MusiQ/ui.conf` file (separate from core's files).

## 20. Keyboard shortcuts and resuming where you left off

| Key (Cmd instead of Ctrl on macOS) | Action |
|---|---|
| Space | play / pause |
| Ctrl+→ / Ctrl+← | next / previous |
| Shift+→ / Shift+← | 5 s forward / back |
| Ctrl+↑ / Ctrl+↓ | volume ±5% |
| Ctrl+M (Ctrl on macOS too) | mute |
| Ctrl+S, Ctrl+R | shuffle, repeat mode |
| Ctrl+F, Alt+←, Esc | search, back, clear search |

If a text field is focused, its keys (arrow combinations) do not go to the player.

At startup the last queue, track, position, shuffle and repeat come back; playback stays **paused**.

## 21. Right-click menu and Queue

- Right click on a track row, album card or artist row: Play, Play next, Add to queue; where applicable Go to album, Go to artist, Show in folder, Edit tags… / Edit album tags… (§27).
- At the end of the track and album menus "Delete from computer…" / "Delete album from computer…" (not on artist rows or "Open with" tracks). Confirmation dialog: "Delete song?" (for an album "Delete N songs?"), "Cancel" / "Delete". On confirmation `DeleteTracks`: files are moved to the OS trash, not deleted permanently; on a disk without a trash the file stays in place. If it fails, a "File not deleted" notice (`Event::Deleted`). If the playing track is deleted, the queue stays and it moves to the next track (stays paused if it was paused). If there is no next one (and the queue does not repeat), playback stops and the remaining tracks stay in the queue. Playlist entries stay: if the file is restored from the trash, it returns to its place.
- If the queue is empty, "Play next" and "Add to queue" play immediately.
- The "Queue" page is opened with the button to the left of the volume icon on the PlayerBar. Tracks are in playback order; an equalizer on the current track.
- Clicking a row jumps to that position (the queue is not rebuilt). Right click: Play now, Move up, Move down, Remove from queue. The current track cannot be removed.
- "Clear upcoming" removes the ones after the current track.
- While a menu is open, Enter, Esc, Space and shortcuts apply only to the menu.

## 22. Playlists and Favorites

- "Playlists" page: "Favorites" first (cannot be deleted or renamed), then the user's lists; "New playlist", "Import M3U".
- Playlist page: Play, Rename, Delete (with confirmation); the number of tracks not in the library is shown, and they are not lost.
- "Export M3U" (playlist and "Favorites" page, if the list is not empty): save dialog, the name is the playlist name; UTF-8 `.m3u8`, an absolute path on each line, tracks not in the library are written too. `.m3u8` is added to a name without an extension; if that file exists it is not overwritten. The result is shown in a notice.
- Track menu: Add to / remove from Favorites, Add to playlist ▸ (New playlist…); on a playlist page Move up / down, Remove from playlist.
- The heart on the PlayerBar adds the playing track to "Favorites".
- At the end of every track row there is a heart (Favorites) and a "…" button; "…" opens the right-click menu. Clicking a button does not play the track. The Queue page does not have these buttons.
- On M3U import only the tracks found in the library are taken; a "Found M of N tracks." notice. If none are found, the playlist is not created.

- After "Favorites", the fixed "Most played" and "Recently played" rows (§25).

## 23. "Open with"

- An MP3, FLAC, M4A (AAC, ALAC), AAC, OGG, Opus, WAV or AIFF file given by the OS (or the command line) is played immediately; if the application is open, in that window. Other files and folders are ignored.
- The queue is replaced with the opened files; all files selected together go into the queue.
- A file that is not in the library is **temporary**: it does not appear in lists, search or counts; it appears in the PlayerBar, the Queue and the OS media panel. The heart is grayed out; the menu has only the playback items and "Show in folder".
- When the application closes, the temporary track is forgotten and the previous queue returns.
- If the application is **started** with a single file, the window is small (800×120): only the title and PlayerBar. This window cannot be enlarged: there is no maximize, "Queue", "Audio output" or "Sleep timer" button, and dragging from the edge and double click do not work. Only these switch it to the full window (1280×800): a device error or other notice, reopening MusiQ without a file, or several files selected together. It does not shrink back. The size of an already open window does not change from "Open with".

## 24. Genre and year

- **Genres** in the sidebar after "Artists". Row: genre name, album and track count; sorted by name, "Unknown genre" last. Decision: spellings that differ in case ("rock" / "Rock") are one genre; a list in one line ("Rock; Pop") is not split; if there are several separate genre tags, only the first is taken.
- Genre detail: name, count, "Play", album cards, "Songs" (order: artist, album, disc, track).
- A **Year** column in "All songs" (sortable; album by album within a year; those without a year last in both directions). Hidden in a narrow window together with Album.
- The year in the album detail summary ("2019 · 10 tracks · 40 min"); if the tracks' years differ, the oldest.
- There is no search by year or genre.

## 25. Most played and Recently played

- On the "Playlists" page, after "Favorites". Decision: there is no separate sidebar section.
- Page: "Play", track list and a "Plays" column; most to least, ties with the most recently listened first, at most 100 tracks. Explanatory text when empty.
- Decision: a track is counted when half of it (at most 4 minutes of it) has been heard; a part skipped by seeking is not counted; with `Repeat::One` each cycle is counted separately. A temporary track opened with "Open with" is not counted. Both lists are built from listens counted by the same rule.
- "Recently played": its row is after "Most played". Page: "Play" and the track list (no count column), most recently listened first, each track once, at most 100. Same explanatory text when empty.
- `Event::MostPlayed`, `Event::RecentlyPlayed`.

## 26. Right panel: "Now playing"

- Model: the Spotify "Now Playing view" (maintainer decision, 2026-12-29). There are no online sections (artist biography, tour, online lyrics): the application is offline.
- A 300 px panel on the right. It shows the playing track: clicking a song plays it and the panel moves to it.
- Open by default; × or the "i" button on the PlayerBar closes / opens it, and the choice stays in `ui.conf`. There is no panel without a track, in the mini window or in a window narrower than 1080 px (no button either in a narrow window).
- Design: variant C from the mockup (maintainer decision, 2026-12-29). No box or bordered buttons.
- The fixed part: album name (click: album), "Show in folder" icon, ×; cover with rounded corners (at most 236 px; shrinks in a short window, gone if less than 96 px remains); title, artist (click: artist), heart.
- Below it the "Lyrics / About / Queue" tabs take the remaining height; the selection stays while the application is open.
- **Lyrics:** an `.lrc` with the same name next to the file, otherwise the lyrics in the tag. In timed lyrics the current line is `accent`, and on a line change the list brings it to third from the top; clicking a line jumps to that time. Explanatory text if there are no lyrics. ID3 `SYLT` is not read.
- **About:** artist and credits (name above, role below); year, genre, track #, duration, format / bit rate, sample rate / channels, size, play count (only for those in the top 100), the artist's song and album count, file name.
- **Queue:** upcoming tracks (click: plays), "Open queue".
- "Open with" tracks have no heart and no album and artist links.
- While the panel is open, if the page is narrower than 760 px the Album and Year columns are hidden.

## 27. Tag editor

- Track menu: "Edit tags…" (Title, Artist, Album, Album artist, Genre, Year, Track #, Disc #). Album card menu: "Edit album tags…" (no Title, Track # or Disc #). "Open with" tracks do not have the item. Cover art is not changed.
- For an album, a field that differs between tracks is empty and reads "mixed". Only changed fields are written; clearing a field deletes the tag (a "mixed" field cannot be deleted).
- Year, track and disc number: at most 4 digits.
- While writing, the button reads "Saving…". On success the dialog closes. On error it stays open, the typed text is not lost, and the reason is shown above the buttons; if the dialog is already closed, a notice appears.
- The tag is written to a copy of the file (`.musiq-tmp`), verified, and only then replaces the original. Cover art, lyrics, ReplayGain and unrecognized fields are kept. A "read-only" file is not changed.

## 28. Download

- The eighth sidebar section. Music from a link, saved into the library with `yt-dlp` (maintainer decision: design "B, preview first", 2026-12-31).
- If `yt-dlp` is neither installed by MusiQ nor on `PATH`: an explanation and "Install yt-dlp". While installing, only a message. `Command::InstallDownloader` / `Event::Downloader`.
- Link field with "Paste" and "Find". A pasted link is looked up at once, a typed one on Enter or "Find". Only `http` / `https`. `Command::ResolveLink` / `Event::Resolved`.
- Preview: square cover, site, duration, size; editable Title, Artist, Album; destination folder with "Change" (default `MusiQ` in the Music folder, kept in `ui.conf`); "Download" and "Cancel".
- "Recent downloads" (to the right, below in a narrow window): waiting, running (progress) and failed downloads, then the 8 newest library tracks of the destination folder with a play button.
- One download at a time. A finished one is tagged, gets the cover, is named "Artist - Title" without overwriting, and its folder is added to the library (or rescanned if it is inside one). `Command::Download`, `Command::CancelDownload`, `Event::Downloads`.
- Errors are short texts; "Try again", and "Update yt-dlp" when the site may have changed. The full output goes to `stderr`.
- Not supported: playlists, live streams, formats that would need `ffmpeg` (decision: M4A or MP3 as served, no conversion).
