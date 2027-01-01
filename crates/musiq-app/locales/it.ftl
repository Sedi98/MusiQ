# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Taglia
framework-copy = Copia
framework-paste = Incolla
framework-select-all = Seleziona tutto
framework-clear = Cancella
framework-close = Chiudi
framework-search = Cerca…
framework-no-results = Nessun risultato

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } brano
   *[other] { $n } brani
}
count-song = { $count ->
    [one] { $n } brano
   *[other] { $n } brani
}
count-album = { $count ->
    [one] { $n } album
   *[other] { $n } album
}
count-artist = { $count ->
    [one] { $n } artista
   *[other] { $n } artisti
}
count-genre = { $count ->
    [one] { $n } genere
   *[other] { $n } generi
}
count-folder = { $count ->
    [one] { $n } cartella
   *[other] { $n } cartelle
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minuto
   *[other] { $n } minuti
}

## Pages: headings and sidebar labels
page-home = Home
page-songs = Tutti i brani
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Brani
page-albums = Album
page-artists = Artisti
page-genres = Generi
page-folders = Cartelle
page-playlists = Playlist
page-queue = Coda
page-settings = Impostazioni

## Fallback names for music without tags
various-artists = Vari artisti
unknown-artist = Artista sconosciuto
unknown-genre = Genere sconosciuto
# Used when a track has no name at all
track-fallback = Brano

## Sidebar status while scanning (very narrow: one short word each)
scan = Analisi
scan-failed = Errore

## Search and library pages
search-placeholder = Cerca brani, album, artisti
# Small chip in the search field
search-library = Libreria
nothing-found = Nessun risultato
no-results-for = Nessun risultato per «{ $query }».
results-for = Risultati per «{ $query }»
show-all = Mostra tutto
disc = Disco { $n }
back = ← Indietro
recently-added = Aggiunti di recente
songs = Brani
album-not-found = Questo album non è nella libreria
artist-not-found = Questo artista non è nella libreria
genre-not-found = Questo genere non è nella libreria
playlist-not-found = Questa playlist non esiste
no-albums = Nessun album
no-albums-description = I tuoi brani non hanno tag di album.
history-hint = Un brano compare qui quando ne hai ascoltato la metà (4 minuti al massimo).
add-to-playlist-hint = Fai clic destro su un brano per aggiungerlo alla playlist.
empty-library = La libreria è vuota
empty-library-description = Aggiungi una cartella che contiene musica.
scanning-folder = Scansione della cartella
scanning-folder-description = I brani compariranno man mano che vengono trovati.
no-songs = Nessun brano trovato
no-songs-description = Aggiungi una cartella con file MP3, FLAC, AAC, OGG, Opus, WAV o AIFF.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } brano non è nella libreria
   *[other] { $n } brani non sono nella libreria
}

## Track table columns
column-title = Titolo
column-artist = Artista
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Riproduzioni
column-year = Anno
column-duration = Durata

## Buttons
# Verb: start playback
play = Riproduci
pause = Pausa
shuffle = Casuale
previous = Precedente
next = Successivo
play-next = Riproduci dopo
add-to-queue = Aggiungi alla coda
play-album = Riproduci album
play-now = Riproduci ora
play-track = Riproduci: { $title }
# Screen reader name of the row that is playing
playing = In riproduzione
rename = Rinomina
delete = Elimina
cancel = Annulla
save = Salva
saving = Salvataggio…
remove = Rimuovi
close = Chiudi
minimize = Riduci a icona
maximize = Ingrandisci
restore = Ripristina
rescan = Scansiona di nuovo
# Screen reader name of the "…" button
actions = Azioni

## Context menu
favorite-add = Aggiungi ai preferiti
favorite-remove = Rimuovi dai preferiti
favorites = Preferiti
new-playlist-menu = Nuova playlist…
add-to-playlist = Aggiungi alla playlist
move-up = Sposta su
move-down = Sposta giù
remove-from-playlist = Rimuovi dalla playlist
remove-from-queue = Rimuovi dalla coda
go-to-album = Vai all'album
go-to-artist = Vai all'artista
show-in-folder = Mostra nella cartella
edit-tags = Modifica tag…
edit-album-tags = Modifica tag dell'album…
delete-from-computer = Elimina dal computer…
delete-album-from-computer = Elimina l'album dal computer…

## Delete confirmation
delete-song-title = Eliminare il brano?
delete-song-description = Il file «{ $name }» verrà spostato nel cestino.
delete-songs-title = { $count ->
    [one] Eliminare { $n } brano?
   *[other] Eliminare { $n } brani?
}
delete-songs-description = I file verranno spostati nel cestino.

