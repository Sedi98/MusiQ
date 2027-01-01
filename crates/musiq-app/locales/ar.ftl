# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = قص
framework-copy = نسخ
framework-paste = لصق
framework-select-all = تحديد الكل
framework-clear = مسح
framework-close = إغلاق
framework-search = بحث…
framework-no-results = لا توجد نتائج

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [zero] { $n } مقطع
    [one] { $n } مقطع
    [two] { $n } مقطعان
    [few] { $n } مقاطع
    [many] { $n } مقطعًا
   *[other] { $n } مقطع
}
count-song = { $count ->
    [zero] { $n } أغنية
    [one] { $n } أغنية
    [two] { $n } أغنيتان
    [few] { $n } أغانٍ
    [many] { $n } أغنيةً
   *[other] { $n } أغنية
}
count-album = { $count ->
    [zero] { $n } ألبوم
    [one] { $n } ألبوم
    [two] { $n } ألبومان
    [few] { $n } ألبومات
    [many] { $n } ألبومًا
   *[other] { $n } ألبوم
}
count-artist = { $count ->
    [zero] { $n } فنان
    [one] { $n } فنان
    [two] { $n } فنانان
    [few] { $n } فنانين
    [many] { $n } فنانًا
   *[other] { $n } فنان
}
count-genre = { $count ->
    [zero] { $n } نوع
    [one] { $n } نوع
    [two] { $n } نوعان
    [few] { $n } أنواع
    [many] { $n } نوعًا
   *[other] { $n } نوع
}
count-folder = { $count ->
    [zero] { $n } مجلد
    [one] { $n } مجلد
    [two] { $n } مجلدان
    [few] { $n } مجلدات
    [many] { $n } مجلدًا
   *[other] { $n } مجلد
}
# Sleep timer choices
count-minute = { $count ->
    [zero] { $n } دقيقة
    [one] { $n } دقيقة
    [two] { $n } دقيقتان
    [few] { $n } دقائق
    [many] { $n } دقيقةً
   *[other] { $n } دقيقة
}

## Pages: headings and sidebar labels
page-home = الرئيسية
page-songs = كل الأغاني
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = الأغاني
page-albums = الألبومات
page-artists = الفنانون
page-genres = الأنواع
page-folders = المجلدات
page-playlists = قوائم التشغيل
page-queue = قائمة الانتظار
page-settings = الإعدادات

## Fallback names for music without tags
various-artists = فنانون متنوعون
unknown-artist = فنان غير معروف
unknown-genre = نوع غير معروف
# Used when a track has no name at all
track-fallback = مقطع

## Sidebar status while scanning (very narrow: one short word each)
scan = فحص
scan-failed = فشل

## Search and library pages
search-placeholder = ابحث عن أغانٍ أو ألبومات أو فنانين
# Small chip in the search field
search-library = المكتبة
nothing-found = لم يُعثر على شيء
no-results-for = لا توجد نتائج لـ «{ $query }».
results-for = نتائج «{ $query }»
show-all = عرض الكل
disc = القرص { $n }
back = → رجوع
recently-added = أُضيفت مؤخرًا
songs = الأغاني
album-not-found = هذا الألبوم غير موجود في المكتبة
artist-not-found = هذا الفنان غير موجود في المكتبة
genre-not-found = هذا النوع غير موجود في المكتبة
playlist-not-found = قائمة التشغيل هذه غير موجودة
no-albums = لا توجد ألبومات
no-albums-description = ليس لأغانيك وسوم ألبومات.
history-hint = يظهر المقطع هنا بعد تشغيل نصفه (4 دقائق كحد أقصى).
add-to-playlist-hint = انقر بالزر الأيمن على أغنية لإضافتها إلى قائمة التشغيل.
empty-library = مكتبتك فارغة
empty-library-description = أضف مجلدًا يحتوي على موسيقى.
scanning-folder = جارٍ فحص المجلد
scanning-folder-description = ستظهر الأغاني فور العثور عليها.
no-songs = لم يُعثر على أغانٍ
no-songs-description = أضف مجلدًا يحتوي على ملفات MP3 أو FLAC أو AAC أو OGG أو Opus أو WAV أو AIFF.
# Short unit for album length, after a number
minutes-short = { $n } د
not-in-library = { $count ->
    [zero] { $n } مقطع ليس في المكتبة
    [one] { $n } مقطع ليس في المكتبة
    [two] { $n } مقطعان ليسا في المكتبة
    [few] { $n } مقاطع ليست في المكتبة
    [many] { $n } مقطعًا ليس في المكتبة
   *[other] { $n } مقطع ليس في المكتبة
}

## Track table columns
column-title = العنوان
column-artist = الفنان
column-album = الألبوم
# Column: how many times a song was played (noun)
column-plays = التشغيلات
column-year = السنة
column-duration = المدة

