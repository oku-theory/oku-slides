pdf-unreadable = PDF ilegível
pdf-unsupported-version = Este PDF foi gravado por uma versão mais recente do Oku Slides
pdf-corrupted = As fontes deste PDF estão danificadas
pdf-write = Não foi possível gravar o PDF

render-compile = Não foi possível renderizar a apresentação
render-pdf = A exportação para PDF falhou
render-no-page = Esta página não existe
render-image = Não foi possível gerar a imagem do slide

render-setup = Não foi possível iniciar o renderizador
render-missing-image = imagem ausente
diagnostic-error = erro
diagnostic-warning = aviso
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = dica: { $hint }
diagnostic-unknown-color = o tema não tem a cor “{ $name }”: ela é desenhada em ink-muted
diagnostic-recolor-failed = a imagem não pode ser recolorida ({ $mode }): é desenhada como está
render-chart-failed = não foi possível desenhar o gráfico

registry-bad-pack-id = Identificador de pacote inválido: { $id }
registry-base-pack-broken = O pacote integrado está danificado ({ $file }); reinstale o app.
registry-duplicate-pack = Dois pacotes da apresentação partilham { $pack }.
registry-compile = Não foi possível compilar os widgets do pacote
registry-missing = O pacote não declara seus widgets
render-timeout = A renderização demorou mais de { $seconds } s e foi interrompida
render-out-of-memory = A renderização precisou de mais de { $mib } MiB de memória e foi interrompida
render-worker-lost = O processo de renderização parou: { $reason }
render-frame = Mensagem ilegível do processo de renderização: { $reason }
render-page-too-large = Este slide é grande demais para a pré-visualização (mais de { $mib } MiB, muitas vezes por causa de uma imagem muito grande). Ainda pode ser exportado como PDF ou PNG.
render-stale = A renderização foi substituída; tente novamente
render-pack-disabled = Os widgets do pacote “{ $pack }” estão desativados nesta sessão
render-protocol = O processo de renderização pertence a outra versão do Oku Slides; reinicie o aplicativo
render-chart-ink = Este tema escuro não define uma cor “{ $color }” utilizável, então seus gráficos ficariam ilegíveis
render-remote = O processo de renderização não conseguiu concluir a solicitação: { $reason }
registry-schema-remote = Registro de widgets inválido: { $message }
probe-not-probed = Ainda não verificado: o tempo reservado aos widgets do pacote se esgotou. Será verificado na próxima renderização.
probe-too-many-files = O pacote tem mais de { $max } arquivos de widgets: ele não é carregado.
probe-too-large = Mais de { $max } KiB: não carregado.

