# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Couper
framework-copy = Copier
framework-paste = Coller
framework-select-all = Tout sélectionner
framework-clear = Effacer
framework-close = Fermer
framework-search = Rechercher…
framework-no-results = Aucun résultat

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } piste
   *[other] { $n } pistes
}
count-song = { $count ->
    [one] { $n } titre
   *[other] { $n } titres
}
count-album = { $count ->
    [one] { $n } album
   *[other] { $n } albums
}
count-artist = { $count ->
    [one] { $n } artiste
   *[other] { $n } artistes
}
count-genre = { $count ->
    [one] { $n } genre
   *[other] { $n } genres
}
count-folder = { $count ->
    [one] { $n } dossier
   *[other] { $n } dossiers
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minute
   *[other] { $n } minutes
}

## Pages: headings and sidebar labels
page-home = Accueil
page-songs = Tous les titres
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Titres
page-albums = Albums
page-artists = Artistes
page-genres = Genres
page-folders = Dossiers
page-playlists = Playlists
page-queue = File d'attente
page-settings = Paramètres

## Fallback names for music without tags
various-artists = Divers artistes
unknown-artist = Artiste inconnu
unknown-genre = Genre inconnu
# Used when a track has no name at all
track-fallback = Piste

## Sidebar status while scanning (very narrow: one short word each)
scan = Analyse
scan-failed = Échec

## Search and library pages
search-placeholder = Rechercher des titres, albums, artistes
# Small chip in the search field
search-library = Bibliothèque
nothing-found = Aucun résultat
no-results-for = Aucun résultat pour « { $query } ».
results-for = Résultats pour « { $query } »
show-all = Tout afficher
disc = Disque { $n }
back = ← Retour
recently-added = Ajouts récents
songs = Titres
album-not-found = Cet album ne figure pas dans la bibliothèque
artist-not-found = Cet artiste ne figure pas dans la bibliothèque
genre-not-found = Ce genre ne figure pas dans la bibliothèque
playlist-not-found = Cette playlist n'existe pas
no-albums = Aucun album
no-albums-description = Vos titres n'ont aucune balise d'album.
history-hint = Une piste apparaît ici dès que vous en avez écouté la moitié (4 minutes au maximum).
add-to-playlist-hint = Faites un clic droit sur un titre pour l'ajouter à la playlist.
empty-library = La bibliothèque est vide
empty-library-description = Ajoutez un dossier contenant de la musique.
scanning-folder = Analyse du dossier
scanning-folder-description = Les titres apparaîtront au fur et à mesure qu'ils seront trouvés.
no-songs = Aucun titre trouvé
no-songs-description = Ajoutez un dossier contenant des fichiers MP3, FLAC, AAC, OGG, Opus, WAV ou AIFF.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } piste absente de la bibliothèque
   *[other] { $n } pistes absentes de la bibliothèque
}

## Track table columns
column-title = Titre
column-artist = Artiste
column-album = Album
# Column: how many times a song was played (noun)
column-plays = Lectures
column-year = Année
column-duration = Durée

## Buttons
# Verb: start playback
play = Lire
pause = Pause
shuffle = Aléatoire
previous = Précédent
next = Suivant
play-next = Lire ensuite
add-to-queue = Ajouter à la file d'attente
play-album = Lire l'album
play-now = Lire maintenant
play-track = Lire : { $title }
# Screen reader name of the row that is playing
playing = En cours de lecture
rename = Renommer
delete = Supprimer
cancel = Annuler
save = Enregistrer
saving = Enregistrement…
remove = Retirer
close = Fermer
minimize = Réduire
maximize = Agrandir
restore = Restaurer
rescan = Réanalyser
# Screen reader name of the "…" button
actions = Actions

## Context menu
favorite-add = Ajouter aux favoris
favorite-remove = Retirer des favoris
favorites = Favoris
new-playlist-menu = Nouvelle playlist…
add-to-playlist = Ajouter à la playlist
move-up = Monter
move-down = Descendre
remove-from-playlist = Retirer de la playlist
remove-from-queue = Retirer de la file d'attente
go-to-album = Aller à l'album
go-to-artist = Aller à l'artiste
show-in-folder = Afficher dans le dossier
edit-tags = Modifier les balises…
edit-album-tags = Modifier les balises de l'album…
delete-from-computer = Supprimer de l'ordinateur…
delete-album-from-computer = Supprimer l'album de l'ordinateur…

## Delete confirmation
delete-song-title = Supprimer le titre ?
delete-song-description = Le fichier « { $name } » sera déplacé dans la corbeille.
delete-songs-title = { $count ->
    [one] Supprimer { $n } titre ?
   *[other] Supprimer { $n } titres ?
}
delete-songs-description = Les fichiers seront déplacés dans la corbeille.