## Folders page
add-folder = Aggiungi cartella
no-folders = Nessuna cartella aggiunta
no-folders-description = Aggiungi una cartella che contiene musica.
queued = In coda
scanning-count = Scansione: { $tracks }
folder-unreadable = Impossibile leggere la cartella
remove-folder-title = Rimuovere la cartella dalla libreria?
remove-folder-description = I file sul disco non vengono eliminati.

## Playlists
most-played = Più ascoltati
recently-played = Ascoltati di recente
new-playlist = Nuova playlist
import-m3u = Importa M3U
export-m3u = Esporta M3U
playlist-name = Nome della playlist
delete-playlist-title = Eliminare la playlist?
delete-playlist-description = I file musicali non vengono eliminati.

## Queue
waiting = { $n } in attesa
clear-upcoming = Svuota i prossimi
open-queue = Apri la coda
queue-empty = La coda è vuota
queue-empty-description = Riproduci un brano o scegli «Riproduci dopo» dal menu contestuale.
queue-hint = Fai clic destro su una riga per riordinarla o rimuoverla.

## Player bar
repeat-off = Ripeti: disattivato
repeat-all = Ripeti: tutto
repeat-one = Ripeti: un brano
now-playing-panel = Pannello di riproduzione
mute = Disattiva audio
unmute = Riattiva audio
sleep-timer = Timer di spegnimento
sleep-off = Disattivato
sleep-end-of-track = Alla fine di questo brano
audio-output = Uscita audio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = In riproduzione
close-panel = Chiudi pannello
tab-lyrics = Testo
# Tab with information about the current song
tab-about = Info
tab-queue = Coda
tab-label = Scheda: { $name }
no-lyrics = Nessun testo trovato per questo brano.
no-lyrics-hint = Metti un file .lrc con lo stesso nome accanto al file audio.
fact-artist = Artista
fact-year = Anno
fact-genre = Genere
fact-track-number = N. brano
fact-duration = Durata
fact-composer = Compositore
fact-lyricist = Paroliere
fact-producer = Produttore
# Record label (music company)
fact-label = Etichetta
fact-format = Formato
fact-audio = Audio
fact-size = Dimensione
fact-plays = Riproduzioni
fact-by-artist = Dello stesso artista
fact-file = File
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } canale
   *[other] { $n } canali
}

## Notifications
audio-device-failed = Il dispositivo audio non funziona
audio-device-failed-description = La riproduzione si è interrotta. Controlla il dispositivo e riprova.
try-again = Riprova
file-unreadable = Impossibile leggere il file
file-skipped = «{ $name }»: passato al brano successivo.
playlist-imported = Playlist importata
playlist-not-imported = Playlist non importata
found-tracks = { $count ->
    [one] Brani trovati: { $found } di { $n }.
   *[other] Brani trovati: { $found } di { $n }.
}
playlist-exported = Playlist esportata
exported-tracks = { $count ->
    [one] Esportato { $n } brano.
   *[other] Esportati { $n } brani.
}
playlist-not-exported = Playlist non esportata
playlist-not-exported-description = Il file non è stato scritto. Scegli un altro nome o percorso.
all-failed = Non è stato possibile riprodurre alcun brano. Controlla i file.
tags-not-written = Tag non scritti
file-not-deleted = File non eliminato
file-not-deleted-description = Il file è ancora lì. Non può essere eliminato da un disco senza cestino o mentre lo usa un altro programma.
files-not-deleted = { $count ->
    [one] Impossibile eliminare { $failed } file su { $n }.
   *[other] Impossibile eliminare { $failed } file su { $n }.
}
folder-not-added = Cartella non aggiunta
folder-nested = Questa cartella si trova all'interno di una cartella già aggiunta:

## Tag editor. Field names sit in a narrow column.
tag-title = Titolo
tag-artist = Artista
tag-album = Album
tag-album-artist = Artista dell'album
tag-genre = Genere
tag-year = Anno
tag-track-number = N. brano
tag-disc-number = N. disco
tags-only-changed = Verranno scritti in tutti i brani solo i campi che modifichi.
# Placeholder of a field whose value differs between tracks
tags-mixed = vari
tags-error-number = Anno, numero di brano e numero di disco devono avere al massimo 4 cifre.
tags-error-year = L'anno deve avere 4 cifre.
# $reason is one of the tags-reason texts
tags-error-file = Impossibile scrivere nel file: { $reason }. Il file non è stato modificato.
tags-wrote = { $count ->
    [one] File scritti: { $written } di { $n }.
   *[other] File scritti: { $written } di { $n }.
}
tags-unchanged = { $count ->
    [one] { $n } file non modificato: { $reason }.
   *[other] { $n } file non modificati: { $reason }.
}
tags-reason-denied = accesso negato
tags-reason-missing = file non trovato
tags-reason-disk-full = il disco è pieno
tags-reason-busy = il file è aperto in un altro programma
tags-reason-unsupported = non è possibile scrivere tag in questo file

