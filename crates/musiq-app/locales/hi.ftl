# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = काटें
framework-copy = कॉपी करें
framework-paste = चिपकाएँ
framework-select-all = सभी चुनें
framework-clear = साफ़ करें
framework-close = बंद करें
framework-search = खोजें…
framework-no-results = कोई परिणाम नहीं

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } ट्रैक
   *[other] { $n } ट्रैक
}
count-song = { $count ->
    [one] { $n } गाना
   *[other] { $n } गाने
}
count-album = { $count ->
    [one] { $n } एल्बम
   *[other] { $n } एल्बम
}
count-artist = { $count ->
    [one] { $n } कलाकार
   *[other] { $n } कलाकार
}
count-genre = { $count ->
    [one] { $n } शैली
   *[other] { $n } शैलियाँ
}
count-folder = { $count ->
    [one] { $n } फ़ोल्डर
   *[other] { $n } फ़ोल्डर
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } मिनट
   *[other] { $n } मिनट
}

## Pages: headings and sidebar labels
page-home = होम
page-songs = सभी गाने
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = गाने
page-albums = एल्बम
page-artists = कलाकार
page-genres = शैलियाँ
page-folders = फ़ोल्डर
page-playlists = प्लेलिस्ट
page-queue = कतार
page-settings = सेटिंग

## Fallback names for music without tags
various-artists = विविध कलाकार
unknown-artist = अज्ञात कलाकार
unknown-genre = अज्ञात शैली
# Used when a track has no name at all
track-fallback = ट्रैक

## Sidebar status while scanning (very narrow: one short word each)
scan = स्कैन
scan-failed = विफल

## Search and library pages
search-placeholder = गाने, एल्बम, कलाकार खोजें
# Small chip in the search field
search-library = लाइब्रेरी
nothing-found = कुछ नहीं मिला
no-results-for = “{ $query }” के लिए कोई परिणाम नहीं।
results-for = “{ $query }” के परिणाम
show-all = सभी दिखाएँ
disc = डिस्क { $n }
back = ← वापस
recently-added = हाल में जोड़े गए
songs = गाने
album-not-found = यह एल्बम लाइब्रेरी में नहीं है
artist-not-found = यह कलाकार लाइब्रेरी में नहीं है
genre-not-found = यह शैली लाइब्रेरी में नहीं है
playlist-not-found = यह प्लेलिस्ट मौजूद नहीं है
no-albums = कोई एल्बम नहीं
no-albums-description = आपके गानों में एल्बम के टैग नहीं हैं।
history-hint = जब आप किसी ट्रैक का आधा (अधिकतम 4 मिनट) चला लेंगे, तो वह यहाँ दिखेगा।
add-to-playlist-hint = प्लेलिस्ट में जोड़ने के लिए किसी गाने पर राइट-क्लिक करें।
empty-library = आपकी लाइब्रेरी खाली है
empty-library-description = संगीत वाला फ़ोल्डर जोड़ें।
scanning-folder = फ़ोल्डर स्कैन हो रहा है
scanning-folder-description = गाने मिलते ही यहाँ दिखेंगे।
no-songs = कोई गाना नहीं मिला
no-songs-description = MP3, FLAC, AAC, OGG, Opus, WAV या AIFF फ़ाइलों वाला फ़ोल्डर जोड़ें।
# Short unit for album length, after a number
minutes-short = { $n } मि.
not-in-library = { $count ->
    [one] { $n } ट्रैक लाइब्रेरी में नहीं
   *[other] { $n } ट्रैक लाइब्रेरी में नहीं
}

## Track table columns
column-title = शीर्षक
column-artist = कलाकार
column-album = एल्बम
# Column: how many times a song was played (noun)
column-plays = प्ले
column-year = वर्ष
column-duration = अवधि

## Buttons
# Verb: start playback
play = चलाएँ
pause = रोकें
shuffle = शफ़ल
previous = पिछला
next = अगला
play-next = इसके बाद चलाएँ
add-to-queue = कतार में जोड़ें
play-album = एल्बम चलाएँ
play-now = अभी चलाएँ
play-track = चलाएँ: { $title }
# Screen reader name of the row that is playing
playing = चल रहा है
rename = नाम बदलें
delete = हटाएँ
cancel = रद्द करें
save = सहेजें
saving = सहेजा जा रहा है…
remove = निकालें
close = बंद करें
minimize = छोटा करें
maximize = बड़ा करें
restore = पुनर्स्थापित करें
rescan = फिर से स्कैन करें
# Screen reader name of the "…" button
actions = क्रियाएँ

