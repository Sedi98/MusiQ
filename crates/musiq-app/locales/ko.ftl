# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = 잘라내기
framework-copy = 복사
framework-paste = 붙여넣기
framework-select-all = 모두 선택
framework-clear = 지우기
framework-close = 닫기
framework-search = 검색…
framework-no-results = 결과 없음

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
   *[other] { $n }곡
}
count-song = { $count ->
   *[other] { $n }곡
}
count-album = { $count ->
   *[other] { $n }개의 앨범
}
count-artist = { $count ->
   *[other] 아티스트 { $n }명
}
count-genre = { $count ->
   *[other] { $n }개의 장르
}
count-folder = { $count ->
   *[other] { $n }개의 폴더
}
# Sleep timer choices
count-minute = { $count ->
   *[other] { $n }분
}

## Pages: headings and sidebar labels
page-home = 홈
page-songs = 모든 곡
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = 곡
page-albums = 앨범
page-artists = 아티스트
page-genres = 장르
page-folders = 폴더
page-playlists = 재생 목록
page-queue = 대기열
page-settings = 설정

## Fallback names for music without tags
various-artists = 여러 아티스트
unknown-artist = 알 수 없는 아티스트
unknown-genre = 알 수 없는 장르
# Used when a track has no name at all
track-fallback = 트랙

## Sidebar status while scanning (very narrow: one short word each)
scan = 스캔
scan-failed = 실패

## Search and library pages
search-placeholder = 곡, 앨범, 아티스트 검색
# Small chip in the search field
search-library = 라이브러리
nothing-found = 찾을 수 없음
no-results-for = “{ $query }”에 대한 결과가 없습니다.
results-for = “{ $query }” 검색 결과
show-all = 모두 보기
disc = 디스크 { $n }
back = ← 뒤로
recently-added = 최근 추가됨
songs = 곡
album-not-found = 이 앨범은 라이브러리에 없습니다
artist-not-found = 이 아티스트는 라이브러리에 없습니다
genre-not-found = 이 장르는 라이브러리에 없습니다
playlist-not-found = 이 재생 목록은 존재하지 않습니다
no-albums = 앨범 없음
no-albums-description = 곡에 앨범 태그가 없습니다.
history-hint = 곡의 절반(최대 4분)을 재생하면 여기에 표시됩니다.
add-to-playlist-hint = 곡을 마우스 오른쪽 버튼으로 클릭하면 재생 목록에 추가할 수 있습니다.
empty-library = 라이브러리가 비어 있습니다
empty-library-description = 음악이 들어 있는 폴더를 추가하세요.
scanning-folder = 폴더 스캔 중
scanning-folder-description = 곡을 찾는 대로 표시됩니다.
no-songs = 곡을 찾을 수 없습니다
no-songs-description = MP3, FLAC, AAC, OGG, Opus, WAV, AIFF 파일이 있는 폴더를 추가하세요.
# Short unit for album length, after a number
minutes-short = { $n }분
not-in-library = { $count ->
   *[other] 라이브러리에 없는 { $n }곡
}

## Track table columns
column-title = 제목
column-artist = 아티스트
column-album = 앨범
# Column: how many times a song was played (noun)
column-plays = 재생 횟수
column-year = 연도
column-duration = 길이

## Buttons
# Verb: start playback
play = 재생
pause = 일시 정지
shuffle = 셔플
previous = 이전
next = 다음
play-next = 다음 곡으로 재생
add-to-queue = 대기열에 추가
play-album = 앨범 재생
play-now = 지금 재생
play-track = 재생: { $title }
# Screen reader name of the row that is playing
playing = 재생 중
rename = 이름 바꾸기
delete = 삭제
cancel = 취소
save = 저장
saving = 저장 중…
remove = 제거
close = 닫기
minimize = 최소화
maximize = 최대화
restore = 이전 크기로 복원
rescan = 다시 스캔
# Screen reader name of the "…" button
actions = 작업

## Context menu
favorite-add = 즐겨찾기에 추가
favorite-remove = 즐겨찾기에서 제거
favorites = 즐겨찾기
new-playlist-menu = 새 재생 목록…
add-to-playlist = 재생 목록에 추가
move-up = 위로 이동
move-down = 아래로 이동
remove-from-playlist = 재생 목록에서 제거
remove-from-queue = 대기열에서 제거
go-to-album = 앨범으로 이동
go-to-artist = 아티스트로 이동
show-in-folder = 폴더에서 보기
edit-tags = 태그 편집…
edit-album-tags = 앨범 태그 편집…
delete-from-computer = 컴퓨터에서 삭제…
delete-album-from-computer = 컴퓨터에서 앨범 삭제…

## Delete confirmation
delete-song-title = 곡을 삭제하시겠습니까?
delete-song-description = “{ $name }” 파일이 휴지통으로 이동합니다.
delete-songs-title = { $count ->
   *[other] { $n }곡을 삭제하시겠습니까?
}
delete-songs-description = 파일이 휴지통으로 이동합니다.

