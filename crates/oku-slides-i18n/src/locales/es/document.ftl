pdf-unreadable = PDF ilegible
pdf-unsupported-version = Este PDF se creó con una versión más reciente de Oku Slides
pdf-corrupted = Las fuentes de este PDF están dañadas
pdf-write = No se pudo escribir el PDF

render-compile = No se pudo generar la presentación
render-pdf = Falló la exportación a PDF
render-no-page = Esta página no existe
render-setup = No se pudo iniciar el motor de renderizado
render-image = No se pudo producir la imagen de la diapositiva
render-missing-image = imagen ausente
diagnostic-error = error
diagnostic-warning = advertencia
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = sugerencia: { $hint }
diagnostic-unknown-color = el tema no tiene el color «{ $name }»: se dibuja en ink-muted
diagnostic-recolor-failed = la imagen no se puede recolorear ({ $mode }): se dibuja tal cual
render-chart-failed = no se pudo dibujar el gráfico

registry-bad-pack-id = Identificador de paquete no válido: { $id }
registry-base-pack-broken = El paquete integrado está dañado ({ $file }); reinstala la app.
registry-duplicate-pack = Dos paquetes de la presentación comparten { $pack }.
registry-compile = No se pudieron compilar los widgets del paquete
registry-missing = El paquete no declara sus widgets
render-timeout = El renderizado tardó más de { $seconds } s y se interrumpió
render-out-of-memory = El renderizado necesitó más de { $mib } MiB de memoria y se interrumpió
render-worker-lost = El proceso de renderizado se detuvo: { $reason }
render-frame = Mensaje ilegible del proceso de renderizado: { $reason }
render-page-too-large = Esta diapositiva es demasiado grande para la vista previa (más de { $mib } MiB, a menudo por una imagen muy grande). Aún se puede exportar como PDF o PNG.
render-stale = El renderizado fue reemplazado; inténtelo de nuevo
render-pack-disabled = Los widgets del paquete «{ $pack }» están desactivados en esta sesión
render-protocol = El proceso de renderizado pertenece a otra versión de Oku Slides; reinicie la aplicación
render-chart-ink = Este tema oscuro no define un color «{ $color }» utilizable, así que sus gráficos serían ilegibles
render-remote = El proceso de renderizado no pudo completar la solicitud: { $reason }
registry-schema-remote = Registro de widgets no válido: { $message }
probe-not-probed = Aún sin comprobar: se agotó el tiempo asignado a los widgets del paquete. Se comprobará en el próximo renderizado.
probe-too-many-files = El paquete tiene más de { $max } archivos de widgets: este no se carga.
probe-too-large = Más de { $max } KiB: no se carga.

