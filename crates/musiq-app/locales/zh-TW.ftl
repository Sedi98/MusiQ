# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = 剪下
framework-copy = 複製
framework-paste = 貼上
framework-select-all = 全選
framework-clear = 清除
framework-close = 關閉
framework-search = 搜尋…
framework-no-results = 沒有結果

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n } 首曲目
}
count-song = { $count ->
   *[other] { $n } 首歌曲
}
count-album = { $count ->
   *[other] { $n } 張專輯
}
count-artist = { $count ->
   *[other] { $n } 位藝人
}
count-genre = { $count ->
   *[other] { $n } 種風格
}
count-folder = { $count ->
   *[other] { $n } 個資料夾
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n } 分鐘
}

## Pages: headings and sidebar labels
page-home = 首頁
page-songs = 所有歌曲
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = 歌曲
page-albums = 專輯
page-artists = 藝人
page-genres = 風格
page-folders = 資料夾
page-playlists = 播放清單
page-queue = 佇列
page-settings = 設定

## Fallback names for music without tags
various-artists = 多位藝人
unknown-artist = 未知藝人
unknown-genre = 未知風格
# Used when a track has no name at all
track-fallback = 曲目

## Sidebar status while scanning (very narrow: one short word each)
scan = 掃描
scan-failed = 失敗

## Search and library pages
search-placeholder = 搜尋歌曲、專輯、藝人
# Small chip in the search field
search-library = 音樂庫
nothing-found = 找不到任何項目
no-results-for = 找不到「{ $query }」的結果。
results-for = 「{ $query }」的搜尋結果
show-all = 顯示全部
disc = 碟片 { $n }
back = ← 返回
recently-added = 最近新增
songs = 歌曲
album-not-found = 音樂庫中沒有這張專輯
artist-not-found = 音樂庫中沒有這位藝人
genre-not-found = 音樂庫中沒有這個風格
playlist-not-found = 這個播放清單不存在
no-albums = 沒有專輯
no-albums-description = 您的歌曲沒有專輯標籤。
history-hint = 播放超過一半（最多 4 分鐘）後，曲目會顯示在這裡。
add-to-playlist-hint = 在歌曲上按滑鼠右鍵，即可加入播放清單。
empty-library = 音樂庫是空的
empty-library-description = 請新增含有音樂的資料夾。
scanning-folder = 正在掃描資料夾
scanning-folder-description = 找到的歌曲會陸續顯示。
no-songs = 找不到歌曲
no-songs-description = 請新增含有 MP3、FLAC、AAC、OGG、Opus、WAV 或 AIFF 檔案的資料夾。
# Short unit for album length, after a number
minutes-short = { $n } 分鐘
not-in-library = { $count ->
   *[other] { $n } 首曲目不在音樂庫中
}

## Track table columns
column-title = 標題
column-artist = 藝人
column-album = 專輯
# Column: how many times a song was played (noun)
column-plays = 播放次數
column-year = 年份
column-duration = 長度

## Buttons
# Verb: start playback
play = 播放
pause = 暫停
shuffle = 隨機播放
previous = 上一首
next = 下一首
play-next = 接著播放
add-to-queue = 加入佇列
play-album = 播放專輯
play-now = 立即播放
play-track = 播放：{ $title }
# Screen reader name of the row that is playing
playing = 播放中
rename = 重新命名
delete = 刪除
cancel = 取消
save = 儲存
saving = 儲存中…
remove = 移除
close = 關閉
minimize = 最小化
maximize = 最大化
restore = 還原
rescan = 重新掃描
# Screen reader name of the "…" button
actions = 動作

## Context menu
favorite-add = 加入最愛
favorite-remove = 從最愛移除
favorites = 最愛
new-playlist-menu = 新增播放清單…
add-to-playlist = 加入播放清單
move-up = 上移
move-down = 下移
remove-from-playlist = 從播放清單移除
remove-from-queue = 從佇列移除
go-to-album = 前往專輯
go-to-artist = 前往藝人
show-in-folder = 在資料夾中顯示
edit-tags = 編輯標籤…
edit-album-tags = 編輯專輯標籤…
delete-from-computer = 從電腦刪除…
delete-album-from-computer = 從電腦刪除專輯…

## Delete confirmation
delete-song-title = 要刪除這首歌曲嗎？
delete-song-description = 檔案「{ $name }」將移至垃圾桶。
delete-songs-title = { $count ->
   *[other] 要刪除 { $n } 首歌曲嗎？
}
delete-songs-description = 這些檔案將移至垃圾桶。