import-unreadable = Não foi possível ler esta apresentação
import-not-a-presentation = Este arquivo não é uma apresentação do PowerPoint
import-protected = Esta apresentação está criptografada ou no antigo formato .ppt: salve-a primeiro como .pptx
import-too-large = Esta apresentação é grande demais para ser importada
import-output-too-large = A apresentação resultante excederia o tamanho permitido para uma importação
import-no-profiles = Os pacotes de layouts escolhidos não propõem nenhum perfil.
import-generated-registry = Os layouts gerados para esta importação não são válidos.
import-generated-pack = Não foi possível escrever o manifesto dos layouts gerados para esta importação.
import-plan-refused = A apresentação criada para esta importação não é válida.
import-loss-list-levels = Níveis de lista reduzidos a um
import-loss-merged-cells = Células mescladas separadas
import-loss-percent-stacked = Gráfico empilhado 100% exibido como empilhado
import-loss-chart-format = Formato numérico { $format } do gráfico não mantido
import-loss-run-style = { $effect ->
    [underline] Sublinhado perdido
    [strike] Tachado perdido
    [baseline] Sobrescrito ou subscrito perdido
    [caps] Maiúsculas perdidas
    [font] Fonte de um trecho substituída pela da caixa
    [tracking] Espaçamento entre letras de um trecho substituído pelo da caixa
    [weight] Trecho normal exibido em negrito como a caixa
    [slant] Trecho reto exibido em itálico como a caixa
   *[highlight] Realce perdido
}
import-loss-transform = Rotação, espelhamento ou corte perdidos
import-loss-color-dropped = A cor { $color } não tem cor próxima no tema: cor do tema usada
import-loss-text-truncated = Texto encurtado para caber nos limites
import-loss-table-truncated = Tabela encurtada para caber nos limites
import-loss-chart-truncated = Dados do gráfico encurtados para caber nos limites
import-loss-opaque = { $reason ->
    [media] Vídeo ou som não importado (sem imagem substituta)
    [ole] Objeto incorporado não importado (sem imagem substituta)
    [math] Equação não importada (sem imagem substituta)
    [smartart] SmartArt não importado (sem imagem substituta)
   *[unknown] Objeto não suportado não importado (sem imagem substituta)
}
import-loss-smartart-layout = SmartArt sem o desenho: o texto foi disposto em cartões e o layout do diagrama foi perdido
import-loss-unsupported-image = Imagem no formato { $format } não importada
import-loss-hidden-slide = Slide oculto importado como visível
import-loss-effects = Sombras, reflexos e efeitos 3D perdidos
import-loss-series-dropped = Um gráfico de pizza mostra uma única série: { $kept } mantida, { $dropped } descartadas
import-loss-repeated-decor = { $slides ->
   [one] Cabeçalho ou rodapé “{ $text }” repetido em { $slides } slide omitido: o tema desenha os seus
  *[other] Cabeçalho ou rodapé “{ $text }” repetido em { $slides } slides omitido: o tema desenha os seus
}
import-loss-no-slot = Conteúdo omitido: o layout escolhido não tem lugar para ele
import-loss-moved-to-notes = Texto movido para as anotações do apresentador: a capa não tem lugar para ele
import-loss-items-dropped = Elementos demais no slide: { $dropped } elementos omitidos
import-loss-page-fitted = A página de origem ({ $width } × { $height } pt) não é 16:9: conteúdo redimensionado e centralizado
import-loss-paragraph-style = Alinhamento, espaçamento de linha ou de parágrafo, ou recuo ajustados aos da caixa
import-loss-shape-style = { $effect ->
    [gradient] Gradiente mostrado como cor sólida
    [picture] Imagem de preenchimento esticada ao quadro da forma
    [dash] Linha tracejada mostrada contínua
    [arrow] Pontas de seta da linha não desenhadas
   *[geometry] Forma desconhecida mostrada como retângulo
}
import-loss-layout-dropped = Layouts demais para um pacote: “{ $layout }” não tem widget; seus slides usam o widget vazio e recebem sua decoração como elementos
import-loss-decor-truncated = { $omitted ->
    [one] Decoração cortada para caber no tamanho de um arquivo do pacote: { $omitted } elemento omitido
   *[other] Decoração cortada para caber no tamanho de um arquivo do pacote: { $omitted } elementos omitidos
}
import-loss-table-style = Estilo da tabela aproximado: seus fundos de célula, bordas, larguras de coluna, alturas de linha ou tamanhos de texto próprios se perdem
import-loss-overflow = O elemento “{ $element }” ultrapassa a borda do slide
import-loss-empty-data = Tabela ou gráfico sem dados: nada é inserido
import-reference-unavailable = Sem pontuação visual: { $cause ->
    [timeout] a renderização de referência demorou demais
    [memory] a renderização de referência usou memória demais
    [pages] a renderização de referência tem { $reference ->
        [one] { $reference } página
       *[other] { $reference } páginas
    } para { $deck } na apresentação
    [missing] o LibreOffice (soffice) não foi encontrado; informe o caminho em import.soffice
    [refused] o LibreOffice foi encontrado, mas não pode ser executado aqui; informe o binário em import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), não um script
   *[failed] o renderizador de referência não conseguiu ler a apresentação
}
import-region-suspect = Diferença deixada de lado, um erro conhecido do renderizador de referência: { $limit ->
    [autofit] ele reduz o texto ajustado à sua caixa quando o PowerPoint não salvou nenhuma escala
    [tracking] ele desenha mais largo o texto com espaçamento entre caracteres
    [chart] ele desenha os gráficos apenas de forma aproximada
    [default_font] ele desenha com sua fonte reserva o texto cuja fonte só os padrões da apresentação indicam
    [no_substitute] ele não tem substituta para esta fonte e a desenha com outra
    [smart_art_style] ele desenha o texto de SmartArt no próprio estilo
   *[smart_art] ele desenha o texto de SmartArt pequeno demais
}
import-font-substituted = { $family } substituída por { $by }, com métricas compatíveis
import-font-missing = { $family } não encontrada: o texto usa { $by }
import-font-restricted = { $family }: a licença proíbe incorporar algumas das suas variantes na apresentação; o texto nesses estilos usa as outras variantes
import-font-restricted-substituted = { $family } não pode ser incorporada na apresentação (licença): substituída por { $by }, com métricas compatíveis
import-font-restricted-missing = { $family } não pode ser incorporada na apresentação (licença): o texto usa { $by }
import-font-too-large = { $family }: arquivos grandes demais para incorporar no deck; o texto usa { $by }
import-font-missing-no-fallback = { $family } não encontrada, nem a fonte do corpo do tema: o texto é renderizado com a fonte padrão do motor
import-font-too-large-no-fallback = { $family }: arquivos grandes demais para incorporar no deck, e a fonte do corpo do tema também não está disponível: o texto é renderizado com a fonte padrão do motor
import-font-restricted-no-fallback = { $family } não pode ser incorporada na apresentação (licença), e a fonte do corpo do tema também não está disponível: o texto é renderizado com a fonte padrão do motor
import-warning-effect-ignored = Efeito não importado: { $detail }
import-warning-approximated = Renderização aproximada: { $detail }
import-warning-unreadable-item = Item ilegível ignorado: { $detail }
import-warning-unreadable-part = Parte ilegível: { $detail }
import-warning-missing-part = Parte ausente: { $detail }
import-warning-unsupported-chart = Gráfico não suportado: { $detail }
import-warning-unsupported-image = Formato de imagem não suportado: { $detail }
import-warning-oversized-image = Imagem grande demais para importar (número de pixels): { $detail }
import-warning-external-image = Imagem vinculada fora do arquivo, não importada: { $detail }
import-warning-unsafe-svg = Imagem SVG limpa de conteúdo inseguro, ou descartada: { $detail }
import-warning-unknown-table-style = Estilo de tabela desconhecido: { $detail }
import-warning-unsafe-link = Link recusado: { $detail }
import-warning-nesting-too-deep = Aninhamento profundo demais, cortado: { $detail }
import-warning-font-embedded-unreadable = Fonte incorporada ilegível: { $detail }
import-warning-truncated = Avisos demais: os seguintes foram omitidos
render-chart-too-many-values = valores demais para desenhar ({ $count }, no máximo { $max })

