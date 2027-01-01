# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Kəs
framework-copy = Kopyala
framework-paste = Yapışdır
framework-select-all = Hamısını seç
framework-clear = Təmizlə
framework-close = Bağla
framework-search = Axtar…
framework-no-results = Nəticə yoxdur

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } trek
   *[other] { $n } trek
}
count-song = { $count ->
    [one] { $n } mahnı
   *[other] { $n } mahnı
}
count-album = { $count ->
    [one] { $n } albom
   *[other] { $n } albom
}
count-artist = { $count ->
    [one] { $n } ifaçı
   *[other] { $n } ifaçı
}
count-genre = { $count ->
    [one] { $n } janr
   *[other] { $n } janr
}
count-folder = { $count ->
    [one] { $n } qovluq
   *[other] { $n } qovluq
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } dəqiqə
   *[other] { $n } dəqiqə
}

## Pages: headings and sidebar labels
page-home = Ana səhifə
page-songs = Bütün mahnılar
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Mahnılar
page-albums = Albomlar
page-artists = İfaçılar
page-genres = Janrlar
page-folders = Qovluqlar
page-playlists = Pleylistlər
page-queue = Növbə
page-settings = Parametrlər

## Fallback names for music without tags
various-artists = Müxtəlif ifaçılar
unknown-artist = Naməlum ifaçı
unknown-genre = Naməlum janr
# Used when a track has no name at all
track-fallback = Trek

## Sidebar status while scanning (very narrow: one short word each)
scan = Skan
scan-failed = Xəta

## Search and library pages
search-placeholder = Mahnı, albom, ifaçı axtar
# Small chip in the search field
search-library = Kitabxana
nothing-found = Heç nə tapılmadı
no-results-for = “{ $query }” üçün nəticə yoxdur.
results-for = “{ $query }” üzrə nəticələr
show-all = Hamısını göstər
disc = Disk { $n }
back = ← Geri
recently-added = Yaxında əlavə edilənlər
songs = Mahnılar
album-not-found = Bu albom kitabxanada yoxdur
artist-not-found = Bu ifaçı kitabxanada yoxdur
genre-not-found = Bu janr kitabxanada yoxdur
playlist-not-found = Bu pleylist mövcud deyil
no-albums = Albom yoxdur
no-albums-description = Mahnılarınızda albom etiketi yoxdur.
history-hint = Trekin yarısı (ən çox 4 dəqiqəsi) dinlənildikdən sonra o burada görünür.
add-to-playlist-hint = Pleylistə əlavə etmək üçün mahnının üzərinə sağ düymə ilə klikləyin.
empty-library = Kitabxananız boşdur
empty-library-description = Musiqi olan qovluq əlavə edin.
scanning-folder = Qovluq skan edilir
scanning-folder-description = Mahnılar tapıldıqca görünəcək.
no-songs = Mahnı tapılmadı
no-songs-description = MP3, FLAC, AAC, OGG, Opus, WAV və ya AIFF fayllarının olduğu qovluq əlavə edin.
# Short unit for album length, after a number
minutes-short = { $n } dəq
not-in-library = { $count ->
    [one] { $n } trek kitabxanada yoxdur
   *[other] { $n } trek kitabxanada yoxdur
}

## Track table columns
column-title = Başlıq
column-artist = İfaçı
column-album = Albom
# Column: how many times a song was played (noun)
column-plays = Dinləmə
column-year = İl
column-duration = Müddət

## Buttons
# Verb: start playback
play = Oynat
pause = Dayandır
shuffle = Qarışdır
previous = Əvvəlki
next = Növbəti
play-next = Növbəti olaraq oynat
add-to-queue = Növbəyə əlavə et
play-album = Albomu oynat
play-now = İndi oynat
play-track = Oynat: { $title }
# Screen reader name of the row that is playing
playing = Oynadılır
rename = Adını dəyiş
delete = Sil
cancel = Ləğv et
save = Yadda saxla
saving = Saxlanılır…
remove = Çıxar
close = Bağla
minimize = Kiçilt
maximize = Böyüt
restore = Bərpa et
rescan = Yenidən skan et
# Screen reader name of the "…" button
actions = Əməliyyatlar

