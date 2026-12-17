cli-reading = lendo { $path }
cli-invalid-deck = apresentação inválida: { $path }
cli-deck-valid = apresentação válida: { $slides } slides
cli-deck-issue = problema { $code }: { $issue }
cli-rendered = { $pages } páginas → { $out } (compilação { $compile }, SVG { $svg })
cli-asset-added = recurso { $path } → { $id }
cli-saved = { $path }: { $pages } páginas, PDF { $pdf } KB, fontes { $sources } KB
cli-opened = { $path }: { $slides } slides, { $assets } recursos, { $fonts } fontes tipográficas
cli-extracted = extraído para { $dir }
cli-knowledge-extracted = conhecimento: { $files } arquivos, { $images } imagens em { $dir }
cli-stripped = { $path }: cópia sem fontes
cli-pdf-modified = o PDF foi alterado por outra ferramenta depois do Oku Slides
cli-tag-bases-unsaved = { $path }: salvo sem os dados das versões etiquetadas { $tags }: lê-los nessas etiquetas falhará neste arquivo
cli-iterations = --iterations deve ser > 0
cli-no-block = a apresentação não tem nenhum bloco para editar
cli-blob-missing = blob de fontes não encontrado
cli-roundtrip-mismatch = a apresentação relida difere da salva
cli-bench-world = construção do mundo (fontes)          { $time }
cli-bench-first = primeira compilação                   { $time }  ({ $pages } páginas)
cli-bench-same = recompilação sem alteração            { $time }
cli-bench-edited-text = Texto editado { $n }
cli-bench-edit = recompilação após set_text            { $time }
cli-bench-svg = SVG de cada slide                     { $time }  ({ $each } por slide)
cli-bench-pdf = exportação PDF                        { $time }  ({ $size } KB)
cli-bench-embed = incorporação do blob de fontes        { $time }
cli-bench-extract = releitura do blob                     { $time }
cli-bench-roundtrip = ida e volta da apresentação           idêntica
cli-bench-history = passo do histórico                        { $mean } ms em média, p50 { $p50 } ms
cli-serving = Oku Slides (dev) em http://{ $host }:{ $port }
cli-serving-token = abra { $url } (o token vale até o servidor parar)
cli-models-dir = modelos de ditado: { $dir }
cli-stopped = servidor parado
cli-not-found = não encontrado
cli-bad-request = solicitação inválida: { $reason }
cli-sse-full = muitos fluxos de eventos já abertos
cli-forbidden = pedido recusado: não vem da interface local
cli-unauthorized = pedido recusado: token de acesso ausente ou incorreto
cli-exposed = escutando em { $host }: o servidor é acessível a partir da rede; só são atendidos os clientes que apresentam o token desta execução. Mantenha [serve] host em 127.0.0.1 se não precisar da rede
cli-imported = { $path }: { $slides ->
       [one] { $slides } slide
      *[other] { $slides } slides
    }, { $pages ->
       [one] { $pages } página
      *[other] { $pages } páginas
    }, { $losses ->
       [one] { $losses } perda
      *[other] { $losses } perdas
    }, { $requests ->
       [one] { $requests } pedido de widget
      *[other] { $requests } pedidos de widget
    }
cli-import-write-failed = não foi possível gravar a apresentação importada { $path }
cli-import-hifi-no-target = --pack e --theme são do modo retrofit: a importação de alta fidelidade (--mode hifi) gera o seu próprio pacote e tema
cli-import-reference-hifi-only = --reference pertence ao modo hifi: uma importação retrofit não é comparada com uma renderização de referência
cli-import-scored = Diferença visual para { $witness }: { $mean } em média, { $above ->
    [0] nenhum slide
    [one] { $above } slide
   *[other] { $above } slides
} acima de { $threshold }
cli-import-unscored = { $reason }

