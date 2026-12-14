op-slide-not-found = Diapositiva no encontrada: { $subject }
op-element-not-found = Elemento no encontrado: { $subject }
op-duplicate-id = Identificador ya en uso: { $subject }
op-index-out-of-range = Posición fuera de rango
op-invalid-value = Valor no válido para { $subject }
op-invalid-value-because = Valor no válido para { $subject }: { $reason }
op-value-no-value = el parámetro no tiene valor
op-value-grid-tracks = una cuadrícula tiene de 1 a 24 columnas y filas
op-value-bad-item-id = un identificador de ítem es un texto no vacío, sin «/»
op-value-missing-item-id = cada ítem necesita un identificador
op-value-too-deep = los elementos se anidan demasiado
op-value-empty-path = la ruta está vacía
op-value-not-text = se espera un texto o null
op-value-empty-frame = el ancho y el alto deben ser mayores que 0
op-value-blocks-off-grid = la diapositiva dispone los slots de flujo y una cuadrícula los oculta; mueve primero cada elemento a un slot libre
op-value-outside-grid = la celda está fuera de la cuadrícula
op-value-not-tokens = se espera un objeto o null
op-value-not-a-slot = este parámetro no es un slot
op-value-out-of-bounds = el número está fuera del rango permitido
op-value-unreadable = el valor no tiene la forma esperada
op-value-valign = se espera top, middle o bottom
op-value-weight = se espera un número entero de 100 a 900
op-value-path = el trazado se compone de comandos M, L, C, Q y Z seguidos de sus números, empezando por M
knowledge-path-empty = la ruta está vacía
knowledge-path-not-absolute = la ruta debe empezar por /
knowledge-path-bad-segment = un segmento está vacío, termina en punto o usa un carácter distinto de a-z, 0-9, punto, guion bajo y guion
knowledge-path-dot-segment = un segmento no puede empezar por un punto
knowledge-path-reserved = un segmento es un nombre reservado del sistema
knowledge-path-too-deep = la ruta tiene demasiados segmentos
knowledge-path-too-long = la ruta es demasiado larga
knowledge-path-not-markdown = el nombre del archivo debe terminar en .md
knowledge-frontmatter-missing = el archivo debe empezar con un bloque de cabecera delimitado por ---
knowledge-frontmatter-unterminated = el bloque de cabecera no tiene el --- de cierre
knowledge-frontmatter-too-large = el bloque de cabecera es demasiado grande
knowledge-frontmatter-not-yaml = la cabecera no es YAML válido
knowledge-frontmatter-not-mapping = la cabecera debe ser un mapa con claves de texto
knowledge-frontmatter-duplicate-key = la clave "{ $key }" aparece dos veces en la cabecera
knowledge-frontmatter-alias = la cabecera no puede usar anclas ni alias de YAML
knowledge-frontmatter-tag = la cabecera no puede usar etiquetas de YAML
knowledge-frontmatter-too-deep = la cabecera tiene un anidamiento demasiado profundo
knowledge-frontmatter-after-document-end = la cabecera tiene texto después del fin de documento YAML ...
knowledge-frontmatter-flow-mapping = la cabecera debe ser un único mapeo en bloque, una clave por línea, sin fin `...`
knowledge-frontmatter-type-missing = la cabecera necesita un tipo no vacío
knowledge-frontmatter-bad-timestamp = el valor "{ $key }" de la cabecera debe ser una fecha y hora RFC 3339 con desfase horario
knowledge-frontmatter-not-allowed = la clave "{ $key }" no está permitida en la cabecera de este archivo
knowledge-reason-not-found = no hay ningún archivo en esta ruta
knowledge-reason-exists = ya existe un archivo en esta ruta
knowledge-reason-id-missing = un archivo nuevo necesita un identificador
knowledge-reason-id-invalid = el identificador de un archivo son 32 dígitos hexadecimales en minúscula
knowledge-reason-id-taken = otro archivo ya tiene este identificador
knowledge-reason-id-mismatch = el archivo de esta ruta tiene otro identificador
knowledge-reason-edit-empty-old = el texto que se va a reemplazar no puede estar vacío
knowledge-reason-edit-no-match = el texto que se va a reemplazar no está en el archivo
knowledge-reason-edit-ambiguous = el texto que se va a reemplazar aparece más de una vez en el archivo
knowledge-reason-too-many-files = el paquete tiene demasiados archivos
knowledge-reason-file-too-large = el archivo es demasiado grande
knowledge-reason-total-too-large = el paquete es demasiado grande
knowledge-reason-over-limit = la base de conocimiento supera sus límites: solo eliminar archivos la devuelve por debajo
knowledge-no-text-layer = este PDF no tiene capa de texto (es un escaneo): expórtalo con texto o pega su texto
knowledge-legacy-format = este formato antiguo de Office no se puede leer: guárdalo como .pptx, .docx o .xlsx
knowledge-document-encrypted = este documento está protegido con contraseña: guarda una copia sin protección
knowledge-unsupported-document = este tipo de documento no se puede importar: PDF, DOCX, PPTX, XLSX, ODS, Markdown o texto
knowledge-document-damaged = este documento está dañado y no se puede leer
knowledge-document-type-mismatch = el contenido de este archivo no coincide con su nombre
knowledge-document-too-large = este documento es demasiado grande para importarlo
op-knowledge = Archivo de conocimiento { $path }: { $reason }
op-unknown-widget = Widget desconocido: { $subject }
op-unknown-namespace = Esta presentación no tiene el paquete { $pack }.
op-pack-required = El paquete { $pack } lo necesita { $by }; quita ese primero.
op-pack-in-use = El paquete { $pack } todavía lo usa { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}.
op-pack-requirement-missing = El paquete { $pack } necesita { $required }, que esta presentación no tiene.
op-base-required = Toda presentación conserva el paquete de widgets base.
op-pack-kind-conflict = Esta presentación ya tiene un paquete { $pack } del otro tipo (widgets o diseños).
op-theme-cycle = Los temas se extienden entre sí en un bucle: { $chain }.
op-theme-closure = Los temas fijados en esta presentación no son exactamente su tema y sus padres ({ $namespace }).
op-unknown-param = Parámetro desconocido: { $subject }
op-param-type-because = Valor no válido para { $subject }: { $reason }
op-param-shape-text = { $nullable ->
    [yes] se espera un texto o null
   *[no] se espera un texto
}
op-param-shape-choice = { $nullable ->
    [yes] se espera uno de sus valores o null
   *[no] se espera uno de sus valores
}
op-param-shape-paragraphs = { $nullable ->
    [yes] se espera una lista de párrafos o null
   *[no] se espera una lista de párrafos
}
op-param-shape-elements = { $nullable ->
    [yes] se espera una lista de elementos o null
   *[no] se espera una lista de elementos
}
op-param-shape-flag = { $nullable ->
    [yes] se espera un booleano o null
   *[no] se espera un booleano
}
op-param-shape-number = { $nullable ->
    [yes] se espera un número o null
   *[no] se espera un número
}
op-param-shape-bounded-number = { $nullable ->
    [yes] se espera un número dentro de sus límites o null
   *[no] se espera un número dentro de sus límites
}
op-param-shape-grid = { $nullable ->
    [yes] se espera una cuadrícula o null
   *[no] se espera una cuadrícula
}
op-param-shape-chart-option = { $nullable ->
    [yes] se espera una opción de gráfico o null
   *[no] se espera una opción de gráfico
}
op-param-shape-table-option = { $nullable ->
    [yes] se espera una opción de tabla o null
   *[no] se espera una opción de tabla
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] se espera una opción de gráfico o de tabla o null
   *[no] se espera una opción de gráfico o de tabla
}
op-param-shape-items = { $nullable ->
    [yes] se espera una lista de ítems o null
   *[no] se espera una lista de ítems
}
op-param-shape-list = { $nullable ->
    [yes] se espera una lista o null
   *[no] se espera una lista
}
op-param-shape-add-element-only = { $nullable ->
    [yes] los elementos se añaden con add_element, o null
   *[no] los elementos se añaden con add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] el valor se da con set_param, o null
   *[no] el valor se da con set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] se espera un trazado de forma (un objeto con d) o null
   *[no] se espera un trazado de forma (un objeto con d)
}
op-item-not-found = No existe el ítem de lista { $subject }
op-list-full = La lista { $subject } está llena (máximo { $max ->
   [one] { $max } ítem
  *[other] { $max } ítems
})
op-list-minimum = La lista { $subject } necesita al menos { $min ->
   [one] { $min } ítem
  *[other] { $min } ítems
}
op-list-cell-too-long = Una celda de la lista { $subject } es demasiado larga (columna { $column })
op-list-id-too-long = Un identificador de ítem de la lista { $subject } es demasiado largo
op-list-too-many-items = La lista { $subject } tiene demasiados ítems (máximo { $max })
op-list-too-many-fields = Los ítems de la lista { $subject } tienen demasiados campos (máximo { $max })
op-list-field-name-invalid = Un ítem de la lista { $subject } tiene un nombre de campo no válido
op-slot-rejects = { $subject } no se acepta aquí
op-wrong-category = { $subject } no se puede usar aquí
op-choice-out-of-range = Valor no permitido para { $subject }
transaction-refused = Operación { $index } rechazada: { $reason }

