# MusiQ

[![CI](https://github.com/Sedi98/MusiQ/actions/workflows/ci.yml/badge.svg)](https://github.com/Sedi98/MusiQ/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**MusiQ plays your music in about 30 MB of RAM** (measured on Windows, see [Memory use](#memory-use)).

MusiQ is a music player for the files you already have. Point it at your music folders and it builds a
library from them. Playback works offline; only downloading from a link and checking for updates (at startup) use the network. It runs on
Windows, macOS and Linux.

It is written in Rust with [CPUI](https://github.com/DEEIX-AI/cpui), which draws the interface on the
CPU.

![MusiQ](docs/screenshot.png)

> Status: 0.4.0. Developed and tested on Windows. The test suite runs on all three systems in CI, but
> the macOS app and the Linux packages have had little or no use on real desktops. Please report what
> breaks.

## Download

Packages are on the [Releases page](https://github.com/Sedi98/MusiQ/releases), with checksums in
`SHA256SUMS.txt`.

| Package | x64 | ARM64 |
| --- | --- | --- |
| Windows installer | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-windows-x64-setup.exe) | — |
| Windows portable ZIP | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-windows-x64-portable.zip) | — |
| macOS PKG | [Intel](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-x64.pkg) | [Apple silicon](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-arm64.pkg) |
| macOS DMG | [Intel](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-x64.dmg) | [Apple silicon](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-arm64.dmg) |
| macOS ZIP | [Intel](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-x64.zip) | [Apple silicon](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-macos-arm64.zip) |
| Linux AppImage | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.AppImage) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.AppImage) |
| Linux AppImage update metadata | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.AppImage.zsync) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.AppImage.zsync) |
| Linux Debian | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.deb) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.deb) |
| Linux RPM | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.rpm) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.rpm) |
| Linux Flatpak | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.flatpak) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.flatpak) |
| Linux Snap | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.snap) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.snap) |
| Linux archive | [x64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-x64.tar.gz) | [ARM64](https://github.com/Sedi98/MusiQ/releases/latest/download/MusiQ-linux-arm64.tar.gz) |

The macOS builds are ad-hoc signed and not notarized, so on first launch right-click the app and choose
Open. The Windows builds are unsigned and SmartScreen may warn about them. The Linux builds need glibc
2.39 or newer; Flatpak and Snap bring their own.

The Flatpak and Snap files are downloads, not store listings:

```sh
flatpak install --user MusiQ-linux-x64.flatpak
sudo snap install --dangerous MusiQ-linux-x64.snap
```

Both are sandboxed. The Flatpak can read and write your home folder, `/media`, `/run/media` and `/mnt`.
For music anywhere else, grant access once:

```sh
flatpak override --user --filesystem=/path/to/music io.github.sedi98.MusiQ
```

The Snap sees non-hidden files in your home folder. For external drives, connect the plug:

```sh
sudo snap connect musiq:removable-media
```

Inside either sandbox, "move to trash" puts files from your home folder into the app's own private
trash (under `~/.var/app/` for Flatpak, `~/snap/musiq/` for Snap), so they do not show up in your
desktop's trash. Use another package if that matters to you.

## Features

- Plays MP3, FLAC, AAC, ALAC, Ogg Vorbis, Opus, WAV and AIFF.
- Browse by songs, albums, artists, genres or folders, and search the whole library.
- Watches your folders, so new and deleted files show up on their own.
- Playlists, favourites, and a queue with shuffle and repeat.
- Gapless playback, crossfade (3 to 12 seconds), ReplayGain and a 10-band equalizer.
- Lyrics from a `.lrc` file next to the track or from its tags, scrolling along when they are timed.
- Edit tags, or move files to the system trash.
- Download a song from a link (YouTube, Bandcamp and other sites) into your library, with
  [yt-dlp](https://github.com/yt-dlp/yt-dlp), which MusiQ installs when you ask it to. Single songs
  only, M4A or MP3; sites that offer only AAC streams (such as many SoundCloud tracks) do not work.
  Download only what you are allowed to: a site's terms may forbid it.
- Sleep timer and output device selection.
- Media keys and the system's media controls.
- Light and dark themes.

Sorting follows the Azerbaijani alphabet, so letters such as `q` and `x` do not fall where an English
reader expects them.

## Screenshots

The music in these pictures is made up.

| All songs | An album |
| --- | --- |
| ![All songs in the dark theme](docs/screenshots/songs.png) | ![An album page in the light theme](docs/screenshots/album.png) |
| **Lyrics next to your albums** | **Settings and equalizer** |
| ![Albums with synced lyrics on the right](docs/screenshots/lyrics.png) | ![Settings with the 10-band equalizer](docs/screenshots/settings.png) |

## Memory use

These are the figures Task Manager showed for MusiQ on Windows 11.

| What MusiQ was doing | Memory |
| --- | --- |
| Open, nothing playing | about 20 MB |
| Playing, full window | about 30 MB |
| Playing, minimized | about 23 MB |
| Playing, mini player | about 16 MB |

The test used a small library and a silent WAV file, so expect different numbers with a large
collection or compressed audio. Browsing albums needs extra memory for the covers. MusiQ frees it 30
seconds after they leave the screen.

## Keyboard shortcuts

| Action | Windows / Linux | macOS |
| --- | --- | --- |
| Play / pause | Space | Space |
| Next / previous | Ctrl+→ / Ctrl+← | Cmd+→ / Cmd+← |
| Seek 5 seconds | Shift+→ / Shift+← | Shift+→ / Shift+← |
| Volume up / down | Ctrl+↑ / Ctrl+↓ | Cmd+↑ / Cmd+↓ |
| Mute | Ctrl+M | Ctrl+M |
| Shuffle / repeat | Ctrl+S / Ctrl+R | Cmd+S / Cmd+R |
| Search | Ctrl+F | Cmd+F |
| Back | Alt+← | Cmd+[ |
| Clear search | Esc | Esc |

## Build from source

You need stable Rust 1.99 or newer. On Debian or Ubuntu, install the build dependencies first:

```sh
sudo apt-get install gcc pkg-config libasound2-dev libdbus-1-dev
```

Then:

```sh
cargo run --release -p musiq-app
```

## Development

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The audio engine and library live in `crates/musiq-core`, which knows nothing about the UI.
`crates/musiq-app` is the interface. [ARCHITECTURE.md](ARCHITECTURE.md) explains the threads and the
audio path.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Report
vulnerabilities privately as described in [SECURITY.md](SECURITY.md). Release notes are in
[CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE) © 2026 Sedi98. The bundled Onest font is licensed under the
[SIL Open Font License](crates/musiq-app/fonts/OFL.txt). The Symphonia decoding libraries that MusiQ
uses are licensed under MPL-2.0.
