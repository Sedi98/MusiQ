# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = ตัด
framework-copy = คัดลอก
framework-paste = วาง
framework-select-all = เลือกทั้งหมด
framework-clear = ล้าง
framework-close = ปิด
framework-search = ค้นหา…
framework-no-results = ไม่พบผลลัพธ์

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n } เพลง
}
count-song = { $count ->
   *[other] { $n } เพลง
}
count-album = { $count ->
   *[other] { $n } อัลบั้ม
}
count-artist = { $count ->
   *[other] { $n } ศิลปิน
}
count-genre = { $count ->
   *[other] { $n } แนวเพลง
}
count-folder = { $count ->
   *[other] { $n } โฟลเดอร์
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n } นาที
}

## Pages: headings and sidebar labels
page-home = หน้าหลัก
page-songs = เพลงทั้งหมด
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = เพลง
page-albums = อัลบั้ม
page-artists = ศิลปิน
page-genres = แนวเพลง
page-folders = โฟลเดอร์
page-playlists = เพลย์ลิสต์
page-queue = คิว
page-settings = การตั้งค่า

## Fallback names for music without tags
various-artists = ศิลปินหลากหลาย
unknown-artist = ไม่ทราบศิลปิน
unknown-genre = ไม่ทราบแนวเพลง
# Used when a track has no name at all
track-fallback = แทร็ก

## Sidebar status while scanning (very narrow: one short word each)
scan = สแกน
scan-failed = ล้มเหลว

## Search and library pages
search-placeholder = ค้นหาเพลง อัลบั้ม ศิลปิน
# Small chip in the search field
search-library = คลัง
nothing-found = ไม่พบสิ่งใด
no-results-for = ไม่พบผลลัพธ์สำหรับ “{ $query }”
results-for = ผลลัพธ์สำหรับ “{ $query }”
show-all = แสดงทั้งหมด
disc = แผ่นที่ { $n }
back = ← กลับ
recently-added = เพิ่มล่าสุด
songs = เพลง
album-not-found = อัลบั้มนี้ไม่อยู่ในคลัง
artist-not-found = ศิลปินนี้ไม่อยู่ในคลัง
genre-not-found = แนวเพลงนี้ไม่อยู่ในคลัง
playlist-not-found = ไม่มีเพลย์ลิสต์นี้
no-albums = ไม่มีอัลบั้ม
no-albums-description = เพลงของคุณไม่มีแท็กอัลบั้ม
history-hint = เพลงจะปรากฏที่นี่เมื่อคุณเล่นไปแล้วครึ่งหนึ่ง (ไม่เกิน 4 นาที)
add-to-playlist-hint = คลิกขวาที่เพลงเพื่อเพิ่มลงในเพลย์ลิสต์
empty-library = คลังของคุณว่างเปล่า
empty-library-description = เพิ่มโฟลเดอร์ที่มีไฟล์เพลง
scanning-folder = กำลังสแกนโฟลเดอร์
scanning-folder-description = เพลงจะปรากฏเมื่อพบ
no-songs = ไม่พบเพลง
no-songs-description = เพิ่มโฟลเดอร์ที่มีไฟล์ MP3, FLAC, AAC, OGG, Opus, WAV หรือ AIFF
# Short unit for album length, after a number
minutes-short = { $n } นาที
not-in-library = { $count ->
   *[other] { $n } เพลงไม่อยู่ในคลัง
}

## Track table columns
column-title = ชื่อเพลง
column-artist = ศิลปิน
column-album = อัลบั้ม
# Column: how many times a song was played (noun)
column-plays = ครั้งที่เล่น
column-year = ปี
column-duration = ความยาว

## Buttons
# Verb: start playback
play = เล่น
pause = หยุดชั่วคราว
shuffle = สุ่มเล่น
previous = ก่อนหน้า
next = ถัดไป
play-next = เล่นถัดไป
add-to-queue = เพิ่มในคิว
play-album = เล่นอัลบั้ม
play-now = เล่นทันที
play-track = เล่น: { $title }
# Screen reader name of the row that is playing
playing = กำลังเล่น
rename = เปลี่ยนชื่อ
delete = ลบ
cancel = ยกเลิก
save = บันทึก
saving = กำลังบันทึก…
remove = นำออก
close = ปิด
minimize = ย่อ
maximize = ขยาย
restore = คืนค่า
rescan = สแกนใหม่
# Screen reader name of the "…" button
actions = เพิ่มเติม