import-unreadable = No se puede leer esta presentación
import-not-a-presentation = Este archivo no es una presentación de PowerPoint
import-protected = Esta presentación está cifrada o en el antiguo formato .ppt: guárdela primero como .pptx
import-too-large = Esta presentación es demasiado grande para importarla
import-output-too-large = La presentación resultante superaría el tamaño permitido para una importación
import-no-profiles = Los paquetes de diseños elegidos no proponen ningún perfil.
import-generated-registry = Los diseños generados para esta importación no son válidos.
import-generated-pack = No se puede escribir el manifiesto de los diseños generados para esta importación.
import-plan-refused = La presentación creada para esta importación no es válida.
import-loss-list-levels = Niveles de lista reducidos a uno
import-loss-merged-cells = Celdas combinadas separadas
import-loss-percent-stacked = Gráfico apilado al 100 % mostrado como apilado
import-loss-chart-format = Formato numérico { $format } del gráfico no conservado
import-loss-run-style = { $effect ->
    [underline] Subrayado perdido
    [strike] Tachado perdido
    [baseline] Superíndice o subíndice perdido
    [caps] Mayúsculas perdidas
    [font] Fuente de un fragmento sustituida por la del cuadro
    [tracking] Espaciado de letras de un fragmento sustituido por el del cuadro
    [weight] Fragmento normal mostrado en negrita como el cuadro
    [slant] Fragmento recto mostrado en cursiva como el cuadro
   *[highlight] Resaltado perdido
}
import-loss-transform = Rotación, volteo o recorte perdidos
import-loss-color-dropped = El color { $color } no tiene un color cercano en el tema: se usa un color del tema
import-loss-text-truncated = Texto acortado para respetar los límites
import-loss-table-truncated = Tabla acortada para respetar los límites
import-loss-chart-truncated = Datos del gráfico acortados para respetar los límites
import-loss-opaque = { $reason ->
    [media] Vídeo o sonido no importado (sin imagen de respaldo)
    [ole] Objeto incrustado no importado (sin imagen de respaldo)
    [math] Ecuación no importada (sin imagen de respaldo)
    [smartart] SmartArt no importado (sin imagen de respaldo)
   *[unknown] Objeto no compatible no importado (sin imagen de respaldo)
}
import-loss-smartart-layout = SmartArt sin su dibujo: su texto se dispone en tarjetas y se pierde el diseño del diagrama
import-loss-unsupported-image = Imagen en formato { $format } no importada
import-loss-hidden-slide = Diapositiva oculta importada como visible
import-loss-effects = Sombras, reflejos y efectos 3D perdidos
import-loss-series-dropped = Un gráfico circular muestra una sola serie: { $kept } conservada, { $dropped } descartadas
import-loss-repeated-decor = { $slides ->
   [one] Encabezado o pie «{ $text }» repetido en { $slides } diapositiva omitido: el tema dibuja los suyos
  *[other] Encabezado o pie «{ $text }» repetido en { $slides } diapositivas omitido: el tema dibuja los suyos
}
import-loss-no-slot = Contenido omitido: el diseño elegido no tiene sitio para él
import-loss-moved-to-notes = Texto movido a las notas del orador: la portada no tiene sitio para él
import-loss-items-dropped = Demasiados elementos en la diapositiva: { $dropped } elementos omitidos
import-loss-page-fitted = La página de origen ({ $width } × { $height } pt) no es 16:9: contenido escalado y centrado
import-loss-paragraph-style = Alineación, interlineado, espaciado o sangría de un párrafo ajustados a los del cuadro
import-loss-shape-style = { $effect ->
    [gradient] Degradado mostrado como color sólido
    [picture] Imagen de relleno estirada al marco de la forma
    [dash] Línea discontinua mostrada continua
    [arrow] Puntas de flecha de la línea no dibujadas
   *[geometry] Forma desconocida mostrada como rectángulo
}
import-loss-layout-dropped = Demasiados diseños para un paquete: «{ $layout }» no tiene widget; sus diapositivas usan el widget vacío y reciben su decoración como elementos
import-loss-decor-truncated = { $omitted ->
    [one] Decoración recortada para caber en el tamaño de un archivo del paquete: { $omitted } elemento omitido
   *[other] Decoración recortada para caber en el tamaño de un archivo del paquete: { $omitted } elementos omitidos
}
import-loss-table-style = Estilo de tabla aproximado: se pierden sus fondos de celda, bordes, anchos de columna, altos de fila o tamaños de texto propios
import-loss-overflow = El elemento «{ $element }» sobrepasa el borde de la diapositiva
import-loss-empty-data = Tabla o gráfico sin datos: no se coloca nada
import-reference-unavailable = Sin puntuación visual: { $cause ->
    [timeout] el renderizado de referencia tardó demasiado
    [memory] el renderizado de referencia usó demasiada memoria
    [pages] el renderizado de referencia tiene { $reference ->
        [one] { $reference } página
       *[other] { $reference } páginas
    } para { $deck } en la presentación
    [missing] no se encontró LibreOffice (soffice); indica su ruta en import.soffice
    [refused] se encontró LibreOffice, pero no puede ejecutarse aquí; indica su binario en import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), no un script
   *[failed] el renderizador de referencia no pudo leer la presentación
}
import-region-suspect = Diferencia apartada, un error conocido del renderizador de referencia: { $limit ->
    [autofit] reduce el texto ajustado a su cuadro cuando PowerPoint no guardó ninguna escala
    [tracking] dibuja más ancho el texto con espaciado entre caracteres
    [chart] dibuja los gráficos solo de forma aproximada
    [default_font] dibuja con su fuente de reserva el texto cuya fuente solo nombran los valores predeterminados de la presentación
    [no_substitute] no tiene sustituto para esta fuente y la dibuja con otra
    [smart_art_style] dibuja el texto de SmartArt con su propio estilo
   *[smart_art] dibuja el texto de SmartArt demasiado pequeño
}
import-font-substituted = { $family } sustituida por { $by }, con métricas compatibles
import-font-missing = { $family } no encontrada: el texto usa { $by }
import-font-restricted = { $family }: su licencia prohíbe incrustar algunas de sus variantes en la presentación; el texto con esos estilos usa sus otras variantes
import-font-restricted-substituted = { $family } no se puede incrustar en la presentación (licencia): sustituida por { $by }, con métricas compatibles
import-font-restricted-missing = { $family } no se puede incrustar en la presentación (licencia): el texto usa { $by }
import-font-too-large = { $family }: archivos demasiado grandes para incrustarlos en el deck; el texto usa { $by }
import-font-missing-no-fallback = No se encuentra { $family } ni la fuente del cuerpo del tema: el texto se muestra con la fuente predeterminada del motor
import-font-too-large-no-fallback = { $family }: archivos demasiado grandes para incrustarlos en el deck, y la fuente del cuerpo del tema tampoco está disponible: el texto se muestra con la fuente predeterminada del motor
import-font-restricted-no-fallback = { $family } no se puede incrustar en la presentación (licencia), y la fuente del cuerpo del tema tampoco está disponible: el texto se muestra con la fuente predeterminada del motor
import-warning-effect-ignored = Efecto no importado: { $detail }
import-warning-approximated = Representación aproximada: { $detail }
import-warning-unreadable-item = Elemento ilegible omitido: { $detail }
import-warning-unreadable-part = Parte ilegible: { $detail }
import-warning-missing-part = Falta una parte: { $detail }
import-warning-unsupported-chart = Gráfico no compatible: { $detail }
import-warning-unsupported-image = Formato de imagen no compatible: { $detail }
import-warning-oversized-image = Imagen demasiado grande para importarla (número de píxeles): { $detail }
import-warning-external-image = Imagen vinculada fuera del archivo, no importada: { $detail }
import-warning-unsafe-svg = Imagen SVG depurada de contenido inseguro, o descartada: { $detail }
import-warning-unknown-table-style = Estilo de tabla desconocido: { $detail }
import-warning-unsafe-link = Vínculo rechazado: { $detail }
import-warning-nesting-too-deep = Anidamiento demasiado profundo, cortado: { $detail }
import-warning-font-embedded-unreadable = Fuente incrustada ilegible: { $detail }
import-warning-truncated = Demasiadas advertencias: se omiten las siguientes
render-chart-too-many-values = demasiados valores para dibujar ({ $count }, como máximo { $max })

