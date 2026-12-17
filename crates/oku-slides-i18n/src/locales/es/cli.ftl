cli-reading = leyendo { $path }
cli-invalid-deck = presentación no válida: { $path }
cli-deck-valid = presentación válida: { $slides } diapositivas
cli-deck-issue = problema { $code }: { $issue }
cli-rendered = { $pages } páginas → { $out } (compilación { $compile }, SVG { $svg })
cli-asset-added = recurso { $path } → { $id }
cli-saved = { $path }: { $pages } páginas, PDF { $pdf } KB, fuentes { $sources } KB
cli-opened = { $path }: { $slides } diapositivas, { $assets } recursos, { $fonts } tipografías
cli-extracted = extraído en { $dir }
cli-knowledge-extracted = conocimiento: { $files } archivos, { $images } imágenes en { $dir }
cli-stripped = { $path }: copia sin fuentes
cli-pdf-modified = otra herramienta modificó el PDF después de Oku Slides
cli-tag-bases-unsaved = { $path }: guardado sin los datos de las versiones etiquetadas { $tags }: leerlos en esas etiquetas fallará en este archivo
cli-iterations = --iterations debe ser > 0
cli-no-block = la presentación no tiene ningún bloque que editar
cli-blob-missing = no se encontró el blob de fuentes
cli-roundtrip-mismatch = la presentación releída difiere de la guardada
cli-bench-world = construcción del mundo (tipografías)  { $time }
cli-bench-first = primera compilación                   { $time }  ({ $pages } páginas)
cli-bench-same = recompilación sin cambios             { $time }
cli-bench-edited-text = Texto editado { $n }
cli-bench-edit = recompilación tras set_text           { $time }
cli-bench-svg = SVG de cada diapositiva               { $time }  ({ $each } por diapositiva)
cli-bench-pdf = exportación PDF                       { $time }  ({ $size } KB)
cli-bench-embed = incrustación del blob de fuentes      { $time }
cli-bench-extract = relectura del blob                    { $time }
cli-bench-roundtrip = ida y vuelta de la presentación       idéntica
cli-bench-history = paso del historial                    { $mean } ms de media, p50 { $p50 } ms
cli-serving = Oku Slides (dev) en http://{ $host }:{ $port }
cli-serving-token = abra { $url } (el token es válido hasta que el servidor se detenga)
cli-models-dir = modelos de dictado: { $dir }
cli-stopped = servidor detenido
cli-not-found = no encontrado
cli-bad-request = solicitud no válida: { $reason }
cli-sse-full = demasiados flujos de eventos ya abiertos
cli-forbidden = solicitud rechazada: no proviene de la interfaz local
cli-unauthorized = solicitud rechazada: token de acceso ausente o incorrecto
cli-exposed = escuchando en { $host }: el servidor es accesible desde la red; solo se atiende a los clientes que presentan el token de este arranque. Mantenga [serve] host en 127.0.0.1 si no necesita la red
cli-imported = { $path }: { $slides ->
       [one] { $slides } diapositiva
      *[other] { $slides } diapositivas
    }, { $pages ->
       [one] { $pages } página
      *[other] { $pages } páginas
    }, { $losses ->
       [one] { $losses } pérdida
      *[other] { $losses } pérdidas
    }, { $requests ->
       [one] { $requests } solicitud de widget
      *[other] { $requests } solicitudes de widget
    }
cli-import-write-failed = no se pudo escribir la presentación importada { $path }
cli-import-hifi-no-target = --pack y --theme son del modo retrofit: la importación de alta fidelidad (--mode hifi) genera su propio paquete y tema
cli-import-reference-hifi-only = --reference pertenece al modo hifi: una importación retrofit no se compara con un renderizado de referencia
cli-import-scored = Diferencia visual con { $witness }: { $mean } de media, { $above ->
    [0] ninguna diapositiva
    [one] { $above } diapositiva
   *[other] { $above } diapositivas
} por encima de { $threshold }
cli-import-unscored = { $reason }

