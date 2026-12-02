# Interface do app (React). Carregada por ui/src/i18n.ts pela solicitação “messages”.
ui-loading = Carregando…

## Documento

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · pacote de layouts
   *[other] { $name } · pacote de widgets
}
ui-title-rename = Renomear a apresentação
ui-title-field = Título da apresentação
ui-status-unsaved = alterações não salvas
ui-status-saved = salvo
ui-status-never-saved = ainda não salvo
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } layout
       *[other] { $count } layouts
    }
   *[other] { $count ->
        [one] { $count } widget
       *[other] { $count } widgets
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } slide
   *[other] { $count } slides
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } aviso
   *[other] { $count } avisos
}
ui-warnings-more = { $count ->
    [one] mais { $count } aviso
   *[other] mais { $count } avisos
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Apresentação: { $text }
ui-confirm-quit-pack = Sair sem salvar o pacote alterado?
ui-confirm-quit-theme = Sair sem salvar o tema alterado?
ui-confirm-quit-read-only-theme = Não é possível salvar { $theme } aqui. Fechar esta aba e perder suas alterações?
ui-confirm-update-opener = Atualizar “{ $deck }” para esta versão do pacote “{ $pack }”?
ui-confirm-update-opener-copy = Mudar “{ $deck }” para a cópia “{ $pack }”?
ui-confirm-update-opener-theme = Atualizar “{ $deck }” para esta versão do tema “{ $pack }”?
ui-close-writes-pending = Esta aba ainda está salvando: feche-a de novo em um instante.
ui-confirm-close-writes-pending = Esta aba ainda está salvando. Fechar mesmo assim e perder o que não foi salvo?
ui-confirm-close-writes-pending-linked = Esta aba ainda está salvando, e estas abas de pacote fecham com ela sem salvar: { $tabs }. Fechar mesmo assim e perder o que não foi salvo?
ui-confirm-close-tab-writes-pending = “{ $tab }” ainda está salvando. Fechar mesmo assim e perder o que não foi salvo?
ui-confirm-quit-read-only-pack = Não é possível salvar { $pack } aqui. Fechar esta aba e perder suas alterações? Para mantê-las, peça ao agente que o salve como um novo pacote.
ui-confirm-discard-ok = Fechar sem salvar
ui-confirm-update-ok = Atualizar
ui-confirm-update-later = Agora não

## Notificações

ui-toast-copied = Cópia salva
ui-toast-field-gone = O campo que você estava editando não existe mais: o texto digitado foi perdido.
ui-toast-edit-replaced = Este texto mudou enquanto você o editava: sua versão o substituiu. Desfazer restaura a outra.

## Barra de ferramentas

ui-toolbar-undo = Desfazer
ui-toolbar-undo-label = Desfazer: { $label }
ui-toolbar-redo = Refazer
ui-toolbar-redo-label = Refazer: { $label }
ui-divider-pile = Largura da pilha de slides
ui-divider-notes = Largura do fio do agente
ui-toolbar-theme = Tema
ui-toolbar-finish = Concluir
ui-pack-deck-only = Salvo apenas nesta apresentação
ui-toolbar-open = Abrir
ui-menu = Menu
ui-menu-new-widget-pack = Novo pacote de widgets
ui-menu-new-layout-pack = Novo pacote de layouts
ui-menu-new-theme = Novo tema
ui-toolbar-add-label = Adicionar ao slide
ui-side-packs = Pacotes da apresentação
ui-side-packs-update = Pacotes da apresentação — atualizações disponíveis
ui-side-panel = Painel lateral
ui-side-fold = Recolher o painel lateral
ui-side-unfold = Expandir o painel lateral
ui-toolbar-history = Mostrar o histórico
ui-toolbar-thumbs-show = Mostrar miniaturas
ui-toolbar-thumbs-hide = Ocultar miniaturas
ui-toolbar-remove-slide = Excluir o slide
ui-toolbar-remove-hint = Slide { $n } · desfaça com ⌘Z

## Rótulos de desfazer

ui-undo-add-widget = Adicionar “{ $name }”
ui-undo-new-slide = Novo slide: { $name }
ui-undo-move-slide = Mover o slide
ui-undo-remove-slide = Excluir o slide
ui-undo-remove = Excluir
ui-undo-paste = Colar
ui-undo-place-on-grid = Posicionar na grade
ui-undo-move-on-grid = Mover na grade
ui-undo-resize-on-grid = Redimensionar na grade
ui-undo-change-anchor = Alterar a ancoragem
ui-undo-move = Mover
ui-undo-resize = Redimensionar
ui-undo-edit-slide = Editar o slide
ui-undo-rename-pack = Renomear o pacote
ui-undo-rename-deck = Renomear a apresentação

## Pilha de slides

ui-pile-slides = Slides
ui-pile-layouts = Layouts
ui-pile-add-slide = Novo slide
ui-pile-drag-hint = Arraste para mover · ⌥↑ ⌥↓
ui-slide-alt = Slide { $n }

## Palco

ui-stage-rendering = Renderizando…
ui-stage-elements = Elementos do slide
ui-stage-fields = Campos do slide
ui-stage-edit-text = Editar o texto
ui-stage-hint-plain = Enter ou Tab para o próximo · Esc para cancelar
ui-stage-hint-rich = Tab para o próximo · ⌘ Enter para confirmar · “- ” para um marcador · “# ” para um título · ⌘B negrito, ⌘I itálico, ⌘K link
ui-field = { $kind ->
    [title] Título
    [subtitle] Subtítulo
    [kicker] Chamada
    [text] Texto
    [body] Corpo
    [author] Autor
    [date] Data
    [organization] Organização
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Texto
    [card] Cartão
    [image] Imagem
    [shape] Forma
    [chart] Gráfico
    [table] Tabela
    [stack] Pilha
   *[other] { $kind }
}
ui-grid-cell = col. { $cols } · linha { $rows }
ui-ghost-zone = Zona

## Notas do slide

ui-notes = Ferramentas do slide
ui-stepper-less = { $label }: um a menos
ui-stepper-more = { $label }: um a mais
ui-list-item = item
ui-list-add = Adicionar { $item }
ui-list-remove = Remover { $item }
ui-list-move = Mover { $item }
ui-list-full = A lista está cheia ({ $max })
ui-list-data-header = Dados da lista
ui-list-data-shared = Partilhados por { $count ->
    [one] { $count } vista
   *[other] { $count } vistas
}
ui-list-data-bind = Dados
ui-list-data-read-only = De uma consulta: só de leitura
ui-list-cell-refused = Este valor não se adequa a este campo, por isso o diapositivo não mostra nada aqui. Edite-o para corrigir.
ui-list-cell-refused-query = Este valor não se adequa a este campo, por isso o diapositivo não mostra nada aqui. É a consulta que o decide.
ui-list-cell-refused-unread = Este valor não se adequa a este campo e é demasiado longo para ser mostrado aqui.
ui-list-cell-refused-empty = (valor recusado)
ui-list-cell-refused-asset = Este ficheiro não se adequa a este campo, por isso o diapositivo não mostra nada aqui.
ui-list-cells-refused-more = { $count ->
    [one] Mais { $count } célula não se adequa
   *[other] Mais { $count } células não se adequam
}
ui-undo-list-move = Mover { $item }
ui-agent-color-other = Outra cor
ui-agent-thread = Agente
ui-agent-new-conversation = Nova conversa
ui-agent-undo-turn = Desfazer este turno
ui-agent-detach = Abrir o agente em uma janela separada
ui-agent-attach = Trazer o agente de volta à janela principal
ui-agent-window-empty = Nenhum agente para esta aba
ui-agent-kept-in-draft = Nada onde escrever: texto mantido no rascunho
ui-agent-panel-missing = O agente não está pronto: texto mantido no rascunho
ui-agent-md-table = Tabela rolável
ui-draft = Rascunho
ui-draft-send = Enviar ao agente
ui-draft-send-title = Enviar ao agente (⌘↩)
ui-draft-discard = Descartar
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Anexos
ui-draft-remove-image = Remover esta imagem
ui-attachment-remove = Remover { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } está vazio.
ui-attach-too-large = { $name } ultrapassa o limite de { NUMBER($mb) } MB.
ui-attach-too-many-images = O rascunho já tem todas as imagens que pode conter ({ $max }).
ui-attach-too-many-documents = O rascunho já tem todos os documentos que pode conter ({ $max }).
ui-attach-not-ready = Os anexos ainda não estão prontos: tente novamente em instantes.
ui-attach-too-many-files = Arquivos demais de uma vez: o limite é { $max }.
ui-image-drop-insecure = Esta página não consegue colocar imagens: abra-a na aplicação ou a partir de um endereço local.
ui-image-drop-too-large = Juntas, estas imagens ultrapassam o limite de { NUMBER($mb) } MB.
ui-image-drop-no-room = Este diapositivo não tem espaço para uma imagem.
ui-image-drop-not-image = Só é possível largar imagens PNG, JPEG, GIF e WebP num diapositivo.
ui-image-drop-shrunk = { $count ->
    [one] Uma imagem foi reduzida para caber no limite de tamanho.
   *[other] { $count } imagens foram reduzidas para caber no limite de tamanho.
}
ui-image-drop-animated = { $name } é animada e ultrapassa o limite de { NUMBER($mb) } MB: reduzi-la manteria apenas o primeiro fotograma.
ui-image-drop-unreadable = { $name } não pode ser lido como imagem.
ui-attach-files = Anexar arquivos
ui-draft-send-needs-text = Diga o que fazer com ela
ui-agent-state-idle = Agente
ui-agent-state-starting = O agente está iniciando…
ui-agent-state-working = O agente está trabalhando…
ui-agent-dock = Em andamento
ui-agent-jump = ↓ Turno atual
ui-agent-tool-input = Argumentos
ui-agent-tool-output = Resultado
ui-agent-sheet = Pergunta do agente
ui-agent-sheet-keys = 1–4 escolher · Enter confirmar · E editar · Esc cancelar
ui-agent-variants = Variantes
ui-agent-drawer-keys = Clique ou 1–4 · Esc fecha
ui-agent-confirm = Confirmação do agente

## Ditado

ui-dictation = Ditado
ui-dictation-start = Ditar
ui-dictation-start-title = Ditar (⌘D)
ui-dictation-type = Escrever ao agente
ui-dictation-type-title = Escrever ao agente (⌘K)
ui-dictation-agent-stop = Parar o agente (⌘⇧D ou Esc)
ui-dictation-agent-working = O agente está trabalhando…
ui-dictation-agent-working-hint = ⌘⇧D ou Esc o interrompe
ui-dictation-finish = Concluir o ditado
ui-dictation-finish-title = Concluir (⌘D)
ui-dictation-finish-send-title = Concluir e enviar (⌘D)
ui-dictation-cancel = Cancelar
ui-dictation-preparing = Preparando o ditado…
ui-dictation-heard-nothing = Nada foi ouvido: fale um pouco mais perto do microfone
ui-dictation-to-cursor = no cursor
ui-dictation-to-draft = no rascunho
ui-dictation-downloading = Baixando o modelo { $name }
ui-dictation-download-progress = { $percent }% · { $received } de { $total } · só uma vez
ui-dictation-listening = Ouvindo · { $time }
ui-dictation-transcribing = Transcrevendo a última frase…
ui-dictation-stop-in = Parando em { $duration }
ui-dictation-speak = Fale, o texto aparece aqui…
ui-dictation-auto-stop = para após { $duration } de silêncio
ui-dictation-to-download = { $size } para baixar
ui-dictation-settings = Configurações
ui-dictation-language-auto = Detecção automática
ui-dictation-model-unavailable = Idioma não suportado
ui-dictation-api-key-missing = { $var } não está definida
ui-hands-free-on = Escuta mãos livres ativa
ui-hands-free-pause = Pausar ou retomar a escuta mãos livres (⌘D)
ui-hands-free-paused = Mãos livres em pausa
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Seletor de modelos

ui-picker-new-slide = Novo slide
ui-picker-set-mine = { $name } · meus
ui-picker-set-received = { $name } · recebidos
ui-picker-keys = ← → para navegar · Enter para adicionar · Esc para fechar
ui-picker-close = Fechar
ui-picker-list = Layouts
ui-widget-picker-filter = Filtrar por nome, rótulo ou descrição
ui-widget-picker-empty = Nenhum widget corresponde a “{ $query }”.
ui-widget-picker-list = Widgets
ui-widget-picker-keys = Setas para navegar · Enter para adicionar · Esc para fechar

## Gráfico

ui-chart-panel = Gráfico
ui-chart-kinds = Tipo de gráfico
ui-chart-kind = { $kind ->
    [line] Linhas
    [pie] Pizza
    [scatter] Dispersão
    [radar] Radar
    [waterfall] Cascata
   *[bar] Barras
}
ui-chart-no-data = Este gráfico não tem tabela de dados.
ui-chart-options = Opções do gráfico
ui-chart-stack = Empilhado
ui-chart-waterfall-hint = Marque Total para uma barra de total.
ui-chart-waterfall-hint-colors = Escolha a cor de uma barra no fim da sua linha.
ui-chart-colors = Cores das séries
ui-chart-color-of = Cor de { $name }
ui-chart-color-auto = Automático
ui-chart-color-pick = Cor { $n }
ui-chart-row-color-header = Cor da barra
ui-chart-row-color-of = Cor da barra da linha { $row }
ui-chart-column-name = Nome da coluna { $col }
ui-chart-remove-column = Excluir a coluna
ui-chart-cell = Linha { $row }, coluna { $col }
ui-chart-remove-row = Excluir a linha
ui-chart-add-row = Linha
ui-chart-add-column = Coluna
ui-chart-series = Série { $n }

## Tabela

ui-table-panel = Tabela
ui-table-options = Opções da tabela
ui-table-header-row = Linha de cabeçalho
ui-table-header-column = Primeira coluna como cabeçalho
ui-table-striped = Linhas alternadas
ui-table-alignment = Alinhamento das colunas
ui-table-align-of = Alinhamento de { $name }
ui-table-align = { $align ->
    [start] Início
    [center] Centro
    [end] Fim
   *[auto] Automático
}
ui-table-column = Coluna { $n }
ui-table-no-data = Esta tabela não tem dados.
ui-show-as = Mostrar como
ui-show-as-table = Mostrar como tabela
ui-show-as-chart = Mostrar como gráfico

## Arquivos

ui-file-open-prompt = Caminho do arquivo a abrir (.oku-slides.pdf, .json ou .pptx)
ui-file-filter-presentations = Apresentações
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Salvar como (caminho completo)

## Abas

ui-tabs = Apresentações abertas
ui-tab-new = Nova aba
ui-tab-close = Fechar aba
ui-tab-unsaved = Alterações não salvas
ui-tab-kind-pack = { $title }, pacote{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, tema{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Tema
ui-preview-theme = Tema de pré-visualização
ui-preview-label = Pré-visualização:
ui-preview-span = Espaço da pré-visualização
ui-preview-span-full = Largura total
ui-preview-span-half = Metade
ui-preview-span-third = Terço
ui-tab-move-new-window = Mover para uma nova janela
ui-tab-move-to = Mover para a janela { $n }
ui-tab-close-others = Fechar as outras abas
ui-close-cancel = Cancelar
ui-disk-replaced-question = { $file } foi substituído no disco por outra apresentação.
ui-disk-replaced-overwrite = Substituir
ui-disk-replaced-save-as = Salvar como…
ui-same-deck-question = { $file } é uma versão da apresentação aberta na aba “{ $title }”.
ui-same-deck-merge = Mesclar nessa aba
ui-same-deck-apart = Abrir separadamente
ui-history = Histórico
ui-history-version = Versão de { $date }
ui-history-restore = Restaurar
ui-history-close = Fechar o histórico
ui-history-anonymous = Anônimo
ui-history-slider = Versões da apresentação
ui-history-removed-since = excluído desde então
ui-history-changed-since = alterado desde então
ui-history-added-since = slides adicionados desde então: { $count }
ui-help = Ajuda
ui-help-caption = Slide { $index } de { $count } · somente leitura
ui-slide-previous = Slide anterior
ui-slide-next = Próximo slide
ui-present = Apresentação
ui-present-slide = Slide { $index } de { $count }
ui-present-screen = Apresentar em tela cheia
ui-help-close = Fechar a ajuda
ui-help-search = Pesquisar na ajuda
ui-help-search-placeholder = Pesquisar…
ui-help-search-empty = Sem resultados
ui-help-search-count = { $count ->
    [one] { $count } resultado
   *[other] { $count } resultados
}
ui-widgets-common = Comum
ui-widgets-new = Novo widget
ui-widgets-name = Nome do widget (minúsculas, algarismos e hifens)
ui-layouts-name = Nome do layout (minúsculas, algarismos e hifens)
ui-widgets-name-taken = Este nome já está em uso
ui-widgets-name-letter = O nome deve começar com uma letra
ui-widgets-empty = Este pacote ainda não tem widgets.
ui-layouts-new = Novo layout
ui-layouts-empty = Este pacote ainda não tem layouts.
ui-confirm-delete-ok = Excluir
ui-widgets-preview = Pré-visualização do widget
ui-widgets-no-preview = Sem pré-visualização
ui-widgets-field-bound = Vinculado à apresentação: somente leitura aqui
ui-widgets-source = Código-fonte
ui-widgets-settings-tab = Parâmetros
ui-widgets-unsaved = Não salvo
ui-widgets-in-error = Widgets com erros
ui-widgets-none-in-error = Nenhum widget tem erros
ui-widgets-open = Abrir o widget { $name }
ui-widgets-delete-named = Excluir { $name }
ui-widgets-confirm-delete = Excluir o widget “{ $name }”?
ui-layouts-confirm-delete = Excluir o layout “{ $name }”?
ui-pile-menu = Ações para { $name }
ui-pile-menu-rename = Renomear
ui-pile-menu-delete = Excluir
ui-pile-menu-duplicate = Duplicar
ui-pack-pile-hint = Arraste para mover · ⌥↑ ⌥↓ · Clique duas vezes ou F2 para renomear
ui-theme-name = Nome do tema
ui-theme-unsaved = Alterações do tema não salvas
ui-widgets-removed-by-agent = O agente excluiu o widget { $name }.
ui-layouts-removed-by-agent = O agente excluiu o layout { $name }.

## Importar

ui-import-title = Importar uma apresentação do PowerPoint
ui-import-mode = Modo de importação
ui-import-hifi = Cópia fiel
ui-import-hifi-note = Mantém a aparência do original, com um tema e layouts feitos para esta apresentação.
ui-import-retrofit = Usar meus layouts
ui-import-retrofit-note = Refaz os slides com pacotes de layouts e um tema da biblioteca.
ui-import-layout-packs = Pacotes de layouts
ui-import-theme-default = Tema padrão
ui-import-no-packs = Nenhum pacote de layouts na biblioteca.
ui-import-tune = Afinar com o agente
ui-import-tune-note = O agente compara cada slide com o original e corrige as diferenças.
ui-import-tune-note-retrofit = O agente compara cada slide com o original e cria widgets para as formas que seus layouts não mostram.
ui-import-tune-unavailable = Nenhum agente disponível: { $reason }
ui-import-submit = Importar
ui-import-busy = Importando…
ui-import-dismiss-waiting = Ignorar os arquivos em espera ({ $count })
ui-update-available = O Oku Slides { $version } está disponível.
ui-update-install = Instalar e reiniciar
ui-update-see-release = Ver a versão
ui-update-later = Mais tarde
ui-update-notice-close = Fechar
ui-update-installing = Baixando a atualização… { $percent }%
ui-update-downloading = Baixando a atualização…
ui-update-up-to-date = O Oku Slides está atualizado.
ui-update-check = Verificar atualizações…
ui-about = Sobre o Oku Slides
ui-about-version = Versão { $version }
ui-about-changelog = Novidades
ui-about-breaking = incompatível
ui-about-close = Fechar

ui-shortcut-theme = tema, temas, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Guias para agentes
ui-guides-edit = Como editar
ui-guides-use = Como usar
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Integrado
ui-guides-origin-local = Seu
ui-guides-origin-received = Recebido
ui-guides-approve = Aprovar este guia
ui-guides-awaiting = Não é enviado ao agente até você aprová-lo.
ui-guides-awaiting-mixed = Para aprová-lo, desfaça suas edições nestes guias, ou reescreva ou esvazie o guia que ainda aguarda.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Esta apresentação traz pacotes ou temas
ui-received-intro = Confira o que cada um contém. Nada entra na sua biblioteca e nenhum guia chega ao agente antes da sua validação.
ui-received-offline = Pacotes e temas não podem ler seus arquivos nem a rede.
ui-received-add = Adicionar à minha biblioteca
ui-received-approve = Aprovar guias
ui-received-dismiss = OK
ui-received-later = Mais tarde
ui-received-install = Será adicionado à sua biblioteca
ui-received-kind-widgets = Widgets
ui-received-kind-layouts = Layouts
ui-received-kind-theme = Tema
ui-received-relation-new-pack = Pacote novo
ui-received-relation-new-version = Versão nova
ui-received-relation-held = Já está na sua biblioteca
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Espaço de nomes: { $namespace }
ui-received-items = Conteúdo: { $names }
ui-received-more = { $names } e mais { $count }
ui-received-requires = Requer: { $names }
ui-received-tokens = Tokens: { $names }
ui-received-fonts = Fontes: { $names }
ui-received-profiles = { $count ->
    [one] { $count } perfil de layout
   *[other] { $count } perfis de layout
  }
ui-received-code = Código Typst: { NUMBER($kb) } KB
ui-trace-gone = Este elemento não existe mais
ui-inspector = Inspetor
ui-inspector-data = Dados
ui-inspector-no-theme = Sem tema
ui-inspector-offer = Proposto pelo agente
ui-data-pane = Dados
ui-data-pane-close = Fechar os dados
ui-data-pane-resize = Redimensionar os dados
ui-data-pane-maximize = Ampliar os dados
ui-data-pane-restore = Reduzir os dados
ui-data-shared-by = Partilhados por { $count ->
    [one] { $count } vista
   *[other] { $count } vistas
}
ui-data-tab = Dados
ui-data-add = Adicionar dados
ui-data-rename = Renomear
ui-data-remove = Remover
ui-data-column-type = Tipo de coluna
ui-data-type-text = Texto
ui-data-type-number = Número
ui-data-type-integer = Inteiro
ui-data-type-bool = Sim/não
ui-data-type-date = Data
ui-data-views = { $count ->
    [one] { $count } visualização
   *[other] { $count } visualizações
}
ui-data-unused = Não usados
ui-data-size = Colunas: { $columns } · Linhas: { $rows }
ui-data-page = Linhas { $first }–{ $last } de { $total }
ui-data-previous = Linhas anteriores
ui-data-next = Próximas linhas
ui-data-open = Abrir os dados
ui-data-add-query = Adicionar consulta
ui-data-kind-manual = Inseridos à mão
ui-data-kind-query = Consulta
ui-data-state-pending = A calcular…
ui-data-state-ready = Pronta
ui-data-state-failed = Falhou
ui-data-query-sql = Consulta SQL
ui-data-query-apply = Aplicar
ui-data-query-inputs = Lê:
ui-data-query-edit = Editar a consulta
ui-data-tags-title = Etiquetas
ui-data-tags-add = Etiquetar esta versão
ui-data-tags-name = Nome da etiqueta
ui-data-tags-remove = Remover a etiqueta «{ $name }»
ui-data-tags-previous = Lida por PREVIOUS
ui-data-tags-unreadable = Histórico ausente aqui
ui-themes = Temas
ui-offer-open = Abrir: { $title }
ui-offer-settings = Configurações propostas: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Esta apresentação contém { $count } arquivo de conhecimento que você não aprovou
   *[other] Esta apresentação contém { $count } arquivos de conhecimento que você não aprovou
  }: o agente não pode lê-los.
ui-knowledge-review = Revisar…
ui-knowledge-over-limit = A base de conhecimento passou dos seus limites ({ $limits }). Só excluir arquivos a traz de volta para baixo deles: peça ao agente que exclua alguns.
ui-knowledge-limit-too-many-files = arquivos demais
ui-knowledge-limit-file-too-large = um arquivo grande demais
ui-knowledge-limit-total-too-large = tamanho total grande demais
ui-knowledge-dialog-title = Conhecimento recebido
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Mostrar
ui-knowledge-hide = Ocultar
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } caractere oculto é mostrado como ⟨U+…⟩.
   *[other] { $count } caracteres ocultos são mostrados como ⟨U+…⟩.
  }