## Context menu
favorite-add = เพิ่มในรายการโปรด
favorite-remove = นำออกจากรายการโปรด
favorites = รายการโปรด
new-playlist-menu = เพลย์ลิสต์ใหม่…
add-to-playlist = เพิ่มในเพลย์ลิสต์
move-up = เลื่อนขึ้น
move-down = เลื่อนลง
remove-from-playlist = นำออกจากเพลย์ลิสต์
remove-from-queue = นำออกจากคิว
go-to-album = ไปที่อัลบั้ม
go-to-artist = ไปที่ศิลปิน
show-in-folder = แสดงในโฟลเดอร์
edit-tags = แก้ไขแท็ก…
edit-album-tags = แก้ไขแท็กอัลบั้ม…
delete-from-computer = ลบออกจากคอมพิวเตอร์…
delete-album-from-computer = ลบอัลบั้มออกจากคอมพิวเตอร์…

## Delete confirmation
delete-song-title = ลบเพลงนี้หรือไม่?
delete-song-description = ไฟล์ “{ $name }” จะถูกย้ายไปถังขยะ
delete-songs-title = { $count ->
   *[other] ลบ { $n } เพลงหรือไม่?
}
delete-songs-description = ไฟล์จะถูกย้ายไปถังขยะ

## Folders page
add-folder = เพิ่มโฟลเดอร์
no-folders = ยังไม่ได้เพิ่มโฟลเดอร์
no-folders-description = เพิ่มโฟลเดอร์ที่มีไฟล์เพลง
queued = อยู่ในคิว
scanning-count = กำลังสแกน: { $tracks }
folder-unreadable = อ่านโฟลเดอร์ไม่ได้
remove-folder-title = นำโฟลเดอร์ออกจากคลังหรือไม่?
remove-folder-description = ไฟล์บนดิสก์จะไม่ถูกลบ

## Playlists
most-played = เล่นมากที่สุด
recently-played = เล่นล่าสุด
new-playlist = เพลย์ลิสต์ใหม่
import-m3u = นำเข้า M3U
export-m3u = ส่งออก M3U
playlist-name = ชื่อเพลย์ลิสต์
delete-playlist-title = ลบเพลย์ลิสต์หรือไม่?
delete-playlist-description = ไฟล์เพลงจะไม่ถูกลบ

## Queue
waiting = รอ { $n } รายการ
clear-upcoming = ล้างรายการถัดไป
open-queue = เปิดคิว
queue-empty = คิวว่างเปล่า
queue-empty-description = เล่นเพลง หรือเลือก “เล่นถัดไป” จากเมนูคลิกขวา
queue-hint = คลิกขวาที่แถวเพื่อจัดลำดับใหม่หรือนำออก

## Player bar
repeat-off = วนซ้ำ: ปิด
repeat-all = วนซ้ำ: ทั้งหมด
repeat-one = วนซ้ำ: เพลงเดียว
now-playing-panel = แผงกำลังเล่น
mute = ปิดเสียง
unmute = เปิดเสียง
sleep-timer = ตั้งเวลาปิด
sleep-off = ปิด
sleep-end-of-track = เมื่อจบเพลงนี้
audio-output = เอาต์พุตเสียง

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = กำลังเล่น
close-panel = ปิดแผง
tab-lyrics = เนื้อเพลง
# Tab with information about the current song
tab-about = ข้อมูล
tab-queue = คิว
tab-label = แท็บ: { $name }
no-lyrics = ไม่พบเนื้อเพลงของเพลงนี้
no-lyrics-hint = วางไฟล์ .lrc ที่มีชื่อเดียวกันไว้ข้างๆ
fact-artist = ศิลปิน
fact-year = ปี
fact-genre = แนวเพลง
fact-track-number = หมายเลขแทร็ก
fact-duration = ความยาว
fact-composer = ผู้ประพันธ์เพลง
fact-lyricist = ผู้แต่งเนื้อร้อง
fact-producer = โปรดิวเซอร์
# Record label (music company)
fact-label = ค่ายเพลง
fact-format = รูปแบบ
fact-audio = เสียง
fact-size = ขนาด
fact-plays = จำนวนครั้งที่เล่น
fact-by-artist = เพลงของศิลปินนี้
fact-file = ไฟล์
channels-mono = โมโน
channels-stereo = สเตอริโอ
channels-other = { $count ->
   *[other] { $n } ช่องสัญญาณ
}