## Buttons
# Verb: start playback
play = تشغيل
pause = إيقاف مؤقت
shuffle = تشغيل عشوائي
previous = السابق
next = التالي
play-next = تشغيل تاليًا
add-to-queue = إضافة إلى قائمة الانتظار
play-album = تشغيل الألبوم
play-now = تشغيل الآن
play-track = تشغيل: { $title }
# Screen reader name of the row that is playing
playing = قيد التشغيل
rename = إعادة تسمية
delete = حذف
cancel = إلغاء
save = حفظ
saving = جارٍ الحفظ…
remove = إزالة
close = إغلاق
minimize = تصغير
maximize = تكبير
restore = استعادة
rescan = إعادة الفحص
# Screen reader name of the "…" button
actions = الإجراءات

## Context menu
favorite-add = إضافة إلى المفضلة
favorite-remove = إزالة من المفضلة
favorites = المفضلة
new-playlist-menu = قائمة تشغيل جديدة…
add-to-playlist = إضافة إلى قائمة التشغيل
move-up = نقل لأعلى
move-down = نقل لأسفل
remove-from-playlist = إزالة من قائمة التشغيل
remove-from-queue = إزالة من قائمة الانتظار
go-to-album = الانتقال إلى الألبوم
go-to-artist = الانتقال إلى الفنان
show-in-folder = عرض في المجلد
edit-tags = تعديل الوسوم…
edit-album-tags = تعديل وسوم الألبوم…
delete-from-computer = حذف من الكمبيوتر…
delete-album-from-computer = حذف الألبوم من الكمبيوتر…

## Delete confirmation
delete-song-title = حذف الأغنية؟
delete-song-description = سيتم نقل الملف «{ $name }» إلى سلة المحذوفات.
delete-songs-title = { $count ->
    [zero] حذف { $n } أغنية؟
    [one] حذف { $n } أغنية؟
    [two] حذف { $n } أغنيتين؟
    [few] حذف { $n } أغانٍ؟
    [many] حذف { $n } أغنيةً؟
   *[other] حذف { $n } أغنية؟
}
delete-songs-description = ستُنقل الملفات إلى سلة المحذوفات.

## Folders page
add-folder = إضافة مجلد
no-folders = لم تُضف أي مجلدات
no-folders-description = أضف مجلدًا يحتوي على موسيقى.
queued = في الانتظار
scanning-count = جارٍ الفحص: { $tracks }
folder-unreadable = تعذّرت قراءة المجلد
remove-folder-title = إزالة المجلد من المكتبة؟
remove-folder-description = لن تُحذف الملفات الموجودة على القرص.

## Playlists
most-played = الأكثر تشغيلًا
recently-played = المُشغّلة مؤخرًا
new-playlist = قائمة تشغيل جديدة
import-m3u = استيراد M3U
export-m3u = تصدير M3U
playlist-name = اسم قائمة التشغيل
delete-playlist-title = حذف قائمة التشغيل؟
delete-playlist-description = لن تُحذف ملفات الموسيقى.

## Queue
waiting = { $n } في الانتظار
clear-upcoming = مسح القادم
open-queue = فتح قائمة الانتظار
queue-empty = قائمة الانتظار فارغة
queue-empty-description = شغّل أغنية أو اختر «تشغيل تاليًا» من قائمة النقر بالزر الأيمن.
queue-hint = انقر بالزر الأيمن على عنصر لإعادة ترتيبه أو إزالته.

## Player bar
repeat-off = التكرار: متوقف
repeat-all = التكرار: الكل
repeat-one = التكرار: مقطع واحد
now-playing-panel = لوحة «قيد التشغيل»
mute = كتم الصوت
unmute = إلغاء الكتم
sleep-timer = مؤقت النوم
sleep-off = إيقاف
sleep-end-of-track = في نهاية هذا المقطع
audio-output = إخراج الصوت

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = قيد التشغيل
close-panel = إغلاق اللوحة
tab-lyrics = كلمات
# Tab with information about the current song
tab-about = معلومات
tab-queue = الانتظار
tab-label = علامة التبويب: { $name }
no-lyrics = لم يُعثر على كلمات لهذه الأغنية.
no-lyrics-hint = ضع بجانبها ملف .lrc يحمل الاسم نفسه.
fact-artist = الفنان
fact-year = السنة
fact-genre = النوع
fact-track-number = رقم المقطع
fact-duration = المدة
fact-composer = الملحن
fact-lyricist = كاتب الكلمات
fact-producer = المنتج
# Record label (music company)
fact-label = شركة التسجيل
fact-format = التنسيق
fact-audio = الصوت
fact-size = الحجم
fact-plays = التشغيلات
fact-by-artist = للفنان نفسه
fact-file = الملف
channels-mono = أحادي
channels-stereo = ستيريو
channels-other = { $count ->
    [zero] { $n } قناة
    [one] { $n } قناة
    [two] { $n } قناتان
    [few] { $n } قنوات
    [many] { $n } قناةً
   *[other] { $n } قناة
}

