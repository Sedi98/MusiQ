# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = 切り取り
framework-copy = コピー
framework-paste = 貼り付け
framework-select-all = すべて選択
framework-clear = クリア
framework-close = 閉じる
framework-search = 検索…
framework-no-results = 結果なし

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n }曲
}
count-song = { $count ->
   *[other] { $n }曲
}
count-album = { $count ->
   *[other] { $n }アルバム
}
count-artist = { $count ->
   *[other] { $n }アーティスト
}
count-genre = { $count ->
   *[other] { $n }ジャンル
}
count-folder = { $count ->
   *[other] { $n }フォルダー
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n }分
}

## Pages: headings and sidebar labels
page-home = ホーム
page-songs = すべての曲
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = 曲
page-albums = アルバム
page-artists = アーティスト
page-genres = ジャンル
page-folders = フォルダー
page-playlists = プレイリスト
page-queue = キュー
page-settings = 設定

## Fallback names for music without tags
various-artists = さまざまなアーティスト
unknown-artist = 不明なアーティスト
unknown-genre = 不明なジャンル
# Used when a track has no name at all
track-fallback = 曲

## Sidebar status while scanning (very narrow: one short word each)
scan = スキャン
scan-failed = 失敗

## Search and library pages
search-placeholder = 曲、アルバム、アーティストを検索
# Small chip in the search field
search-library = ライブラリ
nothing-found = 見つかりません
no-results-for = 「{ $query }」の結果はありません。
results-for = 「{ $query }」の検索結果
show-all = すべて表示
disc = ディスク { $n }
back = ← 戻る
recently-added = 最近追加
songs = 曲
album-not-found = このアルバムはライブラリにありません
artist-not-found = このアーティストはライブラリにありません
genre-not-found = このジャンルはライブラリにありません
playlist-not-found = このプレイリストは存在しません
no-albums = アルバムがありません
no-albums-description = 曲にアルバムのタグがありません。
history-hint = 曲の半分（最大4分）を再生すると、ここに表示されます。
add-to-playlist-hint = 曲を右クリックすると、プレイリストに追加できます。
empty-library = ライブラリは空です
empty-library-description = 音楽が入ったフォルダーを追加してください。
scanning-folder = フォルダーをスキャン中
scanning-folder-description = 見つかった曲から順に表示されます。
no-songs = 曲が見つかりません
no-songs-description = MP3、FLAC、AAC、OGG、Opus、WAV、AIFF のファイルがあるフォルダーを追加してください。
# Short unit for album length, after a number
minutes-short = { $n }分
not-in-library = { $count ->
   *[other] ライブラリにない { $n }曲
}

## Track table columns
column-title = タイトル
column-artist = アーティスト
column-album = アルバム
# Column: how many times a song was played (noun)
column-plays = 再生回数
column-year = 年
column-duration = 長さ

## Buttons
# Verb: start playback
play = 再生
pause = 一時停止
shuffle = シャッフル
previous = 前へ
next = 次へ
play-next = 次に再生
add-to-queue = キューに追加
play-album = アルバムを再生
play-now = 今すぐ再生
play-track = 再生: { $title }
# Screen reader name of the row that is playing
playing = 再生中
rename = 名前の変更
delete = 削除
cancel = キャンセル
save = 保存
saving = 保存中…
remove = 取り除く
close = 閉じる
minimize = 最小化
maximize = 最大化
restore = 元のサイズに戻す
rescan = 再スキャン
# Screen reader name of the "…" button
actions = 操作

## Context menu
favorite-add = お気に入りに追加
favorite-remove = お気に入りから削除
favorites = お気に入り
new-playlist-menu = 新しいプレイリスト…
add-to-playlist = プレイリストに追加
move-up = 上へ移動
move-down = 下へ移動
remove-from-playlist = プレイリストから削除
remove-from-queue = キューから削除
go-to-album = アルバムへ移動
go-to-artist = アーティストへ移動
show-in-folder = フォルダーで表示
edit-tags = タグを編集…
edit-album-tags = アルバムのタグを編集…
delete-from-computer = コンピューターから削除…
delete-album-from-computer = アルバムをコンピューターから削除…

## Delete confirmation
delete-song-title = 曲を削除しますか？
delete-song-description = ファイル「{ $name }」はごみ箱に移動されます。
delete-songs-title = { $count ->
   *[other] { $n }曲を削除しますか？
}
delete-songs-description = ファイルはごみ箱に移動されます。