## Folders page
add-folder = 폴더 추가
no-folders = 추가된 폴더가 없습니다
no-folders-description = 음악이 들어 있는 폴더를 추가하세요.
queued = 대기 중
scanning-count = 스캔 중: { $tracks }
folder-unreadable = 폴더를 읽을 수 없습니다
remove-folder-title = 라이브러리에서 폴더를 제거하시겠습니까?
remove-folder-description = 디스크의 파일은 삭제되지 않습니다.

## Playlists
most-played = 가장 많이 재생한 곡
recently-played = 최근에 재생한 곡
new-playlist = 새 재생 목록
import-m3u = M3U 가져오기
export-m3u = M3U 내보내기
playlist-name = 재생 목록 이름
delete-playlist-title = 재생 목록을 삭제하시겠습니까?
delete-playlist-description = 음악 파일은 삭제되지 않습니다.

## Queue
waiting = { $n }곡 대기 중
clear-upcoming = 예정된 곡 지우기
open-queue = 대기열 열기
queue-empty = 대기열이 비어 있습니다
queue-empty-description = 곡을 재생하거나 마우스 오른쪽 버튼 메뉴에서 “다음 곡으로 재생”을 선택하세요.
queue-hint = 행을 마우스 오른쪽 버튼으로 클릭하면 순서를 바꾸거나 제거할 수 있습니다.

## Player bar
repeat-off = 반복: 끔
repeat-all = 반복: 전체
repeat-one = 반복: 한 곡
now-playing-panel = 재생 중 패널
mute = 음소거
unmute = 음소거 해제
sleep-timer = 수면 타이머
sleep-off = 끔
sleep-end-of-track = 이 곡이 끝난 후
audio-output = 오디오 출력

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = 재생 중
close-panel = 패널 닫기
tab-lyrics = 가사
# Tab with information about the current song
tab-about = 정보
tab-queue = 대기열
tab-label = 탭: { $name }
no-lyrics = 이 곡의 가사를 찾을 수 없습니다.
no-lyrics-hint = 같은 이름의 .lrc 파일을 곡 옆에 두세요.
fact-artist = 아티스트
fact-year = 연도
fact-genre = 장르
fact-track-number = 트랙 번호
fact-duration = 길이
fact-composer = 작곡가
fact-lyricist = 작사가
fact-producer = 프로듀서
# Record label (music company)
fact-label = 레이블
fact-format = 형식
fact-audio = 오디오
fact-size = 크기
fact-plays = 재생 횟수
fact-by-artist = 이 아티스트의 곡
fact-file = 파일
channels-mono = 모노
channels-stereo = 스테레오
channels-other = { $count ->
   *[other] { $n }채널
}

## Notifications
audio-device-failed = 오디오 장치가 작동하지 않습니다
audio-device-failed-description = 재생이 중지되었습니다. 장치를 확인하고 다시 시도하세요.
try-again = 다시 시도
file-unreadable = 파일을 읽을 수 없습니다
file-skipped = “{ $name }”: 다음 곡으로 넘어갔습니다.
playlist-imported = 재생 목록을 가져왔습니다
playlist-not-imported = 재생 목록을 가져오지 못했습니다
found-tracks = { $count ->
   *[other] { $n }곡 중 { $found }곡을 찾았습니다.
}
playlist-exported = 재생 목록을 내보냈습니다
exported-tracks = { $count ->
   *[other] { $n }곡을 내보냈습니다.
}
playlist-not-exported = 재생 목록을 내보내지 못했습니다
playlist-not-exported-description = 파일을 쓰지 못했습니다. 다른 이름이나 위치를 선택하세요.
all-failed = 재생할 수 있는 곡이 없습니다. 파일을 확인하세요.
tags-not-written = 태그를 쓰지 못했습니다
file-not-deleted = 파일을 삭제하지 못했습니다
file-not-deleted-description = 파일이 그대로 남아 있습니다. 휴지통이 없는 드라이브이거나 다른 프로그램이 사용 중이면 삭제할 수 없습니다.
files-not-deleted = { $count ->
   *[other] { $n }개 파일 중 { $failed }개를 삭제하지 못했습니다.
}
folder-not-added = 폴더를 추가하지 못했습니다
folder-nested = 이 폴더는 이미 추가한 폴더 안에 있습니다:

## Tag editor. Field names sit in a narrow column.
tag-title = 제목
tag-artist = 아티스트
tag-album = 앨범
tag-album-artist = 앨범 아티스트
tag-genre = 장르
tag-year = 연도
tag-track-number = 트랙 번호
tag-disc-number = 디스크 번호
tags-only-changed = 변경한 항목만 모든 곡에 적용됩니다.
# Placeholder of a field whose value differs between tracks
tags-mixed = 여러 값
tags-error-number = 연도, 트랙 번호, 디스크 번호는 최대 4자리여야 합니다.
tags-error-year = 연도는 4자리여야 합니다.
# $reason is one of the tags-reason texts
tags-error-file = 파일에 쓸 수 없습니다: { $reason }. 파일은 변경되지 않았습니다.
tags-wrote = { $count ->
   *[other] { $n }개 파일 중 { $written }개에 기록했습니다.
}
tags-unchanged = { $count ->
   *[other] { $n }개 파일이 변경되지 않았습니다: { $reason }.
}
tags-reason-denied = 액세스가 거부됨
tags-reason-missing = 파일을 찾을 수 없음
tags-reason-disk-full = 디스크가 가득 참
tags-reason-busy = 파일이 다른 프로그램에서 열려 있음
tags-reason-unsupported = 이 파일에는 태그를 쓸 수 없음

