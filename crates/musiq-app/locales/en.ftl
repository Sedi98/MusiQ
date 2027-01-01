# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Cut
framework-copy = Copy
framework-paste = Paste
framework-select-all = Select All
framework-clear = Clear
framework-close = Close
framework-search = Search…
framework-no-results = No results

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } track
   *[other] { $n } tracks
}
count-song = { $count ->
    [one] { $n } song
   *[other] { $n } songs
}
count-album = { $count ->
    [one] { $n } album
   *[other] { $n } albums
}
count-artist = { $count ->
    [one] { $n } artist
   *[other] { $n } artists
}
count-genre = { $count ->
    [one] { $n } genre
   *[other] { $n } genres
}
count-folder = { $count ->
    [one] { $n } folder
   *[other] { $n } folders
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minute
   *[other] { $n } minutes
}

## Pages: headings and sidebar labels
page-home = Home
page-songs = All songs
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Songs
page-albums = Albums
page-artists = Artists
page-genres = Genres
page-folders = Folders
page-playlists = Playlists
page-queue = Queue
page-settings = Settings

## Fallback names for music without tags
various-artists = Various artists
unknown-artist = Unknown artist
unknown-genre = Unknown genre
# Used when a track has no name at all
track-fallback = Track

## Sidebar status while scanning (very narrow: one short word each)
scan = Scan
scan-failed = Failed

## Search and library pages
search-placeholder = Search songs, albums, artists
# Small chip in the search field
search-library = Library
nothing-found = Nothing found
no-results-for = No results for “{ $query }”.
results-for = Results for “{ $query }”
show-all = Show all
disc = Disc { $n }
back = ← Back
recently-added = Recently added
songs = Songs
album-not-found = This album is not in the library
artist-not-found = This artist is not in the library
genre-not-found = This genre is not in the library
playlist-not-found = This playlist does not exist
no-albums = No albums
no-albums-description = Your songs have no album tags.
history-hint = A track appears here once you have played half of it (4 minutes at most).
add-to-playlist-hint = Right-click a song to add it to the playlist.
empty-library = Your library is empty
empty-library-description = Add a folder that contains music.
scanning-folder = Scanning folder
scanning-folder-description = Songs will appear as they are found.
no-songs = No songs found
no-songs-description = Add a folder with MP3, FLAC, AAC, OGG, Opus, WAV or AIFF files.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } track not in the library
   *[other] { $n } tracks not in the library
}

## Track table columns
column-title = Title
column-artist = Artist
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Plays
column-year = Year
column-duration = Duration

## Buttons
# Verb: start playback
play = Play
pause = Pause
shuffle = Shuffle
previous = Previous
next = Next
play-next = Play next
add-to-queue = Add to queue
play-album = Play album
play-now = Play now
play-track = Play: { $title }
# Screen reader name of the row that is playing
playing = Playing
rename = Rename
delete = Delete
cancel = Cancel
save = Save
saving = Saving…
remove = Remove
close = Close
minimize = Minimize
maximize = Maximize
restore = Restore
rescan = Rescan
# Screen reader name of the "…" button
actions = Actions

## Context menu
favorite-add = Add to Favorites
favorite-remove = Remove from Favorites
favorites = Favorites
new-playlist-menu = New playlist…
add-to-playlist = Add to playlist
move-up = Move up
move-down = Move down
remove-from-playlist = Remove from playlist
remove-from-queue = Remove from queue
go-to-album = Go to album
go-to-artist = Go to artist
show-in-folder = Show in folder
edit-tags = Edit tags…
edit-album-tags = Edit album tags…
delete-from-computer = Delete from computer…
delete-album-from-computer = Delete album from computer…

## Delete confirmation
delete-song-title = Delete song?
delete-song-description = The file “{ $name }” will be moved to the trash.
delete-songs-title = { $count ->
    [one] Delete { $n } song?
   *[other] Delete { $n } songs?
}
delete-songs-description = The files will be moved to the trash.

## Folders page
add-folder = Add folder
no-folders = No folders added
no-folders-description = Add a folder that contains music.
queued = Queued
scanning-count = Scanning: { $tracks }
folder-unreadable = Could not read folder
remove-folder-title = Remove folder from library?
remove-folder-description = Files on disk are not deleted.

## Playlists
most-played = Most played
recently-played = Recently played
new-playlist = New playlist
import-m3u = Import M3U
export-m3u = Export M3U
playlist-name = Playlist name
delete-playlist-title = Delete playlist?
delete-playlist-description = Music files are not deleted.

## Queue
waiting = { $n } waiting
clear-upcoming = Clear upcoming
open-queue = Open queue
queue-empty = Queue is empty
queue-empty-description = Play a song or choose "Play next" from the right-click menu.
queue-hint = Right-click a row to reorder or remove it.

## Player bar
repeat-off = Repeat: off
repeat-all = Repeat: all
repeat-one = Repeat: one track
now-playing-panel = Now playing panel
mute = Mute
unmute = Unmute
sleep-timer = Sleep timer
sleep-off = Off
sleep-end-of-track = End of this track
audio-output = Audio output

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Now playing
close-panel = Close panel
tab-lyrics = Lyrics
# Tab with information about the current song
tab-about = About
tab-queue = Queue
tab-label = Tab: { $name }
no-lyrics = No lyrics found for this song.
no-lyrics-hint = Put a .lrc file with the same name next to it.
fact-artist = Artist
fact-year = Year
fact-genre = Genre
fact-track-number = Track #
fact-duration = Duration
fact-composer = Composer
fact-lyricist = Lyricist
fact-producer = Producer
# Record label (music company)
fact-label = Label
fact-format = Format
fact-audio = Audio
fact-size = Size
fact-plays = Plays
fact-by-artist = By this artist
fact-file = File
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } channel
   *[other] { $n } channels
}

