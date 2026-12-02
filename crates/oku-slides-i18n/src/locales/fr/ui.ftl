# Interface de l’app (React). Chargé par ui/src/i18n.ts via la requête « messages ».
ui-loading = Chargement…

## Document

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · pack de layouts
   *[other] { $name } · pack de widgets
}
ui-title-rename = Renommer la présentation
ui-title-field = Titre de la présentation
ui-status-unsaved = modifications non enregistrées
ui-status-saved = enregistré
ui-status-never-saved = pas encore enregistré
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
    [one] { $count } avertissement
   *[other] { $count } avertissements
}
ui-warnings-more = { $count ->
    [one] { $count } autre avertissement
   *[other] { $count } autres avertissements
}
ui-warnings-entry = { $slide } : { $text }
ui-warnings-entry-deck = Deck : { $text }
ui-confirm-quit-pack = Quitter sans enregistrer le pack modifié ?
ui-confirm-quit-theme = Quitter sans enregistrer le thème modifié ?
ui-confirm-quit-read-only-theme = { $theme } ne peut pas être enregistré ici. Fermer cet onglet et perdre ses modifications ?
ui-confirm-update-opener = Mettre à jour « { $deck } » avec cette version du pack « { $pack } » ?
ui-confirm-update-opener-copy = Faire passer « { $deck } » à la copie « { $pack } » ?
ui-confirm-update-opener-theme = Mettre à jour « { $deck } » avec cette version du thème « { $pack } » ?
ui-close-writes-pending = Cet onglet enregistre encore : fermez-le de nouveau dans un instant.
ui-confirm-close-writes-pending = Cet onglet enregistre encore. Le fermer quand même et perdre ce qui n'est pas enregistré ?
ui-confirm-close-writes-pending-linked = Cet onglet enregistre encore, et ces onglets de pack se ferment avec lui sans être enregistrés : { $tabs }. Les fermer quand même et perdre ce qui n'est pas enregistré ?
ui-confirm-close-tab-writes-pending = « { $tab } » enregistre encore. Le fermer quand même et perdre ce qui n'est pas enregistré ?
ui-confirm-quit-read-only-pack = { $pack } ne peut pas être enregistré ici. Fermer cet onglet et perdre ses modifications ? Pour les garder, demandez à l'agent de l'enregistrer comme nouveau pack.
ui-confirm-discard-ok = Fermer sans enregistrer
ui-confirm-update-ok = Mettre à jour
ui-confirm-update-later = Plus tard

## Toasts

ui-toast-copied = Copie enregistrée
ui-toast-field-gone = Le champ modifié n'existe plus : la saisie est perdue.
ui-toast-edit-replaced = Ce texte a changé pendant votre saisie : votre version l'a remplacé. Annuler rétablit l'autre.

## Toolbar

ui-toolbar-undo = Annuler
ui-toolbar-undo-label = Annuler : { $label }
ui-toolbar-redo = Rétablir
ui-toolbar-redo-label = Rétablir : { $label }
ui-divider-pile = Largeur de la pile de slides
ui-divider-notes = Largeur du fil de l'agent
ui-toolbar-theme = Thème
ui-toolbar-finish = Terminer
ui-pack-deck-only = Enregistré dans cette présentation seulement
ui-toolbar-open = Ouvrir
ui-menu = Menu
ui-menu-new-widget-pack = Nouveau pack de widgets
ui-menu-new-layout-pack = Nouveau pack de layouts
ui-menu-new-theme = Nouveau thème
ui-toolbar-add-label = Ajouter sur la slide
ui-side-packs = Packs du deck
ui-side-packs-update = Packs du deck — mises à jour disponibles
ui-side-panel = Panneau latéral
ui-side-fold = Replier le panneau latéral
ui-side-unfold = Déplier le panneau latéral
ui-toolbar-history = Afficher l'historique
ui-toolbar-thumbs-show = Afficher les miniatures
ui-toolbar-thumbs-hide = Masquer les miniatures
ui-toolbar-remove-slide = Supprimer la slide
ui-toolbar-remove-hint = Slide { $n } · annulable avec ⌘Z

## Undo labels