## Notifications
audio-device-failed = جهاز الصوت لا يعمل
audio-device-failed-description = توقف التشغيل. تحقق من الجهاز وحاول مرة أخرى.
try-again = إعادة المحاولة
file-unreadable = تعذّرت قراءة الملف
file-skipped = «{ $name }»: تم الانتقال إلى المقطع التالي.
playlist-imported = تم استيراد قائمة التشغيل
playlist-not-imported = لم تُستورد قائمة التشغيل
found-tracks = { $count ->
    [zero] تم العثور على { $found } من أصل { $n } مقطع.
    [one] تم العثور على { $found } من أصل { $n } مقطع.
    [two] تم العثور على { $found } من أصل { $n } مقطعين.
    [few] تم العثور على { $found } من أصل { $n } مقاطع.
    [many] تم العثور على { $found } من أصل { $n } مقطعًا.
   *[other] تم العثور على { $found } من أصل { $n } مقطع.
}
playlist-exported = تم تصدير قائمة التشغيل
exported-tracks = { $count ->
    [zero] تم تصدير { $n } مقطع.
    [one] تم تصدير { $n } مقطع.
    [two] تم تصدير { $n } مقطعين.
    [few] تم تصدير { $n } مقاطع.
    [many] تم تصدير { $n } مقطعًا.
   *[other] تم تصدير { $n } مقطع.
}
playlist-not-exported = لم تُصدَّر قائمة التشغيل
playlist-not-exported-description = لم يُكتب الملف. اختر اسمًا أو موقعًا آخر.
all-failed = تعذّر تشغيل أي مقطع. تحقق من الملفات.
tags-not-written = لم تُكتب الوسوم
file-not-deleted = لم يُحذف الملف
file-not-deleted-description = الملف ما زال موجودًا. لا يمكن حذفه من قرص ليست فيه سلة محذوفات، أو أثناء استخدام برنامج آخر له.
files-not-deleted = { $count ->
    [zero] تعذّر حذف { $failed } من أصل { $n } ملف.
    [one] تعذّر حذف { $failed } من أصل { $n } ملف.
    [two] تعذّر حذف { $failed } من أصل { $n } ملفين.
    [few] تعذّر حذف { $failed } من أصل { $n } ملفات.
    [many] تعذّر حذف { $failed } من أصل { $n } ملفًا.
   *[other] تعذّر حذف { $failed } من أصل { $n } ملف.
}
folder-not-added = لم يُضف المجلد
folder-nested = هذا المجلد موجود داخل مجلد أضفته سابقًا:

## Tag editor. Field names sit in a narrow column.
tag-title = العنوان
tag-artist = الفنان
tag-album = الألبوم
tag-album-artist = فنان الألبوم
tag-genre = النوع
tag-year = السنة
tag-track-number = رقم المقطع
tag-disc-number = رقم القرص
tags-only-changed = لن تُكتب في جميع المقاطع إلا الحقول التي تغيّرها.
# Placeholder of a field whose value differs between tracks
tags-mixed = متعدد
tags-error-number = يجب ألا تتجاوز السنة ورقم المقطع ورقم القرص 4 أرقام.
tags-error-year = يجب أن تتكون السنة من 4 أرقام.
# $reason is one of the tags-reason texts
tags-error-file = تعذّرت الكتابة إلى الملف: { $reason }. لم يتغير الملف.
tags-wrote = { $count ->
    [zero] كُتب { $written } من أصل { $n } ملف.
    [one] كُتب { $written } من أصل { $n } ملف.
    [two] كُتب { $written } من أصل { $n } ملفين.
    [few] كُتب { $written } من أصل { $n } ملفات.
    [many] كُتب { $written } من أصل { $n } ملفًا.
   *[other] كُتب { $written } من أصل { $n } ملف.
}
tags-unchanged = { $count ->
    [zero] { $n } ملف لم يتغير: { $reason }.
    [one] { $n } ملف لم يتغير: { $reason }.
    [two] { $n } ملفان لم يتغيرا: { $reason }.
    [few] { $n } ملفات لم تتغير: { $reason }.
    [many] { $n } ملفًا لم يتغير: { $reason }.
   *[other] { $n } ملف لم يتغير: { $reason }.
}
tags-reason-denied = الوصول مرفوض
tags-reason-missing = الملف غير موجود
tags-reason-disk-full = القرص ممتلئ
tags-reason-busy = الملف مفتوح في برنامج آخر
tags-reason-unsupported = لا يمكن كتابة الوسوم في هذا الملف

