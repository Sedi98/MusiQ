# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Cortar
framework-copy = Copiar
framework-paste = Pegar
framework-select-all = Seleccionar todo
framework-clear = Borrar
framework-close = Cerrar
framework-search = Buscar…
framework-no-results = Sin resultados

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } pista
   *[other] { $n } pistas
}
count-song = { $count ->
    [one] { $n } canción
   *[other] { $n } canciones
}
count-album = { $count ->
    [one] { $n } álbum
   *[other] { $n } álbumes
}
count-artist = { $count ->
    [one] { $n } artista
   *[other] { $n } artistas
}
count-genre = { $count ->
    [one] { $n } género
   *[other] { $n } géneros
}
count-folder = { $count ->
    [one] { $n } carpeta
   *[other] { $n } carpetas
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minuto
   *[other] { $n } minutos
}

## Pages: headings and sidebar labels
page-home = Inicio
page-songs = Todas las canciones
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Temas
page-albums = Álbumes
page-artists = Artistas
page-genres = Géneros
page-folders = Carpetas
page-playlists = Listas
page-queue = Cola
page-settings = Configuración

## Fallback names for music without tags
various-artists = Varios artistas
unknown-artist = Artista desconocido
unknown-genre = Género desconocido
# Used when a track has no name at all
track-fallback = Pista

## Sidebar status while scanning (very narrow: one short word each)
scan = Escaneo
scan-failed = Error

## Search and library pages
search-placeholder = Buscar canciones, álbumes, artistas
# Small chip in the search field
search-library = Biblioteca
nothing-found = No se encontró nada
no-results-for = No hay resultados para «{ $query }».
results-for = Resultados de «{ $query }»
show-all = Mostrar todo
disc = Disco { $n }
back = ← Atrás
recently-added = Añadidas recientemente
songs = Canciones
album-not-found = Este álbum no está en la biblioteca
artist-not-found = Este artista no está en la biblioteca
genre-not-found = Este género no está en la biblioteca
playlist-not-found = Esta lista no existe
no-albums = No hay álbumes
no-albums-description = Tus canciones no tienen etiquetas de álbum.
history-hint = Una pista aparece aquí cuando has reproducido la mitad (4 minutos como máximo).
add-to-playlist-hint = Haz clic derecho en una canción para añadirla a una lista.
empty-library = La biblioteca está vacía
empty-library-description = Añade una carpeta que contenga música.
scanning-folder = Escaneando carpeta
scanning-folder-description = Las canciones aparecerán a medida que se encuentren.
no-songs = No se encontraron canciones
no-songs-description = Añade una carpeta con archivos MP3, FLAC, AAC, OGG, Opus, WAV o AIFF.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } pista no está en la biblioteca
   *[other] { $n } pistas no están en la biblioteca
}

## Track table columns
column-title = Título
column-artist = Artista
column-album = Álbum
# Column: how many times a song was played (noun)
column-plays = Reproducciones
column-year = Año
column-duration = Duración

## Buttons
# Verb: start playback
play = Reproducir
pause = Pausa
shuffle = Aleatorio
previous = Anterior
next = Siguiente
play-next = Reproducir a continuación
add-to-queue = Añadir a la cola
play-album = Reproducir álbum
play-now = Reproducir ahora
play-track = Reproducir: { $title }
# Screen reader name of the row that is playing
playing = Reproduciendo
rename = Cambiar nombre
delete = Eliminar
cancel = Cancelar
save = Guardar
saving = Guardando…
remove = Quitar
close = Cerrar
minimize = Minimizar
maximize = Maximizar
restore = Restaurar
rescan = Volver a escanear
# Screen reader name of the "…" button
actions = Acciones

## Context menu
favorite-add = Añadir a favoritos
favorite-remove = Quitar de favoritos
favorites = Favoritos
new-playlist-menu = Nueva lista…
add-to-playlist = Añadir a la lista
move-up = Subir
move-down = Bajar
remove-from-playlist = Quitar de la lista
remove-from-queue = Quitar de la cola
go-to-album = Ir al álbum
go-to-artist = Ir al artista
show-in-folder = Mostrar en la carpeta
edit-tags = Editar etiquetas…
edit-album-tags = Editar etiquetas del álbum…
delete-from-computer = Eliminar del equipo…
delete-album-from-computer = Eliminar el álbum del equipo…

## Delete confirmation
delete-song-title = ¿Eliminar la canción?
delete-song-description = El archivo «{ $name }» se moverá a la papelera.
delete-songs-title = { $count ->
    [one] ¿Eliminar { $n } canción?
   *[other] ¿Eliminar { $n } canciones?
}
delete-songs-description = Los archivos se moverán a la papelera.