## Settings
language = 언어
# Follow the operating system's choice (language)
language-system = 시스템 기본값
appearance = 모양
# Theme that follows the operating system
theme-system = 시스템
theme-light = 밝게
theme-dark = 어둡게
animations = 애니메이션
animations-description = 재생 표시기의 움직임
gapless = 갭리스 재생
gapless-description = 곡 사이에 무음이 없습니다
gapless-overridden = 크로스페이드가 켜져 있습니다
crossfade = 크로스페이드
crossfade-off = 끔
replay-gain = 볼륨 정규화 (ReplayGain)
replay-gain-off = 끔
# ReplayGain mode: level every track on its own
replay-gain-track = 곡별
replay-gain-album = 앨범별
analyzing = 분석 중: { $done } / { $total }
system-default-device = 시스템 기본값
device-missing = { $name } (찾을 수 없음)
equalizer = 이퀄라이저
equalizer-bands = 10개 밴드
equalizer-custom = 사용자 지정
eq-flat = 플랫
eq-bass = 베이스
eq-treble = 트레블
eq-vocal = 보컬
eq-rock = 록
eq-pop = 팝
eq-classical = 클래식
eq-jazz = 재즈
shortcuts = 키보드 바로 가기
library = 라이브러리
manage-folders = 폴더 관리
about = 정보

## Keyboard shortcut descriptions
# Name of the space bar
key-space = 스페이스
help-play-pause = 재생 / 일시 정지
help-next-previous = 다음 / 이전
help-seek = 5초 앞으로 / 뒤로
help-volume = 볼륨 올리기 / 내리기
help-mute = 음소거
help-shuffle = 셔플
help-repeat = 반복 모드
help-search = 검색
help-back = 뒤로
help-clear-search = 검색 지우기

## Download page
page-download = 다운로드
page-download-short = 받기
download-link = 음악 링크
download-paste = 붙여넣기
download-find = 찾기
download-hint = YouTube나 Bandcamp 같은 곳의 노래 링크를 붙여넣으세요.
download-looking = 링크 확인 중…
download-folder = 폴더
download-change = 변경
download-recent = 최근 다운로드
download-cancel = 다운로드 취소: { $name }
download-update = yt-dlp 업데이트
download-install = yt-dlp 설치
download-installing = yt-dlp 설치 중…
download-tool-missing = yt-dlp가 필요합니다
download-tool-description = 링크 다운로드에는 무료 프로그램 yt-dlp를 사용합니다. MusiQ는 공식 GitHub 릴리스에서 받아 파일을 검증합니다.
download-install-failed = yt-dlp를 설치할 수 없습니다
download-error-unsupported = 지원하지 않는 링크입니다.
download-error-no-audio = MusiQ가 저장할 수 있는 오디오가 없습니다.
download-error-playlist = 재생목록은 아직 지원하지 않습니다. 노래 한 곡의 링크를 붙여넣으세요.
download-error-live = 라이브 방송은 다운로드할 수 없습니다.
download-error-unavailable = 비공개이거나 삭제되었거나 이용할 수 없는 콘텐츠입니다.
download-error-network = 연결할 수 없습니다. 인터넷 연결을 확인하세요.
download-error-tool = yt-dlp가 실행되지 않았습니다.
download-error-disk = 파일을 저장할 수 없습니다.
download-error-other = 다운로드에 실패했습니다.
download-found = 노래를 찾았습니다. 다운로드하기 전에 정보를 바꿀 수 있습니다.
download-not-updated = yt-dlp를 업데이트하지 못했습니다
download-not-updated-description = 이전 버전을 계속 사용합니다. 인터넷 연결을 확인하고 다시 시도하세요.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version }을(를) 사용할 수 있습니다
update-restarts = MusiQ가 종료되고 업데이트를 설치한 뒤 다시 열립니다.
update-manual = 릴리스 페이지에서 새 버전을 다운로드하세요.
update-install = 다운로드 및 설치
update-open = 릴리스 페이지 열기
update-downloading = 업데이트 다운로드 중…
update-installing = 설치 중…
update-changes = 새로운 기능
update-check = 업데이트 확인
update-checking = 업데이트 확인 중…
update-current = MusiQ가 최신 버전입니다.
update-error-network = 연결할 수 없습니다. 인터넷 연결을 확인하세요.
update-error-disk = 업데이트를 저장할 수 없습니다.
update-error-checksum = 다운로드한 파일이 손상되었습니다. 다시 시도하세요.
update-error-other = 업데이트에 실패했습니다.
update-later = 나중에