cli-about = Genera y almacena presentaciones de Oku Slides
cli-arg-fonts = Carpeta de tipografías adicional (TTF/OTF); por defecto: paths.fonts en la configuración
cli-cmd-check = Comprobar una presentación y su base de conocimiento
cli-arg-deck = Presentación (JSON o .oku-slides.pdf)
cli-cmd-render = Genera cada diapositiva en SVG, con los cuadros de los elementos
cli-arg-input = Archivo deck.json o .oku-slides.pdf
cli-arg-out = Carpeta de salida
cli-arg-theme = Sustituir el tema de la presentación: uno incluido o de la biblioteca, por su espacio de nombres, id o nombre
cli-cmd-save = Guardar una presentación como .oku-slides.pdf (PDF + blob de fuentes)
cli-arg-output = Archivo que se escribirá
cli-arg-assets = Carpeta de recursos: cada archivo se convierte en un recurso sha256:…
cli-arg-embed-fonts = Incrustar también en las fuentes las tipografías de --fonts
cli-cmd-open = Reabrir un .oku-slides.pdf: extraer la presentación, sus recursos y su base de conocimiento
cli-arg-extract = Carpeta donde escribir deck.json, assets/, fonts/ y la base de conocimiento (knowledge/); los archivos existentes se sobrescriben y ninguno se elimina
cli-cmd-strip = Copiar un .oku-slides.pdf sin su blob de fuentes
cli-cmd-bench = Medir los tiempos de compilación y exportación
cli-arg-iterations = Mediciones por paso
cli-cmd-schema = Mostrar el esquema JSON de las operaciones
cli-cmd-serve = Servidor de desarrollo: la interfaz en un navegador, sin Tauri
cli-arg-serve-input = Presentación que abrir (.oku-slides.pdf o .json)
cli-arg-port = Puerto; por defecto: serve.port en la configuración
cli-arg-ui = Carpeta de la interfaz compilada (ui/dist)
cli-cmd-usage = Suma el uso del agente registrado en las presentaciones
cli-arg-usage-decks = Presentaciones (.oku-slides.pdf o JSON); un turno presente en varias cuenta una sola vez
cli-arg-usage-by = Agrupa las filas por día, mes, modelo, agente, pestaña o presentación (días UTC)
cli-arg-usage-since = Primer día UTC incluido (AAAA-MM-DD)
cli-arg-usage-until = Último día UTC incluido (AAAA-MM-DD)
cli-arg-usage-json = Muestra el informe en JSON
cli-cmd-import = Importar una presentación de PowerPoint (.pptx) como .oku-slides.pdf
cli-arg-pptx = Presentación de PowerPoint (.pptx)
cli-arg-mode = retrofit: el contenido sobre un paquete y un tema existentes; hifi: copia fiel, sobre un paquete y un tema generados para ella
cli-arg-pack = Paquete de diseños para retrofit (espacio de nombres, id o carpeta); repetible, por defecto essentiel
cli-arg-import-theme = Tema de destino: uno incluido o de la biblioteca, por su espacio de nombres, id o nombre; por defecto: el tema predeterminado
cli-arg-report = Escribir también el informe de importación (JSON): pérdidas, sustituciones, cobertura
cli-arg-no-system-fonts = En modo hifi, no buscar las fuentes de la presentación entre las fuentes del sistema
cli-arg-reference = En modo hifi, comparar cada diapositiva con un renderizado de referencia de la presentación: auto (por defecto: [import] witness, si no office2pdf), office2pdf, soffice (LibreOffice) o no (none)