## Folders page
add-folder = Añadir carpeta
no-folders = No hay carpetas añadidas
no-folders-description = Añade una carpeta que contenga música.
queued = En cola
scanning-count = Escaneando: { $tracks }
folder-unreadable = No se puede leer la carpeta
remove-folder-title = ¿Quitar la carpeta de la biblioteca?
remove-folder-description = Los archivos del disco no se eliminan.

## Playlists
most-played = Más escuchadas
recently-played = Escuchadas recientemente
new-playlist = Nueva lista
import-m3u = Importar M3U
export-m3u = Exportar M3U
playlist-name = Nombre de la lista
delete-playlist-title = ¿Eliminar la lista?
delete-playlist-description = Los archivos de música no se eliminan.

## Queue
waiting = { $n } en espera
clear-upcoming = Vaciar las siguientes
open-queue = Abrir la cola
queue-empty = La cola está vacía
queue-empty-description = Reproduce una canción o elige «Reproducir a continuación» en el menú contextual.
queue-hint = Haz clic derecho en una fila para reordenarla o quitarla.

## Player bar
repeat-off = Repetir: desactivado
repeat-all = Repetir: todo
repeat-one = Repetir: una pista
now-playing-panel = Panel de reproducción actual
mute = Silenciar
unmute = Activar sonido
sleep-timer = Temporizador de apagado
sleep-off = Desactivado
sleep-end-of-track = Al final de esta pista
audio-output = Salida de audio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Reproduciendo ahora
close-panel = Cerrar panel
tab-lyrics = Letra
# Tab with information about the current song
tab-about = Info
tab-queue = Cola
tab-label = Pestaña: { $name }
no-lyrics = No se encontró letra para esta canción.
no-lyrics-hint = Coloca un archivo .lrc con el mismo nombre junto al archivo de audio.
fact-artist = Artista
fact-year = Año
fact-genre = Género
fact-track-number = Nº de pista
fact-duration = Duración
fact-composer = Compositor
fact-lyricist = Letrista
fact-producer = Productor
# Record label (music company)
fact-label = Sello
fact-format = Formato
fact-audio = Audio
fact-size = Tamaño
fact-plays = Reproducciones
fact-by-artist = Del mismo artista
fact-file = Archivo
channels-mono = Mono
channels-stereo = Estéreo
channels-other = { $count ->
    [one] { $n } canal
   *[other] { $n } canales
}

## Notifications
audio-device-failed = El dispositivo de audio no funciona
audio-device-failed-description = La reproducción se ha detenido. Comprueba el dispositivo e inténtalo de nuevo.
try-again = Reintentar
file-unreadable = No se puede leer el archivo
file-skipped = «{ $name }»: se ha pasado a la siguiente pista.
playlist-imported = Lista importada
playlist-not-imported = Lista no importada
found-tracks = { $count ->
    [one] Pistas encontradas: { $found } de { $n }.
   *[other] Pistas encontradas: { $found } de { $n }.
}
playlist-exported = Lista exportada
exported-tracks = { $count ->
    [one] Se ha exportado { $n } pista.
   *[other] Se han exportado { $n } pistas.
}
playlist-not-exported = Lista no exportada
playlist-not-exported-description = No se ha escrito el archivo. Elige otro nombre o ubicación.
all-failed = No se pudo reproducir ninguna canción. Revisa los archivos.
tags-not-written = Etiquetas no guardadas
file-not-deleted = Archivo no eliminado
file-not-deleted-description = El archivo sigue ahí. No se puede eliminar de una unidad sin papelera ni mientras lo usa otro programa.
files-not-deleted = { $count ->
    [one] No se pudo eliminar { $failed } de { $n } archivo.
   *[other] No se pudieron eliminar { $failed } de { $n } archivos.
}
folder-not-added = Carpeta no añadida
folder-nested = Esta carpeta está dentro de una carpeta que ya has añadido:

## Tag editor. Field names sit in a narrow column.
tag-title = Título
tag-artist = Artista
tag-album = Álbum
tag-album-artist = Artista del álbum
tag-genre = Género
tag-year = Año
tag-track-number = Nº de pista
tag-disc-number = Nº de disco
tags-only-changed = Solo se escribirán en todas las pistas los campos que cambies.
# Placeholder of a field whose value differs between tracks
tags-mixed = varios
tags-error-number = El año, el número de pista y el número de disco deben tener como máximo 4 cifras.
tags-error-year = El año debe tener 4 cifras.
# $reason is one of the tags-reason texts
tags-error-file = No se pudo escribir en el archivo: { $reason }. El archivo no ha cambiado.
tags-wrote = { $count ->
    [one] Archivos escritos: { $written } de { $n }.
   *[other] Archivos escritos: { $written } de { $n }.
}
tags-unchanged = { $count ->
    [one] { $n } archivo sin cambios: { $reason }.
   *[other] { $n } archivos sin cambios: { $reason }.
}
tags-reason-denied = acceso denegado
tags-reason-missing = archivo no encontrado
tags-reason-disk-full = el disco está lleno
tags-reason-busy = el archivo está abierto en otro programa
tags-reason-unsupported = no se pueden escribir etiquetas en este archivo

