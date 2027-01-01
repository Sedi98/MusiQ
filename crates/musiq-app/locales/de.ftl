# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Ausschneiden
framework-copy = Kopieren
framework-paste = Einfügen
framework-select-all = Alles auswählen
framework-clear = Leeren
framework-close = Schließen
framework-search = Suchen…
framework-no-results = Keine Ergebnisse

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } Titel
   *[other] { $n } Titel
}
count-song = { $count ->
    [one] { $n } Lied
   *[other] { $n } Lieder
}
count-album = { $count ->
    [one] { $n } Album
   *[other] { $n } Alben
}
count-artist = { $count ->
    [one] { $n } Künstler
   *[other] { $n } Künstler
}
count-genre = { $count ->
    [one] { $n } Genre
   *[other] { $n } Genres
}
count-folder = { $count ->
    [one] { $n } Ordner
   *[other] { $n } Ordner
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } Minute
   *[other] { $n } Minuten
}

## Pages: headings and sidebar labels
page-home = Start
page-songs = Alle Lieder
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Lieder
page-albums = Alben
page-artists = Künstler
page-genres = Genres
page-folders = Ordner
page-playlists = Playlists
page-queue = Warteschlange
page-settings = Einstellungen

## Fallback names for music without tags
various-artists = Verschiedene Künstler
unknown-artist = Unbekannter Künstler
unknown-genre = Unbekanntes Genre
# Used when a track has no name at all
track-fallback = Titel

## Sidebar status while scanning (very narrow: one short word each)
scan = Scan
scan-failed = Fehler

## Search and library pages
search-placeholder = Lieder, Alben, Künstler suchen
# Small chip in the search field
search-library = Bibliothek
nothing-found = Nichts gefunden
no-results-for = Keine Ergebnisse für „{ $query }“.
results-for = Ergebnisse für „{ $query }“
show-all = Alle anzeigen
disc = CD { $n }
back = ← Zurück
recently-added = Kürzlich hinzugefügt
songs = Lieder
album-not-found = Dieses Album ist nicht in der Bibliothek
artist-not-found = Dieser Künstler ist nicht in der Bibliothek
genre-not-found = Dieses Genre ist nicht in der Bibliothek
playlist-not-found = Diese Playlist existiert nicht
no-albums = Keine Alben
no-albums-description = Ihre Lieder haben keine Album-Tags.
history-hint = Ein Titel erscheint hier, sobald Sie die Hälfte davon gehört haben (höchstens 4 Minuten).
add-to-playlist-hint = Klicken Sie mit der rechten Maustaste auf ein Lied, um es zur Playlist hinzuzufügen.
empty-library = Ihre Bibliothek ist leer
empty-library-description = Fügen Sie einen Ordner mit Musik hinzu.
scanning-folder = Ordner wird durchsucht
scanning-folder-description = Lieder erscheinen, sobald sie gefunden werden.
no-songs = Keine Lieder gefunden
no-songs-description = Fügen Sie einen Ordner mit MP3-, FLAC-, AAC-, OGG-, Opus-, WAV- oder AIFF-Dateien hinzu.
# Short unit for album length, after a number
minutes-short = { $n } Min.
not-in-library = { $count ->
    [one] { $n } Titel nicht in der Bibliothek
   *[other] { $n } Titel nicht in der Bibliothek
}

## Track table columns
column-title = Titel
column-artist = Künstler
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Wiedergaben
column-year = Jahr
column-duration = Dauer

## Buttons
# Verb: start playback
play = Abspielen
pause = Pause
shuffle = Zufällig
previous = Vorheriger
next = Nächster
play-next = Als Nächstes abspielen
add-to-queue = Zur Warteschlange hinzufügen
play-album = Album abspielen
play-now = Jetzt abspielen
play-track = Abspielen: { $title }
# Screen reader name of the row that is playing
playing = Wird abgespielt
rename = Umbenennen
delete = Löschen
cancel = Abbrechen
save = Speichern
saving = Wird gespeichert…
remove = Entfernen
close = Schließen
minimize = Minimieren
maximize = Maximieren
restore = Wiederherstellen
rescan = Erneut durchsuchen
# Screen reader name of the "…" button
actions = Aktionen

## Context menu
favorite-add = Zu Favoriten hinzufügen
favorite-remove = Aus Favoriten entfernen
favorites = Favoriten
new-playlist-menu = Neue Playlist…
add-to-playlist = Zur Playlist hinzufügen
move-up = Nach oben
move-down = Nach unten
remove-from-playlist = Aus Playlist entfernen
remove-from-queue = Aus Warteschlange entfernen
go-to-album = Zum Album
go-to-artist = Zum Künstler
show-in-folder = Im Ordner anzeigen
edit-tags = Tags bearbeiten…
edit-album-tags = Album-Tags bearbeiten…
delete-from-computer = Vom Computer löschen…
delete-album-from-computer = Album vom Computer löschen…

## Delete confirmation
delete-song-title = Lied löschen?
delete-song-description = Die Datei „{ $name }“ wird in den Papierkorb verschoben.
delete-songs-title = { $count ->
    [one] { $n } Lied löschen?
   *[other] { $n } Lieder löschen?
}
delete-songs-description = Die Dateien werden in den Papierkorb verschoben.