## Context menu
favorite-add = पसंदीदा में जोड़ें
favorite-remove = पसंदीदा से निकालें
favorites = पसंदीदा
new-playlist-menu = नई प्लेलिस्ट…
add-to-playlist = प्लेलिस्ट में जोड़ें
move-up = ऊपर ले जाएँ
move-down = नीचे ले जाएँ
remove-from-playlist = प्लेलिस्ट से निकालें
remove-from-queue = कतार से निकालें
go-to-album = एल्बम पर जाएँ
go-to-artist = कलाकार पर जाएँ
show-in-folder = फ़ोल्डर में दिखाएँ
edit-tags = टैग संपादित करें…
edit-album-tags = एल्बम के टैग संपादित करें…
delete-from-computer = कंप्यूटर से हटाएँ…
delete-album-from-computer = एल्बम कंप्यूटर से हटाएँ…

## Delete confirmation
delete-song-title = गाना हटाएँ?
delete-song-description = फ़ाइल “{ $name }” रीसायकल बिन में भेज दी जाएगी।
delete-songs-title = { $count ->
    [one] { $n } गाना हटाएँ?
   *[other] { $n } गाने हटाएँ?
}
delete-songs-description = फ़ाइलें रीसायकल बिन में भेज दी जाएँगी।

## Folders page
add-folder = फ़ोल्डर जोड़ें
no-folders = कोई फ़ोल्डर नहीं जोड़ा गया
no-folders-description = संगीत वाला फ़ोल्डर जोड़ें।
queued = कतार में
scanning-count = स्कैन हो रहा है: { $tracks }
folder-unreadable = फ़ोल्डर पढ़ा नहीं जा सका
remove-folder-title = लाइब्रेरी से फ़ोल्डर निकालें?
remove-folder-description = डिस्क पर मौजूद फ़ाइलें नहीं हटेंगी।

## Playlists
most-played = सबसे ज़्यादा चले
recently-played = हाल में चले
new-playlist = नई प्लेलिस्ट
import-m3u = M3U आयात करें
export-m3u = M3U निर्यात करें
playlist-name = प्लेलिस्ट का नाम
delete-playlist-title = प्लेलिस्ट हटाएँ?
delete-playlist-description = संगीत फ़ाइलें नहीं हटेंगी।

## Queue
waiting = { $n } प्रतीक्षा में
clear-upcoming = आगे की कतार साफ़ करें
open-queue = कतार खोलें
queue-empty = कतार खाली है
queue-empty-description = कोई गाना चलाएँ, या राइट-क्लिक मेनू से "इसके बाद चलाएँ" चुनें।
queue-hint = किसी पंक्ति का क्रम बदलने या उसे निकालने के लिए उस पर राइट-क्लिक करें।

## Player bar
repeat-off = दोहराएँ: बंद
repeat-all = दोहराएँ: सभी
repeat-one = दोहराएँ: एक ट्रैक
now-playing-panel = “अभी चल रहा है” पैनल
mute = म्यूट करें
unmute = अनम्यूट करें
sleep-timer = स्लीप टाइमर
sleep-off = बंद
sleep-end-of-track = इस ट्रैक के अंत पर
audio-output = ऑडियो आउटपुट

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = अभी चल रहा है
close-panel = पैनल बंद करें
tab-lyrics = बोल
# Tab with information about the current song
tab-about = जानकारी
tab-queue = कतार
tab-label = टैब: { $name }
no-lyrics = इस गाने के बोल नहीं मिले।
no-lyrics-hint = इसके साथ उसी नाम की .lrc फ़ाइल रखें।
fact-artist = कलाकार
fact-year = वर्ष
fact-genre = शैली
fact-track-number = ट्रैक नंबर
fact-duration = अवधि
fact-composer = संगीतकार
fact-lyricist = गीतकार
fact-producer = निर्माता
# Record label (music company)
fact-label = लेबल
fact-format = प्रारूप
fact-audio = ऑडियो
fact-size = आकार
fact-plays = प्ले संख्या
fact-by-artist = इसी कलाकार के अन्य
fact-file = फ़ाइल
channels-mono = मोनो
channels-stereo = स्टीरियो
channels-other = { $count ->
    [one] { $n } चैनल
   *[other] { $n } चैनल
}

