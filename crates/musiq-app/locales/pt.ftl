# MusiQ interface texts. English is the source language.
# Comments describe where a text is shown. Keep message ids and { $variables } unchanged.

## Framework: text field context menu, clear and close buttons
framework-cut = Recortar
framework-copy = Copiar
framework-paste = Colar
framework-select-all = Selecionar tudo
framework-clear = Limpar
framework-close = Fechar
framework-search = Pesquisar…
framework-no-results = Nenhum resultado

## Counts. $count chooses the plural form, $n is the number as displayed.
count-track = { $count ->
    [one] { $n } faixa
   *[other] { $n } faixas
}
count-song = { $count ->
    [one] { $n } música
   *[other] { $n } músicas
}
count-album = { $count ->
    [one] { $n } álbum
   *[other] { $n } álbuns
}
count-artist = { $count ->
    [one] { $n } artista
   *[other] { $n } artistas
}
count-genre = { $count ->
    [one] { $n } gênero
   *[other] { $n } gêneros
}
count-folder = { $count ->
    [one] { $n } pasta
   *[other] { $n } pastas
}
# Sleep timer choices
count-minute = { $count ->
    [one] { $n } minuto
   *[other] { $n } minutos
}

## Pages: headings and sidebar labels
page-home = Início
page-songs = Todas as músicas
# Very narrow sidebar label (about 70 px): keep it short.
page-songs-short = Músicas
page-albums = Álbuns
page-artists = Artistas
page-genres = Gêneros
page-folders = Pastas
page-playlists = Playlists
page-queue = Fila
page-settings = Configurações

## Fallback names for music without tags
various-artists = Vários artistas
unknown-artist = Artista desconhecido
unknown-genre = Gênero desconhecido
# Used when a track has no name at all
track-fallback = Faixa

## Sidebar status while scanning (very narrow: one short word each)
scan = Análise
scan-failed = Falha

## Search and library pages
search-placeholder = Pesquisar músicas, álbuns, artistas
# Small chip in the search field
search-library = Biblioteca
nothing-found = Nada encontrado
no-results-for = Nenhum resultado para “{ $query }”.
results-for = Resultados para “{ $query }”
show-all = Mostrar tudo
disc = Disco { $n }
back = ← Voltar
recently-added = Adicionados recentemente
songs = Músicas
album-not-found = Este álbum não está na biblioteca
artist-not-found = Este artista não está na biblioteca
genre-not-found = Este gênero não está na biblioteca
playlist-not-found = Esta playlist não existe
no-albums = Nenhum álbum
no-albums-description = Suas músicas não têm tags de álbum.
history-hint = Uma faixa aparece aqui depois que você reproduzir metade dela (no máximo 4 minutos).
add-to-playlist-hint = Clique com o botão direito em uma música para adicioná-la à playlist.
empty-library = A biblioteca está vazia
empty-library-description = Adicione uma pasta que contenha músicas.
scanning-folder = Analisando pasta
scanning-folder-description = As músicas aparecerão conforme forem encontradas.
no-songs = Nenhuma música encontrada
no-songs-description = Adicione uma pasta com arquivos MP3, FLAC, AAC, OGG, Opus, WAV ou AIFF.
# Short unit for album length, after a number
minutes-short = { $n } min
not-in-library = { $count ->
    [one] { $n } faixa não está na biblioteca
   *[other] { $n } faixas não estão na biblioteca
}

## Track table columns
column-title = Título
column-artist = Artista
column-album = Álbum
# Column: how many times a song was played (noun)
column-plays = Reproduções
column-year = Ano
column-duration = Duração

## Buttons
# Verb: start playback
play = Reproduzir
pause = Pausar
shuffle = Aleatório
previous = Anterior
next = Próxima
play-next = Reproduzir em seguida
add-to-queue = Adicionar à fila
play-album = Reproduzir álbum
play-now = Reproduzir agora
play-track = Reproduzir: { $title }
# Screen reader name of the row that is playing
playing = Reproduzindo
rename = Renomear
delete = Excluir
cancel = Cancelar
save = Salvar
saving = Salvando…
remove = Remover
close = Fechar
minimize = Minimizar
maximize = Maximizar
restore = Restaurar
rescan = Analisar novamente
# Screen reader name of the "…" button
actions = Ações

## Context menu
favorite-add = Adicionar aos favoritos
favorite-remove = Remover dos favoritos
favorites = Favoritos
new-playlist-menu = Nova playlist…
add-to-playlist = Adicionar à playlist
move-up = Mover para cima
move-down = Mover para baixo
remove-from-playlist = Remover da playlist
remove-from-queue = Remover da fila
go-to-album = Ir para o álbum
go-to-artist = Ir para o artista
show-in-folder = Mostrar na pasta
edit-tags = Editar tags…
edit-album-tags = Editar tags do álbum…
delete-from-computer = Excluir do computador…
delete-album-from-computer = Excluir o álbum do computador…

