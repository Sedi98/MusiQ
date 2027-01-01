# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = 剪切
framework-copy = 复制
framework-paste = 粘贴
framework-select-all = 全选
framework-clear = 清除
framework-close = 关闭
framework-search = 搜索…
framework-no-results = 无结果

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n } 首曲目
}
count-song = { $count ->
   *[other] { $n } 首歌曲
}
count-album = { $count ->
   *[other] { $n } 张专辑
}
count-artist = { $count ->
   *[other] { $n } 位艺术家
}
count-genre = { $count ->
   *[other] { $n } 种流派
}
count-folder = { $count ->
   *[other] { $n } 个文件夹
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n } 分钟
}

## Pages: headings and sidebar labels
page-home = 主页
page-songs = 所有歌曲
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = 歌曲
page-albums = 专辑
page-artists = 艺术家
page-genres = 流派
page-folders = 文件夹
page-playlists = 播放列表
page-queue = 队列
page-settings = 设置

## Fallback names for music without tags
various-artists = 多位艺术家
unknown-artist = 未知艺术家
unknown-genre = 未知流派
# Used when a track has no name at all
track-fallback = 曲目

## Sidebar status while scanning (very narrow: one short word each)
scan = 扫描
scan-failed = 失败

## Search and library pages
search-placeholder = 搜索歌曲、专辑、艺术家
# Small chip in the search field
search-library = 音乐库
nothing-found = 未找到
no-results-for = 没有找到“{ $query }”的结果。
results-for = “{ $query }”的结果
show-all = 显示全部
disc = 碟片 { $n }
back = ← 返回
recently-added = 最近添加
songs = 歌曲
album-not-found = 音乐库中没有此专辑
artist-not-found = 音乐库中没有此艺术家
genre-not-found = 音乐库中没有此流派
playlist-not-found = 此播放列表不存在
no-albums = 没有专辑
no-albums-description = 您的歌曲没有专辑标签。
history-hint = 播放超过一半（最多 4 分钟）后，曲目会出现在这里。
add-to-playlist-hint = 右键点击歌曲，即可将其添加到播放列表。
empty-library = 音乐库为空
empty-library-description = 添加包含音乐的文件夹。
scanning-folder = 正在扫描文件夹
scanning-folder-description = 找到的歌曲会陆续显示。
no-songs = 未找到歌曲
no-songs-description = 添加包含 MP3、FLAC、AAC、OGG、Opus、WAV 或 AIFF 文件的文件夹。
# Short unit for album length, after a number
minutes-short = { $n } 分钟
not-in-library = { $count ->
   *[other] { $n } 首曲目不在音乐库中
}

## Track table columns
column-title = 标题
column-artist = 艺术家
column-album = 专辑
# Column: how many times a song was played (noun)
column-plays = 播放次数
column-year = 年份
column-duration = 时长

## Buttons
# Verb: start playback
play = 播放
pause = 暂停
shuffle = 随机播放
previous = 上一首
next = 下一首
play-next = 下一首播放
add-to-queue = 添加到队列
play-album = 播放专辑
play-now = 立即播放
play-track = 播放：{ $title }
# Screen reader name of the row that is playing
playing = 正在播放
rename = 重命名
delete = 删除
cancel = 取消
save = 保存
saving = 正在保存…
remove = 移除
close = 关闭
minimize = 最小化
maximize = 最大化
restore = 还原
rescan = 重新扫描
# Screen reader name of the "…" button
actions = 操作

## Context menu
favorite-add = 添加到收藏
favorite-remove = 从收藏中移除
favorites = 收藏
new-playlist-menu = 新建播放列表…
add-to-playlist = 添加到播放列表
move-up = 上移
move-down = 下移
remove-from-playlist = 从播放列表中移除
remove-from-queue = 从队列中移除
go-to-album = 转到专辑
go-to-artist = 转到艺术家
show-in-folder = 在文件夹中显示
edit-tags = 编辑标签…
edit-album-tags = 编辑专辑标签…
delete-from-computer = 从电脑中删除…
delete-album-from-computer = 从电脑中删除专辑…