## Folders page
add-folder = 新增資料夾
no-folders = 尚未新增資料夾
no-folders-description = 請新增含有音樂的資料夾。
queued = 等待中
scanning-count = 掃描中：{ $tracks }
folder-unreadable = 無法讀取資料夾
remove-folder-title = 要從音樂庫移除這個資料夾嗎？
remove-folder-description = 磁碟上的檔案不會被刪除。

## Playlists
most-played = 最常播放
recently-played = 最近播放
new-playlist = 新增播放清單
import-m3u = 匯入 M3U
export-m3u = 匯出 M3U
playlist-name = 播放清單名稱
delete-playlist-title = 要刪除這個播放清單嗎？
delete-playlist-description = 音樂檔案不會被刪除。

## Queue
waiting = { $n } 首待播
clear-upcoming = 清除待播曲目
open-queue = 開啟佇列
queue-empty = 佇列是空的
queue-empty-description = 播放歌曲，或在右鍵選單中選擇「接著播放」。
queue-hint = 在項目上按滑鼠右鍵，即可重新排序或移除。

## Player bar
repeat-off = 重複播放：關
repeat-all = 重複播放：全部
repeat-one = 重複播放：單曲
now-playing-panel = 播放中面板
mute = 靜音
unmute = 取消靜音
sleep-timer = 睡眠計時器
sleep-off = 關
sleep-end-of-track = 本曲結束後
audio-output = 音訊輸出

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = 播放中
close-panel = 關閉面板
tab-lyrics = 歌詞
# Tab with information about the current song
tab-about = 資訊
tab-queue = 佇列
tab-label = 分頁：{ $name }
no-lyrics = 找不到這首歌的歌詞。
no-lyrics-hint = 請將同名的 .lrc 檔案放在歌曲旁邊。
fact-artist = 藝人
fact-year = 年份
fact-genre = 風格
fact-track-number = 曲目編號
fact-duration = 長度
fact-composer = 作曲
fact-lyricist = 作詞
fact-producer = 製作人
# Record label (music company)
fact-label = 唱片公司
fact-format = 格式
fact-audio = 音訊
fact-size = 大小
fact-plays = 播放次數
fact-by-artist = 同一位藝人的作品
fact-file = 檔案
channels-mono = 單聲道
channels-stereo = 立體聲
channels-other = { $count ->
   *[other] { $n } 個聲道
}

## Notifications
audio-device-failed = 音訊裝置無法使用
audio-device-failed-description = 播放已停止。請檢查裝置後再試一次。
try-again = 再試一次
file-unreadable = 無法讀取檔案
file-skipped = 「{ $name }」：已跳至下一首。
playlist-imported = 已匯入播放清單
playlist-not-imported = 無法匯入播放清單
found-tracks = { $count ->
   *[other] 在 { $n } 首曲目中找到 { $found } 首。
}
playlist-exported = 已匯出播放清單
exported-tracks = { $count ->
   *[other] 已匯出 { $n } 首曲目。
}
playlist-not-exported = 無法匯出播放清單
playlist-not-exported-description = 檔案未寫入。請選擇其他名稱或位置。
all-failed = 沒有任何曲目能播放。請檢查檔案。
tags-not-written = 無法寫入標籤
file-not-deleted = 無法刪除檔案
file-not-deleted-description = 檔案仍然存在。若磁碟機沒有垃圾桶，或檔案正被其他程式使用，就無法刪除。
files-not-deleted = { $count ->
   *[other] { $n } 個檔案中有 { $failed } 個無法刪除。
}
folder-not-added = 無法新增資料夾
folder-nested = 此資料夾位於您已新增的資料夾之中：

## Tag editor. Field names sit in a narrow column.
tag-title = 標題
tag-artist = 藝人
tag-album = 專輯
tag-album-artist = 專輯藝人
tag-genre = 風格
tag-year = 年份
tag-track-number = 曲目編號
tag-disc-number = 碟片編號
tags-only-changed = 只有您變更的欄位會寫入所有曲目。
# Placeholder of a field whose value differs between tracks
tags-mixed = 多個值
tags-error-number = 年份、曲目編號與碟片編號最多只能有 4 位數。
tags-error-year = 年份必須是 4 位數。
# $reason is one of the tags-reason texts
tags-error-file = 無法寫入檔案：{ $reason }。檔案未變更。
tags-wrote = { $count ->
   *[other] 已寫入 { $n } 個檔案中的 { $written } 個。
}
tags-unchanged = { $count ->
   *[other] { $n } 個檔案未變更：{ $reason }。
}
tags-reason-denied = 存取遭拒
tags-reason-missing = 找不到檔案
tags-reason-disk-full = 磁碟已滿
tags-reason-busy = 檔案已被其他程式開啟
tags-reason-unsupported = 無法對此檔案寫入標籤