## Folders page
add-folder = フォルダーを追加
no-folders = フォルダーが追加されていません
no-folders-description = 音楽が入ったフォルダーを追加してください。
queued = 待機中
scanning-count = スキャン中: { $tracks }
folder-unreadable = フォルダーを読み取れませんでした
remove-folder-title = ライブラリからフォルダーを削除しますか？
remove-folder-description = ディスク上のファイルは削除されません。

## Playlists
most-played = よく再生する曲
recently-played = 最近再生した曲
new-playlist = 新しいプレイリスト
import-m3u = M3U をインポート
export-m3u = M3U をエクスポート
playlist-name = プレイリスト名
delete-playlist-title = プレイリストを削除しますか？
delete-playlist-description = 音楽ファイルは削除されません。

## Queue
waiting = { $n }曲待機中
clear-upcoming = 待機中の曲をクリア
open-queue = キューを開く
queue-empty = キューは空です
queue-empty-description = 曲を再生するか、右クリックメニューから「次に再生」を選んでください。
queue-hint = 行を右クリックすると、順序を変えたり削除したりできます。

## Player bar
repeat-off = リピート: オフ
repeat-all = リピート: すべて
repeat-one = リピート: 1曲
now-playing-panel = 再生中パネル
mute = ミュート
unmute = ミュート解除
sleep-timer = スリープタイマー
sleep-off = オフ
sleep-end-of-track = この曲の終了後
audio-output = オーディオ出力

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = 再生中
close-panel = パネルを閉じる
tab-lyrics = 歌詞
# Tab with information about the current song
tab-about = 情報
tab-queue = キュー
tab-label = タブ: { $name }
no-lyrics = この曲の歌詞は見つかりませんでした。
no-lyrics-hint = 同じ名前の .lrc ファイルを隣に置いてください。
fact-artist = アーティスト
fact-year = 年
fact-genre = ジャンル
fact-track-number = トラック番号
fact-duration = 長さ
fact-composer = 作曲者
fact-lyricist = 作詞者
fact-producer = プロデューサー
# Record label (music company)
fact-label = レーベル
fact-format = 形式
fact-audio = オーディオ
fact-size = サイズ
fact-plays = 再生回数
fact-by-artist = このアーティストの曲
fact-file = ファイル
channels-mono = モノラル
channels-stereo = ステレオ
channels-other = { $count ->
   *[other] { $n }チャンネル
}

## Notifications
audio-device-failed = オーディオデバイスが動作していません
audio-device-failed-description = 再生を停止しました。デバイスを確認して、もう一度お試しください。
try-again = 再試行
file-unreadable = ファイルを読み取れませんでした
file-skipped = 「{ $name }」: 次の曲に進みました。
playlist-imported = プレイリストをインポートしました
playlist-not-imported = プレイリストをインポートできませんでした
found-tracks = { $count ->
   *[other] { $n }曲中{ $found }曲が見つかりました。
}
playlist-exported = プレイリストをエクスポートしました
exported-tracks = { $count ->
   *[other] { $n }曲をエクスポートしました。
}
playlist-not-exported = プレイリストをエクスポートできませんでした
playlist-not-exported-description = ファイルは書き込まれませんでした。別の名前または場所を選んでください。
all-failed = どの曲も再生できませんでした。ファイルを確認してください。
tags-not-written = タグを書き込めませんでした
file-not-deleted = ファイルを削除できませんでした
file-not-deleted-description = ファイルはまだ残っています。ごみ箱がないドライブや、別のプログラムが使用中のファイルは削除できません。
files-not-deleted = { $count ->
   *[other] { $n }件中{ $failed }件のファイルを削除できませんでした。
}
folder-not-added = フォルダーを追加できませんでした
folder-nested = このフォルダーは、追加済みのフォルダーの中にあります:

## Tag editor. Field names sit in a narrow column.
tag-title = タイトル
tag-artist = アーティスト
tag-album = アルバム
tag-album-artist = アルバムアーティスト
tag-genre = ジャンル
tag-year = 年
tag-track-number = トラック番号
tag-disc-number = ディスク番号
tags-only-changed = 変更した項目だけが、すべての曲に書き込まれます。
# Placeholder of a field whose value differs between tracks
tags-mixed = 複数の値
tags-error-number = 年、トラック番号、ディスク番号は 4桁以内で入力してください。
tags-error-year = 年は 4桁で入力してください。
# $reason is one of the tags-reason texts
tags-error-file = ファイルに書き込めませんでした: { $reason }。ファイルは変更されていません。
tags-wrote = { $count ->
   *[other] { $n }件中{ $written }件のファイルに書き込みました。
}
tags-unchanged = { $count ->
   *[other] { $n }件のファイルは変更されていません: { $reason }。
}
tags-reason-denied = アクセスが拒否されました
tags-reason-missing = ファイルが見つかりません
tags-reason-disk-full = ディスクに空きがありません
tags-reason-busy = ファイルが別のプログラムで開かれています
tags-reason-unsupported = このファイルにはタグを書き込めません