lint-at-slide = slide { $number } ({ $slide })
lint-at-element = slide { $number } ({ $slide }), elemento { $element }
lint-underfilled = { $at }: o conteúdo preenche só { $fill }% da área do corpo; acrescente conteúdo, amplie-o ou use um layout mais leve
lint-empty-body = { $at }: { $kind ->
    [headings] o corpo tem só linhas de título e nenhum conteúdo; escreva o conteúdo abaixo delas ou remova o slide
   *[empty] o corpo está vazio sob o título; escreva o conteúdo que o título anuncia ou remova o slide
}
lint-overflow = { $at }: { $side ->
    [page] transborda para outra página; encurte o texto ou divida o slide
    [right] passa da borda direita em { $pt } pt; encurte-o ou estreite-o
   *[bottom] passa da borda inferior em { $pt } pt; encurte o texto ou divida o slide
}
lint-overlap = { $at }: o texto é desenhado sobre { $with } ({ $pct }% do menor); mova ou redimensione um dos dois
lint-placeholder = { $at }: { $field } ainda contém o texto provisório “{ $text }”; escreva o texto real
lint-title-count = { $at }: o título anuncia { $said }, mas nenhum grupo do conteúdo tem essa quantidade (o maior tem { $shown }); faça o título e o slide concordarem
lint-param-weights-count = { $at }: a proporção { $param } tem { $parts ->
    [one] { $parts } parte
   *[other] { $parts } partes
    } para { $columns ->
    [one] { $columns } coluna
   *[other] { $columns } colunas
    }, então as colunas são desenhadas iguais; escolha uma proporção de { $columns ->
    [one] { $columns } parte
   *[other] { $columns } partes
    }, ou equal