## Folders page
add-folder = Ajouter un dossier
no-folders = Aucun dossier ajouté
no-folders-description = Ajoutez un dossier contenant de la musique.
queued = En attente
scanning-count = Analyse : { $tracks }
folder-unreadable = Impossible de lire le dossier
remove-folder-title = Retirer le dossier de la bibliothèque ?
remove-folder-description = Les fichiers sur le disque ne sont pas supprimés.

## Playlists
most-played = Les plus écoutés
recently-played = Écoutés récemment
new-playlist = Nouvelle playlist
import-m3u = Importer M3U
export-m3u = Exporter M3U
playlist-name = Nom de la playlist
delete-playlist-title = Supprimer la playlist ?
delete-playlist-description = Les fichiers musicaux ne sont pas supprimés.

## Queue
waiting = { $n } en attente
clear-upcoming = Vider la suite
open-queue = Ouvrir la file d'attente
queue-empty = La file d'attente est vide
queue-empty-description = Lisez un titre ou choisissez « Lire ensuite » dans le menu contextuel.
queue-hint = Faites un clic droit sur une ligne pour la déplacer ou la retirer.

## Player bar
repeat-off = Répétition : désactivée
repeat-all = Répétition : tout
repeat-one = Répétition : un titre
now-playing-panel = Panneau de lecture en cours
mute = Couper le son
unmute = Rétablir le son
sleep-timer = Minuterie de veille
sleep-off = Désactivée
sleep-end-of-track = Fin de ce titre
audio-output = Sortie audio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = En cours de lecture
close-panel = Fermer le panneau
tab-lyrics = Paroles
# Tab with information about the current song
tab-about = Infos
tab-queue = File
tab-label = Onglet : { $name }
no-lyrics = Paroles introuvables pour ce titre.
no-lyrics-hint = Placez un fichier .lrc portant le même nom à côté du fichier audio.
fact-artist = Artiste
fact-year = Année
fact-genre = Genre
fact-track-number = N° de piste
fact-duration = Durée
fact-composer = Compositeur
fact-lyricist = Parolier
fact-producer = Producteur
# Record label (music company)
fact-label = Label
fact-format = Format
fact-audio = Audio
fact-size = Taille
fact-plays = Lectures
fact-by-artist = Du même artiste
fact-file = Fichier
channels-mono = Mono
channels-stereo = Stéréo
channels-other = { $count ->
    [one] { $n } canal
   *[other] { $n } canaux
}

## Notifications
audio-device-failed = Le périphérique audio ne fonctionne pas
audio-device-failed-description = La lecture s'est arrêtée. Vérifiez le périphérique et réessayez.
try-again = Réessayer
file-unreadable = Impossible de lire le fichier
file-skipped = « { $name } » : passage au titre suivant.
playlist-imported = Playlist importée
playlist-not-imported = Playlist non importée
found-tracks = { $count ->
    [one] Pistes trouvées : { $found } sur { $n }.
   *[other] Pistes trouvées : { $found } sur { $n }.
}
playlist-exported = Playlist exportée
exported-tracks = { $count ->
    [one] { $n } piste exportée.
   *[other] { $n } pistes exportées.
}
playlist-not-exported = Playlist non exportée
playlist-not-exported-description = Le fichier n'a pas été écrit. Choisissez un autre nom ou un autre emplacement.
all-failed = Aucun titre n'a pu être lu. Vérifiez les fichiers.
tags-not-written = Balises non enregistrées
file-not-deleted = Fichier non supprimé
file-not-deleted-description = Le fichier est toujours là. Il ne peut pas être supprimé d'un disque sans corbeille, ni pendant qu'un autre programme l'utilise.
files-not-deleted = { $count ->
    [one] { $failed } sur { $n } fichier n'a pas pu être supprimé.
   *[other] { $failed } sur { $n } fichiers n'ont pas pu être supprimés.
}
folder-not-added = Dossier non ajouté
folder-nested = Ce dossier se trouve dans un dossier déjà ajouté :

## Tag editor. Field names sit in a narrow column.
tag-title = Titre
tag-artist = Artiste
tag-album = Album
tag-album-artist = Artiste de l'album
tag-genre = Genre
tag-year = Année
tag-track-number = N° de piste
tag-disc-number = N° de disque
tags-only-changed = Seuls les champs que vous modifiez seront écrits dans toutes les pistes.
# Placeholder of a field whose value differs between tracks
tags-mixed = divers
tags-error-number = L'année, le numéro de piste et le numéro de disque doivent comporter au plus 4 chiffres.
tags-error-year = L'année doit comporter 4 chiffres.
# $reason is one of the tags-reason texts
tags-error-file = Impossible d'écrire dans le fichier : { $reason }. Le fichier n'a pas été modifié.
tags-wrote = { $count ->
    [one] Fichiers écrits : { $written } sur { $n }.
   *[other] Fichiers écrits : { $written } sur { $n }.
}
tags-unchanged = { $count ->
    [one] { $n } fichier inchangé : { $reason }.
   *[other] { $n } fichiers inchangés : { $reason }.
}
tags-reason-denied = accès refusé
tags-reason-missing = fichier introuvable
tags-reason-disk-full = le disque est plein
tags-reason-busy = le fichier est ouvert dans un autre programme
tags-reason-unsupported = les balises ne peuvent pas être écrites dans ce fichier

