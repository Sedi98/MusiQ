# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Вирізати
framework-copy = Копіювати
framework-paste = Вставити
framework-select-all = Виділити все
framework-clear = Очистити
framework-close = Закрити
framework-search = Пошук…
framework-no-results = Немає результатів

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } трек
    [few] { $n } треки
    [many] { $n } треків
   *[other] { $n } треку
}
count-song = { $count ->
    [one] { $n } пісня
    [few] { $n } пісні
    [many] { $n } пісень
   *[other] { $n } пісні
}
count-album = { $count ->
    [one] { $n } альбом
    [few] { $n } альбоми
    [many] { $n } альбомів
   *[other] { $n } альбому
}
count-artist = { $count ->
    [one] { $n } виконавець
    [few] { $n } виконавці
    [many] { $n } виконавців
   *[other] { $n } виконавця
}
count-genre = { $count ->
    [one] { $n } жанр
    [few] { $n } жанри
    [many] { $n } жанрів
   *[other] { $n } жанру
}
count-folder = { $count ->
    [one] { $n } папка
    [few] { $n } папки
    [many] { $n } папок
   *[other] { $n } папки
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } хвилина
    [few] { $n } хвилини
    [many] { $n } хвилин
   *[other] { $n } хвилини
}

## Pages: headings and sidebar labels
page-home = Головна
page-songs = Усі пісні
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Пісні
page-albums = Альбоми
page-artists = Виконавці
page-genres = Жанри
page-folders = Папки
page-playlists = Плейлисти
page-queue = Черга
page-settings = Налаштування

## Fallback names for music without tags
various-artists = Різні виконавці
unknown-artist = Невідомий виконавець
unknown-genre = Невідомий жанр
# Used when a track has no name at all
track-fallback = Трек

## Sidebar status while scanning (very narrow: one short word each)
scan = Скан
scan-failed = Помилка

## Search and library pages
search-placeholder = Пошук пісень, альбомів, виконавців
# Small chip in the search field
search-library = Медіатека
nothing-found = Нічого не знайдено
no-results-for = Немає результатів для «{ $query }».
results-for = Результати для «{ $query }»
show-all = Показати всі
disc = Диск { $n }
back = ← Назад
recently-added = Нещодавно додані
songs = Пісні
album-not-found = Цього альбому немає в медіатеці
artist-not-found = Цього виконавця немає в медіатеці
genre-not-found = Цього жанру немає в медіатеці
playlist-not-found = Цього плейлиста не існує
no-albums = Немає альбомів
no-albums-description = У ваших піснях немає тегів альбомів.
history-hint = Трек з’явиться тут, коли ви відтворите його половину (не більше 4 хвилин).
add-to-playlist-hint = Клацніть пісню правою кнопкою миші, щоб додати її до плейлиста.
empty-library = Медіатека порожня
empty-library-description = Додайте папку, яка містить музику.
scanning-folder = Сканування папки
scanning-folder-description = Пісні з’являтимуться в міру знаходження.
no-songs = Пісень не знайдено
no-songs-description = Додайте папку з файлами MP3, FLAC, AAC, OGG, Opus, WAV або AIFF.
# Short unit for album length, after a number
minutes-short = { $n } хв
not-in-library = { $count ->
    [one] { $n } трек не в медіатеці
    [few] { $n } треки не в медіатеці
    [many] { $n } треків не в медіатеці
   *[other] { $n } треку не в медіатеці
}

## Track table columns
column-title = Назва
column-artist = Виконавець
column-album = Альбом
# Column: how many times a song was played (noun)
column-plays = Прослух.
column-year = Рік
column-duration = Час

## Buttons
# Verb: start playback
play = Відтворити
pause = Пауза
shuffle = Перемішати
previous = Попередній
next = Наступний
play-next = Відтворити наступним
add-to-queue = Додати до черги
play-album = Відтворити альбом
play-now = Відтворити зараз
play-track = Відтворити: { $title }
# Screen reader name of the row that is playing
playing = Відтворюється
rename = Перейменувати
delete = Видалити
cancel = Скасувати
save = Зберегти
saving = Збереження…
remove = Прибрати
close = Закрити
minimize = Згорнути
maximize = Розгорнути
restore = Відновити
rescan = Сканувати знову
# Screen reader name of the "…" button
actions = Дії

## Context menu
favorite-add = Додати до улюблених
favorite-remove = Прибрати з улюблених
favorites = Улюблені
new-playlist-menu = Новий плейлист…
add-to-playlist = Додати до плейлиста
move-up = Перемістити вгору
move-down = Перемістити вниз
remove-from-playlist = Прибрати з плейлиста
remove-from-queue = Прибрати з черги
go-to-album = Перейти до альбому
go-to-artist = Перейти до виконавця
show-in-folder = Показати в папці
edit-tags = Редагувати теги…
edit-album-tags = Редагувати теги альбому…
delete-from-computer = Видалити з комп’ютера…
delete-album-from-computer = Видалити альбом з комп’ютера…

