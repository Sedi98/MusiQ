# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Cắt
framework-copy = Sao chép
framework-paste = Dán
framework-select-all = Chọn tất cả
framework-clear = Xóa
framework-close = Đóng
framework-search = Tìm kiếm…
framework-no-results = Không có kết quả

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n } bản nhạc
}
count-song = { $count ->
   *[other] { $n } bài hát
}
count-album = { $count ->
   *[other] { $n } album
}
count-artist = { $count ->
   *[other] { $n } nghệ sĩ
}
count-genre = { $count ->
   *[other] { $n } thể loại
}
count-folder = { $count ->
   *[other] { $n } thư mục
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n } phút
}

## Pages: headings and sidebar labels
page-home = Trang chủ
page-songs = Tất cả bài hát
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Bài hát
page-albums = Album
page-artists = Nghệ sĩ
page-genres = Thể loại
page-folders = Thư mục
page-playlists = Danh sách phát
page-queue = Hàng đợi
page-settings = Cài đặt

## Fallback names for music without tags
various-artists = Nhiều nghệ sĩ
unknown-artist = Không rõ nghệ sĩ
unknown-genre = Không rõ thể loại
# Used when a track has no name at all
track-fallback = Bản nhạc

## Sidebar status while scanning (very narrow: one short word each)
scan = Quét
scan-failed = Lỗi

## Search and library pages
search-placeholder = Tìm bài hát, album, nghệ sĩ
# Small chip in the search field
search-library = Thư viện
nothing-found = Không tìm thấy gì
no-results-for = Không có kết quả cho “{ $query }”.
results-for = Kết quả cho “{ $query }”
show-all = Hiện tất cả
disc = Đĩa { $n }
back = ← Quay lại
recently-added = Mới thêm gần đây
songs = Bài hát
album-not-found = Album này không có trong thư viện
artist-not-found = Nghệ sĩ này không có trong thư viện
genre-not-found = Thể loại này không có trong thư viện
playlist-not-found = Danh sách phát này không tồn tại
no-albums = Không có album
no-albums-description = Bài hát của bạn không có thẻ album.
history-hint = Bản nhạc sẽ xuất hiện ở đây khi bạn đã phát được một nửa (tối đa 4 phút).
add-to-playlist-hint = Nhấp chuột phải vào bài hát để thêm vào danh sách phát.
empty-library = Thư viện của bạn trống
empty-library-description = Thêm một thư mục có chứa nhạc.
scanning-folder = Đang quét thư mục
scanning-folder-description = Bài hát sẽ hiện ra khi được tìm thấy.
no-songs = Không tìm thấy bài hát nào
no-songs-description = Thêm thư mục chứa tệp MP3, FLAC, AAC, OGG, Opus, WAV hoặc AIFF.
# Short unit for album length, after a number
minutes-short = { $n } ph
not-in-library = { $count ->
   *[other] { $n } bản nhạc không có trong thư viện
}

## Track table columns
column-title = Tiêu đề
column-artist = Nghệ sĩ
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Lượt phát
column-year = Năm
column-duration = Thời lượng

## Buttons
# Verb: start playback
play = Phát
pause = Tạm dừng
shuffle = Phát ngẫu nhiên
previous = Trước
next = Tiếp
play-next = Phát tiếp theo
add-to-queue = Thêm vào hàng đợi
play-album = Phát album
play-now = Phát ngay
play-track = Phát: { $title }
# Screen reader name of the row that is playing
playing = Đang phát
rename = Đổi tên
delete = Xóa
cancel = Hủy
save = Lưu
saving = Đang lưu…
remove = Gỡ bỏ
close = Đóng
minimize = Thu nhỏ
maximize = Phóng to
restore = Khôi phục
rescan = Quét lại
# Screen reader name of the "…" button
actions = Thao tác

## Context menu
favorite-add = Thêm vào Yêu thích
favorite-remove = Gỡ khỏi Yêu thích
favorites = Yêu thích
new-playlist-menu = Danh sách phát mới…
add-to-playlist = Thêm vào danh sách phát
move-up = Di chuyển lên
move-down = Di chuyển xuống
remove-from-playlist = Gỡ khỏi danh sách phát
remove-from-queue = Gỡ khỏi hàng đợi
go-to-album = Đến album
go-to-artist = Đến nghệ sĩ
show-in-folder = Hiện trong thư mục
edit-tags = Sửa thẻ…
edit-album-tags = Sửa thẻ album…
delete-from-computer = Xóa khỏi máy tính…
delete-album-from-computer = Xóa album khỏi máy tính…

## Delete confirmation
delete-song-title = Xóa bài hát?
delete-song-description = Tệp “{ $name }” sẽ được chuyển vào thùng rác.
delete-songs-title = { $count ->
   *[other] Xóa { $n } bài hát?
}
delete-songs-description = Các tệp sẽ được chuyển vào thùng rác.