cli-about = Renderiza e armazena apresentações do Oku Slides
cli-arg-fonts = Pasta de fontes extras (TTF/OTF); padrão: paths.fonts nas configurações
cli-cmd-check = Verificar uma apresentação e sua base de conhecimento
cli-arg-deck = Apresentação (JSON ou .oku-slides.pdf)
cli-cmd-render = Renderiza cada slide em SVG, com as caixas dos elementos
cli-arg-input = Arquivo deck.json ou .oku-slides.pdf
cli-arg-out = Pasta de saída
cli-arg-theme = Substituir o tema da apresentação: um tema incluído ou da biblioteca, pelo namespace, id ou nome
cli-cmd-save = Salvar uma apresentação como .oku-slides.pdf (PDF + blob de fontes)
cli-arg-output = Arquivo a gravar
cli-arg-assets = Pasta de recursos: cada arquivo se torna um recurso sha256:…
cli-arg-embed-fonts = Incorporar também no blob de fontes as fontes tipográficas de --fonts
cli-cmd-open = Reabrir um .oku-slides.pdf: extrair a apresentação, seus recursos e sua base de conhecimento
cli-arg-extract = Pasta onde gravar deck.json, assets/, fonts/ e a base de conhecimento (knowledge/); os arquivos existentes são sobrescritos e nenhum é excluído
cli-cmd-strip = Copiar um .oku-slides.pdf sem o blob de fontes
cli-cmd-bench = Medir os tempos de compilação e exportação
cli-arg-iterations = Medições por etapa
cli-cmd-schema = Exibir o esquema JSON das operações
cli-cmd-serve = Servidor de desenvolvimento: a interface em um navegador, sem Tauri
cli-arg-serve-input = Apresentação a abrir (.oku-slides.pdf ou .json)
cli-arg-port = Porta; padrão: serve.port nas configurações
cli-arg-ui = Pasta da interface compilada (ui/dist)
cli-cmd-usage = Soma o uso do agente registrado nas apresentações
cli-arg-usage-decks = Apresentações (.oku-slides.pdf ou JSON); um turno presente em várias conta uma só vez
cli-arg-usage-by = Agrupa as linhas por dia, mês, modelo, agente, aba ou apresentação (dias UTC)
cli-arg-usage-since = Primeiro dia UTC incluído (AAAA-MM-DD)
cli-arg-usage-until = Último dia UTC incluído (AAAA-MM-DD)
cli-arg-usage-json = Exibe o relatório em JSON
cli-cmd-import = Importar uma apresentação do PowerPoint (.pptx) como .oku-slides.pdf
cli-arg-pptx = Apresentação do PowerPoint (.pptx)
cli-arg-mode = retrofit: o conteúdo sobre um pacote e um tema existentes; hifi: cópia fiel, sobre um pacote e um tema gerados para ela
cli-arg-pack = Pacote de layouts para retrofit (espaço de nomes, id ou pasta); repetível, padrão essentiel
cli-arg-import-theme = Tema de destino: um tema incluído ou da biblioteca, pelo namespace, id ou nome; padrão: o tema padrão
cli-arg-report = Gravar também o relatório de importação (JSON): perdas, substituições, cobertura
cli-arg-no-system-fonts = No modo hifi, não procurar as fontes da apresentação entre as fontes do sistema
cli-arg-reference = No modo hifi, comparar cada slide com uma renderização de referência da apresentação: auto (o padrão: [import] witness, senão office2pdf), office2pdf, soffice (LibreOffice) ou não (none)