sources-unreadable = Fuentes ilegibles
deck-inline-data = El elemento { $element } guarda sus datos dentro de sus opciones: este archivo de deck no tiene el formato actual
sources-not-sources = Esto no es un archivo de fuentes de Oku Slides
sources-unsupported-version = Estas fuentes se crearon con una versión más reciente de Oku Slides: actualice la app para abrirlas
sources-bad-name = Nombre de archivo rechazado en las fuentes
sources-missing-deck = Falta la presentación en las fuentes
sources-too-large = Las fuentes de este archivo son demasiado grandes para abrirlas
sources-too-deep = Esta presentación anida elementos a demasiada profundidad
sources-base-refused = Un archivo de datos de esta presentación está dañado o no se pudo guardar

issue-empty-slide-id = identificador de diapositiva vacío
issue-duplicate-slide-id = identificador de diapositiva duplicado
issue-duplicate-element-id = identificador de elemento duplicado
issue-empty-element-id = identificador vacío
issue-cell-outside-grid = celda fuera de la cuadrícula
issue-empty-frame = marco de tamaño cero
issue-free-without-frame = elemento libre sin marco
issue-unknown-widget = widget desconocido: { $kind }
issue-wrong-category = { $kind } no se puede usar aquí
issue-unknown-param = parámetro desconocido: { $param }
issue-param-type = valor no válido para { $param }
issue-choice-out-of-range = valor no permitido para { $param }
issue-slot-rejects = { $kind } no se acepta aquí
issue-placed-in-flow = elemento colocado con un marco en una lista maquetada
issue-unknown-bind = { $param } está vinculado a un ajuste del deck desconocido
issue-slot-too-deep = los elementos están anidados demasiado profundamente
issue-invalid-style = valor de estilo no válido: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = recurso ausente: { $asset }
issue-pack-version-mismatch = versión de paquete alterada descartada: { $version }
issue-pack-version-missing = versión de paquete ausente de las fuentes: { $version }
issue-pack-pin-mismatch = El paquete incrustado { $pack } no coincide con lo que espera la presentación.
issue-pack-tokens-invalid = El paquete incrustado { $pack } tiene un token de componente no válido: { $reason }
issue-pack-kind-mismatch = El paquete incrustado { $pack } no es del tipo que espera la presentación (widgets o diseños).
issue-pack-kind-conflict = El espacio de nombres { $pack } está fijado a la vez como paquete de widgets y como paquete de diseños: solo uno puede usarse.
issue-pack-requirement-missing = El paquete { $pack } necesita { $required }, que esta presentación no tiene.
issue-theme-version-mismatch = versión de tema alterada descartada: { $version }
issue-theme-version-missing = versión de tema ausente de las fuentes: { $version }
issue-theme-pin-mismatch = El tema incrustado { $namespace } no coincide con lo que espera la presentación.
issue-theme-closure = Los temas fijados en esta presentación no son exactamente su tema y sus padres ({ $namespace }).
issue-usage-line-invalid = línea { $line } del registro de uso ilegible, descartada
issue-usage-line-forged = turno de uso { $turn } registrado dos veces con contenido distinto, uno descartado
issue-usage-too-large = registro de uso demasiado grande, descartado
issue-usage-unreadable = registro de uso ilegible, descartado
issue-usage-lines-dropped = { $count ->
    [one] { $count } línea más del registro de uso descartada
   *[other] { $count } líneas más del registro de uso descartadas
}
usage-range-bad-date = «{ $date }» no es una fecha: use AAAA-MM-DD.
usage-range-reversed = La fecha de inicio { $since } es posterior a la fecha de fin { $until }.
pack-token-entry-invalid = Token de componente «{ $path }» no válido en el manifiesto del paquete.
pack-manifest-json = No se puede leer el manifiesto del paquete: { $reason }
pack-manifest-order = El orden de los elementos del pack no es válido en «{ $name }».
pack-manifest-data-count = El paquete contiene { $count ->
    [one] { $count } dato
   *[other] { $count } datos
}, como máximo { $max }.
pack-manifest-data-base = Los datos «{ $data }» del paquete remiten a un archivo externo; los datos de un paquete contienen sus propias celdas.
pack-manifest-data-cells = Los datos del paquete contienen { $count ->
    [one] { $count } celda
   *[other] { $count } celdas
}, como máximo { $max }.
issue-unsupported-link = enlace no admitido: { $link }
issue-highlight-zero = los colores de resaltado se numeran desde 1
-figure-advice = para una palabra o un puesto, use un título con texto, tarjetas o una comparación
issue-key-figure-not-number = Cifra clave { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (tabla de datos: { $item } / { $column })
   *[param] { $param }
  }: «{ $value }» no es un número; { -figure-advice }