## Notifications
audio-device-failed = อุปกรณ์เสียงใช้งานไม่ได้
audio-device-failed-description = หยุดการเล่นแล้ว ตรวจสอบอุปกรณ์แล้วลองอีกครั้ง
try-again = ลองอีกครั้ง
file-unreadable = อ่านไฟล์ไม่ได้
file-skipped = “{ $name }”: ข้ามไปยังเพลงถัดไปแล้ว
playlist-imported = นำเข้าเพลย์ลิสต์แล้ว
playlist-not-imported = ไม่สามารถนำเข้าเพลย์ลิสต์ได้
found-tracks = { $count ->
   *[other] พบ { $found } จาก { $n } เพลง
}
playlist-exported = ส่งออกเพลย์ลิสต์แล้ว
exported-tracks = { $count ->
   *[other] ส่งออก { $n } เพลงแล้ว
}
playlist-not-exported = ไม่สามารถส่งออกเพลย์ลิสต์ได้
playlist-not-exported-description = ไม่สามารถเขียนไฟล์ได้ เลือกชื่อหรือตำแหน่งอื่น
all-failed = ไม่สามารถเล่นเพลงใดได้ ตรวจสอบไฟล์
tags-not-written = ไม่สามารถเขียนแท็กได้
file-not-deleted = ไม่สามารถลบไฟล์ได้
file-not-deleted-description = ไฟล์ยังอยู่ ไม่สามารถลบได้จากไดรฟ์ที่ไม่มีถังขยะ หรือเมื่อมีโปรแกรมอื่นกำลังใช้ไฟล์อยู่
files-not-deleted = { $count ->
   *[other] ลบไม่ได้ { $failed } จาก { $n } ไฟล์
}
folder-not-added = ไม่สามารถเพิ่มโฟลเดอร์ได้
folder-nested = โฟลเดอร์นี้อยู่ภายในโฟลเดอร์ที่คุณเพิ่มไปแล้ว:

## Tag editor. Field names sit in a narrow column.
tag-title = ชื่อเพลง
tag-artist = ศิลปิน
tag-album = อัลบั้ม
tag-album-artist = ศิลปินอัลบั้ม
tag-genre = แนวเพลง
tag-year = ปี
tag-track-number = หมายเลขแทร็ก
tag-disc-number = หมายเลขแผ่น
tags-only-changed = จะเขียนเฉพาะฟิลด์ที่คุณเปลี่ยนลงในทุกเพลง
# Placeholder of a field whose value differs between tracks
tags-mixed = ต่างกัน
tags-error-number = ปี หมายเลขแทร็ก และหมายเลขแผ่นต้องไม่เกิน 4 หลัก
tags-error-year = ปีต้องมี 4 หลัก
# $reason is one of the tags-reason texts
tags-error-file = เขียนลงไฟล์ไม่ได้: { $reason } ไฟล์ไม่มีการเปลี่ยนแปลง
tags-wrote = { $count ->
   *[other] เขียนแล้ว { $written } จาก { $n } ไฟล์
}
tags-unchanged = { $count ->
   *[other] { $n } ไฟล์ไม่เปลี่ยนแปลง: { $reason }
}
tags-reason-denied = ไม่อนุญาตให้เข้าถึง
tags-reason-missing = ไม่พบไฟล์
tags-reason-disk-full = ดิสก์เต็ม
tags-reason-busy = ไฟล์กำลังเปิดอยู่ในโปรแกรมอื่น
tags-reason-unsupported = ไม่สามารถเขียนแท็กลงไฟล์นี้ได้

## Settings
language = ภาษา
# Follow the operating system's choice (language)
language-system = ค่าเริ่มต้นของระบบ
appearance = ลักษณะที่ปรากฏ
# Theme that follows the operating system
theme-system = ตามระบบ
theme-light = สว่าง
theme-dark = มืด
animations = แอนิเมชัน
animations-description = การเคลื่อนไหวของตัวบ่งชี้การเล่น
gapless = เล่นต่อเนื่องไม่มีช่วงเงียบ
gapless-description = ไม่มีความเงียบระหว่างเพลง
gapless-overridden = เปิดการเฟดข้ามอยู่
crossfade = เฟดข้าม
crossfade-off = ปิด
replay-gain = ปรับระดับเสียงให้เท่ากัน (ReplayGain)
replay-gain-off = ปิด
# ReplayGain mode: level every track on its own
replay-gain-track = ทีละเพลง
replay-gain-album = ทีละอัลบั้ม
analyzing = กำลังวิเคราะห์: { $done } / { $total }
system-default-device = ค่าเริ่มต้นของระบบ
device-missing = { $name } (ไม่พบ)
equalizer = ตัวปรับเสียง
equalizer-bands = 10 แบนด์
equalizer-custom = กำหนดเอง
eq-flat = ราบเรียบ
eq-bass = เบส
eq-treble = เสียงแหลม
eq-vocal = เสียงร้อง
eq-rock = ร็อก
eq-pop = ป็อป
eq-classical = คลาสสิก
eq-jazz = แจ๊ส
shortcuts = แป้นพิมพ์ลัด
library = คลัง
manage-folders = จัดการโฟลเดอร์
about = เกี่ยวกับ