## Delete confirmation
delete-song-title = Видалити пісню?
delete-song-description = Файл «{ $name }» буде переміщено до кошика.
delete-songs-title = { $count ->
    [one] Видалити { $n } пісню?
    [few] Видалити { $n } пісні?
    [many] Видалити { $n } пісень?
   *[other] Видалити { $n } пісні?
}
delete-songs-description = Файли буде переміщено до кошика.

## Folders page
add-folder = Додати папку
no-folders = Папки не додано
no-folders-description = Додайте папку, яка містить музику.
queued = У черзі
scanning-count = Сканування: { $tracks }
folder-unreadable = Не вдалося прочитати папку
remove-folder-title = Прибрати папку з медіатеки?
remove-folder-description = Файли на диску не буде видалено.

## Playlists
most-played = Найчастіше відтворювані
recently-played = Нещодавно відтворені
new-playlist = Новий плейлист
import-m3u = Імпорт M3U
export-m3u = Експорт M3U
playlist-name = Назва плейлиста
delete-playlist-title = Видалити плейлист?
delete-playlist-description = Музичні файли не буде видалено.

## Queue
waiting = { $n } в очікуванні
clear-upcoming = Очистити наступні
open-queue = Відкрити чергу
queue-empty = Черга порожня
queue-empty-description = Відтворіть пісню або виберіть «Відтворити наступним» у контекстному меню.
queue-hint = Клацніть рядок правою кнопкою миші, щоб перемістити або прибрати його.

## Player bar
repeat-off = Повтор: вимк.
repeat-all = Повтор: усі
repeat-one = Повтор: один трек
now-playing-panel = Панель «Зараз грає»
mute = Вимкнути звук
unmute = Увімкнути звук
sleep-timer = Таймер сну
sleep-off = Вимк.
sleep-end-of-track = Після цього треку
audio-output = Аудіовихід

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Зараз грає
close-panel = Закрити панель
tab-lyrics = Текст
# Tab with information about the current song
tab-about = Відомості
tab-queue = Черга
tab-label = Вкладка: { $name }
no-lyrics = Текст для цієї пісні не знайдено.
no-lyrics-hint = Покладіть поруч файл .lrc з такою самою назвою.
fact-artist = Виконавець
fact-year = Рік
fact-genre = Жанр
fact-track-number = Трек №
fact-duration = Тривалість
fact-composer = Композитор
fact-lyricist = Автор тексту
fact-producer = Продюсер
# Record label (music company)
fact-label = Лейбл
fact-format = Формат
fact-audio = Аудіо
fact-size = Розмір
fact-plays = Прослуховувань
fact-by-artist = Ще від виконавця
fact-file = Файл
channels-mono = Моно
channels-stereo = Стерео
channels-other = { $count ->
    [one] { $n } канал
    [few] { $n } канали
    [many] { $n } каналів
   *[other] { $n } каналу
}

## Notifications
audio-device-failed = Аудіопристрій не працює
audio-device-failed-description = Відтворення зупинено. Перевірте пристрій і спробуйте ще раз.
try-again = Спробувати знову
file-unreadable = Не вдалося прочитати файл
file-skipped = «{ $name }»: пропущено, відтворюється наступний трек.
playlist-imported = Плейлист імпортовано
playlist-not-imported = Плейлист не імпортовано
found-tracks = { $count ->
    [one] Знайдено { $found } з { $n } треку.
    [few] Знайдено { $found } з { $n } треків.
    [many] Знайдено { $found } з { $n } треків.
   *[other] Знайдено { $found } з { $n } треку.
}
playlist-exported = Плейлист експортовано
exported-tracks = { $count ->
    [one] Експортовано { $n } трек.
    [few] Експортовано { $n } треки.
    [many] Експортовано { $n } треків.
   *[other] Експортовано { $n } треку.
}
playlist-not-exported = Плейлист не експортовано
playlist-not-exported-description = Файл не записано. Виберіть інше ім’я або місце.
all-failed = Жодного треку не вдалося відтворити. Перевірте файли.
tags-not-written = Теги не записано
file-not-deleted = Файл не видалено
file-not-deleted-description = Файл досі на місці. Його не можна видалити з диска без кошика або поки його використовує інша програма.
files-not-deleted = { $count ->
    [one] Не вдалося видалити { $failed } з { $n } файлу.
    [few] Не вдалося видалити { $failed } з { $n } файлів.
    [many] Не вдалося видалити { $failed } з { $n } файлів.
   *[other] Не вдалося видалити { $failed } з { $n } файлу.
}
folder-not-added = Папку не додано
folder-nested = Ця папка розташована всередині папки, яку ви вже додали:

