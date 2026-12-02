# Interfaz de la app (React). Cargada por ui/src/i18n.ts mediante la solicitud «messages».
ui-loading = Cargando…

## Documento

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · paquete de diseños
   *[other] { $name } · paquete de widgets
}
ui-title-rename = Cambiar el nombre de la presentación
ui-title-field = Título de la presentación
ui-status-unsaved = cambios sin guardar
ui-status-saved = guardado
ui-status-never-saved = aún no guardado
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } diseño
       *[other] { $count } diseños
    }
   *[other] { $count ->
        [one] { $count } widget
       *[other] { $count } widgets
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } diapositiva
   *[other] { $count } diapositivas
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } advertencia
   *[other] { $count } advertencias
}
ui-warnings-more = { $count ->
    [one] { $count } advertencia más
   *[other] { $count } advertencias más
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Presentación: { $text }
ui-confirm-quit-pack = ¿Salir sin guardar el paquete modificado?
ui-confirm-quit-theme = ¿Salir sin guardar el tema modificado?
ui-confirm-quit-read-only-theme = { $theme } no se puede guardar aquí. ¿Cerrar esta pestaña y perder sus cambios?
ui-confirm-update-opener = ¿Actualizar «{ $deck }» a esta versión del paquete «{ $pack }»?
ui-confirm-update-opener-copy = ¿Cambiar «{ $deck }» a la copia «{ $pack }»?
ui-confirm-update-opener-theme = ¿Actualizar «{ $deck }» a esta versión del tema «{ $pack }»?
ui-close-writes-pending = Esta pestaña aún está guardando: ciérrala de nuevo en un momento.
ui-confirm-close-writes-pending = Esta pestaña aún está guardando. ¿Cerrarla de todos modos y perder lo que no se ha guardado?
ui-confirm-close-writes-pending-linked = Esta pestaña aún está guardando, y estas pestañas de paquete se cierran con ella sin guardar: { $tabs }. ¿Cerrarlas de todos modos y perder lo que no se ha guardado?
ui-confirm-close-tab-writes-pending = «{ $tab }» aún está guardando. ¿Cerrarla de todos modos y perder lo que no se ha guardado?
ui-confirm-quit-read-only-pack = { $pack } no se puede guardar aquí. ¿Cerrar esta pestaña y perder sus cambios? Para conservarlos, pide al agente que lo guarde como un paquete nuevo.
ui-confirm-discard-ok = Cerrar sin guardar
ui-confirm-update-ok = Actualizar
ui-confirm-update-later = Ahora no

## Avisos

ui-toast-copied = Copia guardada
ui-toast-field-gone = El campo que editabas ya no existe: se ha perdido lo escrito.
ui-toast-edit-replaced = Este texto cambió mientras lo editabas: tu versión lo ha reemplazado. Deshacer recupera la otra.

## Barra de herramientas

ui-toolbar-undo = Deshacer
ui-toolbar-undo-label = Deshacer: { $label }
ui-toolbar-redo = Rehacer
ui-toolbar-redo-label = Rehacer: { $label }
ui-divider-pile = Ancho de la pila de diapositivas
ui-divider-notes = Ancho del hilo del agente
ui-toolbar-theme = Tema
ui-toolbar-finish = Listo
ui-pack-deck-only = Guardado solo en esta presentación
ui-toolbar-open = Abrir
ui-menu = Menú
ui-menu-new-widget-pack = Nuevo paquete de widgets
ui-menu-new-layout-pack = Nuevo paquete de layouts
ui-menu-new-theme = Nuevo tema
ui-toolbar-add-label = Añadir a la diapositiva
ui-side-packs = Paquetes de la presentación
ui-side-packs-update = Paquetes de la presentación — actualizaciones disponibles
ui-side-panel = Panel lateral
ui-side-fold = Contraer el panel lateral
ui-side-unfold = Expandir el panel lateral
ui-toolbar-history = Mostrar el historial
ui-toolbar-thumbs-show = Mostrar miniaturas
ui-toolbar-thumbs-hide = Ocultar miniaturas
ui-toolbar-remove-slide = Eliminar la diapositiva
ui-toolbar-remove-hint = Diapositiva { $n } · deshaz con ⌘Z

## Etiquetas de deshacer

ui-undo-add-widget = Añadir «{ $name }»
ui-undo-new-slide = Nueva diapositiva: { $name }
ui-undo-move-slide = Mover la diapositiva
ui-undo-remove-slide = Eliminar la diapositiva
ui-undo-remove = Eliminar
ui-undo-paste = Pegar
ui-undo-place-on-grid = Colocar en la cuadrícula
ui-undo-move-on-grid = Mover en la cuadrícula
ui-undo-resize-on-grid = Redimensionar en la cuadrícula
ui-undo-change-anchor = Cambiar el anclaje
ui-undo-move = Mover
ui-undo-resize = Redimensionar
ui-undo-edit-slide = Editar la diapositiva
ui-undo-rename-pack = Cambiar el nombre del paquete
ui-undo-rename-deck = Cambiar el nombre de la presentación

## Pila de diapositivas

ui-pile-slides = Diapositivas
ui-pile-layouts = Diseños
ui-pile-add-slide = Nueva diapositiva
ui-pile-drag-hint = Arrastra para mover · ⌥↑ ⌥↓
ui-slide-alt = Diapositiva { $n }

## Escenario

ui-stage-rendering = Generando…
ui-stage-elements = Elementos de la diapositiva
ui-stage-fields = Campos de la diapositiva
ui-stage-edit-text = Editar el texto
ui-stage-hint-plain = Intro o Tab para pasar al siguiente · Esc para cancelar
ui-stage-hint-rich = Tab para pasar al siguiente · ⌘ Intro para confirmar · «- » para una viñeta · «# » para un título · ⌘B negrita, ⌘I cursiva, ⌘K enlace
ui-field = { $kind ->
    [title] Título
    [subtitle] Subtítulo
    [kicker] Antetítulo
    [text] Texto
    [body] Cuerpo
    [author] Autor
    [date] Fecha
    [organization] Organización
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Texto
    [card] Tarjeta
    [image] Imagen
    [shape] Forma
    [chart] Gráfico
    [table] Tabla
    [stack] Pila
   *[other] { $kind }
}
ui-grid-cell = col. { $cols } · fila { $rows }
ui-ghost-zone = Zona

## Notas de la diapositiva

ui-notes = Herramientas de la diapositiva
ui-stepper-less = { $label }: uno menos
ui-stepper-more = { $label }: uno más
ui-list-item = ítem
ui-list-add = Añadir { $item }
ui-list-remove = Quitar { $item }
ui-list-move = Mover { $item }
ui-list-full = La lista está llena ({ $max })
ui-list-data-header = Datos de la lista
ui-list-data-shared = Compartidos por { $count ->
    [one] { $count } vista
   *[other] { $count } vistas
}
ui-list-data-bind = Datos
ui-list-data-read-only = De una consulta: solo lectura
ui-list-cell-refused = Este valor no encaja en este campo, así que la diapositiva no muestra nada aquí. Edítalo para corregirlo.
ui-list-cell-refused-query = Este valor no encaja en este campo, así que la diapositiva no muestra nada aquí. Lo decide la consulta.
ui-list-cell-refused-unread = Este valor no encaja en este campo y es demasiado largo para mostrarlo aquí.
ui-list-cell-refused-empty = (valor rechazado)
ui-list-cell-refused-asset = Este archivo no encaja en este campo, así que la diapositiva no muestra nada aquí.
ui-list-cells-refused-more = { $count ->
    [one] { $count } celda más no encaja
   *[other] { $count } celdas más no encajan
}
ui-undo-list-move = Mover { $item }
ui-agent-color-other = Otro color
ui-agent-thread = Agente
ui-agent-new-conversation = Nueva conversación
ui-agent-undo-turn = Deshacer este turno
ui-agent-detach = Abrir el agente en una ventana aparte
ui-agent-attach = Devolver el agente a la ventana principal
ui-agent-window-empty = No hay agente para esta pestaña
ui-agent-kept-in-draft = Nada donde escribir: texto guardado en el borrador
ui-agent-panel-missing = El agente no está listo: texto guardado en el borrador
ui-agent-md-table = Tabla desplazable
ui-draft = Borrador
ui-draft-send = Enviar al agente
ui-draft-send-title = Enviar al agente (⌘↩)
ui-draft-discard = Descartar
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Adjuntos
ui-draft-remove-image = Quitar esta imagen
ui-attachment-remove = Quitar { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } está vacío.
ui-attach-too-large = { $name } supera el límite de { NUMBER($mb) } MB.
ui-attach-too-many-images = El borrador ya contiene todas las imágenes que admite ({ $max }).
ui-attach-too-many-documents = El borrador ya contiene todos los documentos que admite ({ $max }).
ui-attach-not-ready = Los adjuntos aún no están listos: vuelve a intentarlo en un momento.
ui-attach-too-many-files = Demasiados archivos a la vez: el límite es { $max }.
ui-image-drop-insecure = Esta página no puede colocar imágenes: ábrala en la aplicación o desde una dirección local.
ui-image-drop-too-large = Juntas, estas imágenes superan el límite de { NUMBER($mb) } MB.
ui-image-drop-no-room = Esta diapositiva no tiene espacio para una imagen.
ui-image-drop-not-image = Solo se pueden soltar imágenes PNG, JPEG, GIF y WebP en una diapositiva.
ui-image-drop-shrunk = { $count ->
    [one] Se redujo una imagen para que cumpla el límite de tamaño.
   *[other] Se redujeron { $count } imágenes para que cumplan el límite de tamaño.
}
ui-image-drop-animated = { $name } es animada y supera el límite de { NUMBER($mb) } MB: al reducirla solo se conservaría su primer fotograma.
ui-image-drop-unreadable = { $name } no se puede leer como imagen.
ui-attach-files = Adjuntar archivos
ui-draft-send-needs-text = Diga qué hacer con ella
ui-agent-state-idle = Agente
ui-agent-state-starting = El agente se está iniciando…
ui-agent-state-working = El agente está trabajando…
ui-agent-dock = En curso
ui-agent-jump = ↓ Turno actual
ui-agent-tool-input = Argumentos
ui-agent-tool-output = Resultado
ui-agent-sheet = Pregunta del agente
ui-agent-sheet-keys = 1–4 elegir · Intro confirmar · E retocar · Esc cancelar
ui-agent-variants = Variantes
ui-agent-drawer-keys = Clic o 1–4 · Esc cierra
ui-agent-confirm = Confirmación del agente

## Dictado

ui-dictation = Dictado
ui-dictation-start = Dictar
ui-dictation-start-title = Dictar (⌘D)
ui-dictation-type = Escribir al agente
ui-dictation-type-title = Escribir al agente (⌘K)
ui-dictation-agent-stop = Detener el agente (⌘⇧D o Esc)
ui-dictation-agent-working = El agente está trabajando…
ui-dictation-agent-working-hint = ⌘⇧D o Esc lo detiene
ui-dictation-finish = Terminar el dictado
ui-dictation-finish-title = Terminar (⌘D)
ui-dictation-finish-send-title = Terminar y enviar (⌘D)
ui-dictation-cancel = Cancelar
ui-dictation-preparing = Preparando el dictado…
ui-dictation-heard-nothing = No se oyó nada: habla un poco más cerca del micrófono
ui-dictation-to-cursor = en el cursor
ui-dictation-to-draft = en el borrador
ui-dictation-downloading = Descargando el modelo { $name }
ui-dictation-download-progress = { $percent } % · { $received } de { $total } · solo una vez
ui-dictation-listening = Escuchando · { $time }
ui-dictation-transcribing = Transcribiendo la última frase…
ui-dictation-stop-in = Se detiene en { $duration }
ui-dictation-speak = Habla, el texto aparece aquí…
ui-dictation-auto-stop = se detiene tras { $duration } de silencio
ui-dictation-to-download = { $size } para descargar
ui-dictation-settings = Ajustes
ui-dictation-language-auto = Detección automática
ui-dictation-model-unavailable = Idioma no compatible
ui-dictation-api-key-missing = { $var } no está definida
ui-hands-free-on = Escucha manos libres activa
ui-hands-free-pause = Pausar o reanudar la escucha manos libres (⌘D)
ui-hands-free-paused = Manos libres en pausa
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Selector de plantillas

ui-picker-new-slide = Nueva diapositiva
ui-picker-set-mine = { $name } · mías
ui-picker-set-received = { $name } · recibidas
ui-picker-keys = ← → para explorar · Intro para añadir · Esc para cerrar
ui-picker-close = Cerrar
ui-picker-list = Diseños
ui-widget-picker-filter = Filtrar por nombre, etiqueta o descripción
ui-widget-picker-empty = Ningún widget coincide con «{ $query }».
ui-widget-picker-list = Widgets
ui-widget-picker-keys = Flechas para recorrer · Intro para añadir · Esc para cerrar

## Gráfico

ui-chart-panel = Gráfico
ui-chart-kinds = Tipo de gráfico
ui-chart-kind = { $kind ->
    [line] Líneas
    [pie] Circular
    [scatter] Dispersión
    [radar] Radar
    [waterfall] Cascada
   *[bar] Barras
}
ui-chart-no-data = Este gráfico no tiene tabla de datos.
ui-chart-options = Opciones del gráfico
ui-chart-stack = Apilado
ui-chart-waterfall-hint = Marque Total para una barra de total.
ui-chart-waterfall-hint-colors = Elija el color de una barra al final de su fila.
ui-chart-colors = Colores de las series
ui-chart-color-of = Color de { $name }
ui-chart-color-auto = Automático
ui-chart-color-pick = Color { $n }
ui-chart-row-color-header = Color de la barra
ui-chart-row-color-of = Color de la barra de la fila { $row }
ui-chart-column-name = Nombre de la columna { $col }
ui-chart-remove-column = Eliminar la columna
ui-chart-cell = Fila { $row }, columna { $col }
ui-chart-remove-row = Eliminar la fila
ui-chart-add-row = Fila
ui-chart-add-column = Columna
ui-chart-series = Serie { $n }

## Tabla

ui-table-panel = Tabla
ui-table-options = Opciones de la tabla
ui-table-header-row = Fila de encabezado
ui-table-header-column = Primera columna como encabezado
ui-table-striped = Filas alternas
ui-table-alignment = Alineación de las columnas
ui-table-align-of = Alineación de { $name }
ui-table-align = { $align ->
    [start] Inicio
    [center] Centro
    [end] Fin
   *[auto] Automática
}
ui-table-column = Columna { $n }
ui-table-no-data = Esta tabla no tiene datos.
ui-show-as = Mostrar como
ui-show-as-table = Mostrar como tabla
ui-show-as-chart = Mostrar como gráfico

## Archivos

ui-file-open-prompt = Ruta del archivo que abrir (.oku-slides.pdf, .json o .pptx)
ui-file-filter-presentations = Presentaciones
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Guardar como (ruta completa)

## Pestañas

ui-tabs = Presentaciones abiertas
ui-tab-new = Nueva pestaña
ui-tab-close = Cerrar pestaña
ui-tab-unsaved = Cambios sin guardar
ui-tab-kind-pack = { $title }, paquete{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, tema{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Tema
ui-preview-theme = Tema de vista previa
ui-preview-label = Vista previa:
ui-preview-span = Casilla de vista previa
ui-preview-span-full = Ancho completo
ui-preview-span-half = Mitad
ui-preview-span-third = Tercio
ui-tab-move-new-window = Mover a una ventana nueva
ui-tab-move-to = Mover a la ventana { $n }
ui-tab-close-others = Cerrar las demás pestañas
ui-close-cancel = Cancelar
ui-disk-replaced-question = { $file } fue reemplazado en el disco por otra presentación.
ui-disk-replaced-overwrite = Sobrescribir
ui-disk-replaced-save-as = Guardar como…
ui-same-deck-question = { $file } es una versión de la presentación abierta en la pestaña «{ $title }».
ui-same-deck-merge = Fusionar en esa pestaña
ui-same-deck-apart = Abrir por separado
ui-history = Historial
ui-history-version = Versión del { $date }
ui-history-restore = Restaurar
ui-history-close = Cerrar el historial
ui-history-anonymous = Anónimo
ui-history-slider = Versiones de la presentación
ui-history-removed-since = eliminada desde entonces
ui-history-changed-since = modificada desde entonces
ui-history-added-since = diapositivas añadidas desde entonces: { $count }
ui-help = Ayuda
ui-help-caption = Diapositiva { $index } de { $count } · solo lectura
ui-slide-previous = Diapositiva anterior
ui-slide-next = Diapositiva siguiente
ui-present = Presentación
ui-present-slide = Diapositiva { $index } de { $count }
ui-present-screen = Presentar a pantalla completa
ui-help-close = Cerrar la ayuda
ui-help-search = Buscar en la ayuda
ui-help-search-placeholder = Buscar…
ui-help-search-empty = Sin resultados
ui-help-search-count = { $count ->
    [one] 1 resultado
   *[other] { $count } resultados
}
ui-widgets-common = Común
ui-widgets-new = Nuevo widget
ui-widgets-name = Nombre del widget (minúsculas, cifras y guiones)
ui-layouts-name = Nombre del diseño (minúsculas, cifras y guiones)
ui-widgets-name-taken = Este nombre ya está en uso
ui-widgets-name-letter = El nombre debe empezar por una letra
ui-widgets-empty = Este paquete aún no tiene widgets.
ui-layouts-new = Nuevo diseño
ui-layouts-empty = Este paquete aún no tiene diseños.
ui-confirm-delete-ok = Eliminar
ui-widgets-preview = Vista previa del widget
ui-widgets-no-preview = Sin vista previa
ui-widgets-field-bound = Vinculado a la presentación: solo lectura aquí
ui-widgets-source = Código fuente
ui-widgets-settings-tab = Parámetros
ui-widgets-unsaved = Sin guardar
ui-widgets-in-error = Widgets con errores
ui-widgets-none-in-error = Ningún widget tiene errores
ui-widgets-open = Abrir el widget { $name }
ui-widgets-delete-named = Eliminar { $name }
ui-widgets-confirm-delete = ¿Eliminar el widget «{ $name }»?
ui-layouts-confirm-delete = ¿Eliminar el diseño «{ $name }»?
ui-pile-menu = Acciones para { $name }
ui-pile-menu-rename = Cambiar nombre
ui-pile-menu-delete = Eliminar
ui-pile-menu-duplicate = Duplicar
ui-pack-pile-hint = Arrastra para mover · ⌥↑ ⌥↓ · Doble clic o F2 para renombrar
ui-theme-name = Nombre del tema
ui-theme-unsaved = Cambios del tema sin guardar
ui-widgets-removed-by-agent = El agente eliminó el widget { $name }.
ui-layouts-removed-by-agent = El agente eliminó el diseño { $name }.

## Importar

ui-import-title = Importar una presentación de PowerPoint
ui-import-mode = Modo de importación
ui-import-hifi = Copia fiel
ui-import-hifi-note = Conserva el aspecto del original, con un tema y diseños hechos para esta presentación.
ui-import-retrofit = Usar mis diseños
ui-import-retrofit-note = Rehace las diapositivas con paquetes de diseños y un tema de la biblioteca.
ui-import-layout-packs = Paquetes de diseños
ui-import-theme-default = Tema predeterminado
ui-import-no-packs = No hay ningún paquete de diseños en la biblioteca.
ui-import-tune = Afinar con el agente
ui-import-tune-note = El agente compara cada diapositiva con el original y corrige las diferencias.
ui-import-tune-note-retrofit = El agente compara cada diapositiva con el original y diseña widgets para las formas que tus diseños no muestran.
ui-import-tune-unavailable = Ningún agente disponible: { $reason }
ui-import-submit = Importar
ui-import-busy = Importando…
ui-import-dismiss-waiting = Omitir los archivos en espera ({ $count })
ui-update-available = Oku Slides { $version } está disponible.
ui-update-install = Instalar y reiniciar
ui-update-see-release = Ver la versión
ui-update-later = Más tarde
ui-update-notice-close = Cerrar
ui-update-installing = Descargando la actualización… { $percent } %
ui-update-downloading = Descargando la actualización…
ui-update-up-to-date = Oku Slides está actualizado.
ui-update-check = Buscar actualizaciones…
ui-about = Acerca de Oku Slides
ui-about-version = Versión { $version }
ui-about-changelog = Novedades
ui-about-breaking = incompatible
ui-about-close = Cerrar

ui-shortcut-theme = tema, temas, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Guías para agentes
ui-guides-edit = Cómo editar
ui-guides-use = Cómo usar
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Integrada
ui-guides-origin-local = Tuya
ui-guides-origin-received = Recibida
ui-guides-approve = Aprobar esta guía
ui-guides-awaiting = No se envía al agente hasta que la apruebes.
ui-guides-awaiting-mixed = Para aprobarla, deshaz tus cambios en estas guías, o reescribe o vacía la guía que sigue pendiente.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Esta presentación trae paquetes o temas
ui-received-intro = Revisa lo que contiene cada uno. Nada entra en tu biblioteca ni ninguna guía llega al agente hasta que lo valides.
ui-received-offline = Los paquetes y temas no pueden leer tus archivos ni la red.
ui-received-add = Añadir a mi biblioteca
ui-received-approve = Aprobar guías
ui-received-dismiss = Aceptar
ui-received-later = Más tarde
ui-received-install = Se añadirá a tu biblioteca
ui-received-kind-widgets = Widgets
ui-received-kind-layouts = Diseños
ui-received-kind-theme = Tema
ui-received-relation-new-pack = Paquete nuevo
ui-received-relation-new-version = Versión nueva
ui-received-relation-held = Ya está en tu biblioteca
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Espacio de nombres: { $namespace }
ui-received-items = Contenido: { $names }
ui-received-more = { $names } y { $count } más
ui-received-requires = Requiere: { $names }
ui-received-tokens = Tokens: { $names }
ui-received-fonts = Fuentes: { $names }
ui-received-profiles = { $count ->
    [one] { $count } perfil de diseño
   *[other] { $count } perfiles de diseño
  }
ui-received-code = Código Typst: { NUMBER($kb) } KB
ui-trace-gone = Este elemento ya no existe
ui-inspector = Inspector
ui-inspector-data = Datos
ui-inspector-no-theme = Sin tema
ui-inspector-offer = Propuesto por el agente
ui-data-pane = Datos
ui-data-pane-close = Cerrar los datos
ui-data-pane-resize = Cambiar el tamaño de los datos
ui-data-pane-maximize = Ampliar los datos
ui-data-pane-restore = Reducir los datos
ui-data-shared-by = Compartidos por { $count ->
    [one] { $count } vista
   *[other] { $count } vistas
}
ui-data-tab = Datos
ui-data-add = Añadir datos
ui-data-rename = Cambiar nombre
ui-data-remove = Eliminar
ui-data-column-type = Tipo de columna
ui-data-type-text = Texto
ui-data-type-number = Número
ui-data-type-integer = Entero
ui-data-type-bool = Sí/no
ui-data-type-date = Fecha
ui-data-views = { $count ->
    [one] { $count } vista
   *[other] { $count } vistas
}
ui-data-unused = Sin usar
ui-data-size = Columnas: { $columns } · Filas: { $rows }
ui-data-page = Filas { $first }–{ $last } de { $total }
ui-data-previous = Filas anteriores
ui-data-next = Filas siguientes
ui-data-open = Abrir los datos
ui-data-add-query = Añadir consulta
ui-data-kind-manual = Introducidos a mano
ui-data-kind-query = Consulta
ui-data-state-pending = Calculando…
ui-data-state-ready = Lista
ui-data-state-failed = Con error
ui-data-query-sql = Consulta SQL
ui-data-query-apply = Aplicar
ui-data-query-inputs = Lee:
ui-data-query-edit = Editar la consulta
ui-data-tags-title = Etiquetas
ui-data-tags-add = Etiquetar esta versión
ui-data-tags-name = Nombre de la etiqueta
ui-data-tags-remove = Eliminar la etiqueta «{ $name }»
ui-data-tags-previous = Leída por PREVIOUS
ui-data-tags-unreadable = Falta el historial aquí
ui-themes = Temas
ui-offer-open = Abrir: { $title }
ui-offer-settings = Ajustes propuestos: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Esta presentación contiene { $count } archivo de conocimiento que no has aprobado
   *[other] Esta presentación contiene { $count } archivos de conocimiento que no has aprobado
  }: el agente no puede leerlos.
ui-knowledge-review = Revisar…
ui-knowledge-over-limit = La base de conocimiento supera sus límites ({ $limits }). Solo eliminar archivos la devuelve por debajo: pide al agente que elimine algunos.
ui-knowledge-limit-too-many-files = demasiados archivos
ui-knowledge-limit-file-too-large = un archivo demasiado grande
ui-knowledge-limit-total-too-large = tamaño total demasiado grande
ui-knowledge-dialog-title = Conocimiento recibido
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Mostrar
ui-knowledge-hide = Ocultar
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } carácter oculto se muestra como ⟨U+…⟩.
   *[other] { $count } caracteres ocultos se muestran como ⟨U+…⟩.
  }