ui-undo-add-widget = Ajouter « { $name } »
ui-undo-new-slide = Nouvelle slide : { $name }
ui-undo-move-slide = Déplacer la slide
ui-undo-remove-slide = Supprimer la slide
ui-undo-remove = Supprimer
ui-undo-paste = Coller
ui-undo-place-on-grid = Placer sur la grille
ui-undo-move-on-grid = Déplacer sur la grille
ui-undo-resize-on-grid = Redimensionner sur la grille
ui-undo-change-anchor = Changer l'accroche
ui-undo-move = Déplacer
ui-undo-resize = Redimensionner
ui-undo-edit-slide = Modifier la slide
ui-undo-rename-pack = Renommer le pack
ui-undo-rename-deck = Renommer la présentation

## Slide pile

ui-pile-slides = Slides
ui-pile-layouts = Layouts
ui-pile-add-slide = Nouvelle slide
ui-pile-drag-hint = Glisser pour déplacer · ⌥↑ ⌥↓
ui-slide-alt = Slide { $n }

## Stage

ui-stage-rendering = Rendu…
ui-stage-elements = Éléments de la slide
ui-stage-fields = Champs de la slide
ui-stage-edit-text = Modifier le texte
ui-stage-hint-plain = Entrée ou Tab pour passer au suivant · Échap pour annuler
ui-stage-hint-rich = Tab pour passer au suivant · ⌘ Entrée pour valider · « - » pour une puce · « # » pour un titre · ⌘B gras, ⌘I italique, ⌘K lien
ui-field = { $kind ->
    [title] Titre
    [subtitle] Sous-titre
    [kicker] Surtitre
    [text] Texte
    [body] Corps
    [author] Auteur
    [date] Date
    [organization] Organisation
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Texte
    [card] Carte
    [image] Image
    [shape] Forme
    [chart] Graphique
    [table] Tableau
    [stack] Pile
   *[other] { $kind }
}
ui-grid-cell = col. { $cols } · lig. { $rows }
ui-ghost-zone = Zone

## Slide notes

ui-notes = Outils de la slide
ui-stepper-less = { $label } : une de moins
ui-stepper-more = { $label } : une de plus
ui-list-item = élément
ui-list-add = Ajouter { $item }
ui-list-remove = Supprimer { $item }
ui-list-move = Déplacer { $item }
ui-list-full = La liste est pleine ({ $max })
ui-list-data-header = Données de la liste
ui-list-data-shared = Partagées par { $count ->
    [one] { $count } vue
   *[other] { $count } vues
}
ui-list-data-bind = Données
ui-list-data-read-only = Issues d'une requête : lecture seule
ui-list-cell-refused = Cette valeur ne convient pas à ce champ : la diapositive n'affiche rien ici. Modifiez-la pour corriger.
ui-list-cell-refused-query = Cette valeur ne convient pas à ce champ : la diapositive n'affiche rien ici. C'est la requête qui la fournit.
ui-list-cell-refused-unread = Cette valeur ne convient pas à ce champ et elle est trop longue pour être affichée ici.
ui-list-cell-refused-empty = (valeur refusée)
ui-list-cell-refused-asset = Ce fichier ne convient pas à ce champ : la diapositive n'affiche rien ici.
ui-list-cells-refused-more = { $count ->
    [one] { $count } autre cellule ne convient pas
   *[other] { $count } autres cellules ne conviennent pas
}
ui-undo-list-move = Déplacer { $item }
ui-agent-color-other = Autre couleur
ui-agent-thread = Agent
ui-agent-new-conversation = Nouvelle conversation
ui-agent-undo-turn = Annuler ce tour
ui-agent-detach = Ouvrir l'agent dans une fenêtre séparée
ui-agent-attach = Ramener l'agent dans la fenêtre principale
ui-agent-window-empty = Pas d'agent pour cet onglet
ui-agent-kept-in-draft = Rien où écrire : texte gardé dans le brouillon
ui-agent-panel-missing = Agent pas prêt : texte gardé dans le brouillon
ui-agent-md-table = Tableau défilant
ui-draft = Brouillon
ui-draft-send = Envoyer à l'agent
ui-draft-send-title = Envoyer à l'agent (⌘↩)
ui-draft-discard = Effacer
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Pièces jointes
ui-draft-remove-image = Retirer cette image
ui-attachment-remove = Retirer { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } Mo
   *[kb] { NUMBER($size) } Ko
}
ui-attach-empty = { $name } est vide.
ui-attach-too-large = { $name } dépasse la limite de { NUMBER($mb) } Mo.
ui-attach-too-many-images = Le brouillon a déjà autant d'images qu'il peut en contenir ({ $max }).
ui-attach-too-many-documents = Le brouillon a déjà autant de documents qu'il peut en contenir ({ $max }).
ui-attach-not-ready = Les pièces jointes ne sont pas encore prêtes : réessayez dans un instant.
ui-attach-too-many-files = Trop de fichiers à la fois : la limite est de { $max }.
ui-image-drop-insecure = Cette page ne peut pas placer d'images : ouvrez-la dans l'application ou depuis une adresse locale.
ui-image-drop-too-large = Ensemble, ces images dépassent la limite de { NUMBER($mb) } Mo.
ui-image-drop-no-room = Cette diapositive n'a pas de place pour une image.
ui-image-drop-not-image = Seules les images PNG, JPEG, GIF et WebP peuvent être déposées sur une diapositive.
ui-image-drop-shrunk = { $count ->
    [one] Une image a été réduite pour tenir dans la limite de taille.
   *[other] { $count } images ont été réduites pour tenir dans la limite de taille.
}
ui-image-drop-animated = { $name } est animée et dépasse la limite de { NUMBER($mb) } Mo : la réduire n'en garderait que la première image.
ui-image-drop-unreadable = { $name } ne peut pas être lue comme une image.
ui-attach-files = Joindre des fichiers
ui-draft-send-needs-text = Dites ce qu'il faut en faire
ui-agent-state-idle = Agent
ui-agent-state-starting = L'agent démarre…
ui-agent-state-working = L'agent travaille…
ui-agent-dock = En cours
ui-agent-jump = ↓ Tour en cours
ui-agent-tool-input = Arguments
ui-agent-tool-output = Résultat
ui-agent-sheet = Question de l'agent
ui-agent-sheet-keys = 1–4 choisir · Entrée valider · E retoucher · Échap abandonner
ui-agent-variants = Variantes
ui-agent-drawer-keys = Clic ou 1–4 · Échap ferme
ui-agent-confirm = Confirmation de l'agent