## Context menu
favorite-add = Sevimlilərə əlavə et
favorite-remove = Sevimlilərdən çıxar
favorites = Sevimlilər
new-playlist-menu = Yeni pleylist…
add-to-playlist = Pleylistə əlavə et
move-up = Yuxarı apar
move-down = Aşağı apar
remove-from-playlist = Pleylistdən çıxar
remove-from-queue = Növbədən çıxar
go-to-album = Alboma keç
go-to-artist = İfaçıya keç
show-in-folder = Qovluqda göstər
edit-tags = Etiketləri redaktə et…
edit-album-tags = Albom etiketlərini redaktə et…
delete-from-computer = Kompüterdən sil…
delete-album-from-computer = Albomu kompüterdən sil…

## Delete confirmation
delete-song-title = Mahnı silinsin?
delete-song-description = “{ $name }” faylı zibil qutusuna köçürüləcək.
delete-songs-title = { $count ->
    [one] { $n } mahnı silinsin?
   *[other] { $n } mahnı silinsin?
}
delete-songs-description = Fayllar zibil qutusuna köçürüləcək.

## Folders page
add-folder = Qovluq əlavə et
no-folders = Heç bir qovluq əlavə edilməyib
no-folders-description = Musiqi olan qovluq əlavə edin.
queued = Növbədə
scanning-count = Skan edilir: { $tracks }
folder-unreadable = Qovluq oxuna bilmədi
remove-folder-title = Qovluq kitabxanadan çıxarılsın?
remove-folder-description = Diskdəki fayllar silinmir.

## Playlists
most-played = Ən çox dinlənilənlər
recently-played = Son dinlənilənlər
new-playlist = Yeni pleylist
import-m3u = M3U idxal et
export-m3u = M3U ixrac et
playlist-name = Pleylistin adı
delete-playlist-title = Pleylist silinsin?
delete-playlist-description = Musiqi faylları silinmir.

## Queue
waiting = { $n } gözləyir
clear-upcoming = Növbəti mahnıları təmizlə
open-queue = Növbəni aç
queue-empty = Növbə boşdur
queue-empty-description = Mahnı oynatın və ya sağ düymə menyusundan “Növbəti olaraq oynat” seçin.
queue-hint = Sıranı dəyişmək və ya treki çıxarmaq üçün sətrə sağ düymə ilə klikləyin.

## Player bar
repeat-off = Təkrar: söndürülüb
repeat-all = Təkrar: hamısı
repeat-one = Təkrar: bir trek
now-playing-panel = “İndi oynadılır” paneli
mute = Səsi bağla
unmute = Səsi aç
sleep-timer = Yuxu taymeri
sleep-off = Söndürülüb
sleep-end-of-track = Bu trekin sonunda
audio-output = Səs çıxışı

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = İndi oynadılır
close-panel = Paneli bağla
tab-lyrics = Sözlər
# Tab with information about the current song
tab-about = Haqqında
tab-queue = Növbə
tab-label = Vərəq: { $name }
no-lyrics = Bu mahnı üçün söz tapılmadı.
no-lyrics-hint = Yanına eyni adlı .lrc faylı qoyun.
fact-artist = İfaçı
fact-year = İl
fact-genre = Janr
fact-track-number = Trek №
fact-duration = Müddət
fact-composer = Bəstəkar
fact-lyricist = Söz müəllifi
fact-producer = Prodüser
# Record label (music company)
fact-label = Leybl
fact-format = Format
fact-audio = Audio
fact-size = Ölçü
fact-plays = Dinləmə
fact-by-artist = Bu ifaçıdan
fact-file = Fayl
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } kanal
   *[other] { $n } kanal
}

