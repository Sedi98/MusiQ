# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Potong
framework-copy = Salin
framework-paste = Tempel
framework-select-all = Pilih Semua
framework-clear = Hapus
framework-close = Tutup
framework-search = Cari…
framework-no-results = Tidak ada hasil

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n } trek
}
count-song = { $count ->
   *[other] { $n } lagu
}
count-album = { $count ->
   *[other] { $n } album
}
count-artist = { $count ->
   *[other] { $n } artis
}
count-genre = { $count ->
   *[other] { $n } genre
}
count-folder = { $count ->
   *[other] { $n } folder
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n } menit
}

## Pages: headings and sidebar labels
page-home = Beranda
page-songs = Semua lagu
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Lagu
page-albums = Album
page-artists = Artis
page-genres = Genre
page-folders = Folder
page-playlists = Daftar putar
page-queue = Antrean
page-settings = Pengaturan

## Fallback names for music without tags
various-artists = Berbagai artis
unknown-artist = Artis tidak dikenal
unknown-genre = Genre tidak dikenal
# Used when a track has no name at all
track-fallback = Trek

## Sidebar status while scanning (very narrow: one short word each)
scan = Pindai
scan-failed = Gagal

## Search and library pages
search-placeholder = Cari lagu, album, artis
# Small chip in the search field
search-library = Pustaka
nothing-found = Tidak ada yang ditemukan
no-results-for = Tidak ada hasil untuk “{ $query }”.
results-for = Hasil untuk “{ $query }”
show-all = Tampilkan semua
disc = Disk { $n }
back = ← Kembali
recently-added = Baru ditambahkan
songs = Lagu
album-not-found = Album ini tidak ada di pustaka
artist-not-found = Artis ini tidak ada di pustaka
genre-not-found = Genre ini tidak ada di pustaka
playlist-not-found = Daftar putar ini tidak ada
no-albums = Tidak ada album
no-albums-description = Lagu Anda tidak memiliki tag album.
history-hint = Trek muncul di sini setelah Anda memutar setengahnya (paling lama 4 menit).
add-to-playlist-hint = Klik kanan lagu untuk menambahkannya ke daftar putar.
empty-library = Pustaka Anda kosong
empty-library-description = Tambahkan folder yang berisi musik.
scanning-folder = Memindai folder
scanning-folder-description = Lagu akan muncul saat ditemukan.
no-songs = Tidak ada lagu ditemukan
no-songs-description = Tambahkan folder dengan file MP3, FLAC, AAC, OGG, Opus, WAV, atau AIFF.
# Short unit for album length, after a number
minutes-short = { $n } mnt
not-in-library = { $count ->
   *[other] { $n } trek tidak ada di pustaka
}

## Track table columns
column-title = Judul
column-artist = Artis
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Diputar
column-year = Tahun
column-duration = Durasi

## Buttons
# Verb: start playback
play = Putar
pause = Jeda
shuffle = Acak
previous = Sebelumnya
next = Berikutnya
play-next = Putar berikutnya
add-to-queue = Tambahkan ke antrean
play-album = Putar album
play-now = Putar sekarang
play-track = Putar: { $title }
# Screen reader name of the row that is playing
playing = Sedang diputar
rename = Ganti nama
delete = Hapus
cancel = Batal
save = Simpan
saving = Menyimpan…
remove = Hapus
close = Tutup
minimize = Minimalkan
maximize = Maksimalkan
restore = Pulihkan
rescan = Pindai ulang
# Screen reader name of the "…" button
actions = Tindakan

## Context menu
favorite-add = Tambahkan ke Favorit
favorite-remove = Hapus dari Favorit
favorites = Favorit
new-playlist-menu = Daftar putar baru…
add-to-playlist = Tambahkan ke daftar putar
move-up = Pindah ke atas
move-down = Pindah ke bawah
remove-from-playlist = Hapus dari daftar putar
remove-from-queue = Hapus dari antrean
go-to-album = Buka album
go-to-artist = Buka artis
show-in-folder = Tampilkan di folder
edit-tags = Edit tag…
edit-album-tags = Edit tag album…
delete-from-computer = Hapus dari komputer…
delete-album-from-computer = Hapus album dari komputer…

## Delete confirmation
delete-song-title = Hapus lagu?
delete-song-description = File “{ $name }” akan dipindahkan ke Tempat Sampah.
delete-songs-title = { $count ->
   *[other] Hapus { $n } lagu?
}
delete-songs-description = File akan dipindahkan ke Tempat Sampah.