## Notifications
audio-device-failed = ऑडियो डिवाइस काम नहीं कर रहा है
audio-device-failed-description = प्लेबैक रुक गया। डिवाइस जाँचें और फिर कोशिश करें।
try-again = फिर से कोशिश करें
file-unreadable = फ़ाइल पढ़ी नहीं जा सकी
file-skipped = “{ $name }”: इसे छोड़कर अगला ट्रैक चलाया गया।
playlist-imported = प्लेलिस्ट आयात हो गई
playlist-not-imported = प्लेलिस्ट आयात नहीं हुई
found-tracks = { $count ->
    [one] मिले ट्रैक: { $n } में से { $found }।
   *[other] मिले ट्रैक: { $n } में से { $found }।
}
playlist-exported = प्लेलिस्ट निर्यात हो गई
exported-tracks = { $count ->
    [one] { $n } ट्रैक निर्यात किया गया।
   *[other] { $n } ट्रैक निर्यात किए गए।
}
playlist-not-exported = प्लेलिस्ट निर्यात नहीं हुई
playlist-not-exported-description = फ़ाइल नहीं लिखी गई। कोई दूसरा नाम या स्थान चुनें।
all-failed = कोई ट्रैक नहीं चलाया जा सका। फ़ाइलें जाँचें।
tags-not-written = टैग नहीं लिखे गए
file-not-deleted = फ़ाइल नहीं हटाई गई
file-not-deleted-description = फ़ाइल अब भी मौजूद है। बिना रीसायकल बिन वाली ड्राइव से, या किसी दूसरे प्रोग्राम के उपयोग में होने पर, इसे नहीं हटाया जा सकता।
files-not-deleted = { $count ->
    [one] न हट सकी फ़ाइलें: { $n } में से { $failed }।
   *[other] न हट सकी फ़ाइलें: { $n } में से { $failed }।
}
folder-not-added = फ़ोल्डर नहीं जोड़ा गया
folder-nested = यह फ़ोल्डर उस फ़ोल्डर के अंदर है जो आप पहले ही जोड़ चुके हैं:

## Tag editor. Field names sit in a narrow column.
tag-title = शीर्षक
tag-artist = कलाकार
tag-album = एल्बम
tag-album-artist = एल्बम कलाकार
tag-genre = शैली
tag-year = वर्ष
tag-track-number = ट्रैक #
tag-disc-number = डिस्क #
tags-only-changed = केवल वही फ़ील्ड सभी ट्रैक में लिखे जाएँगे जिन्हें आप बदलेंगे।
# Placeholder of a field whose value differs between tracks
tags-mixed = अलग-अलग
tags-error-number = वर्ष, ट्रैक और डिस्क नंबर अधिकतम 4 अंकों के होने चाहिए।
tags-error-year = वर्ष 4 अंकों का होना चाहिए।
# $reason is one of the tags-reason texts
tags-error-file = फ़ाइल में नहीं लिखा जा सका: { $reason }। फ़ाइल नहीं बदली गई।
tags-wrote = { $count ->
    [one] लिखी गई फ़ाइलें: { $n } में से { $written }।
   *[other] लिखी गई फ़ाइलें: { $n } में से { $written }।
}
tags-unchanged = { $count ->
    [one] { $n } फ़ाइल नहीं बदली: { $reason }।
   *[other] { $n } फ़ाइलें नहीं बदलीं: { $reason }।
}
tags-reason-denied = पहुँच अस्वीकृत
tags-reason-missing = फ़ाइल नहीं मिली
tags-reason-disk-full = डिस्क भरी है
tags-reason-busy = फ़ाइल किसी दूसरे प्रोग्राम में खुली है
tags-reason-unsupported = इस फ़ाइल में टैग नहीं लिखे जा सकते

## Settings
language = भाषा
# Follow the operating system's choice (language)
language-system = सिस्टम डिफ़ॉल्ट
appearance = रूप
# Theme that follows the operating system
theme-system = सिस्टम
theme-light = हल्का
theme-dark = गहरा
animations = एनिमेशन
animations-description = प्लेबैक संकेतक की गति
gapless = गैपलेस प्लेबैक
gapless-description = ट्रैकों के बीच कोई खामोशी नहीं
gapless-overridden = क्रॉसफ़ेड चालू है
crossfade = क्रॉसफ़ेड
crossfade-off = बंद
replay-gain = वॉल्यूम सामान्यीकरण (ReplayGain)
replay-gain-off = बंद
# ReplayGain mode: level every track on its own
replay-gain-track = प्रति ट्रैक
replay-gain-album = प्रति एल्बम
analyzing = विश्लेषण: { $done } / { $total }
system-default-device = सिस्टम डिफ़ॉल्ट
device-missing = { $name } (नहीं मिला)
equalizer = इक्वलाइज़र
equalizer-bands = 10 बैंड
equalizer-custom = कस्टम
eq-flat = सपाट
eq-bass = बास
eq-treble = ट्रेबल
eq-vocal = वोकल
eq-rock = रॉक
eq-pop = पॉप
eq-classical = शास्त्रीय
eq-jazz = जैज़
shortcuts = कीबोर्ड शॉर्टकट
library = लाइब्रेरी
manage-folders = फ़ोल्डर प्रबंधित करें
about = ऐप के बारे में