## Dictation

ui-dictation = Dictée
ui-dictation-start = Dicter
ui-dictation-start-title = Dicter (⌘D)
ui-dictation-type = Écrire à l'agent
ui-dictation-type-title = Écrire à l'agent (⌘K)
ui-dictation-agent-stop = Arrêter l'agent (⌘⇧D ou Échap)
ui-dictation-agent-working = L'agent travaille…
ui-dictation-agent-working-hint = ⌘⇧D ou Échap l'arrête
ui-dictation-finish = Terminer la dictée
ui-dictation-finish-title = Terminer (⌘D)
ui-dictation-finish-send-title = Terminer et envoyer (⌘D)
ui-dictation-cancel = Annuler
ui-dictation-preparing = Préparation de la dictée…
ui-dictation-heard-nothing = Rien entendu : parlez un peu plus près du micro
ui-dictation-to-cursor = au curseur
ui-dictation-to-draft = dans le brouillon
ui-dictation-downloading = Téléchargement du modèle { $name }
ui-dictation-download-progress = { $percent } % · { $received } sur { $total } · une seule fois
ui-dictation-listening = J'écoute · { $time }
ui-dictation-transcribing = Transcription de la dernière phrase…
ui-dictation-stop-in = Arrêt dans { $duration }
ui-dictation-speak = Parlez, le texte apparaît ici…
ui-dictation-auto-stop = arrêt après { $duration } de silence
ui-dictation-to-download = { $size } à télécharger
ui-dictation-settings = Réglages
ui-dictation-language-auto = Détection automatique
ui-dictation-model-unavailable = Langue non prise en charge
ui-dictation-api-key-missing = { $var } n'est pas définie
ui-hands-free-on = À l'écoute, mains libres
ui-hands-free-pause = Mettre en pause ou reprendre l'écoute mains libres (⌘D)
ui-hands-free-paused = Mains libres en pause
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } Go
ui-size-mb = { $value } Mo

## Layout picker