## Settings
language = Lingua
# Follow the operating system's choice (language)
language-system = Predefinita di sistema
appearance = Aspetto
# Theme that follows the operating system
theme-system = Sistema
theme-light = Chiaro
theme-dark = Scuro
animations = Animazioni
animations-description = Movimento dell'indicatore di riproduzione
gapless = Riproduzione senza pause
gapless-description = Nessun silenzio tra i brani
gapless-overridden = La dissolvenza incrociata è attiva
crossfade = Dissolvenza incrociata
crossfade-off = Disattivata
replay-gain = Normalizzazione del volume (ReplayGain)
replay-gain-off = Disattivata
# ReplayGain mode: level every track on its own
replay-gain-track = Per brano
replay-gain-album = Album
analyzing = Analisi: { $done } / { $total }
system-default-device = Predefinito di sistema
device-missing = { $name } (non trovato)
equalizer = Equalizzatore
equalizer-bands = 10 bande
equalizer-custom = Personalizzato
eq-flat = Piatto
eq-bass = Bassi
eq-treble = Acuti
eq-vocal = Voce
eq-rock = Rock
eq-pop = Pop
eq-classical = Classica
eq-jazz = Jazz
shortcuts = Scorciatoie da tastiera
library = Libreria
manage-folders = Gestisci cartelle
about = Informazioni

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Spazio
help-play-pause = Riproduci / pausa
help-next-previous = Successivo / precedente
help-seek = Avanti / indietro di 5 secondi
help-volume = Volume su / giù
help-mute = Disattiva audio
help-shuffle = Casuale
help-repeat = Modalità di ripetizione
help-search = Cerca
help-back = Indietro
help-clear-search = Cancella ricerca

## Download page
page-download = Scarica
page-download-short = Scarica
download-link = Link della musica
download-paste = Incolla
download-find = Cerca
download-hint = Incolla il link di un brano, per esempio da YouTube o Bandcamp.
download-looking = Controllo del link…
download-folder = Cartella
download-change = Cambia
download-recent = Download recenti
download-cancel = Annulla download: { $name }
download-update = Aggiorna yt-dlp
download-install = Installa yt-dlp
download-installing = Installazione di yt-dlp…
download-tool-missing = Serve yt-dlp
download-tool-description = Il download da link usa yt-dlp, un programma gratuito. MusiQ lo scarica dalla versione ufficiale su GitHub e verifica il file.
download-install-failed = Impossibile installare yt-dlp
download-error-unsupported = Questo link non è supportato.
download-error-no-audio = Qui non c’è audio che MusiQ possa salvare.
download-error-playlist = Le playlist non sono ancora supportate. Incolla il link di un solo brano.
download-error-live = Le dirette non si possono scaricare.
download-error-unavailable = Il contenuto è privato, rimosso o non disponibile.
download-error-network = Connessione non riuscita. Controlla la connessione a internet.
download-error-tool = yt-dlp non si è avviato.
download-error-disk = Impossibile salvare il file.
download-error-other = Download non riuscito.
download-found = Brano trovato. Puoi modificarne i dati prima di scaricarlo.
download-not-updated = yt-dlp non è stato aggiornato
download-not-updated-description = Resta in uso la vecchia versione. Controlla la connessione e riprova.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = È disponibile MusiQ { $version }
update-restarts = MusiQ si chiude, installa l’aggiornamento e si riapre.
update-manual = Scarica la nuova versione dalla pagina della release.
update-install = Scarica e installa
update-open = Apri la pagina della release
update-downloading = Download dell’aggiornamento…
update-installing = Installazione…
update-changes = Novità
update-check = Controlla aggiornamenti
update-checking = Controllo aggiornamenti…
update-current = MusiQ è aggiornato.
update-error-network = Connessione non riuscita. Controlla la connessione a internet.
update-error-disk = Impossibile salvare l’aggiornamento.
update-error-checksum = Il file scaricato è danneggiato. Riprova.
update-error-other = Aggiornamento non riuscito.
update-later = Più tardi