issue-key-figure-not-number-more = Cifra clave { $param }: { $count ->
    [one] { $count } valor más no es un número, sin listar
   *[other] { $count } valores más no son números, sin listar
}
issue-unreadable-element = elemento ilegible, apartado
issue-slot-repaired = elemento sin slot conocido, colocado en { $slot }
issue-unreadable-item = ítem de lista ilegible, apartado
issue-unreadable-row = fila de tabla ilegible, apartada
issue-data-truncated = datos «{ $data }» demasiado grandes, truncados al leer y conservados en solo lectura
issue-data-name-taken = el nombre de datos «{ $data }» ya está en uso
issue-data-cell-type = datos «{ $data }»: la columna «{ $column }» contiene valores que no son de tipo { $type }
issue-data-too-many = demasiados datos en la presentación ({ $count }); no leídos: { $dropped }
issue-data-base-missing = datos «{ $data }»: falta su archivo base, conservados en solo lectura
issue-data-edits-lost = datos «{ $data }»: se perdieron en la fusión cambios hechos a una tabla reemplazada
issue-data-inline-dropped = Elemento { $element }: una versión anterior guardó los datos de su gráfico o tabla dentro de sus opciones; se han eliminado
issue-data-kind-unknown = datos «{ $data }»: tipo desconocido «{ $kind }», quizá de una versión más reciente; no leídos
issue-data-query-cycle = datos «{ $data }»: su consulta se lee a sí misma, directamente o a través de otras consultas; no calculados
issue-data-query-missing-input = datos «{ $data }»: su consulta lee «{ $input }», que no está en la presentación; no calculados
issue-data-query-invalid = datos «{ $data }»: su consulta no es válida ({ $reason }); no calculados
issue-data-query-failed = datos «{ $data }»: su consulta falló ({ $reason }); sin resultado
issue-more = otros problemas no mostrados: { $count }
op-data-deck-full = Los datos de la presentación superarían su límite: como máximo { $max } { $what ->
    [row-ids] identificadores de fila
    [overlay] celdas modificadas
    [text] bytes de texto
   *[data] datos
}
op-data-missing = Datos «{ $data }» no encontrados
op-data-name-taken = El nombre de datos «{ $name }» ya está en uso
op-data-column-in-use = La columna «{ $column }» la muestran { $views }; vincúlalos primero a otras columnas (bind_data con columns)
op-data-in-use = Estos datos los muestran { $views }{ $more ->
    [0] {""}
    [one] {" "}y { $more } vista más
   *[other] {" "}y { $more } vistas más
}; elimínalas o vincúlalas primero a otros datos
op-data-column-missing = Los datos «{ $data }» no tienen la columna «{ $column }»
op-data-not-view = El parámetro «{ $param }» no puede mostrar datos: solo una opción de gráfico o de tabla, o una lista, puede
op-data-list-nested = La columna «{ $column }» de la lista es a su vez una lista: una lista con una lista anidada no puede mostrar datos y se sigue editando en su sitio
op-data-list-column = Los datos no tienen una columna «{ $column }» de un tipo adecuado (se espera: { $expected ->
    [text-or-date] texto o fechas
    [bool] verdadero o falso
    [number] números
   *[text] texto
})
op-data-list-inline = La lista «{ $param }» no admite elementos en línea: vincúlala a unos datos y edítala con edit_list
op-data-list-too-large = La lista en línea supera { $max } elementos
op-data-truncated = Los datos «{ $data }» se truncaron al leerse y son de solo lectura; reemplaza toda su tabla para editarlos
op-data-rebind = El elemento { $subject } ya muestra otros datos; usa bind_data para cambiarlos
op-data-internal = Un lote no puede fijar la base ni la capa de cambios de una tabla
op-data-batch-too-large = El lote es demasiado grande: número de celdas { $count }, como máximo { $max }
op-data-inline = El elemento { $subject } lleva sus datos dentro de sus opciones; añádelos como datos del deck con add_data y vincúlalos con bind_data
op-data-derived = los datos «{ $data }» se derivan de una consulta: edita su consulta, no sus filas
op-data-source = Unos datos llevan una tabla o una consulta (sql), exactamente una de las dos
op-data-cycle = Los datos «{ $data }» se volverían a leer a sí mismos a través de sus consultas; elimina el bucle
op-data-unknown-input = La consulta lee «{ $name }», que no son datos de la presentación
op-data-not-query = Los datos «{ $data }» no son una consulta; edita su tabla con edit_data
op-data-read-by-queries = Estos datos los leen las consultas { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}y los muestran { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}y { $more } más
}; edítalos o elimínalos primero
op-data-rename-captured = La consulta de «{ $reader }» ya llama «{ $name }» a una de sus propias tablas; cambia el nombre de esa tabla en su consulta (set_query) o elige otro nombre
op-data-name-ambiguous = Varios datos se llaman «{ $name }» y hay consultas que leen ese nombre sin que se sepa cuál; edita primero esas consultas (set_query)
rich-markdown-invalid = Texto enriquecido no válido: { $reason ->
    [link] una dirección de enlace se escribe codificada (%20, %28, %29, %5C, %3C)
    [highlight] el color de un resaltado es un número de 0 a 255
   *[size] el texto es demasiado largo
}
issue-tag-malformed = etiqueta { $tag } ilegible, apartada
issue-tag-unreadable = la etiqueta { $tag } designa una versión que esta copia del deck no tiene
issue-tag-duplicate = varias etiquetas se llaman «{ $tag }»
issue-tags-dropped = etiquetas descartadas sin leer: { $count }
op-not-a-figure = Cifra clave { $subject }: «{ $value }» no es un número; { -figure-advice }
op-tag-name = Un nombre de etiqueta tiene de 1 a 100 caracteres, sin caracteres de control
op-tag-duplicate = Ya hay una etiqueta llamada «{ $name }»; elija otro nombre
op-tag-too-many = La presentación ya tiene { $max } etiquetas, el máximo; elimine una primero (remove_tag)
op-tag-not-alone = tag_version debe ser la única op de su lote
op-tag-in-use = La etiqueta «{ $tag }» la leen las consultas { $data }{ $more ->
    [0] {""}
   *[other] {" "}y { $more } más
}; edítelas primero (set_query)
op-tag-stamp-external = Una op tag_version no puede dar su sello; lo pone la aplicación
op-tag-unstamped = Esta op tag_version no la preparó la aplicación, así que no tiene sello
op-tag-too-large = El historial de la presentación es demasiado grande para etiquetarlo
op-tag-missing = La presentación no tiene la etiqueta «{ $tag }»
op-data-query-unknown-tag = La consulta lee en la etiqueta «{ $tag }», que ninguna etiqueta de la presentación tiene
op-data-query-ambiguous-tag = La consulta lee en la etiqueta «{ $tag }», y varias etiquetas tienen ese nombre
op-data-query-no-previous = La consulta lee en PREVIOUS, pero la presentación aún no tiene etiquetas
issue-data-query-unknown-tag = datos «{ $data }»: su consulta lee en la etiqueta «{ $tag }», que falta en la presentación; no calculados
issue-data-query-ambiguous-tag = datos «{ $data }»: su consulta lee en la etiqueta «{ $tag }», que tienen varias etiquetas; no calculados
issue-data-query-no-previous = datos «{ $data }»: su consulta lee en PREVIOUS, pero la presentación no tiene etiquetas; no calculados
issue-unreadable-slide = diapositiva ilegible, apartada
issue-unreadable-field = campo { $field } del deck ilegible, restablecido
issue-knowledge-unreadable = entrada de conocimiento { $id } ilegible, apartada
issue-knowledge-entries-dropped = entradas de conocimiento descartadas sin leer: { $count } ({ $cause ->
        [files] demasiados archivos para leer
        [file-bytes] archivo demasiado grande para leer
        [total-bytes] conjunto demasiado grande para leer
       *[unreadable] más entradas ilegibles
    })
