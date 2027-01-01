# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Вырезать
framework-copy = Копировать
framework-paste = Вставить
framework-select-all = Выделить всё
framework-clear = Очистить
framework-close = Закрыть
framework-search = Поиск…
framework-no-results = Нет результатов

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } трек
    [few] { $n } трека
    [many] { $n } треков
   *[other] { $n } трека
}
count-song = { $count ->
    [one] { $n } песня
    [few] { $n } песни
    [many] { $n } песен
   *[other] { $n } песни
}
count-album = { $count ->
    [one] { $n } альбом
    [few] { $n } альбома
    [many] { $n } альбомов
   *[other] { $n } альбома
}
count-artist = { $count ->
    [one] { $n } исполнитель
    [few] { $n } исполнителя
    [many] { $n } исполнителей
   *[other] { $n } исполнителя
}
count-genre = { $count ->
    [one] { $n } жанр
    [few] { $n } жанра
    [many] { $n } жанров
   *[other] { $n } жанра
}
count-folder = { $count ->
    [one] { $n } папка
    [few] { $n } папки
    [many] { $n } папок
   *[other] { $n } папки
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } минута
    [few] { $n } минуты
    [many] { $n } минут
   *[other] { $n } минуты
}

## Pages: headings and sidebar labels
page-home = Главная
page-songs = Все песни
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Песни
page-albums = Альбомы
page-artists = Исполнители
page-genres = Жанры
page-folders = Папки
page-playlists = Плейлисты
page-queue = Очередь
page-settings = Настройки

## Fallback names for music without tags
various-artists = Разные исполнители
unknown-artist = Неизвестный исполнитель
unknown-genre = Неизвестный жанр
# Used when a track has no name at all
track-fallback = Трек

## Sidebar status while scanning (very narrow: one short word each)
scan = Скан
scan-failed = Ошибка

## Search and library pages
search-placeholder = Поиск песен, альбомов, исполнителей
# Small chip in the search field
search-library = Медиатека
nothing-found = Ничего не найдено
no-results-for = Нет результатов по запросу «{ $query }».
results-for = Результаты по запросу «{ $query }»
show-all = Показать все
disc = Диск { $n }
back = ← Назад
recently-added = Недавно добавленные
songs = Песни
album-not-found = Этого альбома нет в медиатеке
artist-not-found = Этого исполнителя нет в медиатеке
genre-not-found = Этого жанра нет в медиатеке
playlist-not-found = Этого плейлиста не существует
no-albums = Нет альбомов
no-albums-description = В ваших песнях нет тегов альбомов.
history-hint = Трек появится здесь, когда вы прослушаете его половину (не более 4 минут).
add-to-playlist-hint = Щёлкните песню правой кнопкой мыши, чтобы добавить её в плейлист.
empty-library = Медиатека пуста
empty-library-description = Добавьте папку с музыкой.
scanning-folder = Сканирование папки
scanning-folder-description = Песни будут появляться по мере нахождения.
no-songs = Песни не найдены
no-songs-description = Добавьте папку с файлами MP3, FLAC, AAC, OGG, Opus, WAV или AIFF.
# Short unit for album length, after a number
minutes-short = { $n } мин
not-in-library = { $count ->
    [one] { $n } трек не в медиатеке
    [few] { $n } трека не в медиатеке
    [many] { $n } треков не в медиатеке
   *[other] { $n } трека не в медиатеке
}

## Track table columns
column-title = Название
column-artist = Исполнитель
column-album = Альбом
# Column: how many times a song was played (noun)
column-plays = Прослуш.
column-year = Год
column-duration = Время

## Buttons
# Verb: start playback
play = Воспроизвести
pause = Пауза
shuffle = Перемешать
previous = Предыдущий
next = Следующий
play-next = Воспроизвести следующим
add-to-queue = Добавить в очередь
play-album = Воспроизвести альбом
play-now = Воспроизвести сейчас
play-track = Воспроизвести: { $title }
# Screen reader name of the row that is playing
playing = Воспроизводится
rename = Переименовать
delete = Удалить
cancel = Отмена
save = Сохранить
saving = Сохранение…
remove = Убрать
close = Закрыть
minimize = Свернуть
maximize = Развернуть
restore = Восстановить
rescan = Пересканировать
# Screen reader name of the "…" button
actions = Действия

## Context menu
favorite-add = Добавить в избранное
favorite-remove = Убрать из избранного
favorites = Избранное
new-playlist-menu = Новый плейлист…
add-to-playlist = Добавить в плейлист
move-up = Переместить вверх
move-down = Переместить вниз
remove-from-playlist = Убрать из плейлиста
remove-from-queue = Убрать из очереди
go-to-album = Перейти к альбому
go-to-artist = Перейти к исполнителю
show-in-folder = Показать в папке
edit-tags = Изменить теги…
edit-album-tags = Изменить теги альбома…
delete-from-computer = Удалить с компьютера…
delete-album-from-computer = Удалить альбом с компьютера…