## Settings
language = Idioma
# Follow the operating system's choice (language)
language-system = Predeterminado del sistema
appearance = Apariencia
# Theme that follows the operating system
theme-system = Sistema
theme-light = Claro
theme-dark = Oscuro
animations = Animaciones
animations-description = Movimiento del indicador de reproducción
gapless = Reproducción sin pausas
gapless-description = Sin silencio entre pistas
gapless-overridden = El fundido cruzado está activado
crossfade = Fundido cruzado
crossfade-off = Desactivado
replay-gain = Normalización de volumen (ReplayGain)
replay-gain-off = Desactivada
# ReplayGain mode: level every track on its own
replay-gain-track = Por pista
replay-gain-album = Álbum
analyzing = Analizando: { $done } / { $total }
system-default-device = Predeterminado del sistema
device-missing = { $name } (no encontrado)
equalizer = Ecualizador
equalizer-bands = 10 bandas
equalizer-custom = Personalizado
eq-flat = Plano
eq-bass = Graves
eq-treble = Agudos
eq-vocal = Voz
eq-rock = Rock
eq-pop = Pop
eq-classical = Clásica
eq-jazz = Jazz
shortcuts = Atajos de teclado
library = Biblioteca
manage-folders = Administrar carpetas
about = Acerca de

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Espacio
help-play-pause = Reproducir / pausar
help-next-previous = Siguiente / anterior
help-seek = Avanzar / retroceder 5 segundos
help-volume = Subir / bajar volumen
help-mute = Silenciar
help-shuffle = Aleatorio
help-repeat = Modo de repetición
help-search = Buscar
help-back = Atrás
help-clear-search = Borrar búsqueda

## Download page
page-download = Descargar
page-download-short = Bajar
download-link = Enlace de música
download-paste = Pegar
download-find = Buscar
download-hint = Pega el enlace de una canción, por ejemplo de YouTube o Bandcamp.
download-looking = Comprobando el enlace…
download-folder = Carpeta
download-change = Cambiar
download-recent = Descargas recientes
download-cancel = Cancelar descarga: { $name }
download-update = Actualizar yt-dlp
download-install = Instalar yt-dlp
download-installing = Instalando yt-dlp…
download-tool-missing = Se necesita yt-dlp
download-tool-description = La descarga desde enlaces usa yt-dlp, un programa gratuito. MusiQ lo obtiene de su versión oficial en GitHub y verifica el archivo.
download-install-failed = No se pudo instalar yt-dlp
download-error-unsupported = Este enlace no es compatible.
download-error-no-audio = Aquí no hay audio que MusiQ pueda guardar.
download-error-playlist = Las listas de reproducción aún no son compatibles. Pega el enlace de una sola canción.
download-error-live = Las emisiones en directo no se pueden descargar.
download-error-unavailable = El contenido es privado, se eliminó o no está disponible.
download-error-network = No se pudo conectar. Comprueba tu conexión a internet.
download-error-tool = yt-dlp no se ejecutó.
download-error-disk = No se pudo guardar el archivo.
download-error-other = La descarga falló.
download-found = Canción encontrada. Puedes cambiar sus datos antes de descargarla.
download-not-updated = yt-dlp no se actualizó
download-not-updated-description = Se sigue usando la versión anterior. Comprueba tu conexión e inténtalo de nuevo.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = MusiQ { $version } está disponible
update-restarts = MusiQ se cerrará, instalará la actualización y volverá a abrirse.
update-manual = Descarga la nueva versión desde la página de la versión.
update-install = Descargar e instalar
update-open = Abrir la página de la versión
update-downloading = Descargando la actualización…
update-installing = Instalando…
update-changes = Novedades
update-check = Buscar actualizaciones
update-checking = Buscando actualizaciones…
update-current = MusiQ está actualizado.
update-error-network = No se pudo conectar. Comprueba tu conexión a internet.
update-error-disk = No se pudo guardar la actualización.
update-error-checksum = El archivo descargado está dañado. Vuelve a intentarlo.
update-error-other = La actualización ha fallado.
update-later = Más tarde