## Keyboard shortcut descriptions
# Name of the space bar
key-space = स्पेस
help-play-pause = चलाएँ / रोकें
help-next-previous = अगला / पिछला
help-seek = 5 सेकंड आगे / पीछे जाएँ
help-volume = वॉल्यूम बढ़ाएँ / घटाएँ
help-mute = म्यूट करें
help-shuffle = शफ़ल
help-repeat = दोहराने का मोड
help-search = खोजें
help-back = वापस
help-clear-search = खोज साफ़ करें

## Download page
page-download = डाउनलोड
page-download-short = डाउनलोड
download-link = संगीत लिंक
download-paste = चिपकाएँ
download-find = खोजें
download-hint = किसी गाने का लिंक चिपकाएँ, जैसे YouTube या Bandcamp से।
download-looking = लिंक जाँचा जा रहा है…
download-folder = फ़ोल्डर
download-change = बदलें
download-recent = हाल के डाउनलोड
download-cancel = डाउनलोड रद्द करें: { $name }
download-update = yt-dlp अपडेट करें
download-install = yt-dlp इंस्टॉल करें
download-installing = yt-dlp इंस्टॉल हो रहा है…
download-tool-missing = yt-dlp चाहिए
download-tool-description = लिंक से डाउनलोड के लिए मुफ़्त प्रोग्राम yt-dlp इस्तेमाल होता है। MusiQ इसे आधिकारिक GitHub रिलीज़ से लेता है और फ़ाइल की जाँच करता है।
download-install-failed = yt-dlp इंस्टॉल नहीं हो सका
download-error-unsupported = यह लिंक समर्थित नहीं है।
download-error-no-audio = यहाँ ऐसा ऑडियो नहीं है जिसे MusiQ सहेज सके।
download-error-playlist = प्लेलिस्ट अभी समर्थित नहीं हैं। किसी एक गाने का लिंक चिपकाएँ।
download-error-live = लाइव प्रसारण डाउनलोड नहीं किए जा सकते।
download-error-unavailable = यह निजी है, हटा दिया गया है या उपलब्ध नहीं है।
download-error-network = कनेक्ट नहीं हो सका। इंटरनेट कनेक्शन जाँचें।
download-error-tool = yt-dlp नहीं चला।
download-error-disk = फ़ाइल सहेजी नहीं जा सकी।
download-error-other = डाउनलोड विफल रहा।
download-found = गाना मिल गया। डाउनलोड से पहले उसकी जानकारी बदल सकते हैं।
download-not-updated = yt-dlp अपडेट नहीं हुआ
download-not-updated-description = पुराना संस्करण ही इस्तेमाल हो रहा है। इंटरनेट कनेक्शन जाँचकर दोबारा कोशिश करें।

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } उपलब्ध है
update-restarts = MusiQ बंद होगा, अपडेट इंस्टॉल करेगा और फिर खुलेगा।
update-manual = नया संस्करण रिलीज़ पेज से डाउनलोड करें।
update-install = डाउनलोड और इंस्टॉल करें
update-open = रिलीज़ पेज खोलें
update-downloading = अपडेट डाउनलोड हो रहा है…
update-installing = इंस्टॉल हो रहा है…
update-changes = नया क्या है
update-check = अपडेट जाँचें
update-checking = अपडेट जाँचे जा रहे हैं…
update-current = MusiQ अप टू डेट है।
update-error-network = कनेक्ट नहीं हो सका। अपना इंटरनेट कनेक्शन जाँचें।
update-error-disk = अपडेट सहेजा नहीं जा सका।
update-error-checksum = डाउनलोड की गई फ़ाइल खराब है। फिर से कोशिश करें।
update-error-other = अपडेट विफल रहा।
update-later = बाद में
