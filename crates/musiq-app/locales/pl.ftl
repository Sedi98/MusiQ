# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Wytnij
framework-copy = Kopiuj
framework-paste = Wklej
framework-select-all = Zaznacz wszystko
framework-clear = Wyczyść
framework-close = Zamknij
framework-search = Szukaj…
framework-no-results = Brak wyników

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } utwór
    [few] { $n } utwory
    [many] { $n } utworów
   *[other] { $n } utworu
}
count-song = { $count ->
    [one] { $n } piosenka
    [few] { $n } piosenki
    [many] { $n } piosenek
   *[other] { $n } piosenki
}
count-album = { $count ->
    [one] { $n } album
    [few] { $n } albumy
    [many] { $n } albumów
   *[other] { $n } albumu
}
count-artist = { $count ->
    [one] { $n } wykonawca
    [few] { $n } wykonawcy
    [many] { $n } wykonawców
   *[other] { $n } wykonawcy
}
count-genre = { $count ->
    [one] { $n } gatunek
    [few] { $n } gatunki
    [many] { $n } gatunków
   *[other] { $n } gatunku
}
count-folder = { $count ->
    [one] { $n } folder
    [few] { $n } foldery
    [many] { $n } folderów
   *[other] { $n } folderu
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minuta
    [few] { $n } minuty
    [many] { $n } minut
   *[other] { $n } minuty
}

## Pages: headings and sidebar labels
page-home = Start
page-songs = Wszystkie piosenki
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Piosenki
page-albums = Albumy
page-artists = Wykonawcy
page-genres = Gatunki
page-folders = Foldery
page-playlists = Playlisty
page-queue = Kolejka
page-settings = Ustawienia

## Fallback names for music without tags
various-artists = Różni wykonawcy
unknown-artist = Nieznany wykonawca
unknown-genre = Nieznany gatunek
# Used when a track has no name at all
track-fallback = Utwór

## Sidebar status while scanning (very narrow: one short word each)
scan = Skan
scan-failed = Błąd

## Search and library pages
search-placeholder = Szukaj piosenek, albumów, wykonawców
# Small chip in the search field
search-library = Biblioteka
nothing-found = Nic nie znaleziono
no-results-for = Brak wyników dla „{ $query }”.
results-for = Wyniki dla „{ $query }”
show-all = Pokaż wszystkie
disc = Płyta { $n }
back = ← Wstecz
recently-added = Ostatnio dodane
songs = Piosenki
album-not-found = Tego albumu nie ma w bibliotece
artist-not-found = Tego wykonawcy nie ma w bibliotece
genre-not-found = Tego gatunku nie ma w bibliotece
playlist-not-found = Ta playlista nie istnieje
no-albums = Brak albumów
no-albums-description = Twoje piosenki nie mają tagów albumów.
history-hint = Utwór pojawi się tutaj, gdy odtworzysz jego połowę (maksymalnie 4 minuty).
add-to-playlist-hint = Kliknij piosenkę prawym przyciskiem myszy, aby dodać ją do playlisty.
empty-library = Biblioteka jest pusta
empty-library-description = Dodaj folder zawierający muzykę.
scanning-folder = Skanowanie folderu
scanning-folder-description = Piosenki będą pojawiać się w miarę znajdowania.
no-songs = Nie znaleziono piosenek
no-songs-description = Dodaj folder z plikami MP3, FLAC, AAC, OGG, Opus, WAV lub AIFF.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } utwór nie jest w bibliotece
    [few] { $n } utwory nie są w bibliotece
    [many] { $n } utworów nie jest w bibliotece
   *[other] { $n } utworu nie jest w bibliotece
}

## Track table columns
column-title = Tytuł
column-artist = Wykonawca
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Odtworzenia
column-year = Rok
column-duration = Czas