ui-picker-new-slide = Nouvelle slide
ui-picker-set-mine = { $name } · à moi
ui-picker-set-received = { $name } · reçu
ui-picker-keys = ← → pour parcourir · Entrée pour ajouter · Échap pour fermer
ui-picker-close = Fermer
ui-picker-list = Layouts
ui-widget-picker-filter = Filtrer par nom, libellé ou description
ui-widget-picker-empty = Aucun widget ne correspond à « { $query } ».
ui-widget-picker-list = Widgets
ui-widget-picker-keys = Flèches pour parcourir · Entrée pour ajouter · Échap pour fermer

## Chart

ui-chart-panel = Graphique
ui-chart-kinds = Type de graphique
ui-chart-kind = { $kind ->
    [line] Lignes
    [pie] Secteurs
    [scatter] Nuage de points
    [radar] Radar
    [waterfall] Cascade
   *[bar] Barres
}
ui-chart-no-data = Ce graphique n'a pas de tableau de données.
ui-chart-options = Options du graphique
ui-chart-stack = Empilé
ui-chart-waterfall-hint = Cochez Total pour une barre de total.
ui-chart-waterfall-hint-colors = Choisissez la couleur d'une barre au bout de sa ligne.
ui-chart-colors = Couleurs des séries
ui-chart-color-of = Couleur de { $name }
ui-chart-color-auto = Automatique
ui-chart-color-pick = Couleur { $n }
ui-chart-row-color-header = Couleur de la barre
ui-chart-row-color-of = Couleur de la barre de la ligne { $row }
ui-chart-column-name = Nom de la colonne { $col }
ui-chart-remove-column = Supprimer la colonne
ui-chart-cell = Ligne { $row }, colonne { $col }
ui-chart-remove-row = Supprimer la ligne
ui-chart-add-row = Ajouter une ligne
ui-chart-add-column = Ajouter une colonne
ui-chart-series = Série { $n }

## Table

ui-table-panel = Tableau
ui-table-options = Options du tableau
ui-table-header-row = Ligne d'en-tête
ui-table-header-column = Première colonne en en-tête
ui-table-striped = Lignes zébrées
ui-table-alignment = Alignement des colonnes
ui-table-align-of = Alignement de { $name }
ui-table-align = { $align ->
    [start] Début
    [center] Centre
    [end] Fin
   *[auto] Automatique
}
ui-table-column = Colonne { $n }
ui-table-no-data = Ce tableau n'a pas de données.
ui-show-as = Afficher en
ui-show-as-table = Afficher en tableau
ui-show-as-chart = Afficher en graphique

## Files

ui-file-open-prompt = Chemin du fichier à ouvrir (.oku-slides.pdf, .json ou .pptx)
ui-file-filter-presentations = Présentations
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Enregistrer sous (chemin complet)

## Onglets