cli-cmd-replay = Reproduce las instrucciones de un escenario con un agente, paso a paso
cli-cmd-replay-run = Reproduce los pasos del escenario con un agente: imágenes de las diapositivas, punto de control, respuestas y coste de cada paso
cli-arg-replay-scenario = Archivo del escenario (scenario.toml)
cli-arg-replay-agent = Preajuste de agente de la configuración, con un modelo opcional (preajuste:modelo); dos unidos con + (simple+complejo) hacen que el enrutador de turnos elija entre ellos; por defecto: los destinos de la configuración
cli-arg-replay-steps = Pasos que reproducir: 23..60, 23 o 23..
cli-arg-replay-from = Reproduce desde este paso hasta el final, retomando el punto de control de --base
cli-arg-replay-base = Carpeta de agente de una ejecución anterior cuyo punto de control se retoma
cli-arg-replay-variant = Carpeta cuyas instructions/ y packs/ se instalan para la ejecución
cli-arg-replay-keep-pins = Conservar los paquetes y temas fijados por el deck inicial o el punto de reanudación, en lugar de llevarlos a la versión actual de la biblioteca antes del primer paso
cli-arg-replay-fulfilment-judge = Juez de cumplimiento de la ejecución, como preset o preset:model; su preset debe declarar confine; desactivado salvo que se indique, nunca tomado de los ajustes de la app
cli-arg-replay-out = Carpeta de las ejecuciones; por defecto: runs/ junto al escenario
cli-arg-replay-step-timeout = Tiempo dado a cada paso, en milisegundos
cli-cmd-replay-judge = Volver a juzgar una carpeta de ejecución, en su sitio, según la rúbrica
cli-arg-replay-run-dir = Carpeta de agente de la ejecución que se juzga
cli-arg-replay-judge-final-only = Evaluar solo la presentación final; se descartan los veredictos anteriores de los pasos
cli-arg-replay-judge = Comando del juez, dividido como una línea de shell pero nunca ejecutado por un shell; por defecto: claude -p
cli-arg-replay-judge-model = Modelo del comando del juez por defecto
cli-arg-replay-judge-samples = Llamadas al juez por pasada, promediadas (al menos 1)
cli-arg-replay-final-judge-samples = Llamadas al evaluador sobre la presentación final, promediadas (por defecto: --judge-samples)
cli-arg-replay-judge-timeout = Tiempo dado al juez para cada paso, en segundos
cli-arg-replay-final-judge-timeout = Tiempo dado al juez para el deck final, en segundos
cli-arg-replay-no-judge = No juzgar la ejecución
cli-replay-step = Paso { $step } hecho en { $seconds } s, diapositivas cambiadas: { $changed }
cli-replay-packs-updated = Actualizaciones de paquetes y temas adoptadas al inicio, versiones fijadas movidas: { $count }
cli-replay-model-not-used = { $used ->
    [none] El agente no ofrece elección de modelo: no se usó el modelo { $asked }.
   *[other] El agente usó el modelo { $used }, no { $asked }: indica un id de modelo que el agente ofrezca.
}
cli-replay-done = Ejecución escrita en { $dir }. Pasos: { $steps }, coste conocido: { $cost } USD, pasos de coste desconocido: { $unknown }, respuestas marcadas: { $flagged }
cli-replay-judge-step = Paso { $step } juzgado: { $headline }/5
cli-replay-judge-step-unjudged = Paso { $step } no juzgado: { $reason }
cli-replay-judge-final = Deck final juzgado: { $headline }/5
cli-replay-judge-final-unjudged = Deck final no juzgado: { $reason }
cli-replay-judged = Ejecución { $dir } juzgada de nuevo. Coste conocido: { $cost } USD, pasadas de coste desconocido: { $unknown }
cli-replay-no-manifest = no hay manifest.json en la carpeta del pack
cli-replay-stack-closed = el agente dejó de enviar eventos antes de terminar el turno
cli-replay-no-tab = el espacio de trabajo de la reproducción no tiene pestañas
cli-replay-error-read = No se puede leer { $path }: { $message }
cli-replay-error-toml = { $path } no es un escenario válido: { $message }
cli-replay-error-missing-file = No se encuentra el archivo { $path } del paso { $step }
cli-replay-error-path-outside-scenario = La ruta { $path } del paso { $step } está fuera de la carpeta del escenario
cli-replay-error-unsorted-steps = El paso { $step } está fuera de orden: los números de paso deben crecer
cli-replay-error-empty-scenario = El escenario { $path } no tiene pasos
cli-replay-error-bad-range = Rango de pasos no válido «{ $text }»: se esperaba 23..60, 23 o 23..
cli-replay-error-bad-weights = Pesos de puntuación no válidos: { $reason }
cli-replay-error-unanswered-ask = Ninguna regla ni valor por defecto responde a la pregunta del agente «{ $question }»
cli-replay-error-choice-not-offered = La respuesta a «{ $question }» no está entre sus opciones: { $labels }
cli-replay-error-rule-kind-mismatch = La regla { $rule } para «{ $question }» fija { $field }, que una pregunta { $ask } no admite
cli-replay-error-bad-agent = Agente no válido «{ $text }»: se esperaba preajuste, preajuste:modelo o dos de ellos unidos con +
cli-replay-error-run-record-invalid = Registro de ejecución no válido { $path }: { $message }
cli-replay-error-write = No se puede escribir { $path }: { $message }
cli-replay-error-unknown-preset = No existe el preajuste de agente «{ $preset }»; preajustes conocidos: { $known }
cli-replay-error-pack-refused = Pack { $pack } rechazado: { $diagnostics }
cli-replay-error-out-dir-tracked = La carpeta de salida { $path } está en un repositorio git y no se ignora: añádala a .gitignore o elija otra carpeta
cli-replay-error-out-dir-check = No se puede saber si git sigue la carpeta de salida { $path }: { $message }
cli-replay-error-missing-checkpoint = No se puede retomar: falta el punto de control del paso { $step } ({ $path })
cli-replay-error-step-failed = Falló el paso { $step }: { $error }; run.json conserva los pasos hechos
cli-replay-error-theme-refused = No se puede aplicar el tema «{ $theme }»: { $message }
cli-replay-error-pack-update-refused = El deck inicial rechazó una actualización de paquete o tema: { $message }
cli-replay-error-no-step-in-range = Ningún paso del escenario en { $range }
cli-replay-error-run-exists = La carpeta de ejecución { $path } ya existe
cli-replay-error-verdict-parse = La respuesta del juez no es un veredicto válido: { $message }
cli-replay-error-judge-error = El juez falló: { $message }
cli-replay-error-judge-timeout = El juez no respondió en { $seconds } s
cli-replay-error-child-timeout = El comando no terminó en { $seconds } s
cli-replay-error-child-failed = El comando falló ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = El comando escribió más de { $limit } bytes
cli-replay-error-child-spawn = No se puede iniciar { $program }: { $message }
cli-replay-error-bad-judge-command = Comando del juez «{ $text }» no válido: { $message }
cli-replay-error-judge-not-found = No se encuentra el programa del juez { $program }
cli-replay-error-scenario-mismatch = La ejecución { $run } no es una ejecución del escenario { $scenario }: { $reason }
cli-replay-error-duplicate-agent = El agente { $agent } está repetido: cada agente necesita su propia carpeta de ejecución
cli-replay-error-agents-failed = Agentes con fallos: { $agents }
cli-replay-error-router-unavailable = El enrutador de turnos no puede funcionar: { $message }
cli-cmd-replay-compare = Comparar ejecuciones lado a lado en una página HTML: notas, diferencias con la primera ejecución, coste e imágenes de las diapositivas
cli-arg-replay-compare-runs = Carpetas de agente de las ejecuciones que comparar (al menos dos); la primera es la referencia de las diferencias
cli-arg-replay-compare-out = Archivo HTML que escribir; por defecto: compare.html junto a la carpeta de la primera ejecución
cli-replay-compare-row = { $agent }: nota global { $headline } ({ $delta } respecto a la primera), media de los pasos { $steps }, coste { $cost } USD, turnos de coste desconocido: { $unknown }, respuestas marcadas: { $flagged }
cli-replay-compare-routes = { $agent }: simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } respaldo
   *[other] { $fallbacks } respaldos
}
cli-replay-compare-cache = { $agent }: { $share } % de la entrada leída de la caché del prompt
cli-replay-compare-cache-unknown = { $agent }: proporción leída de la caché desconocida (un paso sin recuento de caché)
cli-replay-compared = Comparación escrita en { $path }
cli-replay-agent-failed = { $agent } falló: { $error }
cli-replay-error-compare-too-few = Se necesitan al menos dos ejecuciones para compararlas
cli-replay-error-compare-mismatch = Estas ejecuciones no se pueden comparar: difieren en { $field }
replay-report-started = iniciada { $at }
replay-report-judge = juez { $model } · rúbrica { $rubric }
replay-report-not-judged = sin juzgar
replay-report-resumed = Reanudada en el paso { $step } desde el punto de control { $checkpoint } de { $run }
replay-report-totals = Totales
replay-report-cost = coste { $cost } USD
replay-report-unknown-turns = { $unknown } turnos de coste desconocido
replay-report-duration-flagged = duración { $seconds } s · respuestas marcadas: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = leído de la caché { $share } %
replay-report-fulfilment = { $agent }: juez de cumplimiento, coste { $cost } USD ({ $share } % del coste del agente y del juez, { $unknown } de coste desconocido), con faltas { $found }, sin nada { $nothing }, fallidos { $failed }, no reconocidos { $other }
replay-report-step = Paso { $id }
replay-report-skipped = omitido
replay-report-manual-edit = edición manual
replay-report-step-unknown = (paso ausente del escenario)
replay-report-reference-text = Texto de referencia
replay-report-reference = Referencia
replay-report-substitutions = Sustituciones
replay-report-slides = Diapositivas
replay-report-judge-title = Juez
replay-report-answers = Respuestas
replay-report-warning = aviso: { $text }
replay-report-stopped = detenido: { $reason }
replay-report-error = error: { $text }
replay-report-deck = Deck
replay-report-final-deck = Deck final
replay-report-verdict = nota { $headline }/5 · dispersión { $spread } · muestras { $samples }
replay-report-sample = Muestra { $n }
replay-report-slide-comment = diapositiva { $slide }: { $comment }
replay-report-unjudged = sin juzgar: { $reason }
replay-report-raw-output = Salida bruta del juez
replay-report-layout-richness = riqueza de maquetación
replay-report-widget-craft = calidad de los widgets
replay-report-hierarchy-polish = pulido de la jerarquía
replay-report-defects = defectos
replay-report-instruction-fidelity = fidelidad a las instrucciones
replay-report-fact-fidelity = fidelidad a los hechos
replay-report-picture-unavailable = { $caption } (imagen no disponible)
replay-report-flagged = marcada (por defecto)
replay-report-comparison = Comparación
replay-report-comparison-title = Comparación - { $scenario }
replay-report-vs-first = Notas respecto a la primera ejecución
replay-report-col-agent = agente
replay-report-col-headline = nota
replay-report-col-steps-mean = media de los pasos
replay-report-col-cost = coste (USD)
replay-report-col-duration = duración
replay-report-col-flagged = respuestas marcadas
replay-report-col-routes = rutas
replay-report-routes = simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } respaldo
   *[other] { $fallbacks } respaldos
}
replay-report-col-lint = lint de diapositivas
replay-report-col-cache = leído de la caché
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] lint de diapositivas: sin hallazgos
   *[other] lint de diapositivas: { $counts }
}
replay-report-lint-blocking = { $errors } bloqueantes
replay-report-step-missing = paso ausente de esta ejecución
replay-report-final-decks = Decks finales
replay-report-cost-unknown = { $cost } (+{ $unknown } turnos de coste desconocido)
replay-report-train-title = Entrenamiento
replay-report-train-best = mejor variante { $path }
replay-report-train-curve = Puntuación de entrenamiento por iteración
replay-report-train-iterations = Iteraciones
replay-report-train-col-train = { $agent } entrenamiento
replay-report-train-col-holdout = { $agent } control
replay-report-train-col-kept = conservada
replay-report-train-col-reason = motivo
replay-report-train-col-rationale = justificación
replay-report-train-diff = Mejor variante frente a la variante inicial
replay-report-train-binary = Archivo binario, no se muestra
replay-report-train-unchanged = La mejor variante es la variante inicial
cli-replay-error-variant-layout = Variante { $path } rechazada: { $reason }
cli-replay-error-bad-train-config = Opción de entrenamiento no válida: { $reason }
cli-replay-error-baseline-failed = La repetición de referencia no dio ninguna puntuación: { $reason }
cli-replay-error-train-not-resumable = El entrenamiento no se puede reanudar: { $reason ->
       [no-setup] su train.json es anterior a --resume y no registra ninguna configuración
       [older-format] su train.json lo escribió una versión anterior, cuyas puntuaciones esta no puede leer
       [scenario-differs] el escenario difiere del del entrenamiento
       [train-range-differs] el rango de entrenamiento difiere del registrado
       [holdout-range-differs] el rango de control difiere del del entrenamiento
       [start-variant-differs] la variante inicial difiere de la del entrenamiento
       [judge-differs] el juez difiere del del entrenamiento
       [judge-samples-differ] el número de muestras del juez difiere del del entrenamiento
       [final-judge-samples-differ] el número de muestras del juez sobre el deck final difiere del del entrenamiento
       [rubric-differs] la rúbrica difiere de la del entrenamiento
       [pins-frozen-in-training] el entrenamiento congeló sus pins: reanúdelo con --keep-pins
       [pins-adopted-in-training] el entrenamiento adoptó los pins de la biblioteca: reanúdelo sin --keep-pins
       [train-base-differs] el punto de control desde el que empieza el rango de entrenamiento difiere del registrado
       [holdout-base-differs] el punto de control desde el que empieza el rango de control difiere del del entrenamiento
       [agents-differ] los agentes difieren de los del entrenamiento
       [baseline-scores-missing] faltan sus puntuaciones de referencia
       [scores-mismatch] sus puntuaciones no corresponden a sus agentes
       [note-missing] falta su nota { $path }
      *[best-variant-changed] la mejor variante { $path } cambió desde que se conservó
    }