cli-cmd-replay = Reproduz as instruções de um cenário com um agente, passo a passo
cli-cmd-replay-run = Reproduz os passos do cenário com um agente: imagens dos slides, ponto de retomada, respostas e custo de cada passo
cli-arg-replay-scenario = Arquivo do cenário (scenario.toml)
cli-arg-replay-agent = Predefinição de agente das configurações, com um modelo opcional (predefinição:modelo); duas unidas por + (simples+complexo) fazem o roteador de turnos escolher entre elas; padrão: os destinos das configurações
cli-arg-replay-steps = Passos a reproduzir: 23..60, 23 ou 23..
cli-arg-replay-from = Reproduz deste passo até o fim, retomando do ponto de retomada de --base
cli-arg-replay-base = Pasta de agente de uma execução anterior cujo ponto de retomada é usado
cli-arg-replay-variant = Pasta cujas instructions/ e packs/ são instalados para a execução
cli-arg-replay-keep-pins = Manter os pacotes e temas fixados pelo deck inicial ou pelo ponto de retomada, em vez de levá-los à versão atual da biblioteca antes do primeiro passo
cli-arg-replay-fulfilment-judge = Juiz de cumprimento da execução, como preset ou preset:model; seu preset deve declarar confine; desativado se não informado, nunca tomado das configurações do app
cli-arg-replay-out = Pasta das execuções; padrão: runs/ ao lado do cenário
cli-arg-replay-step-timeout = Tempo dado a cada passo, em milissegundos
cli-cmd-replay-judge = Julgar de novo uma pasta de execução, no lugar, segundo a rubrica
cli-arg-replay-run-dir = Pasta do agente da execução a julgar
cli-arg-replay-judge-final-only = Avaliar só a apresentação final; os vereditos antigos das etapas são descartados
cli-arg-replay-judge = Comando do juiz, dividido como uma linha de shell mas nunca executado por um shell; padrão: claude -p
cli-arg-replay-judge-model = Modelo do comando do juiz padrão
cli-arg-replay-judge-samples = Chamadas ao juiz por passada, em média (pelo menos 1)
cli-arg-replay-final-judge-samples = Chamadas ao avaliador sobre a apresentação final, em média (padrão: --judge-samples)
cli-arg-replay-judge-timeout = Tempo dado ao juiz para cada etapa, em segundos
cli-arg-replay-final-judge-timeout = Tempo dado ao juiz para o deck final, em segundos
cli-arg-replay-no-judge = Não julgar a execução
cli-replay-step = Passo { $step } concluído em { $seconds } s, slides alterados: { $changed }
cli-replay-packs-updated = Atualizações de pacotes e temas adotadas no início, versões fixadas movidas: { $count }
cli-replay-model-not-used = { $used ->
    [none] O agente não oferece escolha de modelo: o modelo { $asked } não foi usado.
   *[other] O agente rodou no modelo { $used }, não em { $asked }: informe um id de modelo que o agente oferece.
}
cli-replay-done = Execução gravada em { $dir }. Passos: { $steps }, custo conhecido: { $cost } USD, passos de custo desconhecido: { $unknown }, respostas sinalizadas: { $flagged }
cli-replay-judge-step = Etapa { $step } julgada: { $headline }/5
cli-replay-judge-step-unjudged = Etapa { $step } não julgada: { $reason }
cli-replay-judge-final = Deck final julgado: { $headline }/5
cli-replay-judge-final-unjudged = Deck final não julgado: { $reason }
cli-replay-judged = Execução { $dir } julgada de novo. Custo conhecido: { $cost } USD, passadas de custo desconhecido: { $unknown }
cli-replay-no-manifest = nenhum manifest.json na pasta do pack
cli-replay-stack-closed = o agente parou de enviar eventos antes do fim do turno
cli-replay-no-tab = o espaço de trabalho da reprodução não tem abas
cli-replay-error-read = Não foi possível ler { $path }: { $message }
cli-replay-error-toml = { $path } não é um cenário válido: { $message }
cli-replay-error-missing-file = Arquivo { $path } do passo { $step } não encontrado
cli-replay-error-path-outside-scenario = O caminho { $path } do passo { $step } está fora da pasta do cenário
cli-replay-error-unsorted-steps = O passo { $step } está fora de ordem: os números dos passos devem crescer
cli-replay-error-empty-scenario = O cenário { $path } não tem passos
cli-replay-error-bad-range = Intervalo de passos inválido “{ $text }”: esperado 23..60, 23 ou 23..
cli-replay-error-bad-weights = Pesos de pontuação inválidos: { $reason }
cli-replay-error-unanswered-ask = Nenhuma regra nem padrão responde à pergunta do agente “{ $question }”
cli-replay-error-choice-not-offered = A resposta a “{ $question }” não está entre as opções: { $labels }
cli-replay-error-rule-kind-mismatch = A regra { $rule } para “{ $question }” define { $field }, que uma pergunta { $ask } não aceita
cli-replay-error-bad-agent = Agente inválido “{ $text }”: esperado predefinição, predefinição:modelo ou duas delas unidas por +
cli-replay-error-run-record-invalid = Registro de execução inválido { $path }: { $message }
cli-replay-error-write = Não foi possível gravar { $path }: { $message }
cli-replay-error-unknown-preset = Não existe a predefinição de agente “{ $preset }”; predefinições conhecidas: { $known }
cli-replay-error-pack-refused = Pack { $pack } recusado: { $diagnostics }
cli-replay-error-out-dir-tracked = A pasta de saída { $path } está em um repositório git e não é ignorada: adicione-a ao .gitignore ou escolha outra pasta
cli-replay-error-out-dir-check = Não é possível saber se o git rastreia a pasta de saída { $path }: { $message }
cli-replay-error-missing-checkpoint = Não é possível retomar: falta o ponto de retomada do passo { $step } ({ $path })
cli-replay-error-step-failed = Falha no passo { $step }: { $error }; run.json mantém os passos concluídos
cli-replay-error-theme-refused = Não é possível aplicar o tema “{ $theme }”: { $message }
cli-replay-error-pack-update-refused = O deck inicial recusou uma atualização de pacote ou tema: { $message }
cli-replay-error-no-step-in-range = Nenhum passo do cenário em { $range }
cli-replay-error-run-exists = A pasta de execução { $path } já existe
cli-replay-error-verdict-parse = A resposta do juiz não é um veredito válido: { $message }
cli-replay-error-judge-error = O juiz falhou: { $message }
cli-replay-error-judge-timeout = O juiz não respondeu em { $seconds } s
cli-replay-error-child-timeout = O comando não terminou em { $seconds } s
cli-replay-error-child-failed = O comando falhou ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = O comando escreveu mais de { $limit } bytes
cli-replay-error-child-spawn = Não é possível iniciar { $program }: { $message }
cli-replay-error-bad-judge-command = Comando do juiz “{ $text }” inválido: { $message }
cli-replay-error-judge-not-found = Programa do juiz { $program } não encontrado
cli-replay-error-scenario-mismatch = A execução { $run } não é uma execução do cenário { $scenario }: { $reason }
cli-replay-error-duplicate-agent = O agente { $agent } foi informado duas vezes: cada agente precisa de sua própria pasta de execução
cli-replay-error-agents-failed = Agentes com falha: { $agents }
cli-replay-error-router-unavailable = O roteador de turnos não pode funcionar: { $message }
cli-cmd-replay-compare = Comparar execuções lado a lado em uma página HTML: notas, diferenças em relação à primeira execução, custo e imagens dos slides
cli-arg-replay-compare-runs = Pastas do agente das execuções a comparar (pelo menos duas); a primeira é a referência das diferenças
cli-arg-replay-compare-out = Arquivo HTML a gravar; padrão: compare.html ao lado da pasta da primeira execução
cli-replay-compare-row = { $agent }: nota geral { $headline } ({ $delta } em relação à primeira), média das etapas { $steps }, custo { $cost } USD, passadas de custo desconhecido: { $unknown }, respostas sinalizadas: { $flagged }
cli-replay-compare-routes = { $agent }: simples { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } alternativa
   *[other] { $fallbacks } alternativas
}
cli-replay-compare-cache = { $agent }: { $share } % da entrada lida do cache do prompt
cli-replay-compare-cache-unknown = { $agent }: parcela lida do cache desconhecida (uma etapa sem contagem de cache)
cli-replay-compared = Comparação gravada em { $path }
cli-replay-agent-failed = { $agent } falhou: { $error }
cli-replay-error-compare-too-few = São necessárias pelo menos duas execuções para compará-las
cli-replay-error-compare-mismatch = Estas execuções não podem ser comparadas: elas diferem em { $field }
replay-report-started = iniciada { $at }
replay-report-judge = juiz { $model } · rubrica { $rubric }
replay-report-not-judged = não julgada
replay-report-resumed = Retomada na etapa { $step } a partir do ponto de controle { $checkpoint } de { $run }
replay-report-totals = Totais
replay-report-cost = custo { $cost } USD
replay-report-unknown-turns = { $unknown } passadas de custo desconhecido
replay-report-duration-flagged = duração { $seconds } s · respostas sinalizadas: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = lido do cache { $share } %
replay-report-fulfilment = { $agent }: juiz de cumprimento, custo { $cost } USD ({ $share } % do custo do agente e do juiz, { $unknown } de custo desconhecido), com pendências { $found }, nada { $nothing }, falhas { $failed }, não reconhecidos { $other }
replay-report-step = Etapa { $id }
replay-report-skipped = ignorada
replay-report-manual-edit = edição manual
replay-report-step-unknown = (etapa ausente do cenário)
replay-report-reference-text = Texto de referência
replay-report-reference = Referência
replay-report-substitutions = Substituições
replay-report-slides = Slides
replay-report-judge-title = Juiz
replay-report-answers = Respostas
replay-report-warning = aviso: { $text }
replay-report-stopped = interrompida: { $reason }
replay-report-error = erro: { $text }
replay-report-deck = Deck
replay-report-final-deck = Deck final
replay-report-verdict = nota { $headline }/5 · dispersão { $spread } · amostras { $samples }
replay-report-sample = Amostra { $n }
replay-report-slide-comment = slide { $slide }: { $comment }
replay-report-unjudged = não julgada: { $reason }
replay-report-raw-output = Saída bruta do juiz
replay-report-layout-richness = riqueza de layout
replay-report-widget-craft = qualidade dos widgets
replay-report-hierarchy-polish = acabamento da hierarquia
replay-report-defects = defeitos
replay-report-instruction-fidelity = fidelidade às instruções
replay-report-fact-fidelity = fidelidade aos fatos
replay-report-picture-unavailable = { $caption } (imagem indisponível)
replay-report-flagged = sinalizada (padrão)
replay-report-comparison = Comparação
replay-report-comparison-title = Comparação - { $scenario }
replay-report-vs-first = Notas em relação à primeira execução
replay-report-col-agent = agente
replay-report-col-headline = nota
replay-report-col-steps-mean = média das etapas
replay-report-col-cost = custo (USD)
replay-report-col-duration = duração
replay-report-col-flagged = respostas sinalizadas
replay-report-col-routes = rotas
replay-report-routes = simples { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } alternativa
   *[other] { $fallbacks } alternativas
}
replay-report-col-lint = lint dos slides
replay-report-col-cache = lido do cache
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] lint dos slides: nenhum problema
   *[other] lint dos slides: { $counts }
}
replay-report-lint-blocking = { $errors } bloqueantes
replay-report-step-missing = etapa ausente desta execução
replay-report-final-decks = Decks finais
replay-report-cost-unknown = { $cost } (+{ $unknown } passadas de custo desconhecido)
replay-report-train-title = Treino
replay-report-train-best = melhor variante { $path }
replay-report-train-curve = Pontuação de treino por iteração
replay-report-train-iterations = Iterações
replay-report-train-col-train = { $agent } treino
replay-report-train-col-holdout = { $agent } controlo
replay-report-train-col-kept = mantida
replay-report-train-col-reason = motivo
replay-report-train-col-rationale = justificação
replay-report-train-diff = Melhor variante face à variante inicial
replay-report-train-binary = Ficheiro binário, não mostrado
replay-report-train-unchanged = A melhor variante é a variante inicial
cli-replay-error-variant-layout = Variante { $path } recusada: { $reason }
cli-replay-error-bad-train-config = Opção de treino inválida: { $reason }
cli-replay-error-baseline-failed = A repetição de referência não deu pontuação: { $reason }
cli-replay-error-train-not-resumable = O treino não pode ser retomado: { $reason ->
       [no-setup] o train.json é anterior a --resume e não registra nenhuma configuração
       [older-format] o train.json foi escrito por uma versão anterior, cujas pontuações esta não consegue ler
       [scenario-differs] o cenário difere do cenário do treino
       [train-range-differs] o intervalo de treino difere do registrado
       [holdout-range-differs] o intervalo de controle difere do intervalo do treino
       [start-variant-differs] a variante inicial difere da variante do treino
       [judge-differs] o juiz difere do juiz do treino
       [judge-samples-differ] o número de amostras do juiz difere do número do treino
       [final-judge-samples-differ] o número de amostras do juiz no deck final difere do número do treino
       [rubric-differs] a rubrica difere da rubrica do treino
       [pins-frozen-in-training] o treino congelou seus pins: retome-o com --keep-pins
       [pins-adopted-in-training] o treino adotou os pins da biblioteca: retome-o sem --keep-pins
       [train-base-differs] o ponto de retomada de onde parte o intervalo de treino difere do registrado
       [holdout-base-differs] o ponto de retomada de onde parte o intervalo de controle difere do ponto do treino
       [agents-differ] os agentes diferem dos agentes do treino
       [baseline-scores-missing] faltam as pontuações de referência do treino
       [scores-mismatch] as pontuações do treino não correspondem aos seus agentes
       [note-missing] falta a nota { $path }
      *[best-variant-changed] a melhor variante { $path } mudou desde que foi mantida
    }