## Buttons
# Verb: start playback
play = Odtwórz
pause = Pauza
shuffle = Losowo
previous = Poprzedni
next = Następny
play-next = Odtwórz jako następny
add-to-queue = Dodaj do kolejki
play-album = Odtwórz album
play-now = Odtwórz teraz
play-track = Odtwórz: { $title }
# Screen reader name of the row that is playing
playing = Odtwarzane
rename = Zmień nazwę
delete = Usuń
cancel = Anuluj
save = Zapisz
saving = Zapisywanie…
remove = Usuń
close = Zamknij
minimize = Minimalizuj
maximize = Maksymalizuj
restore = Przywróć
rescan = Skanuj ponownie
# Screen reader name of the "…" button
actions = Akcje

## Context menu
favorite-add = Dodaj do ulubionych
favorite-remove = Usuń z ulubionych
favorites = Ulubione
new-playlist-menu = Nowa playlista…
add-to-playlist = Dodaj do playlisty
move-up = Przenieś w górę
move-down = Przenieś w dół
remove-from-playlist = Usuń z playlisty
remove-from-queue = Usuń z kolejki
go-to-album = Przejdź do albumu
go-to-artist = Przejdź do wykonawcy
show-in-folder = Pokaż w folderze
edit-tags = Edytuj tagi…
edit-album-tags = Edytuj tagi albumu…
delete-from-computer = Usuń z komputera…
delete-album-from-computer = Usuń album z komputera…

## Delete confirmation
delete-song-title = Usunąć piosenkę?
delete-song-description = Plik „{ $name }” zostanie przeniesiony do kosza.
delete-songs-title = { $count ->
    [one] Usunąć { $n } piosenkę?
    [few] Usunąć { $n } piosenki?
    [many] Usunąć { $n } piosenek?
   *[other] Usunąć { $n } piosenki?
}
delete-songs-description = Pliki zostaną przeniesione do kosza.

## Folders page
add-folder = Dodaj folder
no-folders = Nie dodano folderów
no-folders-description = Dodaj folder zawierający muzykę.
queued = W kolejce
scanning-count = Skanowanie: { $tracks }
folder-unreadable = Nie można odczytać folderu
remove-folder-title = Usunąć folder z biblioteki?
remove-folder-description = Pliki na dysku nie zostaną usunięte.

## Playlists
most-played = Najczęściej odtwarzane
recently-played = Ostatnio odtwarzane
new-playlist = Nowa playlista
import-m3u = Importuj M3U
export-m3u = Eksportuj M3U
playlist-name = Nazwa playlisty
delete-playlist-title = Usunąć playlistę?
delete-playlist-description = Pliki muzyczne nie zostaną usunięte.

## Queue
waiting = { $n } w oczekiwaniu
clear-upcoming = Wyczyść nadchodzące
open-queue = Otwórz kolejkę
queue-empty = Kolejka jest pusta
queue-empty-description = Odtwórz piosenkę lub wybierz „Odtwórz jako następny” z menu kontekstowego.
queue-hint = Kliknij wiersz prawym przyciskiem myszy, aby go przenieść lub usunąć.

## Player bar
repeat-off = Powtarzanie: wył.
repeat-all = Powtarzanie: wszystkie
repeat-one = Powtarzanie: jeden utwór
now-playing-panel = Panel „Teraz odtwarzane”
mute = Wycisz
unmute = Wyłącz wyciszenie
sleep-timer = Wyłącznik czasowy
sleep-off = Wył.
sleep-end-of-track = Po zakończeniu utworu
audio-output = Wyjście audio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Teraz odtwarzane
close-panel = Zamknij panel
tab-lyrics = Tekst
# Tab with information about the current song
tab-about = Info
tab-queue = Kolejka
tab-label = Karta: { $name }
no-lyrics = Nie znaleziono tekstu tej piosenki.
no-lyrics-hint = Umieść obok pliku muzycznego plik .lrc o tej samej nazwie.
fact-artist = Wykonawca
fact-year = Rok
fact-genre = Gatunek
fact-track-number = Nr utworu
fact-duration = Czas trwania
fact-composer = Kompozytor
fact-lyricist = Autor tekstu
fact-producer = Producent
# Record label (music company)
fact-label = Wytwórnia
fact-format = Format
fact-audio = Audio
fact-size = Rozmiar
fact-plays = Odtworzenia
fact-by-artist = Więcej tego wykonawcy
fact-file = Plik
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } kanał
    [few] { $n } kanały
    [many] { $n } kanałów
   *[other] { $n } kanału
}

