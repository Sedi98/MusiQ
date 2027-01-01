# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Kes
framework-copy = Kopyala
framework-paste = Yapıştır
framework-select-all = Tümünü Seç
framework-clear = Temizle
framework-close = Kapat
framework-search = Ara…
framework-no-results = Sonuç yok

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } parça
   *[other] { $n } parça
}
count-song = { $count ->
    [one] { $n } şarkı
   *[other] { $n } şarkı
}
count-album = { $count ->
    [one] { $n } albüm
   *[other] { $n } albüm
}
count-artist = { $count ->
    [one] { $n } sanatçı
   *[other] { $n } sanatçı
}
count-genre = { $count ->
    [one] { $n } tür
   *[other] { $n } tür
}
count-folder = { $count ->
    [one] { $n } klasör
   *[other] { $n } klasör
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } dakika
   *[other] { $n } dakika
}

## Pages: headings and sidebar labels
page-home = Ana Sayfa
page-songs = Tüm şarkılar
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Şarkılar
page-albums = Albümler
page-artists = Sanatçılar
page-genres = Türler
page-folders = Klasörler
page-playlists = Çalma listeleri
page-queue = Kuyruk
page-settings = Ayarlar

## Fallback names for music without tags
various-artists = Çeşitli sanatçılar
unknown-artist = Bilinmeyen sanatçı
unknown-genre = Bilinmeyen tür
# Used when a track has no name at all
track-fallback = Parça

## Sidebar status while scanning (very narrow: one short word each)
scan = Tarama
scan-failed = Hata

## Search and library pages
search-placeholder = Şarkı, albüm, sanatçı ara
# Small chip in the search field
search-library = Kütüphane
nothing-found = Hiçbir şey bulunamadı
no-results-for = “{ $query }” için sonuç yok.
results-for = “{ $query }” için sonuçlar
show-all = Tümünü göster
disc = Disk { $n }
back = ← Geri
recently-added = Son eklenenler
songs = Şarkılar
album-not-found = Bu albüm kütüphanede yok
artist-not-found = Bu sanatçı kütüphanede yok
genre-not-found = Bu tür kütüphanede yok
playlist-not-found = Bu çalma listesi mevcut değil
no-albums = Albüm yok
no-albums-description = Şarkılarınızda albüm etiketi yok.
history-hint = Bir parça, yarısını (en fazla 4 dakikasını) dinlediğinizde burada görünür.
add-to-playlist-hint = Çalma listesine eklemek için bir şarkıya sağ tıklayın.
empty-library = Kütüphaneniz boş
empty-library-description = Müzik içeren bir klasör ekleyin.
scanning-folder = Klasör taranıyor
scanning-folder-description = Şarkılar bulundukça burada görünecek.
no-songs = Şarkı bulunamadı
no-songs-description = MP3, FLAC, AAC, OGG, Opus, WAV veya AIFF dosyaları içeren bir klasör ekleyin.
# Short unit for album length, after a number
minutes-short = { $n } dk
not-in-library = { $count ->
    [one] { $n } parça kütüphanede yok
   *[other] { $n } parça kütüphanede yok
}

## Track table columns
column-title = Başlık
column-artist = Sanatçı
column-album = Albüm
# Column: how many times a song was played (noun)
column-plays = Çalma
column-year = Yıl
column-duration = Süre

## Buttons
# Verb: start playback
play = Çal
pause = Duraklat
shuffle = Karışık
previous = Önceki
next = Sonraki
play-next = Sonraki olarak çal
add-to-queue = Kuyruğa ekle
play-album = Albümü çal
play-now = Şimdi çal
play-track = Çal: { $title }
# Screen reader name of the row that is playing
playing = Çalıyor
rename = Yeniden adlandır
delete = Sil
cancel = İptal
save = Kaydet
saving = Kaydediliyor…
remove = Kaldır
close = Kapat
minimize = Küçült
maximize = Büyüt
restore = Geri yükle
rescan = Yeniden tara
# Screen reader name of the "…" button
actions = İşlemler

## Context menu
favorite-add = Favorilere ekle
favorite-remove = Favorilerden çıkar
favorites = Favoriler
new-playlist-menu = Yeni çalma listesi…
add-to-playlist = Çalma listesine ekle
move-up = Yukarı taşı
move-down = Aşağı taşı
remove-from-playlist = Çalma listesinden kaldır
remove-from-queue = Kuyruktan kaldır
go-to-album = Albüme git
go-to-artist = Sanatçıya git
show-in-folder = Klasörde göster
edit-tags = Etiketleri düzenle…
edit-album-tags = Albüm etiketlerini düzenle…
delete-from-computer = Bilgisayardan sil…
delete-album-from-computer = Albümü bilgisayardan sil…

## Delete confirmation
delete-song-title = Şarkı silinsin mi?
delete-song-description = “{ $name }” dosyası çöp kutusuna taşınacak.
delete-songs-title = { $count ->
    [one] { $n } şarkı silinsin mi?
   *[other] { $n } şarkı silinsin mi?
}
delete-songs-description = Dosyalar çöp kutusuna taşınacak.