## Keyboard shortcut descriptions
# Name of the space bar
key-space = เว้นวรรค
help-play-pause = เล่น / หยุดชั่วคราว
help-next-previous = ถัดไป / ก่อนหน้า
help-seek = ข้ามไปข้างหน้า / ย้อนกลับ 5 วินาที
help-volume = เพิ่ม / ลดระดับเสียง
help-mute = ปิดเสียง
help-shuffle = สุ่มเล่น
help-repeat = โหมดวนซ้ำ
help-search = ค้นหา
help-back = กลับ
help-clear-search = ล้างการค้นหา

## Download page
page-download = ดาวน์โหลด
page-download-short = โหลด
download-link = ลิงก์เพลง
download-paste = วาง
download-find = ค้นหา
download-hint = วางลิงก์เพลง เช่น จาก YouTube หรือ Bandcamp
download-looking = กำลังตรวจสอบลิงก์…
download-folder = โฟลเดอร์
download-change = เปลี่ยน
download-recent = ดาวน์โหลดล่าสุด
download-cancel = ยกเลิกการดาวน์โหลด: { $name }
download-update = อัปเดต yt-dlp
download-install = ติดตั้ง yt-dlp
download-installing = กำลังติดตั้ง yt-dlp…
download-tool-missing = ต้องใช้ yt-dlp
download-tool-description = การดาวน์โหลดจากลิงก์ใช้โปรแกรมฟรี yt-dlp MusiQ จะดึงจากรุ่นทางการบน GitHub และตรวจสอบไฟล์
download-install-failed = ติดตั้ง yt-dlp ไม่สำเร็จ
download-error-unsupported = ไม่รองรับลิงก์นี้
download-error-no-audio = ไม่มีเสียงที่ MusiQ บันทึกได้
download-error-playlist = ยังไม่รองรับเพลย์ลิสต์ โปรดวางลิงก์เพลงเดียว
download-error-live = ดาวน์โหลดการถ่ายทอดสดไม่ได้
download-error-unavailable = เนื้อหานี้เป็นส่วนตัว ถูกลบ หรือใช้งานไม่ได้
download-error-network = เชื่อมต่อไม่ได้ โปรดตรวจสอบอินเทอร์เน็ต
download-error-tool = yt-dlp ไม่ทำงาน
download-error-disk = บันทึกไฟล์ไม่ได้
download-error-other = ดาวน์โหลดไม่สำเร็จ
download-found = พบเพลงแล้ว คุณแก้ไขข้อมูลก่อนดาวน์โหลดได้
download-not-updated = ไม่ได้อัปเดต yt-dlp
download-not-updated-description = ยังคงใช้รุ่นเดิม ตรวจสอบอินเทอร์เน็ตแล้วลองอีกครั้ง

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } พร้อมใช้งาน
update-restarts = MusiQ จะปิด ติดตั้งการอัปเดต แล้วเปิดอีกครั้ง
update-manual = ดาวน์โหลดเวอร์ชันใหม่จากหน้ารีลีส
update-install = ดาวน์โหลดและติดตั้ง
update-open = เปิดหน้ารีลีส
update-downloading = กำลังดาวน์โหลดการอัปเดต…
update-installing = กำลังติดตั้ง…
update-changes = มีอะไรใหม่
update-check = ตรวจหาการอัปเดต
update-checking = กำลังตรวจหาการอัปเดต…
update-current = MusiQ เป็นเวอร์ชันล่าสุดแล้ว
update-error-network = เชื่อมต่อไม่ได้ โปรดตรวจสอบการเชื่อมต่ออินเทอร์เน็ต
update-error-disk = บันทึกการอัปเดตไม่ได้
update-error-checksum = ไฟล์ที่ดาวน์โหลดเสียหาย โปรดลองอีกครั้ง
update-error-other = การอัปเดตล้มเหลว
update-later = ภายหลัง