## Notifications
audio-device-failed = Urządzenie audio nie działa
audio-device-failed-description = Odtwarzanie zostało zatrzymane. Sprawdź urządzenie i spróbuj ponownie.
try-again = Spróbuj ponownie
file-unreadable = Nie można odczytać pliku
file-skipped = „{ $name }”: pominięto, odtwarzany jest następny utwór.
playlist-imported = Zaimportowano playlistę
playlist-not-imported = Nie zaimportowano playlisty
found-tracks = { $count ->
    [one] Znaleziono { $found } z { $n } utworu.
    [few] Znaleziono { $found } z { $n } utworów.
    [many] Znaleziono { $found } z { $n } utworów.
   *[other] Znaleziono { $found } z { $n } utworu.
}
playlist-exported = Wyeksportowano playlistę
exported-tracks = { $count ->
    [one] Wyeksportowano { $n } utwór.
    [few] Wyeksportowano { $n } utwory.
    [many] Wyeksportowano { $n } utworów.
   *[other] Wyeksportowano { $n } utworu.
}
playlist-not-exported = Nie wyeksportowano playlisty
playlist-not-exported-description = Plik nie został zapisany. Wybierz inną nazwę lub lokalizację.
all-failed = Nie udało się odtworzyć żadnego utworu. Sprawdź pliki.
tags-not-written = Tagi nie zostały zapisane
file-not-deleted = Nie usunięto pliku
file-not-deleted-description = Plik nadal istnieje. Nie można go usunąć z dysku bez kosza ani wtedy, gdy używa go inny program.
files-not-deleted = { $count ->
    [one] Nie udało się usunąć { $failed } z { $n } pliku.
    [few] Nie udało się usunąć { $failed } z { $n } plików.
    [many] Nie udało się usunąć { $failed } z { $n } plików.
   *[other] Nie udało się usunąć { $failed } z { $n } pliku.
}
folder-not-added = Nie dodano folderu
folder-nested = Ten folder znajduje się w folderze, który już dodano:

## Tag editor. Field names sit in a narrow column.
tag-title = Tytuł
tag-artist = Wykonawca
tag-album = Album
tag-album-artist = Wyk. albumu
tag-genre = Gatunek
tag-year = Rok
tag-track-number = Nr utworu
tag-disc-number = Nr płyty
tags-only-changed = Tylko pola, które zmienisz, zostaną zapisane we wszystkich utworach.
# Placeholder of a field whose value differs between tracks
tags-mixed = różne
tags-error-number = Rok, numer utworu i numer płyty mogą mieć najwyżej 4 cyfry.
tags-error-year = Rok musi mieć 4 cyfry.
# $reason is one of the tags-reason texts
tags-error-file = Nie udało się zapisać do pliku: { $reason }. Plik nie został zmieniony.
tags-wrote = { $count ->
    [one] Zapisano { $written } z { $n } pliku.
    [few] Zapisano { $written } z { $n } plików.
    [many] Zapisano { $written } z { $n } plików.
   *[other] Zapisano { $written } z { $n } pliku.
}
tags-unchanged = { $count ->
    [one] { $n } plik bez zmian: { $reason }.
    [few] { $n } pliki bez zmian: { $reason }.
    [many] { $n } plików bez zmian: { $reason }.
   *[other] { $n } pliku bez zmian: { $reason }.
}
tags-reason-denied = brak dostępu
tags-reason-missing = nie znaleziono pliku
tags-reason-disk-full = dysk jest pełny
tags-reason-busy = plik jest otwarty w innym programie
tags-reason-unsupported = nie można zapisać tagów w tym pliku