ui-knowledge-approve = Aprovar
ui-knowledge-too-large = Este arquivo é grande demais para ser aprovado: exclua-o.
ui-knowledge-more = { $count ->
    [one] Mais { $count } arquivo não está listado.
   *[other] Mais { $count } arquivos não estão listados.
  }
ui-knowledge-close = Fechar
ui-knowledge-link-broken = Este arquivo não está na base de conhecimento.
ui-knowledge-tree-label = Arquivos de conhecimento
ui-knowledge-empty = Esta apresentação ainda não tem conhecimento.
ui-knowledge-awaiting-badge = Aguardando aprovação
ui-knowledge-file-gone = { $path } foi removido da base de conhecimento.
ui-knowledge-trace-gone = Este arquivo não está mais na base de conhecimento
ui-knowledge-truncated = O restante deste arquivo ({ NUMBER($kb) } KB) não é exibido.
ui-knowledge-in-history = A base de conhecimento não está disponível durante a navegação no histórico.
ui-knowledge-header-invalid = O frontmatter deste arquivo não pode ser lido: o texto bruto é exibido.
ui-markdown-failed = Este texto não pôde ser exibido.
ui-markdown-link-blocked = Este link não pode ser aberto a partir daqui.
ui-knowledge-close-file = Fechar o arquivo
ui-knowledge-open-files = Arquivos abertos
ui-knowledge-header-type = Tipo
ui-knowledge-header-status = Status
ui-knowledge-header-tags = Etiquetas
ui-knowledge-header-generated = Gerado
ui-knowledge-header-verified = Verificado
ui-knowledge-header-stale = Desatualizado
ui-knowledge-header-sources = Fontes
ui-knowledge-tab-title = { $name } — Conhecimento
ui-data-canvas-tab-title = { $name } — Dados
ui-knowledge-open = Base de conhecimento
ui-knowledge-open-failed = Não foi possível mostrar a base de conhecimento.
ui-tab-open-data-canvas = Tela de dados
ui-data-canvas-in-history = A apresentação mostra o histórico: a tela de dados volta quando ele fechar.
ui-data-canvas-graph-failed = Não foi possível ler o grafo de dados.
ui-data-canvas-reveal-failed = Não foi possível mostrar o diapositivo.
ui-data-canvas-previous = versão anterior
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Grafo de dados
ui-data-canvas-aria-node = Pressione Enter ou Espaço para selecionar um nó.
ui-data-canvas-aria-edge = Pressione Enter ou Espaço para selecionar uma ligação.
ui-data-canvas-controls = Controles da tela
ui-data-canvas-zoom-in = Aumentar zoom
ui-data-canvas-zoom-out = Diminuir zoom
ui-data-canvas-fit = Ajustar à visualização
ui-data-canvas-minimap = Mapa geral
ui-data-canvas-derive = Novos dados derivados
ui-data-canvas-derive-more = Também selecionados: { $count }
ui-data-canvas-expand = Mostrar sempre a grelha
ui-data-canvas-columns = Colunas
ui-data-picker-title = Quais dados?
ui-data-picker-keys = ↑ ↓ para navegar · Enter para escolher · Esc para cancelar
ui-data-picker-list = Os dados da apresentação
ui-data-picker-new = Novos dados
ui-data-picker-failed = Não foi possível ler os dados da apresentação.
ui-data-picker-old-chart = O pacote Base desta apresentação é anterior aos dados: atualize-o em Pacotes da apresentação para escolher os dados deste gráfico.