cli-replay-error-unknown-cost = { $turns } turnos ou chamadas têm custo desconhecido: passe --allow-unknown-cost para continuar o treino
cli-replay-error-optimizer-wrote-outside = O otimizador alterou { $path }, fora da sua pasta de variante: treino parado
cli-replay-error-optimizer-failed = O otimizador falhou: { $message }
cli-replay-error-child-io = Não é possível ler a saída de { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } contém mais de { $limit } entradas a vigiar durante o treino
cli-replay-error-judge-samples-too-few = O treinamento precisa de pelo menos 2 amostras do avaliador na apresentação final, não { $samples }
cli-replay-error-base-step-failed = O passo { $step } da execução base { $path } falhou: não é possível retomar a partir dele
cli-cmd-replay-train = Treinar variantes de instruções e pacotes: um otimizador propõe-nas, as repetições e o juiz avaliam-nas
cli-arg-replay-train-base = Pasta de agente de uma execução anterior em cujos pontos de controlo ambos os intervalos retomam
cli-arg-replay-train-train = Passos em que as variantes são treinadas: 23..60, 23 ou 23..
cli-arg-replay-train-holdout = Passos reservados para verificar que uma variante não piora
cli-arg-replay-train-iterations = Número máximo de iterações após a referência
cli-arg-replay-train-max-cost = Limite de custo em USD: nenhuma iteração começa depois de atingido
cli-arg-replay-train-out = Pasta do treino; por omissão: train/ junto ao cenário
cli-arg-replay-train-variant = Pasta da variante inicial (instructions/ e packs/); por omissão: as instruções incorporadas
cli-arg-replay-train-optimizer = Comando do otimizador, dividido como uma linha de shell mas nunca executado por uma shell; por omissão: claude -p
cli-arg-replay-train-optimizer-timeout = Tempo dado ao otimizador para cada proposta, em segundos
cli-arg-replay-train-final-judge-samples = Chamadas ao avaliador sobre a apresentação final de cada intervalo, em média (pelo menos 2)
cli-arg-replay-train-allow-unknown-cost = Continuar o treino quando algumas chamadas não indicam custo
cli-arg-replay-train-resume = Retomar o treino já presente na pasta de saída, reutilizando as execuções concluídas e avaliadas
cli-replay-train-done = Treino escrito em { $dir }. Iterações: { $iterations }, melhor variante: { $best }, custo conhecido: { $cost } USD, chamadas de custo desconhecido: { $unknown }
cli-replay-error-bad-optimizer-command = Comando do otimizador “{ $text }” inválido: { $message }
cli-replay-error-optimizer-not-found = Programa do otimizador { $program } não encontrado