## Settings
language = اللغة
# Follow the operating system's choice (language)
language-system = حسب النظام
appearance = المظهر
# Theme that follows the operating system
theme-system = حسب النظام
theme-light = فاتح
theme-dark = داكن
animations = الرسوم المتحركة
animations-description = حركة مؤشر التشغيل
gapless = تشغيل متصل
gapless-description = بلا صمت بين المقاطع
gapless-overridden = التلاشي المتداخل مفعّل
crossfade = التلاشي المتداخل
crossfade-off = إيقاف
replay-gain = موازنة مستوى الصوت (ReplayGain)
replay-gain-off = إيقاف
# ReplayGain mode: level every track on its own
replay-gain-track = لكل مقطع
replay-gain-album = لكل ألبوم
analyzing = جارٍ التحليل: { $done } / { $total }
system-default-device = حسب النظام
device-missing = { $name } (غير موجود)
equalizer = المعادل
equalizer-bands = 10 نطاقات
equalizer-custom = مخصص
eq-flat = مسطّح
eq-bass = الجهير
eq-treble = الحاد
eq-vocal = الصوت البشري
eq-rock = روك
eq-pop = بوب
eq-classical = كلاسيكي
eq-jazz = جاز
shortcuts = اختصارات لوحة المفاتيح
library = المكتبة
manage-folders = إدارة المجلدات
about = حول

## Keyboard shortcut descriptions
# Name of the space bar
key-space = مسافة
help-play-pause = تشغيل / إيقاف مؤقت
help-next-previous = التالي / السابق
help-seek = تقديم 5 ثوانٍ / ترجيع 5 ثوانٍ
help-volume = رفع / خفض الصوت
help-mute = كتم الصوت
help-shuffle = تشغيل عشوائي
help-repeat = وضع التكرار
help-search = بحث
help-back = رجوع
help-clear-search = مسح البحث

## Download page
page-download = تنزيل
page-download-short = تنزيل
download-link = رابط الموسيقى
download-paste = لصق
download-find = بحث
download-hint = الصق رابط أغنية، مثلاً من YouTube أو Bandcamp.
download-looking = جارٍ فحص الرابط…
download-folder = المجلد
download-change = تغيير
download-recent = التنزيلات الأخيرة
download-cancel = إلغاء التنزيل: { $name }
download-update = تحديث yt-dlp
download-install = تثبيت yt-dlp
download-installing = جارٍ تثبيت yt-dlp…
download-tool-missing = يلزم برنامج yt-dlp
download-tool-description = يستخدم التنزيل من الروابط برنامج yt-dlp المجاني. يجلبه MusiQ من إصداره الرسمي على GitHub ويتحقق من الملف.
download-install-failed = تعذّر تثبيت yt-dlp
download-error-unsupported = هذا الرابط غير مدعوم.
download-error-no-audio = لا يوجد هنا صوت يمكن لـ MusiQ حفظه.
download-error-playlist = قوائم التشغيل غير مدعومة بعد. الصق رابط أغنية واحدة.
download-error-live = لا يمكن تنزيل البث المباشر.
download-error-unavailable = هذا المحتوى خاص أو محذوف أو غير متاح.
download-error-network = تعذّر الاتصال. تحقق من اتصال الإنترنت.
download-error-tool = لم يعمل yt-dlp.
download-error-disk = تعذّر حفظ الملف.
download-error-other = فشل التنزيل.
download-found = تم العثور على الأغنية. يمكنك تعديل بياناتها قبل التنزيل.
download-not-updated = لم يتم تحديث yt-dlp
download-not-updated-description = ما زال الإصدار القديم مستخدماً. تحقق من اتصال الإنترنت وأعد المحاولة.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = يتوفر MusiQ { $version }
update-restarts = سيُغلق MusiQ ويثبّت التحديث ثم يُفتح من جديد.
update-manual = نزّل الإصدار الجديد من صفحة الإصدار.
update-install = تنزيل وتثبيت
update-open = فتح صفحة الإصدار
update-downloading = جارٍ تنزيل التحديث…
update-installing = جارٍ التثبيت…
update-changes = ما الجديد
update-check = التحقق من وجود تحديثات
update-checking = جارٍ التحقق من وجود تحديثات…
update-current = MusiQ محدَّث.
update-error-network = تعذّر الاتصال. تحقق من اتصالك بالإنترنت.
update-error-disk = تعذّر حفظ التحديث.
update-error-checksum = الملف المنزَّل تالف. حاول مرة أخرى.
update-error-other = فشل التحديث.
update-later = لاحقًا