## Delete confirmation
delete-song-title = 删除歌曲？
delete-song-description = 文件“{ $name }”将被移到回收站。
delete-songs-title = { $count ->
   *[other] 删除 { $n } 首歌曲？
}
delete-songs-description = 这些文件将被移到回收站。

## Folders page
add-folder = 添加文件夹
no-folders = 未添加文件夹
no-folders-description = 添加包含音乐的文件夹。
queued = 排队中
scanning-count = 正在扫描：{ $tracks }
folder-unreadable = 无法读取文件夹
remove-folder-title = 从音乐库中移除文件夹？
remove-folder-description = 磁盘上的文件不会被删除。

## Playlists
most-played = 最常播放
recently-played = 最近播放
new-playlist = 新建播放列表
import-m3u = 导入 M3U
export-m3u = 导出 M3U
playlist-name = 播放列表名称
delete-playlist-title = 删除播放列表？
delete-playlist-description = 音乐文件不会被删除。

## Queue
waiting = { $n } 首待播
clear-upcoming = 清除待播曲目
open-queue = 打开队列
queue-empty = 队列为空
queue-empty-description = 播放一首歌曲，或在右键菜单中选择“下一首播放”。
queue-hint = 右键点击某一行，即可重新排序或将其移除。

## Player bar
repeat-off = 循环：关
repeat-all = 循环：全部
repeat-one = 循环：单曲
now-playing-panel = 正在播放面板
mute = 静音
unmute = 取消静音
sleep-timer = 睡眠定时器
sleep-off = 关
sleep-end-of-track = 本曲结束后
audio-output = 音频输出

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = 正在播放
close-panel = 关闭面板
tab-lyrics = 歌词
# Tab with information about the current song
tab-about = 简介
tab-queue = 队列
tab-label = 选项卡：{ $name }
no-lyrics = 未找到此歌曲的歌词。
no-lyrics-hint = 请将同名的 .lrc 文件放在歌曲旁边。
fact-artist = 艺术家
fact-year = 年份
fact-genre = 流派
fact-track-number = 曲目编号
fact-duration = 时长
fact-composer = 作曲
fact-lyricist = 作词
fact-producer = 制作人
# Record label (music company)
fact-label = 厂牌
fact-format = 格式
fact-audio = 音频
fact-size = 大小
fact-plays = 播放次数
fact-by-artist = 同一艺术家的作品
fact-file = 文件
channels-mono = 单声道
channels-stereo = 立体声
channels-other = { $count ->
   *[other] { $n } 个声道
}

## Notifications
audio-device-failed = 音频设备无法工作
audio-device-failed-description = 播放已停止。请检查设备后重试。
try-again = 重试
file-unreadable = 无法读取文件
file-skipped = “{ $name }”：已跳到下一首。
playlist-imported = 播放列表已导入
playlist-not-imported = 播放列表未导入
found-tracks = { $count ->
   *[other] 在 { $n } 首曲目中找到 { $found } 首。
}
playlist-exported = 播放列表已导出
exported-tracks = { $count ->
   *[other] 已导出 { $n } 首曲目。
}
playlist-not-exported = 播放列表未导出
playlist-not-exported-description = 文件未写入。请选择其他名称或位置。
all-failed = 没有任何曲目可以播放。请检查文件。
tags-not-written = 标签未写入
file-not-deleted = 文件未删除
file-not-deleted-description = 文件仍然存在。如果驱动器没有回收站，或文件正被其他程序使用，就无法删除。
files-not-deleted = { $count ->
   *[other] { $n } 个文件中有 { $failed } 个无法删除。
}
folder-not-added = 文件夹未添加
folder-nested = 此文件夹位于您已添加的文件夹内：

## Tag editor. Field names sit in a narrow column.
tag-title = 标题
tag-artist = 艺术家
tag-album = 专辑
tag-album-artist = 专辑艺术家
tag-genre = 流派
tag-year = 年份
tag-track-number = 曲目编号
tag-disc-number = 碟片编号
tags-only-changed = 只有您更改的字段会写入所有曲目。
# Placeholder of a field whose value differs between tracks
tags-mixed = 多个值
tags-error-number = 年份、曲目编号和碟片编号最多为 4 位数字。
tags-error-year = 年份必须为 4 位数字。
# $reason is one of the tags-reason texts
tags-error-file = 无法写入文件：{ $reason }。文件未被更改。
tags-wrote = { $count ->
   *[other] 已写入 { $n } 个文件中的 { $written } 个。
}
tags-unchanged = { $count ->
   *[other] { $n } 个文件未更改：{ $reason }。
}
tags-reason-denied = 拒绝访问
tags-reason-missing = 找不到文件
tags-reason-disk-full = 磁盘已满
tags-reason-busy = 文件已被其他程序打开
tags-reason-unsupported = 无法向此文件写入标签