## Folders page
add-folder = Tambahkan folder
no-folders = Belum ada folder yang ditambahkan
no-folders-description = Tambahkan folder yang berisi musik.
queued = Dalam antrean
scanning-count = Memindai: { $tracks }
folder-unreadable = Folder tidak dapat dibaca
remove-folder-title = Hapus folder dari pustaka?
remove-folder-description = File di disk tidak akan dihapus.

## Playlists
most-played = Paling sering diputar
recently-played = Baru diputar
new-playlist = Daftar putar baru
import-m3u = Impor M3U
export-m3u = Ekspor M3U
playlist-name = Nama daftar putar
delete-playlist-title = Hapus daftar putar?
delete-playlist-description = File musik tidak akan dihapus.

## Queue
waiting = { $n } menunggu
clear-upcoming = Kosongkan daftar berikutnya
open-queue = Buka antrean
queue-empty = Antrean kosong
queue-empty-description = Putar lagu, atau pilih “Putar berikutnya” dari menu klik kanan.
queue-hint = Klik kanan baris untuk mengatur ulang atau menghapusnya.

## Player bar
repeat-off = Ulangi: mati
repeat-all = Ulangi: semua
repeat-one = Ulangi: satu trek
now-playing-panel = Panel sedang diputar
mute = Bisukan
unmute = Bunyikan
sleep-timer = Pengatur waktu tidur
sleep-off = Mati
sleep-end-of-track = Setelah trek ini selesai
audio-output = Output audio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Sedang diputar
close-panel = Tutup panel
tab-lyrics = Lirik
# Tab with information about the current song
tab-about = Info
tab-queue = Antrean
tab-label = Tab: { $name }
no-lyrics = Lirik untuk lagu ini tidak ditemukan.
no-lyrics-hint = Letakkan file .lrc dengan nama yang sama di sebelahnya.
fact-artist = Artis
fact-year = Tahun
fact-genre = Genre
fact-track-number = Trek #
fact-duration = Durasi
fact-composer = Komposer
fact-lyricist = Penulis lirik
fact-producer = Produser
# Record label (music company)
fact-label = Label
fact-format = Format
fact-audio = Audio
fact-size = Ukuran
fact-plays = Jumlah putar
fact-by-artist = Lagu lain dari artis ini
fact-file = File
channels-mono = Mono
channels-stereo = Stereo
channels-other = { $count ->
   *[other] { $n } kanal
}

## Notifications
audio-device-failed = Perangkat audio tidak berfungsi
audio-device-failed-description = Pemutaran dihentikan. Periksa perangkat lalu coba lagi.
try-again = Coba lagi
file-unreadable = File tidak dapat dibaca
file-skipped = “{ $name }”: dilewati ke trek berikutnya.
playlist-imported = Daftar putar diimpor
playlist-not-imported = Daftar putar tidak diimpor
found-tracks = { $count ->
   *[other] Ditemukan { $found } dari { $n } trek.
}
playlist-exported = Daftar putar diekspor
exported-tracks = { $count ->
   *[other] { $n } trek diekspor.
}
playlist-not-exported = Daftar putar tidak diekspor
playlist-not-exported-description = File tidak ditulis. Pilih nama atau lokasi lain.
all-failed = Tidak ada trek yang dapat diputar. Periksa file tersebut.
tags-not-written = Tag tidak ditulis
file-not-deleted = File tidak dihapus
file-not-deleted-description = File masih ada. File tidak dapat dihapus dari drive tanpa tempat sampah, atau saat sedang dipakai program lain.
files-not-deleted = { $count ->
   *[other] { $failed } dari { $n } file tidak dapat dihapus.
}
folder-not-added = Folder tidak ditambahkan
folder-nested = Folder ini berada di dalam folder yang sudah Anda tambahkan:

## Tag editor. Field names sit in a narrow column.
tag-title = Judul
tag-artist = Artis
tag-album = Album
tag-album-artist = Artis album
tag-genre = Genre
tag-year = Tahun
tag-track-number = Trek #
tag-disc-number = Disk #
tags-only-changed = Hanya kolom yang Anda ubah yang akan ditulis ke semua trek.
# Placeholder of a field whose value differs between tracks
tags-mixed = campuran
tags-error-number = Tahun, nomor trek, dan nomor disk maksimal 4 digit.
tags-error-year = Tahun harus 4 digit.
# $reason is one of the tags-reason texts
tags-error-file = Tidak dapat menulis ke file: { $reason }. File tidak berubah.
tags-wrote = { $count ->
   *[other] { $written } dari { $n } file ditulis.
}
tags-unchanged = { $count ->
   *[other] { $n } file tidak berubah: { $reason }.
}
tags-reason-denied = akses ditolak
tags-reason-missing = file tidak ditemukan
tags-reason-disk-full = disk penuh
tags-reason-busy = file sedang dibuka di program lain
tags-reason-unsupported = tag tidak dapat ditulis ke file ini