ui-tabs = Présentations ouvertes
ui-tab-new = Nouvel onglet
ui-tab-close = Fermer l'onglet
ui-tab-unsaved = Modifications non enregistrées
ui-tab-kind-pack = { $title }, pack{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, thème{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Thème
ui-preview-theme = Thème d’aperçu
ui-preview-label = Aperçu :
ui-preview-span = Case de l’aperçu
ui-preview-span-full = Pleine largeur
ui-preview-span-half = Moitié
ui-preview-span-third = Tiers
ui-tab-move-new-window = Déplacer vers une nouvelle fenêtre
ui-tab-move-to = Déplacer vers la fenêtre { $n }
ui-tab-close-others = Fermer les autres onglets
ui-close-cancel = Annuler
ui-disk-replaced-question = { $file } a été remplacé sur le disque par une autre présentation.
ui-disk-replaced-overwrite = Écraser
ui-disk-replaced-save-as = Enregistrer sous…
ui-same-deck-question = { $file } est une version de la présentation ouverte dans l'onglet « { $title } ».
ui-same-deck-merge = Fusionner dans cet onglet
ui-same-deck-apart = Ouvrir à part
ui-history = Historique
ui-history-version = Version du { $date }
ui-history-restore = Restaurer
ui-history-close = Fermer l'historique
ui-history-anonymous = Anonyme
ui-history-slider = Versions de la présentation
ui-history-removed-since = supprimée depuis
ui-history-changed-since = modifiée depuis
ui-history-added-since = slides ajoutées depuis : { $count }
ui-help = Aide
ui-help-caption = Slide { $index } sur { $count } · lecture seule
ui-slide-previous = Slide précédente
ui-slide-next = Slide suivante
ui-present = Présentation
ui-present-slide = Slide { $index } sur { $count }
ui-present-screen = Présenter en plein écran
ui-help-close = Fermer l'aide
ui-help-search = Rechercher dans l'aide
ui-help-search-placeholder = Rechercher…
ui-help-search-empty = Aucun résultat
ui-help-search-count = { $count ->
    [one] 1 résultat
   *[other] { $count } résultats
}
ui-widgets-common = Commun
ui-widgets-new = Nouveau widget
ui-widgets-name = Nom du widget (minuscules, chiffres et tirets)
ui-layouts-name = Nom du layout (minuscules, chiffres et tirets)
ui-widgets-name-taken = Ce nom est déjà pris
ui-widgets-name-letter = Le nom doit commencer par une lettre
ui-widgets-empty = Ce pack n'a pas encore de widget.
ui-layouts-new = Nouveau layout
ui-layouts-empty = Ce pack n'a pas encore de layout.
ui-confirm-delete-ok = Supprimer
ui-widgets-preview = Aperçu du widget
ui-widgets-no-preview = Pas d'aperçu
ui-widgets-field-bound = Lié à la présentation : en lecture ici
ui-widgets-source = Code source
ui-widgets-settings-tab = Paramètres
ui-widgets-unsaved = Non enregistré
ui-widgets-in-error = Widgets en erreur
ui-widgets-none-in-error = Aucun widget en erreur
ui-widgets-open = Ouvrir le widget { $name }
ui-widgets-delete-named = Supprimer { $name }
ui-widgets-confirm-delete = Supprimer le widget « { $name } » ?
ui-layouts-confirm-delete = Supprimer le layout « { $name } » ?
ui-pile-menu = Actions pour { $name }
ui-pile-menu-rename = Renommer
ui-pile-menu-delete = Supprimer
ui-pile-menu-duplicate = Dupliquer
ui-pack-pile-hint = Glisser pour déplacer · ⌥↑ ⌥↓ · Double-clic ou F2 pour renommer
ui-theme-name = Nom du thème
ui-theme-unsaved = Thème non enregistré
ui-widgets-removed-by-agent = L'agent a supprimé le widget { $name }.
ui-layouts-removed-by-agent = L'agent a supprimé le layout { $name }.

## Importer

ui-import-title = Importer une présentation PowerPoint
ui-import-mode = Mode d'import
ui-import-hifi = Copie fidèle
ui-import-hifi-note = Garde l'aspect de l'original, avec un thème et des layouts faits pour cette présentation.
ui-import-retrofit = Utiliser mes layouts
ui-import-retrofit-note = Refait les slides avec des packs de layouts et un thème de la bibliothèque.
ui-import-layout-packs = Packs de layouts
ui-import-theme-default = Thème par défaut
ui-import-no-packs = Aucun pack de layouts dans la bibliothèque.
ui-import-tune = Peaufiner avec l'agent
ui-import-tune-note = L'agent compare chaque slide à l'original et corrige les écarts.
ui-import-tune-note-retrofit = L'agent compare chaque slide à l'original et dessine des widgets pour les formes que vos layouts ne montrent pas.
ui-import-tune-unavailable = Aucun agent utilisable : { $reason }
ui-import-submit = Importer
ui-import-busy = Import en cours…
ui-import-dismiss-waiting = Ignorer les fichiers en attente ({ $count })
ui-update-available = Oku Slides { $version } est disponible.
ui-update-install = Installer et redémarrer
ui-update-see-release = Voir la version
ui-update-later = Plus tard
ui-update-notice-close = Fermer
ui-update-installing = Téléchargement de la mise à jour… { $percent } %
ui-update-downloading = Téléchargement de la mise à jour…
ui-update-up-to-date = Oku Slides est à jour.
ui-update-check = Rechercher des mises à jour…
ui-about = À propos d’Oku Slides
ui-about-version = Version { $version }
ui-about-changelog = Nouveautés
ui-about-breaking = incompatible
ui-about-close = Fermer

# Mots qui, seuls dans une consigne, ouvrent le sélecteur de thème ; séparés par des virgules, anglais compris.
ui-shortcut-theme = thème, thèmes, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Guides pour les agents
ui-guides-edit = Comment modifier
ui-guides-use = Comment utiliser
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Intégré
ui-guides-origin-local = Le vôtre
ui-guides-origin-received = Reçu
ui-guides-approve = Approuver ce guide
ui-guides-awaiting = Pas envoyé à l'agent tant que vous ne l'approuvez pas.
ui-guides-awaiting-mixed = Pour l'approuver, annulez vos modifications de ces guides, ou réécrivez ou videz le guide encore en attente.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Ce deck apporte des packs ou des thèmes
ui-received-intro = Vérifiez ce que chacun contient. Rien n'entre dans votre bibliothèque et aucun guide ne parvient à l'agent avant votre validation.
ui-received-offline = Les packs et les thèmes ne peuvent lire ni vos fichiers ni le réseau.
ui-received-add = Ajouter à ma bibliothèque
ui-received-approve = Approuver les guides
ui-received-dismiss = OK
ui-received-later = Plus tard
ui-received-install = Sera ajouté à votre bibliothèque
ui-received-kind-widgets = Widgets
ui-received-kind-layouts = Layouts
ui-received-kind-theme = Thème
ui-received-relation-new-pack = Nouveau pack
ui-received-relation-new-version = Nouvelle version
ui-received-relation-held = Déjà dans votre bibliothèque
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Espace de noms : { $namespace }
ui-received-items = Contenu : { $names }
ui-received-more = { $names } et { $count } de plus
ui-received-requires = Requiert : { $names }
ui-received-tokens = Jetons : { $names }
ui-received-fonts = Polices : { $names }
ui-received-profiles = { $count ->
    [one] { $count } profil de mise en page
   *[other] { $count } profils de mise en page
  }
ui-received-code = Code Typst : { NUMBER($kb) } Ko
ui-trace-gone = Cet élément n'existe plus
ui-inspector = Inspecteur
ui-inspector-data = Données
ui-inspector-no-theme = Aucun thème
ui-inspector-offer = Proposé par l'agent
ui-data-pane = Données
ui-data-pane-close = Fermer les données
ui-data-pane-resize = Redimensionner les données
ui-data-pane-maximize = Agrandir les données
ui-data-pane-restore = Réduire les données
ui-data-shared-by = Partagées par { $count ->
    [one] { $count } vue
   *[other] { $count } vues
}
ui-data-tab = Données
ui-data-add = Ajouter des données
ui-data-rename = Renommer
ui-data-remove = Supprimer
ui-data-column-type = Type de colonne
ui-data-type-text = Texte
ui-data-type-number = Nombre
ui-data-type-integer = Entier
ui-data-type-bool = Oui/non
ui-data-type-date = Date (AAAA-MM-JJ)
ui-data-views = { $count ->
    [one] { $count } vue
   *[other] { $count } vues
}
ui-data-unused = Inutilisées
ui-data-size = Colonnes : { $columns } · Lignes : { $rows }
ui-data-page = Lignes { $first } à { $last } sur { $total }
ui-data-previous = Lignes précédentes
ui-data-next = Lignes suivantes
ui-data-open = Ouvrir les données
ui-data-add-query = Ajouter une requête
ui-data-kind-manual = Saisie à la main
ui-data-kind-query = Requête
ui-data-state-pending = Calcul en cours…
ui-data-state-ready = Prête
ui-data-state-failed = En échec
ui-data-query-sql = Requête SQL
ui-data-query-apply = Appliquer
ui-data-query-inputs = Lit :
ui-data-query-edit = Modifier la requête
ui-data-tags-title = Étiquettes
ui-data-tags-add = Étiqueter cette version
ui-data-tags-name = Nom de l’étiquette
ui-data-tags-remove = Supprimer l’étiquette « { $name } »
ui-data-tags-previous = Lue par PREVIOUS
ui-data-tags-unreadable = Historique absent ici
ui-themes = Thèmes
ui-offer-open = Ouvrir : { $title }
ui-offer-settings = Réglages proposés : { $title }
ui-knowledge-awaiting = { $count ->
    [one] Ce deck contient { $count } fichier de connaissances que vous n'avez pas approuvé
   *[other] Ce deck contient { $count } fichiers de connaissances que vous n'avez pas approuvés
  } : l'agent ne peut pas les lire.
ui-knowledge-review = Examiner…
ui-knowledge-over-limit = La base de connaissances dépasse ses limites ({ $limits }). Seule la suppression de fichiers la ramène en dessous : demandez à l'agent d'en supprimer.
ui-knowledge-limit-too-many-files = trop de fichiers
ui-knowledge-limit-file-too-large = un fichier trop gros
ui-knowledge-limit-total-too-large = taille totale trop grande
ui-knowledge-dialog-title = Connaissances reçues
ui-knowledge-size = { NUMBER($kb) } Ko
ui-knowledge-show = Afficher
ui-knowledge-hide = Masquer
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } caractère caché est affiché sous la forme ⟨U+…⟩.
   *[other] { $count } caractères cachés sont affichés sous la forme ⟨U+…⟩.
  }