## Settings
language = 言語
# Follow the operating system's choice (language)
language-system = システムの既定値
appearance = 外観
# Theme that follows the operating system
theme-system = システム
theme-light = ライト
theme-dark = ダーク
animations = アニメーション
animations-description = 再生中の表示の動き
gapless = ギャップレス再生
gapless-description = 曲の間の無音をなくします
gapless-overridden = クロスフェードが有効です
crossfade = クロスフェード
crossfade-off = オフ
replay-gain = 音量の正規化 (ReplayGain)
replay-gain-off = オフ
# ReplayGain mode: level every track on its own
replay-gain-track = 曲ごと
replay-gain-album = アルバムごと
analyzing = 解析中: { $done } / { $total }
system-default-device = システムの既定
device-missing = { $name } (見つかりません)
equalizer = イコライザー
equalizer-bands = 10バンド
equalizer-custom = カスタム
eq-flat = フラット
eq-bass = ベース
eq-treble = トレブル
eq-vocal = ボーカル
eq-rock = ロック
eq-pop = ポップ
eq-classical = クラシック
eq-jazz = ジャズ
shortcuts = キーボード ショートカット
library = ライブラリ
manage-folders = フォルダーを管理
about = バージョン情報

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Space
help-play-pause = 再生 / 一時停止
help-next-previous = 次へ / 前へ
help-seek = 5秒早送り / 巻き戻し
help-volume = 音量を上げる / 下げる
help-mute = ミュート
help-shuffle = シャッフル
help-repeat = リピート モード
help-search = 検索
help-back = 戻る
help-clear-search = 検索をクリア

## Download page
page-download = ダウンロード
page-download-short = 取得
download-link = 音楽のリンク
download-paste = 貼り付け
download-find = 検索
download-hint = YouTube や Bandcamp などの曲のリンクを貼り付けてください。
download-looking = リンクを確認中…
download-folder = フォルダー
download-change = 変更
download-recent = 最近のダウンロード
download-cancel = ダウンロードをキャンセル: { $name }
download-update = yt-dlp を更新
download-install = yt-dlp をインストール
download-installing = yt-dlp をインストール中…
download-tool-missing = yt-dlp が必要です
download-tool-description = リンクからのダウンロードには無料のプログラム yt-dlp を使います。MusiQ は公式の GitHub リリースから取得し、ファイルを検証します。
download-install-failed = yt-dlp をインストールできませんでした
download-error-unsupported = このリンクには対応していません。
download-error-no-audio = MusiQ で保存できる音声がありません。
download-error-playlist = プレイリストにはまだ対応していません。1 曲のリンクを貼り付けてください。
download-error-live = ライブ配信はダウンロードできません。
download-error-unavailable = 非公開、削除済み、または利用できないコンテンツです。
download-error-network = 接続できません。インターネット接続を確認してください。
download-error-tool = yt-dlp を実行できませんでした。
download-error-disk = ファイルを保存できませんでした。
download-error-other = ダウンロードに失敗しました。
download-found = 曲が見つかりました。ダウンロード前に情報を変更できます。
download-not-updated = yt-dlp は更新されませんでした
download-not-updated-description = 以前のバージョンを引き続き使用します。インターネット接続を確認して、もう一度お試しください。

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } が利用できます
update-restarts = MusiQ を終了して更新をインストールし、再び起動します。
update-manual = リリースページから新しいバージョンをダウンロードしてください。
update-install = ダウンロードしてインストール
update-open = リリースページを開く
update-downloading = 更新をダウンロード中…
update-installing = インストール中…
update-changes = 新機能
update-check = 更新を確認
update-checking = 更新を確認中…
update-current = MusiQ は最新です。
update-error-network = 接続できませんでした。インターネット接続を確認してください。
update-error-disk = 更新を保存できませんでした。
update-error-checksum = ダウンロードしたファイルが壊れています。もう一度お試しください。
update-error-other = 更新に失敗しました。
update-later = 後で