lint-at-slide = diapositiva { $number } ({ $slide })
lint-at-element = diapositiva { $number } ({ $slide }), elemento { $element }
lint-underfilled = { $at }: el contenido solo llena el { $fill } % del área de cuerpo; añade contenido, amplíalo o usa un diseño más despejado
lint-empty-body = { $at }: { $kind ->
    [headings] su cuerpo solo tiene líneas de encabezado y ningún contenido; escribe el contenido debajo o elimina la diapositiva
   *[empty] su cuerpo está vacío bajo el título; escribe el contenido que anuncia el título o elimina la diapositiva
}
lint-overflow = { $at }: { $side ->
    [page] se desborda a otra página; acorta el texto o divide la diapositiva
    [right] sobrepasa el borde derecho en { $pt } pt; acórtalo o estréchalo
   *[bottom] sobrepasa el borde inferior en { $pt } pt; acorta el texto o divide la diapositiva
}
lint-overlap = { $at }: su texto se dibuja sobre { $with } ({ $pct } % del menor); mueve o redimensiona uno de los dos
lint-placeholder = { $at }: { $field } aún contiene el texto provisional «{ $text }»; escribe el texto real
lint-title-count = { $at }: su título anuncia { $said }, pero ningún grupo de su contenido tiene tantos (el mayor tiene { $shown }); haz que el título y la diapositiva coincidan
lint-param-weights-count = { $at }: su proporción { $param } tiene { $parts ->
    [one] { $parts } parte
   *[other] { $parts } partes
    } para { $columns ->
    [one] { $columns } columna
   *[other] { $columns } columnas
    }, así que las columnas se dibujan iguales; elige una proporción de { $columns ->
    [one] { $columns } parte
   *[other] { $columns } partes
    }, o equal