## Delete confirmation
delete-song-title = Удалить песню?
delete-song-description = Файл «{ $name }» будет перемещён в корзину.
delete-songs-title = { $count ->
    [one] Удалить { $n } песню?
    [few] Удалить { $n } песни?
    [many] Удалить { $n } песен?
   *[other] Удалить { $n } песни?
}
delete-songs-description = Файлы будут перемещены в корзину.

## Folders page
add-folder = Добавить папку
no-folders = Папки не добавлены
no-folders-description = Добавьте папку с музыкой.
queued = В очереди
scanning-count = Сканирование: { $tracks }
folder-unreadable = Не удалось прочитать папку
remove-folder-title = Убрать папку из медиатеки?
remove-folder-description = Файлы на диске не будут удалены.

## Playlists
most-played = Самые прослушиваемые
recently-played = Недавно прослушанные
new-playlist = Новый плейлист
import-m3u = Импорт M3U
export-m3u = Экспорт M3U
playlist-name = Название плейлиста
delete-playlist-title = Удалить плейлист?
delete-playlist-description = Музыкальные файлы не будут удалены.

## Queue
waiting = { $n } в ожидании
clear-upcoming = Очистить следующие
open-queue = Открыть очередь
queue-empty = Очередь пуста
queue-empty-description = Включите песню или выберите «Воспроизвести следующим» в контекстном меню.
queue-hint = Щёлкните строку правой кнопкой мыши, чтобы переместить или убрать её.

## Player bar
repeat-off = Повтор: выкл.
repeat-all = Повтор: все
repeat-one = Повтор: один трек
now-playing-panel = Панель «Сейчас играет»
mute = Выключить звук
unmute = Включить звук
sleep-timer = Таймер сна
sleep-off = Выкл.
sleep-end-of-track = В конце трека
audio-output = Аудиовыход

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Сейчас играет
close-panel = Закрыть панель
tab-lyrics = Текст
# Tab with information about the current song
tab-about = Сведения
tab-queue = Очередь
tab-label = Вкладка: { $name }
no-lyrics = Текст этой песни не найден.
no-lyrics-hint = Положите рядом файл .lrc с таким же именем.
fact-artist = Исполнитель
fact-year = Год
fact-genre = Жанр
fact-track-number = Трек №
fact-duration = Длительность
fact-composer = Композитор
fact-lyricist = Автор текста
fact-producer = Продюсер
# Record label (music company)
fact-label = Лейбл
fact-format = Формат
fact-audio = Аудио
fact-size = Размер
fact-plays = Прослушиваний
fact-by-artist = Ещё от исполнителя
fact-file = Файл
channels-mono = Моно
channels-stereo = Стерео
channels-other = { $count ->
    [one] { $n } канал
    [few] { $n } канала
    [many] { $n } каналов
   *[other] { $n } канала
}

## Notifications
audio-device-failed = Аудиоустройство не работает
audio-device-failed-description = Воспроизведение остановлено. Проверьте устройство и попробуйте снова.
try-again = Повторить
file-unreadable = Не удалось прочитать файл
file-skipped = «{ $name }»: пропущен, играет следующий трек.
playlist-imported = Плейлист импортирован
playlist-not-imported = Плейлист не импортирован
found-tracks = { $count ->
    [one] Найдено { $found } из { $n } трека.
    [few] Найдено { $found } из { $n } треков.
    [many] Найдено { $found } из { $n } треков.
   *[other] Найдено { $found } из { $n } трека.
}
playlist-exported = Плейлист экспортирован
exported-tracks = { $count ->
    [one] Экспортирован { $n } трек.
    [few] Экспортировано { $n } трека.
    [many] Экспортировано { $n } треков.
   *[other] Экспортировано { $n } трека.
}
playlist-not-exported = Плейлист не экспортирован
playlist-not-exported-description = Файл не записан. Выберите другое имя или место.
all-failed = Не удалось воспроизвести ни один трек. Проверьте файлы.
tags-not-written = Теги не записаны
file-not-deleted = Файл не удалён
file-not-deleted-description = Файл остался на месте. Его нельзя удалить с диска без корзины или пока его использует другая программа.
files-not-deleted = { $count ->
    [one] Не удалось удалить { $failed } из { $n } файла.
    [few] Не удалось удалить { $failed } из { $n } файлов.
    [many] Не удалось удалить { $failed } из { $n } файлов.
   *[other] Не удалось удалить { $failed } из { $n } файла.
}
folder-not-added = Папка не добавлена
folder-nested = Эта папка находится внутри уже добавленной папки:

## Tag editor. Field names sit in a narrow column.
tag-title = Название
tag-artist = Исполнитель
tag-album = Альбом
tag-album-artist = Исп. альбома
tag-genre = Жанр
tag-year = Год
tag-track-number = Трек №
tag-disc-number = Диск №
tags-only-changed = Во все треки будут записаны только изменённые вами поля.
# Placeholder of a field whose value differs between tracks
tags-mixed = разные
tags-error-number = Год, номер трека и номер диска должны содержать не более 4 цифр.
tags-error-year = Год должен содержать 4 цифры.
# $reason is one of the tags-reason texts
tags-error-file = Не удалось записать в файл: { $reason }. Файл не изменён.
tags-wrote = { $count ->
    [one] Записано { $written } из { $n } файла.
    [few] Записано { $written } из { $n } файлов.
    [many] Записано { $written } из { $n } файлов.
   *[other] Записано { $written } из { $n } файла.
}
tags-unchanged = { $count ->
    [one] { $n } файл не изменён: { $reason }.
    [few] { $n } файла не изменены: { $reason }.
    [many] { $n } файлов не изменено: { $reason }.
   *[other] { $n } файла не изменено: { $reason }.
}
tags-reason-denied = нет доступа
tags-reason-missing = файл не найден
tags-reason-disk-full = на диске нет места
tags-reason-busy = файл открыт в другой программе
tags-reason-unsupported = теги нельзя записать в этот файл

## Settings
language = Язык
# Follow the operating system's choice (language)
language-system = Как в системе
appearance = Оформление
# Theme that follows the operating system
theme-system = Как в системе
theme-light = Светлая
theme-dark = Тёмная
animations = Анимации
animations-description = Движение индикатора воспроизведения
gapless = Бесшовное воспроизведение
gapless-description = Без тишины между треками
gapless-overridden = Включён кроссфейд
crossfade = Кроссфейд
crossfade-off = Выкл.
replay-gain = Выравнивание громкости (ReplayGain)
replay-gain-off = Выкл.
# ReplayGain mode: level every track on its own
replay-gain-track = По трекам
replay-gain-album = По альбомам
analyzing = Анализ: { $done } / { $total }
system-default-device = Как в системе
device-missing = { $name } (не найдено)
equalizer = Эквалайзер
equalizer-bands = 10 полос
equalizer-custom = Свой
eq-flat = Плоский
eq-bass = Бас
eq-treble = Высокие
eq-vocal = Вокал
eq-rock = Рок
eq-pop = Поп
eq-classical = Классика
eq-jazz = Джаз
shortcuts = Сочетания клавиш
library = Медиатека
manage-folders = Управление папками
about = О программе

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Пробел
help-play-pause = Воспроизведение / пауза
help-next-previous = Следующий / предыдущий
help-seek = Перемотка на 5 секунд вперёд / назад
help-volume = Громкость больше / меньше
help-mute = Выключить звук
help-shuffle = Перемешать
help-repeat = Режим повтора
help-search = Поиск
help-back = Назад
help-clear-search = Очистить поиск

## Download page
page-download = Загрузка
page-download-short = Загрузка
download-link = Ссылка на музыку
download-paste = Вставить
download-find = Найти
download-hint = Вставьте ссылку на песню, например с YouTube или Bandcamp.
download-looking = Проверяем ссылку…
download-folder = Папка
download-change = Изменить
download-recent = Недавние загрузки
download-cancel = Отменить загрузку: { $name }
download-update = Обновить yt-dlp
download-install = Установить yt-dlp
download-installing = Установка yt-dlp…
download-tool-missing = Нужна программа yt-dlp
download-tool-description = Загрузка по ссылке работает через бесплатную программу yt-dlp. MusiQ скачивает её из официального релиза на GitHub и проверяет файл.
download-install-failed = Не удалось установить yt-dlp
download-error-unsupported = Эта ссылка не поддерживается.
download-error-no-audio = Здесь нет звука, который MusiQ может сохранить.
download-error-playlist = Плейлисты пока не поддерживаются. Вставьте ссылку на одну песню.
download-error-live = Прямые трансляции скачать нельзя.
download-error-unavailable = Это закрытый, удалённый или недоступный материал.
download-error-network = Нет соединения. Проверьте подключение к интернету.
download-error-tool = Не удалось запустить yt-dlp.
download-error-disk = Не удалось сохранить файл.
download-error-other = Не удалось скачать.
download-found = Песня найдена. Перед загрузкой можно изменить её данные.
download-not-updated = yt-dlp не обновлён
download-not-updated-description = Используется старая версия. Проверьте подключение к интернету и повторите.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = Доступна версия MusiQ { $version }
update-restarts = MusiQ закроется, установит обновление и откроется снова.
update-manual = Скачайте новую версию со страницы выпуска.
update-install = Скачать и установить
update-open = Открыть страницу выпуска
update-downloading = Загрузка обновления…
update-installing = Установка…
update-changes = Что нового
update-check = Проверить обновления
update-checking = Проверка обновлений…
update-current = Установлена последняя версия MusiQ.
update-error-network = Не удалось подключиться. Проверьте подключение к интернету.
update-error-disk = Не удалось сохранить обновление.
update-error-checksum = Загруженный файл повреждён. Повторите попытку.
update-error-other = Не удалось обновить.
update-later = Позже