## Tag editor. Field names sit in a narrow column.
tag-title = Назва
tag-artist = Виконавець
tag-album = Альбом
tag-album-artist = Вик. альбому
tag-genre = Жанр
tag-year = Рік
tag-track-number = Трек №
tag-disc-number = Диск №
tags-only-changed = Лише змінені вами поля буде записано у всі треки.
# Placeholder of a field whose value differs between tracks
tags-mixed = різні
tags-error-number = Рік, номер треку та номер диска мають містити не більше 4 цифр.
tags-error-year = Рік має містити 4 цифри.
# $reason is one of the tags-reason texts
tags-error-file = Не вдалося записати у файл: { $reason }. Файл не змінено.
tags-wrote = { $count ->
    [one] Записано { $written } з { $n } файлу.
    [few] Записано { $written } з { $n } файлів.
    [many] Записано { $written } з { $n } файлів.
   *[other] Записано { $written } з { $n } файлу.
}
tags-unchanged = { $count ->
    [one] { $n } файл не змінено: { $reason }.
    [few] { $n } файли не змінено: { $reason }.
    [many] { $n } файлів не змінено: { $reason }.
   *[other] { $n } файлу не змінено: { $reason }.
}
tags-reason-denied = немає доступу
tags-reason-missing = файл не знайдено
tags-reason-disk-full = на диску немає місця
tags-reason-busy = файл відкрито в іншій програмі
tags-reason-unsupported = теги не можна записати в цей файл

## Settings
language = Мова
# Follow the operating system's choice (language)
language-system = Як у системі
appearance = Оформлення
# Theme that follows the operating system
theme-system = Як у системі
theme-light = Світла
theme-dark = Темна
animations = Анімації
animations-description = Рух індикатора відтворення
gapless = Безперервне відтворення
gapless-description = Без тиші між треками
gapless-overridden = Увімкнено кросфейд
crossfade = Кросфейд
crossfade-off = Вимк.
replay-gain = Вирівнювання гучності (ReplayGain)
replay-gain-off = Вимк.
# ReplayGain mode: level every track on its own
replay-gain-track = За треками
replay-gain-album = За альбомами
analyzing = Аналіз: { $done } / { $total }
system-default-device = Як у системі
device-missing = { $name } (не знайдено)
equalizer = Еквалайзер
equalizer-bands = 10 смуг
equalizer-custom = Власний
eq-flat = Плоский
eq-bass = Бас
eq-treble = Високі
eq-vocal = Вокал
eq-rock = Рок
eq-pop = Поп
eq-classical = Класика
eq-jazz = Джаз
shortcuts = Сполучення клавіш
library = Медіатека
manage-folders = Керування папками
about = Про програму

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Пробіл
help-play-pause = Відтворити / пауза
help-next-previous = Наступний / попередній
help-seek = Перемотування на 5 секунд вперед / назад
help-volume = Гучніше / тихіше
help-mute = Вимкнути звук
help-shuffle = Перемішати
help-repeat = Режим повтору
help-search = Пошук
help-back = Назад
help-clear-search = Очистити пошук

## Download page
page-download = Завантаження
page-download-short = Скачати
download-link = Посилання на музику
download-paste = Вставити
download-find = Знайти
download-hint = Вставте посилання на пісню, наприклад з YouTube або Bandcamp.
download-looking = Перевіряємо посилання…
download-folder = Папка
download-change = Змінити
download-recent = Нещодавні завантаження
download-cancel = Скасувати завантаження: { $name }
download-update = Оновити yt-dlp
download-install = Встановити yt-dlp
download-installing = Встановлення yt-dlp…
download-tool-missing = Потрібна програма yt-dlp
download-tool-description = Завантаження за посиланням працює через безкоштовну програму yt-dlp. MusiQ бере її з офіційного релізу на GitHub і перевіряє файл.
download-install-failed = Не вдалося встановити yt-dlp
download-error-unsupported = Це посилання не підтримується.
download-error-no-audio = Тут немає звуку, який MusiQ може зберегти.
download-error-playlist = Плейлисти поки не підтримуються. Вставте посилання на одну пісню.
download-error-live = Прямі трансляції завантажити не можна.
download-error-unavailable = Це приватний, видалений або недоступний матеріал.
download-error-network = Немає з’єднання. Перевірте підключення до інтернету.
download-error-tool = Не вдалося запустити yt-dlp.
download-error-disk = Не вдалося зберегти файл.
download-error-other = Не вдалося завантажити.
download-found = Пісню знайдено. Перед завантаженням можна змінити її дані.
download-not-updated = yt-dlp не оновлено
download-not-updated-description = Використовується стара версія. Перевірте з’єднання з інтернетом і спробуйте ще раз.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = Доступна версія MusiQ { $version }
update-restarts = MusiQ закриється, встановить оновлення та відкриється знову.
update-manual = Завантажте нову версію зі сторінки випуску.
update-install = Завантажити та встановити
update-open = Відкрити сторінку випуску
update-downloading = Завантаження оновлення…
update-installing = Встановлення…
update-changes = Що нового
update-check = Перевірити оновлення
update-checking = Перевірка оновлень…
update-current = Встановлено найновішу версію MusiQ.
update-error-network = Не вдалося з’єднатися. Перевірте з’єднання з інтернетом.
update-error-disk = Не вдалося зберегти оновлення.
update-error-checksum = Завантажений файл пошкоджено. Спробуйте ще раз.
update-error-other = Не вдалося оновити.
update-later = Пізніше