issue-knowledge-over-limit = colección de conocimiento por encima de un límite: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (archivos afectados: { $count }, el primero { $id }); se conservan todos los archivos; solo eliminar archivos devuelve el paquete por debajo del límite (hasta entonces se rechazan escrituras y ediciones)
issue-knowledge-path-invalid = archivo de conocimiento { $id } movido a /recovered: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = varios archivos de conocimiento estaban en { $path }: los demás se renombraron
issue-knowledge-invalid = archivo de conocimiento { $path } no válido: { $reason ->
        [knowledge-frontmatter-missing] { knowledge-frontmatter-missing }
        [knowledge-frontmatter-unterminated] { knowledge-frontmatter-unterminated }
        [knowledge-frontmatter-too-large] { knowledge-frontmatter-too-large }
        [knowledge-frontmatter-not-yaml] { knowledge-frontmatter-not-yaml }
        [knowledge-frontmatter-not-mapping] { knowledge-frontmatter-not-mapping }
        [knowledge-frontmatter-duplicate-key] { knowledge-frontmatter-duplicate-key }
        [knowledge-frontmatter-alias] { knowledge-frontmatter-alias }
        [knowledge-frontmatter-tag] { knowledge-frontmatter-tag }
        [knowledge-frontmatter-too-deep] { knowledge-frontmatter-too-deep }
        [knowledge-frontmatter-after-document-end] { knowledge-frontmatter-after-document-end }
        [knowledge-frontmatter-flow-mapping] { knowledge-frontmatter-flow-mapping }
        [knowledge-frontmatter-type-missing] { knowledge-frontmatter-type-missing }
        [knowledge-frontmatter-bad-timestamp] { knowledge-frontmatter-bad-timestamp }
       *[knowledge-frontmatter-not-allowed] { knowledge-frontmatter-not-allowed }
    }