## Folders page
add-folder = Thêm thư mục
no-folders = Chưa thêm thư mục nào
no-folders-description = Thêm một thư mục có chứa nhạc.
queued = Trong hàng đợi
scanning-count = Đang quét: { $tracks }
folder-unreadable = Không đọc được thư mục
remove-folder-title = Gỡ thư mục khỏi thư viện?
remove-folder-description = Các tệp trên đĩa sẽ không bị xóa.

## Playlists
most-played = Nghe nhiều nhất
recently-played = Nghe gần đây
new-playlist = Danh sách phát mới
import-m3u = Nhập M3U
export-m3u = Xuất M3U
playlist-name = Tên danh sách phát
delete-playlist-title = Xóa danh sách phát?
delete-playlist-description = Các tệp nhạc sẽ không bị xóa.

## Queue
waiting = { $n } đang chờ
clear-upcoming = Xóa danh sách sắp phát
open-queue = Mở hàng đợi
queue-empty = Hàng đợi trống
queue-empty-description = Phát một bài hát hoặc chọn "Phát tiếp theo" trong menu chuột phải.
queue-hint = Nhấp chuột phải vào một dòng để sắp xếp lại hoặc gỡ bỏ.

## Player bar
repeat-off = Lặp: tắt
repeat-all = Lặp: tất cả
repeat-one = Lặp: một bản nhạc
now-playing-panel = Bảng đang phát
mute = Tắt tiếng
unmute = Bật tiếng
sleep-timer = Hẹn giờ tắt
sleep-off = Tắt
sleep-end-of-track = Khi hết bản nhạc này
audio-output = Đầu ra âm thanh

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Đang phát
close-panel = Đóng bảng
tab-lyrics = Lời bài hát
# Tab with information about the current song
tab-about = Thông tin
tab-queue = Hàng đợi
tab-label = Tab: { $name }
no-lyrics = Không tìm thấy lời cho bài hát này.
no-lyrics-hint = Đặt tệp .lrc cùng tên vào cùng thư mục.
fact-artist = Nghệ sĩ
fact-year = Năm
fact-genre = Thể loại
fact-track-number = Bài số
fact-duration = Thời lượng
fact-composer = Nhạc sĩ sáng tác
fact-lyricist = Người viết lời
fact-producer = Nhà sản xuất
# Record label (music company)
fact-label = Hãng đĩa
fact-format = Định dạng
fact-audio = Âm thanh
fact-size = Kích thước
fact-plays = Lượt phát
fact-by-artist = Cùng nghệ sĩ
fact-file = Tệp
channels-mono = Đơn âm
channels-stereo = Âm thanh nổi
channels-other = { $count ->
   *[other] { $n } kênh
}

## Notifications
audio-device-failed = Thiết bị âm thanh không hoạt động
audio-device-failed-description = Đã dừng phát. Kiểm tra thiết bị rồi thử lại.
try-again = Thử lại
file-unreadable = Không đọc được tệp
file-skipped = “{ $name }”: đã chuyển sang bản nhạc tiếp theo.
playlist-imported = Đã nhập danh sách phát
playlist-not-imported = Chưa nhập được danh sách phát
found-tracks = { $count ->
   *[other] Tìm thấy { $found } trên { $n } bản nhạc.
}
playlist-exported = Đã xuất danh sách phát
exported-tracks = { $count ->
   *[other] Đã xuất { $n } bản nhạc.
}
playlist-not-exported = Chưa xuất được danh sách phát
playlist-not-exported-description = Tệp chưa được ghi. Hãy chọn tên hoặc vị trí khác.
all-failed = Không phát được bản nhạc nào. Kiểm tra các tệp.
tags-not-written = Chưa ghi được thẻ
file-not-deleted = Chưa xóa được tệp
file-not-deleted-description = Tệp vẫn còn đó. Không thể xóa khỏi ổ đĩa không có thùng rác, hoặc khi có chương trình khác đang dùng tệp.
files-not-deleted = { $count ->
   *[other] Không xóa được { $failed } trên { $n } tệp.
}
folder-not-added = Chưa thêm thư mục
folder-nested = Thư mục này nằm trong một thư mục bạn đã thêm:

## Tag editor. Field names sit in a narrow column.
tag-title = Tiêu đề
tag-artist = Nghệ sĩ
tag-album = Album
tag-album-artist = Nghệ sĩ album
tag-genre = Thể loại
tag-year = Năm
tag-track-number = Bài số
tag-disc-number = Đĩa số
tags-only-changed = Chỉ các trường bạn thay đổi mới được ghi vào tất cả bản nhạc.
# Placeholder of a field whose value differs between tracks
tags-mixed = khác nhau
tags-error-number = Năm, bài số và đĩa số tối đa 4 chữ số.
tags-error-year = Năm phải có 4 chữ số.
# $reason is one of the tags-reason texts
tags-error-file = Không ghi được vào tệp: { $reason }. Tệp không thay đổi.
tags-wrote = { $count ->
   *[other] Đã ghi { $written } trên { $n } tệp.
}
tags-unchanged = { $count ->
   *[other] { $n } tệp không thay đổi: { $reason }.
}
tags-reason-denied = bị từ chối truy cập
tags-reason-missing = không tìm thấy tệp
tags-reason-disk-full = ổ đĩa đã đầy
tags-reason-busy = tệp đang mở trong chương trình khác
tags-reason-unsupported = không thể ghi thẻ vào tệp này