## Folders page
add-folder = Ordner hinzufügen
no-folders = Keine Ordner hinzugefügt
no-folders-description = Fügen Sie einen Ordner mit Musik hinzu.
queued = In der Warteschlange
scanning-count = Wird durchsucht: { $tracks }
folder-unreadable = Ordner konnte nicht gelesen werden
remove-folder-title = Ordner aus der Bibliothek entfernen?
remove-folder-description = Dateien auf dem Datenträger werden nicht gelöscht.

## Playlists
most-played = Meistgespielt
recently-played = Zuletzt gespielt
new-playlist = Neue Playlist
import-m3u = M3U importieren
export-m3u = M3U exportieren
playlist-name = Playlist-Name
delete-playlist-title = Playlist löschen?
delete-playlist-description = Musikdateien werden nicht gelöscht.

## Queue
waiting = { $n } wartend
clear-upcoming = Nächste Titel entfernen
open-queue = Warteschlange öffnen
queue-empty = Die Warteschlange ist leer
queue-empty-description = Spielen Sie ein Lied ab oder wählen Sie im Kontextmenü „Als Nächstes abspielen“.
queue-hint = Klicken Sie mit der rechten Maustaste auf eine Zeile, um sie zu verschieben oder zu entfernen.

## Player bar
repeat-off = Wiederholen: aus
repeat-all = Wiederholen: alle
repeat-one = Wiederholen: ein Titel
now-playing-panel = Panel „Wird abgespielt“
mute = Stummschalten
unmute = Ton einschalten
sleep-timer = Schlaftimer
sleep-off = Aus
sleep-end-of-track = Am Ende dieses Titels
audio-output = Audioausgabe

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Wird abgespielt
close-panel = Panel schließen
tab-lyrics = Songtext
# Tab with information about the current song
tab-about = Info
tab-queue = Warteschlange
tab-label = Tab: { $name }
no-lyrics = Für dieses Lied wurde kein Songtext gefunden.
no-lyrics-hint = Legen Sie eine .lrc-Datei mit demselben Namen daneben ab.
fact-artist = Künstler
fact-year = Jahr
fact-genre = Genre
fact-track-number = Titelnr.
fact-duration = Dauer
fact-composer = Komponist
fact-lyricist = Texter
fact-producer = Produzent
# Record label (music company)
fact-label = Label
fact-format = Format
fact-audio = Audio
fact-size = Größe
fact-plays = Wiedergaben
fact-by-artist = Von diesem Künstler
fact-file = Datei
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } Kanal
   *[other] { $n } Kanäle
}

## Notifications
audio-device-failed = Audiogerät funktioniert nicht
audio-device-failed-description = Die Wiedergabe wurde beendet. Prüfen Sie das Gerät und versuchen Sie es erneut.
try-again = Erneut versuchen
file-unreadable = Datei konnte nicht gelesen werden
file-skipped = „{ $name }“: übersprungen, weiter mit dem nächsten Titel.
playlist-imported = Playlist importiert
playlist-not-imported = Playlist nicht importiert
found-tracks = { $count ->
    [one] { $found } von { $n } Titel gefunden.
   *[other] { $found } von { $n } Titeln gefunden.
}
playlist-exported = Playlist exportiert
exported-tracks = { $count ->
    [one] { $n } Titel exportiert.
   *[other] { $n } Titel exportiert.
}
playlist-not-exported = Playlist nicht exportiert
playlist-not-exported-description = Die Datei wurde nicht geschrieben. Wählen Sie einen anderen Namen oder Ort.
all-failed = Kein Titel konnte abgespielt werden. Prüfen Sie die Dateien.
tags-not-written = Tags nicht geschrieben
file-not-deleted = Datei nicht gelöscht
file-not-deleted-description = Die Datei ist noch vorhanden. Sie kann nicht gelöscht werden, wenn der Datenträger keinen Papierkorb hat oder ein anderes Programm die Datei verwendet.
files-not-deleted = { $count ->
    [one] { $failed } von { $n } Datei konnte nicht gelöscht werden.
   *[other] { $failed } von { $n } Dateien konnten nicht gelöscht werden.
}
folder-not-added = Ordner nicht hinzugefügt
folder-nested = Dieser Ordner liegt in einem Ordner, den Sie bereits hinzugefügt haben:

## Tag editor. Field names sit in a narrow column.
tag-title = Titel
tag-artist = Künstler
tag-album = Album
tag-album-artist = Album-Künstler
tag-genre = Genre
tag-year = Jahr
tag-track-number = Titelnr.
tag-disc-number = CD-Nr.
tags-only-changed = Nur die von Ihnen geänderten Felder werden in alle Titel geschrieben.
# Placeholder of a field whose value differs between tracks
tags-mixed = gemischt
tags-error-number = Jahr, Titel- und CD-Nummer dürfen höchstens 4 Ziffern haben.
tags-error-year = Das Jahr muss vierstellig sein.
# $reason is one of the tags-reason texts
tags-error-file = In die Datei konnte nicht geschrieben werden: { $reason }. Die Datei bleibt unverändert.
tags-wrote = { $count ->
    [one] { $written } von { $n } Datei geschrieben.
   *[other] { $written } von { $n } Dateien geschrieben.
}
tags-unchanged = { $count ->
    [one] { $n } Datei unverändert: { $reason }.
   *[other] { $n } Dateien unverändert: { $reason }.
}
tags-reason-denied = Zugriff verweigert
tags-reason-missing = Datei nicht gefunden
tags-reason-disk-full = Datenträger ist voll
tags-reason-busy = Datei ist in einem anderen Programm geöffnet
tags-reason-unsupported = für diese Datei können keine Tags geschrieben werden

## Settings
language = Sprache
# Follow the operating system's choice (language)
language-system = Systemstandard
appearance = Darstellung
# Theme that follows the operating system
theme-system = System
theme-light = Hell
theme-dark = Dunkel
animations = Animationen
animations-description = Bewegung der Wiedergabeanzeige
gapless = Lückenlose Wiedergabe
gapless-description = Keine Stille zwischen Titeln
gapless-overridden = Überblendung ist aktiviert
crossfade = Überblendung
crossfade-off = Aus
replay-gain = Lautstärkeangleichung (ReplayGain)
replay-gain-off = Aus
# ReplayGain mode: level every track on its own
replay-gain-track = Titel
replay-gain-album = Album
analyzing = Wird analysiert: { $done } / { $total }
system-default-device = Systemstandard
device-missing = { $name } (nicht gefunden)
equalizer = Equalizer
equalizer-bands = 10 Bänder
equalizer-custom = Benutzerdefiniert
eq-flat = Linear
eq-bass = Bass
eq-treble = Höhen
eq-vocal = Stimme
eq-rock = Rock
eq-pop = Pop
eq-classical = Klassik
eq-jazz = Jazz
shortcuts = Tastenkombinationen
library = Bibliothek
manage-folders = Ordner verwalten
about = Info

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Leertaste
help-play-pause = Abspielen / Pause
help-next-previous = Nächster / vorheriger Titel
help-seek = 5 Sekunden vor / zurück
help-volume = Lautstärke erhöhen / verringern
help-mute = Stummschalten
help-shuffle = Zufällige Wiedergabe
help-repeat = Wiederholungsmodus
help-search = Suchen
help-back = Zurück
help-clear-search = Suche löschen

## Download page
page-download = Herunterladen
page-download-short = Laden
download-link = Musiklink
download-paste = Einfügen
download-find = Suchen
download-hint = Fügen Sie den Link zu einem Song ein, zum Beispiel von YouTube oder Bandcamp.
download-looking = Link wird geprüft…
download-folder = Ordner
download-change = Ändern
download-recent = Letzte Downloads
download-cancel = Download abbrechen: { $name }
download-update = yt-dlp aktualisieren
download-install = yt-dlp installieren
download-installing = yt-dlp wird installiert…
download-tool-missing = yt-dlp wird benötigt
download-tool-description = Downloads über Links nutzen das freie Programm yt-dlp. MusiQ lädt es aus dem offiziellen GitHub-Release und prüft die Datei.
download-install-failed = yt-dlp konnte nicht installiert werden
download-error-unsupported = Dieser Link wird nicht unterstützt.
download-error-no-audio = Hier gibt es keinen Ton, den MusiQ speichern kann.
download-error-playlist = Playlists werden noch nicht unterstützt. Fügen Sie den Link eines einzelnen Songs ein.
download-error-live = Livestreams können nicht heruntergeladen werden.
download-error-unavailable = Der Inhalt ist privat, entfernt oder nicht verfügbar.
download-error-network = Keine Verbindung. Prüfen Sie Ihre Internetverbindung.
download-error-tool = yt-dlp konnte nicht gestartet werden.
download-error-disk = Die Datei konnte nicht gespeichert werden.
download-error-other = Der Download ist fehlgeschlagen.
download-found = Song gefunden. Sie können die Angaben vor dem Laden ändern.
download-not-updated = yt-dlp wurde nicht aktualisiert
download-not-updated-description = Die alte Version wird weiter verwendet. Prüfen Sie die Verbindung und versuchen Sie es erneut.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } ist verfügbar
update-restarts = MusiQ wird beendet, installiert das Update und startet neu.
update-manual = Lade die neue Version von der Release-Seite herunter.
update-install = Herunterladen und installieren
update-open = Release-Seite öffnen
update-downloading = Update wird heruntergeladen…
update-installing = Wird installiert…
update-changes = Neuerungen
update-check = Nach Updates suchen
update-checking = Suche nach Updates…
update-current = MusiQ ist aktuell.
update-error-network = Keine Verbindung. Prüfe deine Internetverbindung.
update-error-disk = Das Update konnte nicht gespeichert werden.
update-error-checksum = Die heruntergeladene Datei ist beschädigt. Versuche es erneut.
update-error-other = Das Update ist fehlgeschlagen.
update-later = Später