## Settings
language = 語言
# Follow the operating system's choice (language)
language-system = 跟隨系統
appearance = 外觀
# Theme that follows the operating system
theme-system = 跟隨系統
theme-light = 淺色
theme-dark = 深色
animations = 動畫
animations-description = 播放指示器的動態效果
gapless = 無縫播放
gapless-description = 曲目之間沒有靜音
gapless-overridden = 已開啟交叉淡入淡出
crossfade = 交叉淡入淡出
crossfade-off = 關
replay-gain = 音量標準化（ReplayGain）
replay-gain-off = 關
# ReplayGain mode: level every track on its own
replay-gain-track = 依曲目
replay-gain-album = 依專輯
analyzing = 分析中：{ $done } / { $total }
system-default-device = 系統預設
device-missing = { $name }（找不到）
equalizer = 等化器
equalizer-bands = 10 個頻段
equalizer-custom = 自訂
eq-flat = 平坦
eq-bass = 低音
eq-treble = 高音
eq-vocal = 人聲
eq-rock = 搖滾
eq-pop = 流行
eq-classical = 古典
eq-jazz = 爵士
shortcuts = 鍵盤快速鍵
library = 音樂庫
manage-folders = 管理資料夾
about = 關於

## Keyboard shortcut descriptions
# Name of the space bar
key-space = 空白鍵
help-play-pause = 播放 / 暫停
help-next-previous = 下一首 / 上一首
help-seek = 快轉 / 倒轉 5 秒
help-volume = 調高 / 調低音量
help-mute = 靜音
help-shuffle = 隨機播放
help-repeat = 重複播放模式
help-search = 搜尋
help-back = 返回
help-clear-search = 清除搜尋

## Download page
page-download = 下載
page-download-short = 下載
download-link = 音樂連結
download-paste = 貼上
download-find = 尋找
download-hint = 貼上歌曲連結，例如來自 YouTube 或 Bandcamp。
download-looking = 正在檢查連結…
download-folder = 資料夾
download-change = 變更
download-recent = 最近下載
download-cancel = 取消下載：{ $name }
download-update = 更新 yt-dlp
download-install = 安裝 yt-dlp
download-installing = 正在安裝 yt-dlp…
download-tool-missing = 需要 yt-dlp
download-tool-description = 連結下載使用免費程式 yt-dlp。MusiQ 從其官方 GitHub 發行版取得並驗證檔案。
download-install-failed = 無法安裝 yt-dlp
download-error-unsupported = 不支援此連結。
download-error-no-audio = 這裡沒有 MusiQ 可以儲存的音訊。
download-error-playlist = 尚不支援播放清單。請貼上單首歌曲的連結。
download-error-live = 無法下載直播。
download-error-unavailable = 內容為私人、已刪除或無法使用。
download-error-network = 無法連線。請檢查網路連線。
download-error-tool = yt-dlp 無法執行。
download-error-disk = 無法儲存檔案。
download-error-other = 下載失敗。
download-found = 已找到歌曲。下載前可以修改其資訊。
download-not-updated = yt-dlp 未更新
download-not-updated-description = 仍在使用舊版本。請檢查網路連線後再試一次。

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } 已推出
update-restarts = MusiQ 將關閉、安裝更新並重新開啟。
update-manual = 請從發行頁面下載新版本。
update-install = 下載並安裝
update-open = 開啟發行頁面
update-downloading = 正在下載更新…
update-installing = 正在安裝…
update-changes = 更新內容
update-check = 檢查更新
update-checking = 正在檢查更新…
update-current = MusiQ 已是最新版本。
update-error-network = 無法連線。請檢查網路連線。
update-error-disk = 無法儲存更新。
update-error-checksum = 下載的檔案已損毀。請再試一次。
update-error-other = 更新失敗。
update-later = 稍後