## Settings
language = Bahasa
# Follow the operating system's choice (language)
language-system = Default sistem
appearance = Tampilan
# Theme that follows the operating system
theme-system = Sistem
theme-light = Terang
theme-dark = Gelap
animations = Animasi
animations-description = Gerakan indikator pemutaran
gapless = Pemutaran tanpa jeda
gapless-description = Tanpa hening di antara trek
gapless-overridden = Crossfade aktif
crossfade = Crossfade
crossfade-off = Mati
replay-gain = Normalisasi volume (ReplayGain)
replay-gain-off = Mati
# ReplayGain mode: level every track on its own
replay-gain-track = Per trek
replay-gain-album = Per album
analyzing = Menganalisis: { $done } / { $total }
system-default-device = Default sistem
device-missing = { $name } (tidak ditemukan)
equalizer = Ekualiser
equalizer-bands = 10 pita
equalizer-custom = Kustom
eq-flat = Datar
eq-bass = Bass
eq-treble = Treble
eq-vocal = Vokal
eq-rock = Rock
eq-pop = Pop
eq-classical = Klasik
eq-jazz = Jazz
shortcuts = Pintasan keyboard
library = Pustaka
manage-folders = Kelola folder
about = Tentang

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Spasi
help-play-pause = Putar / jeda
help-next-previous = Berikutnya / sebelumnya
help-seek = Maju / mundur 5 detik
help-volume = Volume naik / turun
help-mute = Bisukan
help-shuffle = Acak
help-repeat = Mode ulang
help-search = Cari
help-back = Kembali
help-clear-search = Hapus pencarian

## Download page
page-download = Unduh
page-download-short = Unduh
download-link = Tautan musik
download-paste = Tempel
download-find = Cari
download-hint = Tempel tautan lagu, misalnya dari YouTube atau Bandcamp.
download-looking = Memeriksa tautan…
download-folder = Folder
download-change = Ubah
download-recent = Unduhan terbaru
download-cancel = Batalkan unduhan: { $name }
download-update = Perbarui yt-dlp
download-install = Pasang yt-dlp
download-installing = Memasang yt-dlp…
download-tool-missing = yt-dlp diperlukan
download-tool-description = Unduhan dari tautan memakai yt-dlp, program gratis. MusiQ mengambilnya dari rilis resmi di GitHub dan memeriksa berkasnya.
download-install-failed = yt-dlp gagal dipasang
download-error-unsupported = Tautan ini tidak didukung.
download-error-no-audio = Tidak ada audio di sini yang bisa disimpan MusiQ.
download-error-playlist = Daftar putar belum didukung. Tempel tautan satu lagu.
download-error-live = Siaran langsung tidak bisa diunduh.
download-error-unavailable = Konten ini privat, sudah dihapus, atau tidak tersedia.
download-error-network = Tidak dapat terhubung. Periksa koneksi internet.
download-error-tool = yt-dlp tidak berjalan.
download-error-disk = Berkas gagal disimpan.
download-error-other = Unduhan gagal.
download-found = Lagu ditemukan. Anda bisa mengubah datanya sebelum mengunduh.
download-not-updated = yt-dlp tidak diperbarui
download-not-updated-description = Versi lama tetap dipakai. Periksa koneksi internet lalu coba lagi.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } tersedia
update-restarts = MusiQ akan ditutup, memasang pembaruan, lalu terbuka lagi.
update-manual = Unduh versi baru dari halaman rilis.
update-install = Unduh dan pasang
update-open = Buka halaman rilis
update-downloading = Mengunduh pembaruan…
update-installing = Memasang…
update-changes = Yang baru
update-check = Periksa pembaruan
update-checking = Memeriksa pembaruan…
update-current = MusiQ sudah versi terbaru.
update-error-network = Tidak dapat terhubung. Periksa koneksi internet Anda.
update-error-disk = Pembaruan tidak dapat disimpan.
update-error-checksum = Berkas yang diunduh rusak. Coba lagi.
update-error-other = Pembaruan gagal.
update-later = Nanti