## Settings
language = Ngôn ngữ
# Follow the operating system's choice (language)
language-system = Mặc định hệ thống
appearance = Giao diện
# Theme that follows the operating system
theme-system = Theo hệ thống
theme-light = Sáng
theme-dark = Tối
animations = Hoạt ảnh
animations-description = Chuyển động của biểu tượng đang phát
gapless = Phát liền mạch
gapless-description = Không có khoảng lặng giữa các bản nhạc
gapless-overridden = Đang bật chuyển mờ
crossfade = Chuyển mờ
crossfade-off = Tắt
replay-gain = Chuẩn hóa âm lượng (ReplayGain)
replay-gain-off = Tắt
# ReplayGain mode: level every track on its own
replay-gain-track = Theo bản nhạc
replay-gain-album = Theo album
analyzing = Đang phân tích: { $done } / { $total }
system-default-device = Mặc định hệ thống
device-missing = { $name } (không tìm thấy)
equalizer = Bộ cân bằng
equalizer-bands = 10 dải
equalizer-custom = Tùy chỉnh
eq-flat = Phẳng
eq-bass = Trầm
eq-treble = Bổng
eq-vocal = Giọng hát
eq-rock = Rock
eq-pop = Pop
eq-classical = Cổ điển
eq-jazz = Jazz
shortcuts = Phím tắt
library = Thư viện
manage-folders = Quản lý thư mục
about = Giới thiệu

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Phím cách
help-play-pause = Phát / tạm dừng
help-next-previous = Bài tiếp / trước
help-seek = Tua tới / lùi 5 giây
help-volume = Tăng / giảm âm lượng
help-mute = Tắt tiếng
help-shuffle = Phát ngẫu nhiên
help-repeat = Chế độ lặp
help-search = Tìm kiếm
help-back = Quay lại
help-clear-search = Xóa tìm kiếm

## Download page
page-download = Tải xuống
page-download-short = Tải
download-link = Liên kết nhạc
download-paste = Dán
download-find = Tìm
download-hint = Dán liên kết bài hát, ví dụ từ YouTube hoặc Bandcamp.
download-looking = Đang kiểm tra liên kết…
download-folder = Thư mục
download-change = Đổi
download-recent = Tải xuống gần đây
download-cancel = Hủy tải xuống: { $name }
download-update = Cập nhật yt-dlp
download-install = Cài đặt yt-dlp
download-installing = Đang cài đặt yt-dlp…
download-tool-missing = Cần có yt-dlp
download-tool-description = Tải từ liên kết dùng yt-dlp, một chương trình miễn phí. MusiQ lấy nó từ bản phát hành chính thức trên GitHub và kiểm tra tệp.
download-install-failed = Không cài được yt-dlp
download-error-unsupported = Liên kết này không được hỗ trợ.
download-error-no-audio = Ở đây không có âm thanh mà MusiQ lưu được.
download-error-playlist = Chưa hỗ trợ danh sách phát. Hãy dán liên kết của một bài hát.
download-error-live = Không thể tải phát trực tiếp.
download-error-unavailable = Nội dung này riêng tư, đã bị gỡ hoặc không khả dụng.
download-error-network = Không kết nối được. Hãy kiểm tra mạng.
download-error-tool = yt-dlp không chạy được.
download-error-disk = Không lưu được tệp.
download-error-other = Tải xuống thất bại.
download-found = Đã tìm thấy bài hát. Bạn có thể sửa thông tin trước khi tải.
download-not-updated = Chưa cập nhật được yt-dlp
download-not-updated-description = Vẫn dùng phiên bản cũ. Hãy kiểm tra mạng rồi thử lại.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = Đã có MusiQ { $version }
update-restarts = MusiQ sẽ đóng, cài bản cập nhật rồi mở lại.
update-manual = Tải phiên bản mới từ trang phát hành.
update-install = Tải về và cài đặt
update-open = Mở trang phát hành
update-downloading = Đang tải bản cập nhật…
update-installing = Đang cài đặt…
update-changes = Có gì mới
update-check = Kiểm tra cập nhật
update-checking = Đang kiểm tra cập nhật…
update-current = MusiQ đã là phiên bản mới nhất.
update-error-network = Không thể kết nối. Hãy kiểm tra kết nối internet.
update-error-disk = Không thể lưu bản cập nhật.
update-error-checksum = Tệp tải về bị hỏng. Hãy thử lại.
update-error-other = Cập nhật thất bại.
update-later = Để sau
