# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Knippen
framework-copy = Kopiëren
framework-paste = Plakken
framework-select-all = Alles selecteren
framework-clear = Wissen
framework-close = Sluiten
framework-search = Zoeken…
framework-no-results = Geen resultaten

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } nummer
   *[other] { $n } nummers
}
count-song = { $count ->
    [one] { $n } liedje
   *[other] { $n } liedjes
}
count-album = { $count ->
    [one] { $n } album
   *[other] { $n } albums
}
count-artist = { $count ->
    [one] { $n } artiest
   *[other] { $n } artiesten
}
count-genre = { $count ->
    [one] { $n } genre
   *[other] { $n } genres
}
count-folder = { $count ->
    [one] { $n } map
   *[other] { $n } mappen
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minuut
   *[other] { $n } minuten
}

## Pages: headings and sidebar labels
page-home = Start
page-songs = Alle liedjes
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Liedjes
page-albums = Albums
page-artists = Artiesten
page-genres = Genres
page-folders = Mappen
page-playlists = Afspeellijsten
page-queue = Wachtrij
page-settings = Instellingen

## Fallback names for music without tags
various-artists = Diverse artiesten
unknown-artist = Onbekende artiest
unknown-genre = Onbekend genre
# Used when a track has no name at all
track-fallback = Nummer

## Sidebar status while scanning (very narrow: one short word each)
scan = Scan
scan-failed = Mislukt

## Search and library pages
search-placeholder = Zoek naar liedjes, albums, artiesten
# Small chip in the search field
search-library = Bibliotheek
nothing-found = Niets gevonden
no-results-for = Geen resultaten voor “{ $query }”.
results-for = Resultaten voor “{ $query }”
show-all = Alles tonen
disc = Schijf { $n }
back = ← Terug
recently-added = Recent toegevoegd
songs = Liedjes
album-not-found = Dit album staat niet in de bibliotheek
artist-not-found = Deze artiest staat niet in de bibliotheek
genre-not-found = Dit genre staat niet in de bibliotheek
playlist-not-found = Deze afspeellijst bestaat niet
no-albums = Geen albums
no-albums-description = Uw liedjes hebben geen albumtags.
history-hint = Een nummer verschijnt hier zodra u de helft ervan hebt afgespeeld (maximaal 4 minuten).
add-to-playlist-hint = Klik met de rechtermuisknop op een liedje om het aan een afspeellijst toe te voegen.
empty-library = Uw bibliotheek is leeg
empty-library-description = Voeg een map met muziek toe.
scanning-folder = Map wordt gescand
scanning-folder-description = Liedjes verschijnen zodra ze gevonden worden.
no-songs = Geen liedjes gevonden
no-songs-description = Voeg een map toe met MP3-, FLAC-, AAC-, OGG-, Opus-, WAV- of AIFF-bestanden.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } nummer niet in de bibliotheek
   *[other] { $n } nummers niet in de bibliotheek
}

## Track table columns
column-title = Titel
column-artist = Artiest
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Gespeeld
column-year = Jaar
column-duration = Duur

## Buttons
# Verb: start playback
play = Afspelen
pause = Pauzeren
shuffle = Willekeurig
previous = Vorige
next = Volgende
play-next = Hierna afspelen
add-to-queue = Toevoegen aan wachtrij
play-album = Album afspelen
play-now = Nu afspelen
play-track = Afspelen: { $title }
# Screen reader name of the row that is playing
playing = Speelt af
rename = Hernoemen
delete = Verwijderen
cancel = Annuleren
save = Opslaan
saving = Wordt opgeslagen…
remove = Verwijderen
close = Sluiten
minimize = Minimaliseren
maximize = Maximaliseren
restore = Herstellen
rescan = Opnieuw scannen
# Screen reader name of the "…" button
actions = Acties

## Context menu
favorite-add = Toevoegen aan favorieten
favorite-remove = Verwijderen uit favorieten
favorites = Favorieten
new-playlist-menu = Nieuwe afspeellijst…
add-to-playlist = Toevoegen aan afspeellijst
move-up = Omhoog verplaatsen
move-down = Omlaag verplaatsen
remove-from-playlist = Verwijderen uit afspeellijst
remove-from-queue = Verwijderen uit wachtrij
go-to-album = Naar album
go-to-artist = Naar artiest
show-in-folder = Tonen in map
edit-tags = Tags bewerken…
edit-album-tags = Albumtags bewerken…
delete-from-computer = Van computer verwijderen…
delete-album-from-computer = Album van computer verwijderen…

## Delete confirmation
delete-song-title = Liedje verwijderen?
delete-song-description = Het bestand “{ $name }” wordt naar de prullenbak verplaatst.
delete-songs-title = { $count ->
    [one] { $n } liedje verwijderen?
   *[other] { $n } liedjes verwijderen?
}
delete-songs-description = De bestanden worden naar de prullenbak verplaatst.