lint-param-zero-total = { $at }: os valores de { $param } somam zero, por isso o elemento é desenhado vazio; dê a pelo menos um segmento um valor acima de zero
lint-param-negative-value = { $at }: um valor de { $param } é menor que zero, por isso o elemento é desenhado vazio; use zero ou mais
lint-param-missing-target = { $at }: o modo progresso não tem { $param }, por isso a barra é desenhada vazia; indique o valor que a preenche
lint-param-target-not-positive = { $at }: o seu { $param } não é maior que zero, por isso a barra é desenhada vazia; indique uma meta acima de zero
lint-param-unknown-endpoint = { $at }: uma ligação de { $param } vai de “{ $from }” a “{ $to }”, mas uma destas chaves não pertence a nenhum item, por isso não é desenhada; use a chave de um item existente
lint-param-self-link = { $at }: uma ligação de { $param } liga “{ $key }” a si mesmo, por isso não é desenhada; ligue dois itens diferentes
lint-param-duplicate-link = { $at }: a ligação de { $param } de “{ $from }” a “{ $to }” aparece duas vezes, por isso é desenhada uma vez; remova a cópia
lint-param-cycle = { $at }: a ligação de { $param } de “{ $from }” a “{ $to }” fecha um ciclo, por isso não é desenhada; faça as ligações seguirem num só sentido
lint-param-duplicate-key = { $at }: vários itens de { $param } têm a chave “{ $key }”, por isso só o primeiro é desenhado; dê a cada item a sua própria chave
lint-param-missing-cells = { $at }: uma linha de { $param } tem { $found ->
    [one] { $found } valor
   *[other] { $found } valores
    } para { $expected ->
    [one] { $expected } coluna
   *[other] { $expected } colunas
    }, por isso os que faltam são desenhados vazios; acrescente os valores em falta
lint-param-extra-cells = { $at }: uma linha de { $param } tem { $found ->
    [one] { $found } valor
   *[other] { $found } valores
    } para { $expected ->
    [one] { $expected } coluna
   *[other] { $expected } colunas
    }, por isso os que sobram não são desenhados; remova-os
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } item de { $param } está marcado como recomendado
   *[other] { $count } itens de { $param } estão marcados como recomendados
    }, por isso só o primeiro é destacado; mantenha apenas um
lint-param-span-columns = { $at }: o seu { $param } ocupa { $span ->
    [one] { $span } coluna
   *[other] { $span } colunas
    }, mas só há { $columns ->
    [one] { $columns } coluna
   *[other] { $columns } colunas
    }, então a primeira célula é desenhada em tamanho simples; adicione colunas ou escolha um valor que ocupe uma coluna
lint-unchanged-slides = { $slides }: a renderização não mudou, então nada do que o usuário vê mudou; não relate como feito; verifique se o layout ou o widget lê o que foi definido (um quadro num slot de fluxo, um parâmetro que seu modo ignora)
lint-unchanged-deck = a aparência da apresentação mudou mas a renderização de nenhum slide, então nada do que o usuário vê mudou; não relate como feito; verifique se um slide lê o que foi definido (um token que nenhum widget usa, um tema já em vigor)
lint-unavailable = A escrita foi feita, mas o lint dos slides não pôde ser executado ({ $reason }), então nenhum achado é relatado: verifique a apresentação com deck_outline antes de dizer que está limpa.
lint-reason-stale = a última renderização da apresentação não foi concluída
lint-review-unavailable = A revisão da apresentação não pôde ser executada ({ $reason }), então nada se sabe sobre os seus avisos: verifique a apresentação com deck_outline antes de dizer que está limpa.
review-text-gone = Removido da apresentação sem ter sido pedido: { $tokens }. Verifique se foi intencional.
review-text-gone-more = Removido da apresentação sem ter sido pedido: { $tokens } e mais { $more }. Verifique se foi intencional.
review-text-stale = “{ $old }” passou a “{ $new }” em { $done }, mas o texto antigo continua em { $left }. Aplique a alteração também aí se o pedido a cobrir.
review-list-more = { $list } e mais { $more }
lint-count-2 = dois, duas
lint-count-3 = três
lint-count-4 = quatro
lint-count-5 = cinco
lint-count-6 = seis
lint-count-7 = sete
lint-count-8 = oito
lint-count-9 = nove
lint-count-10 = dez
lint-count-measures = anos, ano, meses, mês, semanas, semana, dias, dia, horas, hora, minutos, minuto, segundos, milhões, milhão, mil, bilhões, bilhão, vezes, kg, km, gb, tb, mb, usd, brl, reais, real, dólares, janeiro, fevereiro, março, abril, maio, junho, julho, agosto, setembro, outubro, novembro, dezembro
lint-count-labels = passo, etapa, fase, parte, capítulo, página, slide, seção, nível, rodada, versão, dia, semana, ano, trimestre, nº, n.º, de, módulo, aula, anexo, figura, tabela, ponto, número
lint-count-ranks = top, melhores, piores
lint-param-short-trend = { $at }: uma tendência em { $param } tem só um número, então nenhum minigráfico é desenhado; dê pelo menos dois números ou remova-a
lint-param-gauge-range = { $at }: um medidor de { $param } tem um máximo que não passa do mínimo, então só a sua trilha é desenhada; defina um máximo acima do mínimo