lint-param-zero-total = { $at }: los valores de { $param } suman cero, así que el elemento se dibuja vacío; da a algún segmento un valor mayor que cero
lint-param-negative-value = { $at }: un valor de { $param } es menor que cero, así que el elemento se dibuja vacío; usa cero o más
lint-param-missing-target = { $at }: el modo progreso no tiene { $param }, así que la barra se dibuja vacía; indica el valor que la llena
lint-param-target-not-positive = { $at }: su { $param } no es mayor que cero, así que la barra se dibuja vacía; indica un objetivo mayor que cero
lint-param-unknown-endpoint = { $at }: un enlace de { $param } va de «{ $from }» a «{ $to }», pero una de estas claves no pertenece a ningún elemento, así que no se dibuja; usa la clave de un elemento existente
lint-param-self-link = { $at }: un enlace de { $param } une «{ $key }» consigo mismo, así que no se dibuja; une dos elementos distintos
lint-param-duplicate-link = { $at }: el enlace de { $param } de «{ $from }» a «{ $to }» aparece dos veces, así que se dibuja una sola vez; elimina la copia
lint-param-cycle = { $at }: el enlace de { $param } de «{ $from }» a «{ $to }» cierra un ciclo, así que no se dibuja; haz que los enlaces vayan en un solo sentido
lint-param-duplicate-key = { $at }: varios elementos de { $param } tienen la clave «{ $key }», así que solo se dibuja el primero; da a cada elemento su propia clave
lint-param-missing-cells = { $at }: una fila de { $param } tiene { $found ->
    [one] { $found } valor
   *[other] { $found } valores
    } para { $expected ->
    [one] { $expected } columna
   *[other] { $expected } columnas
    }, así que los que faltan se dibujan vacíos; añada los valores que faltan
lint-param-extra-cells = { $at }: una fila de { $param } tiene { $found ->
    [one] { $found } valor
   *[other] { $found } valores
    } para { $expected ->
    [one] { $expected } columna
   *[other] { $expected } columnas
    }, así que los que sobran no se dibujan; elimínelos
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } elemento de { $param } está marcado como recomendado
   *[other] { $count } elementos de { $param } están marcados como recomendados
    }, así que solo se resalta el primero; deje uno solo
lint-param-span-columns = { $at }: su { $param } abarca { $span ->
    [one] { $span } columna
   *[other] { $span } columnas
    } pero solo hay { $columns ->
    [one] { $columns } columna
   *[other] { $columns } columnas
    }, así que la primera celda se dibuja en tamaño simple; añade columnas o elige un valor que abarque una columna
lint-unchanged-slides = { $slides }: el renderizado no cambió, así que nada de lo que ve el usuario cambió; no lo comuniques como hecho; comprueba que el diseño o el widget lea lo que se estableció (un marco en una ranura de flujo, un parámetro que su modo ignora)
lint-unchanged-deck = el aspecto de la presentación cambió pero el renderizado de ninguna diapositiva, así que nada de lo que ve el usuario cambió; no lo comuniques como hecho; comprueba que una diapositiva lea lo que se estableció (un token que ningún widget usa, un tema ya vigente)
lint-unavailable = La escritura está hecha, pero el lint de diapositivas no pudo ejecutarse ({ $reason }), así que no se informa ningún hallazgo: revisa la presentación con deck_outline antes de decir que está limpia.
lint-reason-stale = el último renderizado de la presentación no se completó
lint-review-unavailable = La revisión de la presentación no pudo ejecutarse ({ $reason }), así que no se sabe nada de sus avisos: revisa la presentación con deck_outline antes de decir que está limpia.
review-text-gone = Eliminado de la presentación sin que se pidiera: { $tokens }. Compruebe que era intencionado.
review-text-gone-more = Eliminado de la presentación sin que se pidiera: { $tokens } y { $more } más. Compruebe que era intencionado.
review-text-stale = «{ $old }» pasó a «{ $new }» en { $done }, pero el texto anterior sigue en { $left }. Aplique también ahí el cambio si la petición lo cubre.
review-list-more = { $list } y { $more } más
lint-count-2 = dos
lint-count-3 = tres
lint-count-4 = cuatro
lint-count-5 = cinco
lint-count-6 = seis
lint-count-7 = siete
lint-count-8 = ocho
lint-count-9 = nueve
lint-count-10 = diez
lint-count-measures = años, año, meses, mes, semanas, semana, días, día, horas, hora, minutos, minuto, segundos, millones, millón, mil, k, veces, kg, km, gb, tb, mb, usd, eur, euros, dólares, enero, febrero, marzo, abril, mayo, junio, julio, agosto, septiembre, setiembre, octubre, noviembre, diciembre
lint-count-labels = paso, fase, parte, capítulo, página, diapositiva, sección, etapa, nivel, ronda, versión, día, semana, año, trimestre, nº, n.º, no, de, módulo, lección, anexo, figura, tabla, punto, número
lint-count-ranks = top, mejores, peores
lint-param-short-trend = { $at }: una tendencia de { $param } tiene un solo número, así que no se dibuja ninguna minigráfica; da al menos dos números o quítala
lint-param-gauge-range = { $at }: un indicador de { $param } tiene un máximo que no supera su mínimo, así que solo se dibuja su pista; fija un máximo por encima del mínimo