## Folders page
add-folder = Map toevoegen
no-folders = Geen mappen toegevoegd
no-folders-description = Voeg een map met muziek toe.
queued = In wachtrij
scanning-count = Scannen: { $tracks }
folder-unreadable = Map kon niet worden gelezen
remove-folder-title = Map uit de bibliotheek verwijderen?
remove-folder-description = Bestanden op de schijf worden niet verwijderd.

## Playlists
most-played = Meest afgespeeld
recently-played = Recent afgespeeld
new-playlist = Nieuwe afspeellijst
import-m3u = M3U importeren
export-m3u = M3U exporteren
playlist-name = Naam van afspeellijst
delete-playlist-title = Afspeellijst verwijderen?
delete-playlist-description = Muziekbestanden worden niet verwijderd.

## Queue
waiting = { $n } wachtend
clear-upcoming = Komende nummers wissen
open-queue = Wachtrij openen
queue-empty = De wachtrij is leeg
queue-empty-description = Speel een liedje af of kies “Hierna afspelen” in het contextmenu.
queue-hint = Klik met de rechtermuisknop op een rij om de volgorde te wijzigen of de rij te verwijderen.

## Player bar
repeat-off = Herhalen: uit
repeat-all = Herhalen: alles
repeat-one = Herhalen: één nummer
now-playing-panel = Paneel “Wordt nu afgespeeld”
mute = Dempen
unmute = Dempen opheffen
sleep-timer = Slaaptimer
sleep-off = Uit
sleep-end-of-track = Aan het einde van dit nummer
audio-output = Audio-uitvoer

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Wordt nu afgespeeld
close-panel = Paneel sluiten
tab-lyrics = Songtekst
# Tab with information about the current song
tab-about = Info
tab-queue = Wachtrij
tab-label = Tabblad: { $name }
no-lyrics = Geen songtekst gevonden voor dit liedje.
no-lyrics-hint = Plaats een .lrc-bestand met dezelfde naam ernaast.
fact-artist = Artiest
fact-year = Jaar
fact-genre = Genre
fact-track-number = Tracknr.
fact-duration = Duur
fact-composer = Componist
fact-lyricist = Tekstschrijver
fact-producer = Producent
# Record label (music company)
fact-label = Label
fact-format = Formaat
fact-audio = Audio
fact-size = Grootte
fact-plays = Gespeeld
fact-by-artist = Van deze artiest
fact-file = Bestand
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } kanaal
   *[other] { $n } kanalen
}

## Notifications
audio-device-failed = Audioapparaat werkt niet
audio-device-failed-description = Het afspelen is gestopt. Controleer het apparaat en probeer het opnieuw.
try-again = Opnieuw proberen
file-unreadable = Bestand kon niet worden gelezen
file-skipped = “{ $name }”: overgeslagen, verder met het volgende nummer.
playlist-imported = Afspeellijst geïmporteerd
playlist-not-imported = Afspeellijst niet geïmporteerd
found-tracks = { $count ->
    [one] { $found } van { $n } nummer gevonden.
   *[other] { $found } van { $n } nummers gevonden.
}
playlist-exported = Afspeellijst geëxporteerd
exported-tracks = { $count ->
    [one] { $n } nummer geëxporteerd.
   *[other] { $n } nummers geëxporteerd.
}
playlist-not-exported = Afspeellijst niet geëxporteerd
playlist-not-exported-description = Het bestand is niet opgeslagen. Kies een andere naam of locatie.
all-failed = Geen enkel nummer kon worden afgespeeld. Controleer de bestanden.
tags-not-written = Tags niet geschreven
file-not-deleted = Bestand niet verwijderd
file-not-deleted-description = Het bestand staat nog op zijn plek. Het kan niet van een schijf zonder prullenbak worden verwijderd, of terwijl een ander programma het gebruikt.
files-not-deleted = { $count ->
    [one] { $failed } van { $n } bestand kon niet worden verwijderd.
   *[other] { $failed } van { $n } bestanden konden niet worden verwijderd.
}
folder-not-added = Map niet toegevoegd
folder-nested = Deze map staat in een map die u al hebt toegevoegd:

## Tag editor. Field names sit in a narrow column.
tag-title = Titel
tag-artist = Artiest
tag-album = Album
tag-album-artist = Albumartiest
tag-genre = Genre
tag-year = Jaar
tag-track-number = Tracknr.
tag-disc-number = Schijf #
tags-only-changed = Alleen de velden die u wijzigt, worden bij alle nummers geschreven.
# Placeholder of a field whose value differs between tracks
tags-mixed = gemengd
tags-error-number = Jaar, tracknummer en schijfnummer mogen maximaal 4 cijfers hebben.
tags-error-year = Het jaar moet uit 4 cijfers bestaan.
# $reason is one of the tags-reason texts
tags-error-file = Kan niet naar het bestand schrijven: { $reason }. Het bestand is niet gewijzigd.
tags-wrote = { $count ->
    [one] { $written } van { $n } bestand geschreven.
   *[other] { $written } van { $n } bestanden geschreven.
}
tags-unchanged = { $count ->
    [one] { $n } bestand ongewijzigd: { $reason }.
   *[other] { $n } bestanden ongewijzigd: { $reason }.
}
tags-reason-denied = toegang geweigerd
tags-reason-missing = bestand niet gevonden
tags-reason-disk-full = schijf is vol
tags-reason-busy = bestand is open in een ander programma
tags-reason-unsupported = tags kunnen niet naar dit bestand worden geschreven

## Settings
language = Taal
# Follow the operating system's choice (language)
language-system = Systeemstandaard
appearance = Weergave
# Theme that follows the operating system
theme-system = Systeem
theme-light = Licht
theme-dark = Donker
animations = Animaties
animations-description = Beweging van de afspeelindicator
gapless = Naadloos afspelen
gapless-description = Geen stilte tussen nummers
gapless-overridden = Crossfade staat aan
crossfade = Crossfade
crossfade-off = Uit
replay-gain = Volumenormalisatie (ReplayGain)
replay-gain-off = Uit
# ReplayGain mode: level every track on its own
replay-gain-track = Per nummer
replay-gain-album = Per album
analyzing = Analyseren: { $done } / { $total }
system-default-device = Systeemstandaard
device-missing = { $name } (niet gevonden)
equalizer = Equalizer
equalizer-bands = 10 banden
equalizer-custom = Aangepast
eq-flat = Vlak
eq-bass = Bas
eq-treble = Hoog
eq-vocal = Zang
eq-rock = Rock
eq-pop = Pop
eq-classical = Klassiek
eq-jazz = Jazz
shortcuts = Sneltoetsen
library = Bibliotheek
manage-folders = Mappen beheren
about = Info

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Spatiebalk
help-play-pause = Afspelen / pauzeren
help-next-previous = Volgende / vorige
help-seek = 5 seconden vooruit / terug
help-volume = Geluid omhoog / omlaag
help-mute = Dempen
help-shuffle = Willekeurig afspelen
help-repeat = Herhaalmodus
help-search = Zoeken
help-back = Terug
help-clear-search = Zoekopdracht wissen

## Download page
page-download = Downloaden
page-download-short = Download
download-link = Muzieklink
download-paste = Plakken
download-find = Zoeken
download-hint = Plak de link van een nummer, bijvoorbeeld van YouTube of Bandcamp.
download-looking = Link wordt gecontroleerd…
download-folder = Map
download-change = Wijzigen
download-recent = Recente downloads
download-cancel = Download annuleren: { $name }
download-update = yt-dlp bijwerken
download-install = yt-dlp installeren
download-installing = yt-dlp wordt geïnstalleerd…
download-tool-missing = yt-dlp is nodig
download-tool-description = Downloaden via een link gebruikt yt-dlp, een gratis programma. MusiQ haalt het uit de officiële GitHub-release en controleert het bestand.
download-install-failed = yt-dlp kon niet worden geïnstalleerd
download-error-unsupported = Deze link wordt niet ondersteund.
download-error-no-audio = Hier is geen geluid dat MusiQ kan opslaan.
download-error-playlist = Afspeellijsten worden nog niet ondersteund. Plak de link van één nummer.
download-error-live = Livestreams kunnen niet worden gedownload.
download-error-unavailable = Dit is privé, verwijderd of niet beschikbaar.
download-error-network = Geen verbinding. Controleer je internetverbinding.
download-error-tool = yt-dlp is niet gestart.
download-error-disk = Het bestand kon niet worden opgeslagen.
download-error-other = Downloaden is mislukt.
download-found = Nummer gevonden. Je kunt de gegevens wijzigen voor het downloaden.
download-not-updated = yt-dlp is niet bijgewerkt
download-not-updated-description = De oude versie wordt nog gebruikt. Controleer je verbinding en probeer het opnieuw.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } is beschikbaar
update-restarts = MusiQ sluit, installeert de update en opent opnieuw.
update-manual = Download de nieuwe versie van de releasepagina.
update-install = Downloaden en installeren
update-open = Releasepagina openen
update-downloading = Update downloaden…
update-installing = Installeren…
update-changes = Wat is er nieuw
update-check = Controleren op updates
update-checking = Controleren op updates…
update-current = MusiQ is up-to-date.
update-error-network = Geen verbinding. Controleer je internetverbinding.
update-error-disk = De update kon niet worden opgeslagen.
update-error-checksum = Het gedownloade bestand is beschadigd. Probeer het opnieuw.
update-error-other = De update is mislukt.
update-later = Later