## Notifications
audio-device-failed = Audio cihazı işləmir
audio-device-failed-description = Oynatma dayandı. Cihazı yoxlayın və yenidən cəhd edin.
try-again = Yenidən cəhd et
file-unreadable = Fayl oxuna bilmədi
file-skipped = “{ $name }”: növbəti trekə keçildi.
playlist-imported = Pleylist idxal edildi
playlist-not-imported = Pleylist idxal edilmədi
found-tracks = { $count ->
    [one] { $found } trek tapıldı ({ $n } içərisindən).
   *[other] { $found } trek tapıldı ({ $n } içərisindən).
}
playlist-exported = Pleylist ixrac edildi
exported-tracks = { $count ->
    [one] { $n } trek ixrac edildi.
   *[other] { $n } trek ixrac edildi.
}
playlist-not-exported = Pleylist ixrac edilmədi
playlist-not-exported-description = Fayl yazılmadı. Başqa ad və ya yer seçin.
all-failed = Heç bir trek oynadıla bilmədi. Faylları yoxlayın.
tags-not-written = Etiketlər yazılmadı
file-not-deleted = Fayl silinmədi
file-not-deleted-description = Fayl hələ də yerindədir. Zibil qutusu olmayan diskdən və ya fayl başqa proqram tərəfindən istifadə olunarkən silinə bilməz.
files-not-deleted = { $count ->
    [one] { $failed } fayl silinmədi ({ $n } fayldan).
   *[other] { $failed } fayl silinmədi ({ $n } fayldan).
}
folder-not-added = Qovluq əlavə edilmədi
folder-nested = Bu qovluq artıq əlavə etdiyiniz qovluğun içindədir:

## Tag editor. Field names sit in a narrow column.
tag-title = Başlıq
tag-artist = İfaçı
tag-album = Albom
tag-album-artist = Albom ifaçısı
tag-genre = Janr
tag-year = İl
tag-track-number = Trek №
tag-disc-number = Disk №
tags-only-changed = Yalnız dəyişdirdiyiniz sahələr bütün treklərə yazılacaq.
# Placeholder of a field whose value differs between tracks
tags-mixed = müxtəlif
tags-error-number = İl, trek və disk nömrəsi ən çox 4 rəqəmli olmalıdır.
tags-error-year = İl 4 rəqəmli olmalıdır.
# $reason is one of the tags-reason texts
tags-error-file = Fayla yazmaq mümkün olmadı: { $reason }. Fayl dəyişdirilmədi.
tags-wrote = { $count ->
    [one] { $written } fayl yazıldı ({ $n } fayldan).
   *[other] { $written } fayl yazıldı ({ $n } fayldan).
}
tags-unchanged = { $count ->
    [one] { $n } fayl dəyişdirilmədi: { $reason }.
   *[other] { $n } fayl dəyişdirilmədi: { $reason }.
}
tags-reason-denied = giriş rədd edildi
tags-reason-missing = fayl tapılmadı
tags-reason-disk-full = disk doludur
tags-reason-busy = fayl başqa proqramda açıqdır
tags-reason-unsupported = bu fayla etiket yazmaq mümkün deyil