## Delete confirmation
delete-song-title = Excluir a música?
delete-song-description = O arquivo “{ $name }” será movido para a lixeira.
delete-songs-title = { $count ->
    [one] Excluir { $n } música?
   *[other] Excluir { $n } músicas?
}
delete-songs-description = Os arquivos serão movidos para a lixeira.

## Folders page
add-folder = Adicionar pasta
no-folders = Nenhuma pasta adicionada
no-folders-description = Adicione uma pasta que contenha músicas.
queued = Na fila
scanning-count = Analisando: { $tracks }
folder-unreadable = Não foi possível ler a pasta
remove-folder-title = Remover a pasta da biblioteca?
remove-folder-description = Os arquivos no disco não são excluídos.

## Playlists
most-played = Mais tocadas
recently-played = Tocadas recentemente
new-playlist = Nova playlist
import-m3u = Importar M3U
export-m3u = Exportar M3U
playlist-name = Nome da playlist
delete-playlist-title = Excluir a playlist?
delete-playlist-description = Os arquivos de música não são excluídos.

## Queue
waiting = { $n } aguardando
clear-upcoming = Limpar próximas
open-queue = Abrir a fila
queue-empty = A fila está vazia
queue-empty-description = Reproduza uma música ou escolha “Reproduzir em seguida” no menu de contexto.
queue-hint = Clique com o botão direito em uma linha para reordená-la ou removê-la.

## Player bar
repeat-off = Repetir: desativado
repeat-all = Repetir: tudo
repeat-one = Repetir: uma faixa
now-playing-panel = Painel de reprodução atual
mute = Silenciar
unmute = Ativar som
sleep-timer = Temporizador de desligamento
sleep-off = Desativado
sleep-end-of-track = Fim desta faixa
audio-output = Saída de áudio

## "Now playing" panel. The three tabs are narrow (about 90 px).
now-playing = Tocando agora
close-panel = Fechar painel
tab-lyrics = Letra
# Tab with information about the current song
tab-about = Info
tab-queue = Fila
tab-label = Aba: { $name }
no-lyrics = Nenhuma letra encontrada para esta música.
no-lyrics-hint = Coloque um arquivo .lrc com o mesmo nome ao lado do arquivo de áudio.
fact-artist = Artista
fact-year = Ano
fact-genre = Gênero
fact-track-number = Nº da faixa
fact-duration = Duração
fact-composer = Compositor
fact-lyricist = Letrista
fact-producer = Produtor
# Record label (music company)
fact-label = Gravadora
fact-format = Formato
fact-audio = Áudio
fact-size = Tamanho
fact-plays = Reproduções
fact-by-artist = Do mesmo artista
fact-file = Arquivo
channels-mono = Mono
channels-stereo = Estéreo
channels-other = { $count ->
    [one] { $n } canal
   *[other] { $n } canais
}

## Notifications
audio-device-failed = O dispositivo de áudio não está funcionando
audio-device-failed-description = A reprodução foi interrompida. Verifique o dispositivo e tente novamente.
try-again = Tentar novamente
file-unreadable = Não foi possível ler o arquivo
file-skipped = “{ $name }”: passou para a faixa seguinte.
playlist-imported = Playlist importada
playlist-not-imported = Playlist não importada
found-tracks = { $count ->
    [one] Faixas encontradas: { $found } de { $n }.
   *[other] Faixas encontradas: { $found } de { $n }.
}
playlist-exported = Playlist exportada
exported-tracks = { $count ->
    [one] Exportada { $n } faixa.
   *[other] Exportadas { $n } faixas.
}
playlist-not-exported = Playlist não exportada
playlist-not-exported-description = O arquivo não foi gravado. Escolha outro nome ou local.
all-failed = Nenhuma música pôde ser reproduzida. Verifique os arquivos.
tags-not-written = Tags não salvas
file-not-deleted = Arquivo não excluído
file-not-deleted-description = O arquivo continua lá. Ele não pode ser excluído de um disco sem lixeira nem enquanto outro programa o estiver usando.
files-not-deleted = { $count ->
    [one] Não foi possível excluir { $failed } de { $n } arquivo.
   *[other] Não foi possível excluir { $failed } de { $n } arquivos.
}
folder-not-added = Pasta não adicionada
folder-nested = Esta pasta está dentro de uma pasta que você já adicionou:

## Tag editor. Field names sit in a narrow column.
tag-title = Título
tag-artist = Artista
tag-album = Álbum
tag-album-artist = Artista do álbum
tag-genre = Gênero
tag-year = Ano
tag-track-number = Nº da faixa
tag-disc-number = Nº do disco
tags-only-changed = Somente os campos que você alterar serão gravados em todas as faixas.
# Placeholder of a field whose value differs between tracks
tags-mixed = vários
tags-error-number = Ano, número da faixa e número do disco devem ter no máximo 4 dígitos.
tags-error-year = O ano deve ter 4 dígitos.
# $reason is one of the tags-reason texts
tags-error-file = Não foi possível gravar no arquivo: { $reason }. O arquivo não foi alterado.
tags-wrote = { $count ->
    [one] Arquivos gravados: { $written } de { $n }.
   *[other] Arquivos gravados: { $written } de { $n }.
}
tags-unchanged = { $count ->
    [one] { $n } arquivo sem alterações: { $reason }.
   *[other] { $n } arquivos sem alterações: { $reason }.
}
tags-reason-denied = acesso negado
tags-reason-missing = arquivo não encontrado
tags-reason-disk-full = o disco está cheio
tags-reason-busy = o arquivo está aberto em outro programa
tags-reason-unsupported = não é possível gravar tags neste arquivo

## Settings
language = Idioma
# Follow the operating system's choice (language)
language-system = Padrão do sistema
appearance = Aparência
# Theme that follows the operating system
theme-system = Sistema
theme-light = Claro
theme-dark = Escuro
animations = Animações
animations-description = Movimento do indicador de reprodução
gapless = Reprodução contínua
gapless-description = Sem silêncio entre as faixas
gapless-overridden = A transição suave está ativada
crossfade = Transição suave
crossfade-off = Desativada
replay-gain = Normalização de volume (ReplayGain)
replay-gain-off = Desativada
# ReplayGain mode: level every track on its own
replay-gain-track = Por faixa
replay-gain-album = Álbum
analyzing = Analisando: { $done } / { $total }
system-default-device = Padrão do sistema
device-missing = { $name } (não encontrado)
equalizer = Equalizador
equalizer-bands = 10 bandas
equalizer-custom = Personalizado
eq-flat = Plano
eq-bass = Graves
eq-treble = Agudos
eq-vocal = Voz
eq-rock = Rock
eq-pop = Pop
eq-classical = Clássica
eq-jazz = Jazz
shortcuts = Atalhos de teclado
library = Biblioteca
manage-folders = Gerenciar pastas
about = Sobre

## Keyboard shortcut descriptions
# Name of the space bar
key-space = Espaço
help-play-pause = Reproduzir / pausar
help-next-previous = Próxima / anterior
help-seek = Avançar / voltar 5 segundos
help-volume = Aumentar / diminuir volume
help-mute = Silenciar
help-shuffle = Aleatório
help-repeat = Modo de repetição
help-search = Pesquisar
help-back = Voltar
help-clear-search = Limpar pesquisa

## Download page
page-download = Baixar
page-download-short = Baixar
download-link = Link da música
download-paste = Colar
download-find = Buscar
download-hint = Cole o link de uma música, por exemplo do YouTube ou Bandcamp.
download-looking = Verificando o link…
download-folder = Pasta
download-change = Alterar
download-recent = Downloads recentes
download-cancel = Cancelar download: { $name }
download-update = Atualizar o yt-dlp
download-install = Instalar o yt-dlp
download-installing = Instalando o yt-dlp…
download-tool-missing = O yt-dlp é necessário
download-tool-description = O download por link usa o yt-dlp, um programa gratuito. O MusiQ o obtém da versão oficial no GitHub e verifica o arquivo.
download-install-failed = Não foi possível instalar o yt-dlp
download-error-unsupported = Este link não é suportado.
download-error-no-audio = Não há aqui áudio que o MusiQ possa salvar.
download-error-playlist = Playlists ainda não são suportadas. Cole o link de uma única música.
download-error-live = Transmissões ao vivo não podem ser baixadas.
download-error-unavailable = O conteúdo é privado, foi removido ou não está disponível.
download-error-network = Não foi possível conectar. Verifique sua conexão com a internet.
download-error-tool = O yt-dlp não foi executado.
download-error-disk = Não foi possível salvar o arquivo.
download-error-other = O download falhou.
download-found = Música encontrada. Você pode alterar os dados antes de baixar.
download-not-updated = O yt-dlp não foi atualizado
download-not-updated-description = A versão antiga continua em uso. Verifique sua conexão e tente novamente.

## Updates of MusiQ, on the Settings page. $version is a number such as 0.4.0.
update-available = O MusiQ { $version } está disponível
update-restarts = O MusiQ fecha, instala a atualização e abre novamente.
update-manual = Baixe a nova versão na página de lançamento.
update-install = Baixar e instalar
update-open = Abrir a página de lançamento
update-downloading = Baixando a atualização…
update-installing = Instalando…
update-changes = Novidades
update-check = Procurar atualizações
update-checking = Procurando atualizações…
update-current = O MusiQ está atualizado.
update-error-network = Não foi possível conectar. Verifique sua conexão com a internet.
update-error-disk = Não foi possível salvar a atualização.
update-error-checksum = O arquivo baixado está corrompido. Tente novamente.
update-error-other = A atualização falhou.
update-later = Mais tarde
