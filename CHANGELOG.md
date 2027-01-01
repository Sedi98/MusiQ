# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0]

### Added
- MusiQ tells you when a new version is out, in a dialog and in Settings, with what changed. A copy installed with the Windows installer, and the Linux AppImage, download and install it with one click; other packages link to the release page.

### Fixed
- A folder scan no longer shows as finished for a moment before all its songs are in the library.
- Linux: a D-Bus deadlock in a dependency (RUSTSEC-2026-0752) is fixed.

## [0.3.0]

### Added
- A Download page: paste the link of a song, check its title, artist and cover, and save it to your library. It uses yt-dlp, which MusiQ installs on request.

## [0.2.0]

### Added
- The interface is available in 21 languages. It follows the system's language; another one can be chosen in Settings.

### Changed
- Uses less memory after browsing: album covers are freed 30 seconds after they leave the screen.

### Fixed
- Files added while a folder was being scanned, or just after, are no longer missed by folder watching.

## [0.1.0]

First release.

### Added
- Plays MP3, FLAC, AAC, ALAC, Ogg Vorbis, Opus, WAV and AIFF.
- Library built from your music folders, browsed by songs, albums, artists, genres and folders, with search.
- Folder watching, so added and removed files show up without a manual rescan.
- Playlists, favourites and a play queue with shuffle and repeat.
- Gapless playback, crossfade, ReplayGain and a 10-band equalizer.
- Synced and plain lyrics from `.lrc` files or tags.
- Tag editing and moving files to the trash.
- Sleep timer, output device selection, light and dark themes, keyboard shortcuts.
- Media keys and OS media controls.
- A single running instance, with "Open with" on Windows and Linux.
- Packages for Windows (x64), macOS (Intel, Apple silicon) and Linux (x64, ARM64).