## Settings
language = 语言
# Follow the operating system's choice (language)
language-system = 跟随系统
appearance = 外观
# Theme that follows the operating system
theme-system = 跟随系统
theme-light = 浅色
theme-dark = 深色
animations = 动画
animations-description = 播放指示器的动画
gapless = 无缝播放
gapless-description = 曲目之间没有静音
gapless-overridden = 已开启淡入淡出
crossfade = 淡入淡出
crossfade-off = 关
replay-gain = 音量标准化（ReplayGain）
replay-gain-off = 关
# ReplayGain mode: level every track on its own
replay-gain-track = 按曲目
replay-gain-album = 按专辑
analyzing = 正在分析：{ $done } / { $total }
system-default-device = 系统默认
device-missing = { $name }（未找到）
equalizer = 均衡器
equalizer-bands = 10 段
equalizer-custom = 自定义
eq-flat = 平直
eq-bass = 低音
eq-treble = 高音
eq-vocal = 人声
eq-rock = 摇滚
eq-pop = 流行
eq-classical = 古典
eq-jazz = 爵士
shortcuts = 键盘快捷键
library = 音乐库
manage-folders = 管理文件夹
about = 关于

## Keyboard shortcut descriptions
# Name of the space bar
key-space = 空格
help-play-pause = 播放 / 暂停
help-next-previous = 下一首 / 上一首
help-seek = 快进 / 快退 5 秒
help-volume = 增大 / 减小音量
help-mute = 静音
help-shuffle = 随机播放
help-repeat = 循环模式
help-search = 搜索
help-back = 返回
help-clear-search = 清除搜索

## Download page
page-download = 下载
page-download-short = 下载
download-link = 音乐链接
download-paste = 粘贴
download-find = 查找
download-hint = 粘贴歌曲链接，例如来自 YouTube 或 Bandcamp。
download-looking = 正在检查链接…
download-folder = 文件夹
download-change = 更改
download-recent = 最近下载
download-cancel = 取消下载：{ $name }
download-update = 更新 yt-dlp
download-install = 安装 yt-dlp
download-installing = 正在安装 yt-dlp…
download-tool-missing = 需要 yt-dlp
download-tool-description = 链接下载使用免费程序 yt-dlp。MusiQ 从其官方 GitHub 发布版获取并校验文件。
download-install-failed = 无法安装 yt-dlp
download-error-unsupported = 不支持此链接。
download-error-no-audio = 这里没有 MusiQ 可以保存的音频。
download-error-playlist = 暂不支持播放列表。请粘贴单首歌曲的链接。
download-error-live = 无法下载直播。
download-error-unavailable = 内容为私密、已删除或不可用。
download-error-network = 无法连接。请检查网络连接。
download-error-tool = yt-dlp 无法运行。
download-error-disk = 无法保存文件。
download-error-other = 下载失败。
download-found = 已找到歌曲。下载前可以修改其信息。
download-not-updated = yt-dlp 未更新
download-not-updated-description = 仍在使用旧版本。请检查网络连接后重试。

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } 已发布
update-restarts = MusiQ 将关闭、安装更新并重新打开。
update-manual = 请从发布页面下载新版本。
update-install = 下载并安装
update-open = 打开发布页面
update-downloading = 正在下载更新…
update-installing = 正在安装…
update-changes = 更新内容
update-check = 检查更新
update-checking = 正在检查更新…
update-current = MusiQ 已是最新版本。
update-error-network = 无法连接。请检查网络连接。
update-error-disk = 无法保存更新。
update-error-checksum = 下载的文件已损坏。请重试。
update-error-other = 更新失败。
update-later = 稍后