cli-replay-error-unknown-cost = { $turns } turnos o llamadas tienen un coste desconocido: pasa --allow-unknown-cost para seguir entrenando
cli-replay-error-optimizer-wrote-outside = El optimizador modificó { $path }, fuera de su carpeta de variante: entrenamiento detenido
cli-replay-error-optimizer-failed = El optimizador falló: { $message }
cli-replay-error-child-io = No se puede leer la salida de { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } contiene más de { $limit } entradas que vigilar durante el entrenamiento
cli-replay-error-judge-samples-too-few = El entrenamiento necesita al menos 2 muestras del evaluador sobre la presentación final, no { $samples }
cli-replay-error-base-step-failed = El paso { $step } de la ejecución base { $path } falló: no se puede reanudar desde él
cli-cmd-replay-train = Entrenar variantes de instrucciones y paquetes: un optimizador las propone, las repeticiones y el juez las puntúan
cli-arg-replay-train-base = Carpeta de agente de una ejecución anterior en cuyos puntos de control se reanudan ambos rangos
cli-arg-replay-train-train = Pasos con los que se entrenan las variantes: 23..60, 23 o 23..
cli-arg-replay-train-holdout = Pasos reservados para comprobar que una variante no empeora
cli-arg-replay-train-iterations = Número máximo de iteraciones tras la referencia
cli-arg-replay-train-max-cost = Tope de coste en USD: ninguna iteración empieza una vez alcanzado
cli-arg-replay-train-out = Carpeta del entrenamiento; por defecto: train/ junto al escenario
cli-arg-replay-train-variant = Carpeta de la variante inicial (instructions/ y packs/); por defecto: las instrucciones integradas
cli-arg-replay-train-optimizer = Comando del optimizador, dividido como una línea de shell pero nunca ejecutado por un shell; por defecto: claude -p
cli-arg-replay-train-optimizer-timeout = Tiempo dado al optimizador para cada propuesta, en segundos
cli-arg-replay-train-final-judge-samples = Llamadas al evaluador sobre la presentación final de cada rango, promediadas (al menos 2)
cli-arg-replay-train-allow-unknown-cost = Seguir entrenando cuando algunas llamadas no indican su coste
cli-arg-replay-train-resume = Reanudar el entrenamiento que ya está en la carpeta de salida, reutilizando sus ejecuciones terminadas y evaluadas
cli-replay-train-done = Entrenamiento escrito en { $dir }. Iteraciones: { $iterations }, mejor variante: { $best }, coste conocido: { $cost } USD, llamadas de coste desconocido: { $unknown }
cli-replay-error-bad-optimizer-command = Comando del optimizador «{ $text }» no válido: { $message }
cli-replay-error-optimizer-not-found = No se encuentra el programa del optimizador { $program }