## Settings
language = Langue
# Follow the operating system's choice (language)
language-system = Par défaut du système
appearance = Apparence
# Theme that follows the operating system
theme-system = Système
theme-light = Clair
theme-dark = Sombre
animations = Animations
animations-description = Mouvement de l'indicateur de lecture
gapless = Lecture sans interruption
gapless-description = Pas de silence entre les titres
gapless-overridden = Le fondu enchaîné est activé
crossfade = Fondu enchaîné
crossfade-off = Désactivé
replay-gain = Normalisation du volume (ReplayGain)
replay-gain-off = Désactivée
# ReplayGain mode: level every track on its own
replay-gain-track = Par piste
replay-gain-album = Album
analyzing = Analyse : { $done } / { $total }
system-default-device = Par défaut du système
device-missing = { $name } (introuvable)
equalizer = Égaliseur
equalizer-bands = 10 bandes
equalizer-custom = Personnalisé
eq-flat = Plat
eq-bass = Basses
eq-treble = Aigus
eq-vocal = Voix
eq-rock = Rock
eq-pop = Pop
eq-classical = Classique
eq-jazz = Jazz
shortcuts = Raccourcis clavier
library = Bibliothèque
manage-folders = Gérer les dossiers
about = À propos

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Espace
help-play-pause = Lecture / pause
help-next-previous = Suivant / précédent
help-seek = Avancer / reculer de 5 secondes
help-volume = Augmenter / baisser le volume
help-mute = Couper le son
help-shuffle = Aléatoire
help-repeat = Mode de répétition
help-search = Rechercher
help-back = Retour
help-clear-search = Effacer la recherche

## Download page
page-download = Télécharger
page-download-short = Charger
download-link = Lien de la musique
download-paste = Coller
download-find = Chercher
download-hint = Collez le lien d’un morceau, par exemple depuis YouTube ou Bandcamp.
download-looking = Analyse du lien…
download-folder = Dossier
download-change = Modifier
download-recent = Téléchargements récents
download-cancel = Annuler le téléchargement : { $name }
download-update = Mettre à jour yt-dlp
download-install = Installer yt-dlp
download-installing = Installation de yt-dlp…
download-tool-missing = yt-dlp est nécessaire
download-tool-description = Le téléchargement par lien utilise yt-dlp, un programme gratuit. MusiQ le récupère depuis sa version officielle sur GitHub et vérifie le fichier.
download-install-failed = Impossible d’installer yt-dlp
download-error-unsupported = Ce lien n’est pas pris en charge.
download-error-no-audio = Il n’y a pas ici de son que MusiQ puisse enregistrer.
download-error-playlist = Les playlists ne sont pas encore prises en charge. Collez le lien d’un seul morceau.
download-error-live = Les diffusions en direct ne peuvent pas être téléchargées.
download-error-unavailable = Ce contenu est privé, supprimé ou indisponible.
download-error-network = Connexion impossible. Vérifiez votre connexion internet.
download-error-tool = yt-dlp ne s’est pas lancé.
download-error-disk = Impossible d’enregistrer le fichier.
download-error-other = Le téléchargement a échoué.
download-found = Morceau trouvé. Vous pouvez modifier ses informations avant de le télécharger.
download-not-updated = yt-dlp n’a pas été mis à jour
download-not-updated-description = L’ancienne version reste utilisée. Vérifiez votre connexion et réessayez.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } est disponible
update-restarts = MusiQ se ferme, installe la mise à jour puis se rouvre.
update-manual = Téléchargez la nouvelle version depuis la page de la version.
update-install = Télécharger et installer
update-open = Ouvrir la page de la version
update-downloading = Téléchargement de la mise à jour…
update-installing = Installation…
update-changes = Nouveautés
update-check = Rechercher des mises à jour
update-checking = Recherche de mises à jour…
update-current = MusiQ est à jour.
update-error-network = Connexion impossible. Vérifiez votre connexion internet.
update-error-disk = Impossible d’enregistrer la mise à jour.
update-error-checksum = Le fichier téléchargé est endommagé. Réessayez.
update-error-other = La mise à jour a échoué.
update-later = Plus tard