issue-knowledge-link-broken = el archivo de conocimiento { $path } enlaza a { $target }, que no está en el paquete{ $reason ->
        [not-image] {" "}(no es una imagen)
        [asset-missing] {" "}(recurso ausente del deck)
       *[missing] {""}
    }
op-invalid-chart = Gráfico { $subject }: { $reason }
op-invalid-table = Tabla { $subject }: { $reason }

replica-corrupted = El historial de la presentación en este archivo está dañado
replica-too-large = El historial de la presentación en este archivo es demasiado grande para abrirlo
replica-write = No se pudo actualizar el historial de la presentación
replica-unrelated = Estas dos presentaciones no tienen un origen común
replica-unsupported-version = Esta presentación usa un formato de deck que esta versión de Oku Slides no puede leer
replica-newer-version = Esta presentación se creó con una versión más reciente de Oku Slides: actualice la app para abrirla.
replica-too-deep = No se puede guardar esta presentación: hay elementos eliminados anidados a demasiada profundidad en su historial. Deshaga sus últimos movimientos y vuelva a guardar.

widget-unreadable = No se pudieron leer las declaraciones de widgets
widget-fault-empty-name = Widget { $widget }: un widget o parámetro no tiene nombre
widget-fault-duplicate-widget = El widget { $widget } está declarado dos veces
widget-fault-duplicate-param = El widget { $widget } declara el mismo parámetro dos veces
widget-fault-empty-choice = Widget { $widget }: una opción no tiene valores
widget-fault-default-not-in-choice = Widget { $widget }: el valor predeterminado de una opción no está entre sus valores
widget-fault-default-wrong-type = Widget { $widget }: un valor predeterminado no coincide con el tipo de su parámetro
widget-fault-bind-not-plain = Widget { $widget }: solo los parámetros de texto simple pueden vincularse a la presentación
widget-fault-unknown-slot-kind = Widget { $widget }: un slot acepta un widget de elemento desconocido
widget-fault-empty-list = Widget { $widget }: una lista necesita al menos una columna
widget-fault-column-type = Widget { $widget }: una columna de lista puede ser plain, rich, number, flag, choice o asset (o una p.list anidada, un nivel); para contenido libre por ítem, usa p.slot con un widget hijo
widget-fault-reserved-name = Widget { $widget }: nombre reservado: id, kind o un nombre que contenga /
widget-fault-list-bounds = Widget { $widget }: el máximo de una lista está por debajo de su mínimo
widget-fault-list-default-too-large = Widget { $widget }: el valor predeterminado de una lista supera los límites de tamaño de las listas
widget-fault-list-depth = Widget { $widget }: una lista anidada no puede contener una columna de lista; las listas solo se anidan un nivel
widget-fault-list-default-below-min = Widget { $widget }: el valor predeterminado de una lista anidada tiene menos elementos que su mínimo
widget-fault-slide-sizing = Widget { $widget } es una diapositiva: solo los widgets de elemento declaran grow o typography
widget-fault-pack-category = El widget { $widget } no corresponde a su pack: los packs de layouts contienen widgets de diapositiva y los packs de widgets, widgets de elemento
widget-fault-unqualified = El widget { $widget } no tiene espacio de nombres de pack
widget-fault-too-long = Widget { $widget }: un nombre, una etiqueta, un valor, una descripción o una lista supera su límite
widget-fault-figure-not-plain = Widget { $widget }: solo un parámetro de texto simple sin vincular, de primer nivel o columna de una lista no anidada, puede ser una cifra clave
widget-fault-figure-default = Widget { $widget }: el valor predeterminado de una cifra clave debe ser un número
issue-empty-item-id = la lista { $param } tiene un ítem sin identificador
issue-duplicate-item-id = la lista { $param } tiene un identificador de ítem duplicado
issue-invalid-item-id = la lista { $param } tiene un identificador de elemento con una barra
issue-list-bounds = la lista { $param } tiene muy pocos o demasiados ítems
issue-view-truncated = { $element } solo muestra parte de sus datos ({ $what ->
    [rows] filas
   *[columns] columnas
}: { $shown } de { $total })
issue-render-budget = { $element } no se dibuja: las vistas de la presentación leen más datos de los que permite un renderizado
issue-data-missing = { $element } nombra los datos «{ $data }», que no están en la presentación
issue-view-column-missing = { $element } lee la columna «{ $column }», que sus datos no tienen
issue-view-unreadable = { $element } no se dibuja: sus opciones no se pueden leer
issue-chart-row-color-stale = { $element } no se puede dibujar: el rowColors de su serie nombra la fila «{ $id }», que sus datos ya no tienen (claves obsoletas: { $count }); quítelas de rowColors o lea los ids de fila con data_read
issue-list-cut = { $element } solo lista una parte de sus datos (filas: { $shown } de { $rows })
issue-list-cell-invalid = { $element } omite el campo «{ $column }» en { $count ->
    [one] { $count } fila
   *[other] { $count } filas
} (la primera: { $row }): sus celdas no encajan en ese campo
issue-list-pending = { $element } espera a que se lean sus datos: sus elementos aparecerán tras el próximo renderizado
issue-list-inline-kept = La lista «{ $param }» no se pudo convertir en datos: conserva sus propios elementos, mostrados en solo lectura
issue-list-lift-column-kept = La lista «{ $param }» tiene una columna «{ $column }» que su widget ya no tiene: se conserva en sus datos
issue-list-lift-column-text = Lista «{ $param }»: los valores de «{ $column }» que no encajan en el campo se conservaron como texto en «{ $kept }»
issue-list-lift-ids-redrawn = Lista «{ $param }»: { $count ->
    [one] se reemplazó { $count } id de elemento
   *[other] se reemplazaron { $count } ids de elementos
}
op-replica-full = El historial de la presentación casi alcanza { $max } MiB, el máximo para volver a abrirla: quita contenido antes de añadir más.
issue-chart-annotation-stale = { $element } no se puede dibujar: las anotaciones de su serie nombran la fila «{ $id }», que sus datos ya no tienen (claves obsoletas: { $count }); quítalas o lee los identificadores de fila con data_read