## Folders page
add-folder = Klasör ekle
no-folders = Klasör eklenmedi
no-folders-description = Müzik içeren bir klasör ekleyin.
queued = Kuyrukta
scanning-count = Taranıyor: { $tracks }
folder-unreadable = Klasör okunamadı
remove-folder-title = Klasör kütüphaneden kaldırılsın mı?
remove-folder-description = Diskteki dosyalar silinmez.

## Playlists
most-played = En çok çalınanlar
recently-played = Son çalınanlar
new-playlist = Yeni çalma listesi
import-m3u = M3U içe aktar
export-m3u = M3U dışa aktar
playlist-name = Çalma listesi adı
delete-playlist-title = Çalma listesi silinsin mi?
delete-playlist-description = Müzik dosyaları silinmez.

## Queue
waiting = { $n } bekliyor
clear-upcoming = Sıradakileri temizle
open-queue = Kuyruğu aç
queue-empty = Kuyruk boş
queue-empty-description = Bir şarkı çalın veya sağ tık menüsünden “Sonraki olarak çal” seçin.
queue-hint = Sıralamayı değiştirmek veya kaldırmak için bir satıra sağ tıklayın.

## Player bar
repeat-off = Tekrar: kapalı
repeat-all = Tekrar: tümü
repeat-one = Tekrar: tek parça
now-playing-panel = Şu an çalan paneli
mute = Sesi kapat
unmute = Sesi aç
sleep-timer = Uyku zamanlayıcısı
sleep-off = Kapalı
sleep-end-of-track = Bu parçanın sonunda
audio-output = Ses çıkışı

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Şu an çalan
close-panel = Paneli kapat
tab-lyrics = Sözler
# Tab with information about the current song
tab-about = Hakkında
tab-queue = Kuyruk
tab-label = Sekme: { $name }
no-lyrics = Bu şarkı için söz bulunamadı.
no-lyrics-hint = Yanına aynı adlı bir .lrc dosyası koyun.
fact-artist = Sanatçı
fact-year = Yıl
fact-genre = Tür
fact-track-number = Parça No
fact-duration = Süre
fact-composer = Besteci
fact-lyricist = Söz yazarı
fact-producer = Yapımcı
# Record label (music company)
fact-label = Plak şirketi
fact-format = Biçim
fact-audio = Ses
fact-size = Boyut
fact-plays = Çalma
fact-by-artist = Bu sanatçıdan
fact-file = Dosya
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
    [one] { $n } kanal
   *[other] { $n } kanal
}

## Notifications
audio-device-failed = Ses aygıtı çalışmıyor
audio-device-failed-description = Oynatma durdu. Aygıtı kontrol edip tekrar deneyin.
try-again = Tekrar dene
file-unreadable = Dosya okunamadı
file-skipped = “{ $name }”: sonraki parçaya geçildi.
playlist-imported = Çalma listesi içe aktarıldı
playlist-not-imported = Çalma listesi içe aktarılamadı
found-tracks = { $count ->
    [one] { $n } parçadan { $found } tanesi bulundu.
   *[other] { $n } parçadan { $found } tanesi bulundu.
}
playlist-exported = Çalma listesi dışa aktarıldı
exported-tracks = { $count ->
    [one] { $n } parça dışa aktarıldı.
   *[other] { $n } parça dışa aktarıldı.
}
playlist-not-exported = Çalma listesi dışa aktarılamadı
playlist-not-exported-description = Dosya yazılmadı. Başka bir ad veya konum seçin.
all-failed = Hiçbir parça çalınamadı. Dosyaları kontrol edin.
tags-not-written = Etiketler yazılamadı
file-not-deleted = Dosya silinemedi
file-not-deleted-description = Dosya hâlâ duruyor. Çöp kutusu olmayan bir sürücüden veya başka bir program tarafından kullanılırken silinemez.
files-not-deleted = { $count ->
    [one] { $n } dosyadan { $failed } tanesi silinemedi.
   *[other] { $n } dosyadan { $failed } tanesi silinemedi.
}
folder-not-added = Klasör eklenemedi
folder-nested = Bu klasör, zaten eklediğiniz bir klasörün içinde:

## Tag editor. Field names sit in a narrow column.
tag-title = Başlık
tag-artist = Sanatçı
tag-album = Albüm
tag-album-artist = Albüm sanatçısı
tag-genre = Tür
tag-year = Yıl
tag-track-number = Parça No
tag-disc-number = Disk No
tags-only-changed = Yalnızca değiştirdiğiniz alanlar tüm parçalara yazılır.
# Placeholder of a field whose value differs between tracks
tags-mixed = karışık
tags-error-number = Yıl, parça ve disk numarası en fazla 4 haneli olmalıdır.
tags-error-year = Yıl 4 haneli olmalıdır.
# $reason is one of the tags-reason texts
tags-error-file = Dosyaya yazılamadı: { $reason }. Dosya değiştirilmedi.
tags-wrote = { $count ->
    [one] { $n } dosyadan { $written } tanesi yazıldı.
   *[other] { $n } dosyadan { $written } tanesi yazıldı.
}
tags-unchanged = { $count ->
    [one] { $n } dosya değiştirilmedi: { $reason }.
   *[other] { $n } dosya değiştirilmedi: { $reason }.
}
tags-reason-denied = erişim engellendi
tags-reason-missing = dosya bulunamadı
tags-reason-disk-full = disk dolu
tags-reason-busy = dosya başka bir programda açık
tags-reason-unsupported = bu dosyaya etiket yazılamaz