ui-knowledge-approve = Aprobar
ui-knowledge-too-large = Este archivo es demasiado grande para aprobarlo: elimínalo.
ui-knowledge-more = { $count ->
    [one] { $count } archivo más no aparece en la lista.
   *[other] { $count } archivos más no aparecen en la lista.
  }
ui-knowledge-close = Cerrar
ui-knowledge-link-broken = Este archivo no está en la base de conocimientos.
ui-knowledge-tree-label = Archivos de conocimiento
ui-knowledge-empty = Esta presentación aún no tiene conocimiento.
ui-knowledge-awaiting-badge = Pendiente de aprobación
ui-knowledge-file-gone = { $path } se eliminó de la base de conocimientos.
ui-knowledge-trace-gone = Este archivo ya no está en la base de conocimientos
ui-knowledge-truncated = El resto de este archivo ({ NUMBER($kb) } KB) no se muestra.
ui-knowledge-in-history = La base de conocimientos no está disponible mientras se consulta el historial.
ui-knowledge-header-invalid = El frontmatter de este archivo no se puede leer: se muestra su texto sin formato.
ui-markdown-failed = Este texto no se pudo mostrar.
ui-markdown-link-blocked = Este enlace no se puede abrir desde aquí.
ui-knowledge-close-file = Cerrar el archivo
ui-knowledge-open-files = Archivos abiertos
ui-knowledge-header-type = Tipo
ui-knowledge-header-status = Estado
ui-knowledge-header-tags = Etiquetas
ui-knowledge-header-generated = Generado
ui-knowledge-header-verified = Verificado
ui-knowledge-header-stale = Desactualizado
ui-knowledge-header-sources = Fuentes
ui-knowledge-tab-title = { $name } — Conocimiento
ui-data-canvas-tab-title = { $name } — Datos
ui-knowledge-open = Base de conocimientos
ui-knowledge-open-failed = No se pudo mostrar la base de conocimiento.
ui-tab-open-data-canvas = Lienzo de datos
ui-data-canvas-in-history = La presentación muestra su historial: el lienzo de datos vuelve al cerrarlo.
ui-data-canvas-graph-failed = No se pudo leer el grafo de datos.
ui-data-canvas-reveal-failed = No se pudo mostrar la diapositiva.
ui-data-canvas-previous = versión anterior
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Grafo de datos
ui-data-canvas-aria-node = Pulsa Intro o Espacio para seleccionar un nodo.
ui-data-canvas-aria-edge = Pulsa Intro o Espacio para seleccionar un enlace.
ui-data-canvas-controls = Controles del lienzo
ui-data-canvas-zoom-in = Acercar
ui-data-canvas-zoom-out = Alejar
ui-data-canvas-fit = Ajustar a la vista
ui-data-canvas-minimap = Mapa general
ui-data-canvas-derive = Nuevos datos derivados
ui-data-canvas-derive-more = También seleccionados: { $count }
ui-data-canvas-expand = Mostrar siempre la cuadrícula
ui-data-canvas-columns = Columnas
ui-data-picker-title = ¿Qué datos?
ui-data-picker-keys = ↑ ↓ para recorrer · Intro para elegir · Esc para cancelar
ui-data-picker-list = Los datos de la presentación
ui-data-picker-new = Datos nuevos
ui-data-picker-failed = No se pudieron leer los datos de la presentación.
ui-data-picker-old-chart = El paquete Base de esta presentación es anterior a los datos: actualízalo en Paquetes de la presentación para elegir los datos de este gráfico.