ui-knowledge-approve = Approuver
ui-knowledge-too-large = Ce fichier est trop gros pour être approuvé : supprimez-le.
ui-knowledge-more = { $count ->
    [one] { $count } autre fichier n'est pas listé.
   *[other] { $count } autres fichiers ne sont pas listés.
  }
ui-knowledge-close = Fermer
ui-knowledge-link-broken = Ce fichier n'est pas dans la base de connaissances.
ui-knowledge-tree-label = Fichiers de connaissances
ui-knowledge-empty = Cette présentation n'a pas encore de connaissances.
ui-knowledge-awaiting-badge = En attente d'approbation
ui-knowledge-file-gone = { $path } a été retiré de la base de connaissances.
ui-knowledge-trace-gone = Ce fichier n'est plus dans la base de connaissances
ui-knowledge-truncated = La suite de ce fichier ({ NUMBER($kb) } Ko) n'est pas affichée.
ui-knowledge-in-history = La base de connaissances n'est pas disponible pendant la consultation de l'historique.
ui-knowledge-header-invalid = Le frontmatter de ce fichier est illisible : son texte brut est affiché.
ui-markdown-failed = Ce texte n'a pas pu être affiché.
ui-markdown-link-blocked = Ce lien ne peut pas être ouvert d'ici.
ui-knowledge-close-file = Fermer le fichier
ui-knowledge-open-files = Fichiers ouverts
ui-knowledge-header-type = Type
ui-knowledge-header-status = Statut
ui-knowledge-header-tags = Étiquettes
ui-knowledge-header-generated = Généré
ui-knowledge-header-verified = Vérifié
ui-knowledge-header-stale = Obsolète
ui-knowledge-header-sources = Sources
ui-knowledge-tab-title = { $name } — Connaissances
ui-data-canvas-tab-title = { $name } — Données
ui-knowledge-open = Base de connaissances
ui-knowledge-open-failed = La base de connaissances n'a pas pu être affichée.
ui-tab-open-data-canvas = Canevas des données
ui-data-canvas-in-history = Le deck montre son historique : le canevas des données revient à sa fermeture.
ui-data-canvas-graph-failed = Le graphe des données n'a pas pu être lu.
ui-data-canvas-reveal-failed = La diapositive n'a pas pu être affichée.
ui-data-canvas-previous = version précédente
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Graphe des données
ui-data-canvas-aria-node = Appuyez sur Entrée ou Espace pour sélectionner un nœud.
ui-data-canvas-aria-edge = Appuyez sur Entrée ou Espace pour sélectionner un lien.
ui-data-canvas-controls = Commandes du canevas
ui-data-canvas-zoom-in = Zoom avant
ui-data-canvas-zoom-out = Zoom arrière
ui-data-canvas-fit = Ajuster à la vue
ui-data-canvas-minimap = Carte d'ensemble
ui-data-canvas-derive = Nouvelle donnée dérivée
ui-data-canvas-derive-more = Aussi sélectionnées : { $count }
ui-data-canvas-expand = Toujours afficher la grille
ui-data-canvas-columns = Colonnes
ui-data-picker-title = Quelles données ?
ui-data-picker-keys = ↑ ↓ pour parcourir · Entrée pour choisir · Échap pour annuler
ui-data-picker-list = Les données du deck
ui-data-picker-new = Nouvelles données
ui-data-picker-failed = Les données du deck n'ont pas pu être lues.
ui-data-picker-old-chart = Le pack Base de ce deck est antérieur aux données : mettez-le à jour dans Packs du deck pour choisir les données de ce graphique.