## Notifications
audio-device-failed = Audio device is not working
audio-device-failed-description = Playback stopped. Check the device and try again.
try-again = Try again
file-unreadable = Could not read file
file-skipped = “{ $name }”: skipped to the next track.
playlist-imported = Playlist imported
playlist-not-imported = Playlist not imported
found-tracks = { $count ->
    [one] Found { $found } of { $n } track.
   *[other] Found { $found } of { $n } tracks.
}
playlist-exported = Playlist exported
exported-tracks = { $count ->
    [one] Exported { $n } track.
   *[other] Exported { $n } tracks.
}
playlist-not-exported = Playlist not exported
playlist-not-exported-description = The file was not written. Choose another name or location.
all-failed = No track could be played. Check the files.
tags-not-written = Tags not written
file-not-deleted = File not deleted
file-not-deleted-description = The file is still there. It cannot be deleted from a drive without a trash or while another program is using it.
files-not-deleted = { $count ->
    [one] { $failed } of { $n } file could not be deleted.
   *[other] { $failed } of { $n } files could not be deleted.
}
folder-not-added = Folder not added
folder-nested = This folder is inside a folder you already added:

## Tag editor. Field names sit in a narrow column.
tag-title = Title
tag-artist = Artist
tag-album = Album
tag-album-artist = Album artist
tag-genre = Genre
tag-year = Year
tag-track-number = Track #
tag-disc-number = Disc #
tags-only-changed = Only the fields you change will be written to all tracks.
# Placeholder of a field whose value differs between tracks
tags-mixed = mixed
tags-error-number = Year, track and disc number must be at most 4 digits.
tags-error-year = Year must be 4 digits.
# $reason is one of the tags-reason texts
tags-error-file = Could not write to the file: { $reason }. The file is unchanged.
tags-wrote = { $count ->
    [one] Wrote { $written } of { $n } file.
   *[other] Wrote { $written } of { $n } files.
}
tags-unchanged = { $count ->
    [one] { $n } file unchanged: { $reason }.
   *[other] { $n } files unchanged: { $reason }.
}
tags-reason-denied = access denied
tags-reason-missing = file not found
tags-reason-disk-full = disk is full
tags-reason-busy = file is open in another program
tags-reason-unsupported = tags cannot be written to this file

## Settings
language = Language
# Follow the operating system's choice (language)
language-system = System default
appearance = Appearance
# Theme that follows the operating system
theme-system = System
theme-light = Light
theme-dark = Dark
animations = Animations
animations-description = Motion of the playing indicator
gapless = Gapless playback
gapless-description = No silence between tracks
gapless-overridden = Crossfade is on
crossfade = Crossfade
crossfade-off = Off
replay-gain = Volume normalization (ReplayGain)
replay-gain-off = Off
# ReplayGain mode: level every track on its own
replay-gain-track = Track
replay-gain-album = Album
analyzing = Analyzing: { $done } / { $total }
system-default-device = System default
device-missing = { $name } (not found)
equalizer = Equalizer
equalizer-bands = 10 bands
equalizer-custom = Custom
eq-flat = Flat
eq-bass = Bass
eq-treble = Treble
eq-vocal = Vocal
eq-rock = Rock
eq-pop = Pop
eq-classical = Classical
eq-jazz = Jazz
shortcuts = Keyboard shortcuts
library = Library
manage-folders = Manage folders
about = About

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Space
help-play-pause = Play / pause
help-next-previous = Next / previous
help-seek = Seek 5 seconds forward / back
help-volume = Volume up / down
help-mute = Mute
help-shuffle = Shuffle
help-repeat = Repeat mode
help-search = Search
help-back = Back
help-clear-search = Clear search

## Download page: music from a link. $name is the title of a song.
# Very narrow sidebar label (about 70 px): page-download-short.
page-download = Download
page-download-short = Download
download-link = Music link
download-paste = Paste
download-find = Find
download-hint = Paste a link to a song, for example from YouTube or Bandcamp.
download-looking = Looking up the link…
download-folder = Folder
download-change = Change
download-recent = Recent downloads
download-cancel = Cancel download: { $name }
download-update = Update yt-dlp
download-install = Install yt-dlp
download-installing = Installing yt-dlp…
download-tool-missing = yt-dlp is needed
download-tool-description = Downloading from links uses yt-dlp, a free program. MusiQ fetches it from its official GitHub release and checks the file.
download-install-failed = yt-dlp could not be installed
download-error-unsupported = This link is not supported.
download-error-no-audio = There is no audio here that MusiQ can save.
download-error-playlist = Playlists are not supported yet. Paste the link of a single song.
download-error-live = Live streams cannot be downloaded.
download-error-unavailable = This is private, removed or not available.
download-error-network = Could not connect. Check your internet connection.
download-error-tool = yt-dlp did not run.
download-error-disk = The file could not be saved.
download-error-other = The download failed.
download-found = Song found. You can change its details before downloading.
download-not-updated = yt-dlp was not updated
download-not-updated-description = The old version is still used. Check your internet connection and try again.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } is available
update-restarts = MusiQ closes, installs the update and opens again.
update-manual = Download the new version from the release page.
update-install = Download and install
update-open = Open release page
update-downloading = Downloading the update…
update-installing = Installing…
update-changes = What's new
update-check = Check for updates
update-checking = Checking for updates…
update-current = MusiQ is up to date.
update-error-network = Could not connect. Check your internet connection.
update-error-disk = The update could not be saved.
update-error-checksum = The downloaded file is damaged. Try again.
update-error-other = The update failed.
update-later = Later