## Settings
language = Dil
# Follow the operating system's choice (language)
language-system = Sistem dili
appearance = Görünüm
# Theme that follows the operating system
theme-system = Sistem
theme-light = Açık
theme-dark = Koyu
animations = Animasyonlar
animations-description = Çalma göstergesinin hareketi
gapless = Kesintisiz çalma
gapless-description = Parçalar arasında sessizlik yok
gapless-overridden = Yumuşak geçiş açık
crossfade = Yumuşak geçiş
crossfade-off = Kapalı
replay-gain = Ses seviyesini eşitleme (ReplayGain)
replay-gain-off = Kapalı
# ReplayGain mode: level every track on its own
replay-gain-track = Parça başına
replay-gain-album = Albüm başına
analyzing = Analiz ediliyor: { $done } / { $total }
system-default-device = Sistem varsayılanı
device-missing = { $name } (bulunamadı)
equalizer = Ekolayzır
equalizer-bands = 10 bant
equalizer-custom = Özel
eq-flat = Düz
eq-bass = Bas
eq-treble = Tiz
eq-vocal = Vokal
eq-rock = Rock
eq-pop = Pop
eq-classical = Klasik
eq-jazz = Caz
shortcuts = Klavye kısayolları
library = Kütüphane
manage-folders = Klasörleri yönet
about = Hakkında

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Boşluk
help-play-pause = Çal / duraklat
help-next-previous = Sonraki / önceki
help-seek = 5 saniye ileri / geri
help-volume = Sesi artır / azalt
help-mute = Sesi kapat
help-shuffle = Karışık çal
help-repeat = Tekrar modu
help-search = Ara
help-back = Geri
help-clear-search = Aramayı temizle

## Download page
page-download = İndir
page-download-short = İndir
download-link = Müzik bağlantısı
download-paste = Yapıştır
download-find = Bul
download-hint = Bir şarkının bağlantısını yapıştırın, örneğin YouTube veya Bandcamp’ten.
download-looking = Bağlantı inceleniyor…
download-folder = Klasör
download-change = Değiştir
download-recent = Son indirilenler
download-cancel = İndirmeyi iptal et: { $name }
download-update = yt-dlp’yi güncelle
download-install = yt-dlp’yi kur
download-installing = yt-dlp kuruluyor…
download-tool-missing = yt-dlp gerekli
download-tool-description = Bağlantıdan indirme, ücretsiz yt-dlp programını kullanır. MusiQ onu resmî GitHub sürümünden indirir ve dosyayı doğrular.
download-install-failed = yt-dlp kurulamadı
download-error-unsupported = Bu bağlantı desteklenmiyor.
download-error-no-audio = Burada MusiQ’nun kaydedebileceği ses yok.
download-error-playlist = Çalma listeleri henüz desteklenmiyor. Tek bir şarkının bağlantısını yapıştırın.
download-error-live = Canlı yayınlar indirilemez.
download-error-unavailable = Bu içerik gizli, kaldırılmış veya kullanılamıyor.
download-error-network = Bağlanılamadı. İnternet bağlantınızı kontrol edin.
download-error-tool = yt-dlp çalışmadı.
download-error-disk = Dosya kaydedilemedi.
download-error-other = İndirme başarısız oldu.
download-found = Şarkı bulundu. İndirmeden önce bilgilerini değiştirebilirsiniz.
download-not-updated = yt-dlp güncellenmedi
download-not-updated-description = Eski sürüm kullanılmaya devam ediyor. İnternet bağlantınızı kontrol edip yeniden deneyin.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } kullanıma hazır
update-restarts = MusiQ kapanacak, güncellemeyi kurup yeniden açılacak.
update-manual = Yeni sürümü sürüm sayfasından indirin.
update-install = İndir ve kur
update-open = Sürüm sayfasını aç
update-downloading = Güncelleme indiriliyor…
update-installing = Kuruluyor…
update-changes = Yenilikler
update-check = Güncellemeleri denetle
update-checking = Güncellemeler denetleniyor…
update-current = MusiQ güncel.
update-error-network = Bağlanılamadı. İnternet bağlantınızı kontrol edin.
update-error-disk = Güncelleme kaydedilemedi.
update-error-checksum = İndirilen dosya bozuk. Yeniden deneyin.
update-error-other = Güncelleme başarısız oldu.
update-later = Sonra