## Settings
language = Język
# Follow the operating system's choice (language)
language-system = Zgodnie z systemem
appearance = Wygląd
# Theme that follows the operating system
theme-system = Systemowy
theme-light = Jasny
theme-dark = Ciemny
animations = Animacje
animations-description = Ruch wskaźnika odtwarzania
gapless = Odtwarzanie bez przerw
gapless-description = Bez ciszy między utworami
gapless-overridden = Przenikanie jest włączone
crossfade = Przenikanie
crossfade-off = Wył.
replay-gain = Normalizacja głośności (ReplayGain)
replay-gain-off = Wył.
# ReplayGain mode: level every track on its own
replay-gain-track = Według utworu
replay-gain-album = Według albumu
analyzing = Analiza: { $done } / { $total }
system-default-device = Zgodnie z systemem
device-missing = { $name } (nie znaleziono)
equalizer = Korektor
equalizer-bands = 10 pasm
equalizer-custom = Własny
eq-flat = Płaski
eq-bass = Bas
eq-treble = Wysokie
eq-vocal = Wokal
eq-rock = Rock
eq-pop = Pop
eq-classical = Klasyczna
eq-jazz = Jazz
shortcuts = Skróty klawiszowe
library = Biblioteka
manage-folders = Zarządzaj folderami
about = O programie

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Spacja
help-play-pause = Odtwórz / pauza
help-next-previous = Następny / poprzedni
help-seek = Przewiń o 5 sekund do przodu / do tyłu
help-volume = Głośniej / ciszej
help-mute = Wycisz
help-shuffle = Losowo
help-repeat = Tryb powtarzania
help-search = Szukaj
help-back = Wstecz
help-clear-search = Wyczyść wyszukiwanie

## Download page
page-download = Pobieranie
page-download-short = Pobierz
download-link = Link do muzyki
download-paste = Wklej
download-find = Znajdź
download-hint = Wklej link do utworu, na przykład z YouTube lub Bandcamp.
download-looking = Sprawdzanie linku…
download-folder = Folder
download-change = Zmień
download-recent = Ostatnio pobrane
download-cancel = Anuluj pobieranie: { $name }
download-update = Zaktualizuj yt-dlp
download-install = Zainstaluj yt-dlp
download-installing = Instalowanie yt-dlp…
download-tool-missing = Potrzebny jest yt-dlp
download-tool-description = Pobieranie z linków korzysta z darmowego programu yt-dlp. MusiQ pobiera go z oficjalnego wydania na GitHubie i sprawdza plik.
download-install-failed = Nie udało się zainstalować yt-dlp
download-error-unsupported = Ten link nie jest obsługiwany.
download-error-no-audio = Nie ma tu dźwięku, który MusiQ mógłby zapisać.
download-error-playlist = Listy odtwarzania nie są jeszcze obsługiwane. Wklej link do jednego utworu.
download-error-live = Transmisji na żywo nie można pobrać.
download-error-unavailable = Materiał jest prywatny, usunięty lub niedostępny.
download-error-network = Brak połączenia. Sprawdź połączenie z internetem.
download-error-tool = Nie udało się uruchomić yt-dlp.
download-error-disk = Nie udało się zapisać pliku.
download-error-other = Pobieranie nie powiodło się.
download-found = Znaleziono utwór. Przed pobraniem możesz zmienić jego dane.
download-not-updated = Nie zaktualizowano yt-dlp
download-not-updated-description = Nadal używana jest stara wersja. Sprawdź połączenie i spróbuj ponownie.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = Dostępny jest MusiQ { $version }
update-restarts = MusiQ zamknie się, zainstaluje aktualizację i otworzy ponownie.
update-manual = Pobierz nową wersję ze strony wydania.
update-install = Pobierz i zainstaluj
update-open = Otwórz stronę wydania
update-downloading = Pobieranie aktualizacji…
update-installing = Instalowanie…
update-changes = Co nowego
update-check = Sprawdź aktualizacje
update-checking = Sprawdzanie aktualizacji…
update-current = MusiQ jest aktualny.
update-error-network = Nie można się połączyć. Sprawdź połączenie z internetem.
update-error-disk = Nie udało się zapisać aktualizacji.
update-error-checksum = Pobrany plik jest uszkodzony. Spróbuj ponownie.
update-error-other = Aktualizacja nie powiodła się.
update-later = Później