## Settings
language = Dil
# Follow the operating system's choice (language)
language-system = Sistem dili
appearance = Görünüş
# Theme that follows the operating system
theme-system = Sistem
theme-light = Açıq
theme-dark = Tünd
animations = Animasiyalar
animations-description = Oynatma göstəricisinin hərəkəti
gapless = Fasiləsiz oynatma
gapless-description = Treklər arasında sükut yoxdur
gapless-overridden = Yumşaq keçid aktivdir
crossfade = Yumşaq keçid
crossfade-off = Söndürülüb
replay-gain = Səs səviyyəsinin tənzimlənməsi (ReplayGain)
replay-gain-off = Söndürülüb
# ReplayGain mode: level every track on its own
replay-gain-track = Trek üzrə
replay-gain-album = Albom üzrə
analyzing = Təhlil edilir: { $done } / { $total }
system-default-device = Sistem standartı
device-missing = { $name } (tapılmadı)
equalizer = Ekvalayzer
equalizer-bands = 10 zolaq
equalizer-custom = Fərdi
eq-flat = Düz
eq-bass = Bas
eq-treble = Zil
eq-vocal = Vokal
eq-rock = Rok
eq-pop = Pop
eq-classical = Klassik
eq-jazz = Caz
shortcuts = Klaviatura qısayolları
library = Kitabxana
manage-folders = Qovluqları idarə et
about = Haqqında

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Boşluq
help-play-pause = Oynat / dayandır
help-next-previous = Növbəti / əvvəlki
help-seek = 5 saniyə irəli / geri
help-volume = Səsi artır / azalt
help-mute = Səsi bağla
help-shuffle = Qarışdır
help-repeat = Təkrar rejimi
help-search = Axtar
help-back = Geri
help-clear-search = Axtarışı təmizlə

## Download page
page-download = Endir
page-download-short = Endir
download-link = Musiqi linki
download-paste = Yapışdır
download-find = Tap
download-hint = Mahnı linkini yapışdırın, məsələn YouTube və ya Bandcamp-dan.
download-looking = Link yoxlanılır…
download-folder = Qovluq
download-change = Dəyiş
download-recent = Son endirmələr
download-cancel = Endirməni ləğv et: { $name }
download-update = yt-dlp-ni yenilə
download-install = yt-dlp-ni quraşdır
download-installing = yt-dlp quraşdırılır…
download-tool-missing = yt-dlp lazımdır
download-tool-description = Linkdən endirmə pulsuz yt-dlp proqramı ilə işləyir. MusiQ onu rəsmi GitHub relizindən yükləyir və faylı yoxlayır.
download-install-failed = yt-dlp quraşdırılmadı
download-error-unsupported = Bu link dəstəklənmir.
download-error-no-audio = Burada MusiQ-nun saxlaya biləcəyi səs yoxdur.
download-error-playlist = Pleylistlər hələ dəstəklənmir. Tək mahnının linkini yapışdırın.
download-error-live = Canlı yayımı endirmək olmur.
download-error-unavailable = Bu məzmun gizlidir, silinib və ya əlçatmazdır.
download-error-network = Qoşulmaq olmadı. İnternet bağlantısını yoxlayın.
download-error-tool = yt-dlp işə düşmədi.
download-error-disk = Faylı saxlamaq olmadı.
download-error-other = Endirmə alınmadı.
download-found = Mahnı tapıldı. Endirməzdən əvvəl məlumatları dəyişə bilərsiniz.
download-not-updated = yt-dlp yenilənmədi
download-not-updated-description = Köhnə versiya istifadə olunur. İnternet bağlantısını yoxlayıb yenidən cəhd edin.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } hazırdır
update-restarts = MusiQ bağlanacaq, güncəlləməni quraşdırıb yenidən açılacaq.
update-manual = Yeni versiyanı buraxılış səhifəsindən yükləyin.
update-install = Yüklə və quraşdır
update-open = Buraxılış səhifəsini aç
update-downloading = Güncəlləmə yüklənir…
update-installing = Quraşdırılır…
update-changes = Yeniliklər
update-check = Güncəlləməni yoxla
update-checking = Güncəlləmə yoxlanılır…
update-current = MusiQ ən son versiyadadır.
update-error-network = Qoşulmaq alınmadı. İnternet bağlantısını yoxlayın.
update-error-disk = Güncəlləməni yadda saxlamaq alınmadı.
update-error-checksum = Yüklənən fayl zədələnib. Yenidən cəhd edin.
update-error-other = Güncəlləmə alınmadı.
update-later = Sonra
