op-slide-not-found = Slide introuvable : { $subject }
op-element-not-found = Élément introuvable : { $subject }
op-duplicate-id = Identifiant déjà utilisé : { $subject }
op-index-out-of-range = Position hors limites
op-invalid-value = Valeur invalide pour { $subject }
op-invalid-value-because = Valeur invalide pour { $subject } : { $reason }
op-value-no-value = le paramètre n'a pas de valeur
op-value-grid-tracks = une grille a de 1 à 24 colonnes et lignes
op-value-bad-item-id = un identifiant d'item est un texte non vide, sans « / »
op-value-missing-item-id = chaque item doit avoir un identifiant
op-value-too-deep = les éléments s'imbriquent trop profondément
op-value-empty-path = le chemin est vide
op-value-not-text = un texte ou null est attendu
op-value-empty-frame = la largeur et la hauteur doivent être supérieures à 0
op-value-blocks-off-grid = les slots en flux sont disposés par la slide et une grille les cache ; placez d'abord chaque élément dans un slot libre
op-value-outside-grid = la cellule est hors de la grille
op-value-not-tokens = un objet ou null est attendu
op-value-not-a-slot = ce paramètre n'est pas un slot
op-value-out-of-bounds = le nombre est hors des limites permises
op-value-unreadable = la valeur n'a pas la forme attendue
op-value-valign = top, middle ou bottom est attendu
op-value-weight = un nombre entier de 100 à 900 est attendu
op-value-path = le chemin se compose de commandes M, L, C, Q et Z suivies de leurs nombres, en commençant par M
knowledge-path-empty = le chemin est vide
knowledge-path-not-absolute = le chemin doit commencer par /
knowledge-path-bad-segment = un segment est vide, finit par un point ou utilise un caractère autre que a-z, 0-9, point, tiret bas et tiret
knowledge-path-dot-segment = un segment ne doit pas commencer par un point
knowledge-path-reserved = un segment est un nom réservé du système
knowledge-path-too-deep = le chemin a trop de segments
knowledge-path-too-long = le chemin est trop long
knowledge-path-not-markdown = le nom du fichier doit se terminer par .md
knowledge-frontmatter-missing = le fichier doit commencer par un bloc d'en-tête délimité par ---
knowledge-frontmatter-unterminated = le bloc d'en-tête n'a pas de --- de fermeture
knowledge-frontmatter-too-large = le bloc d'en-tête est trop volumineux
knowledge-frontmatter-not-yaml = l'en-tête n'est pas du YAML valide
knowledge-frontmatter-not-mapping = l'en-tête doit être une table à clés textuelles
knowledge-frontmatter-duplicate-key = la clé « { $key } » apparaît deux fois dans l'en-tête
knowledge-frontmatter-alias = l'en-tête ne doit pas utiliser d'ancres ni d'alias YAML
knowledge-frontmatter-tag = l'en-tête ne doit pas utiliser de balises YAML
knowledge-frontmatter-too-deep = l'en-tête est imbriqué trop profondément
knowledge-frontmatter-after-document-end = l'en-tête contient du texte après la fin de document YAML ...
knowledge-frontmatter-flow-mapping = l'en-tête doit être un seul mapping en bloc, une clé par ligne, sans fin `...`
knowledge-frontmatter-type-missing = l'en-tête doit avoir un type non vide
knowledge-frontmatter-bad-timestamp = la valeur « { $key } » de l'en-tête doit être une date RFC 3339 avec décalage horaire
knowledge-frontmatter-not-allowed = la clé « { $key } » n'est pas permise dans l'en-tête de ce fichier
knowledge-reason-not-found = aucun fichier à ce chemin
knowledge-reason-exists = un fichier existe déjà à ce chemin
knowledge-reason-id-missing = un nouveau fichier a besoin d'un identifiant
knowledge-reason-id-invalid = l'identifiant d'un fichier est composé de 32 chiffres hexadécimaux en minuscules
knowledge-reason-id-taken = un autre fichier a déjà cet identifiant
knowledge-reason-id-mismatch = le fichier à ce chemin a un autre identifiant
knowledge-reason-edit-empty-old = le texte à remplacer ne doit pas être vide
knowledge-reason-edit-no-match = le texte à remplacer n'est pas dans le fichier
knowledge-reason-edit-ambiguous = le texte à remplacer apparaît plusieurs fois dans le fichier
knowledge-reason-too-many-files = le dossier a trop de fichiers
knowledge-reason-file-too-large = le fichier est trop volumineux
knowledge-reason-total-too-large = le dossier est trop volumineux
knowledge-reason-over-limit = la base de connaissances dépasse ses limites : seule la suppression de fichiers la ramène en dessous
knowledge-no-text-layer = ce PDF n’a pas de couche de texte (un scan) : exportez-le avec son texte, ou collez son texte
knowledge-legacy-format = cet ancien format Office ne peut pas être lu : enregistrez-le en .pptx, .docx ou .xlsx
knowledge-document-encrypted = ce document est protégé par un mot de passe : enregistrez-en une copie non protégée
knowledge-unsupported-document = ce type de document ne peut pas être importé : PDF, DOCX, PPTX, XLSX, ODS, Markdown ou texte
knowledge-document-damaged = ce document est endommagé et ne peut pas être lu
knowledge-document-type-mismatch = le contenu de ce fichier ne correspond pas à son nom
knowledge-document-too-large = ce document est trop volumineux pour être importé
op-knowledge = Fichier de connaissances { $path } : { $reason }
op-unknown-widget = Widget inconnu : { $subject }
op-unknown-namespace = Ce deck n'a pas de pack { $pack }.
op-pack-required = Le pack { $pack } est nécessaire à { $by } ; retirez d'abord celui-ci.
op-pack-in-use = Le pack { $pack } est encore utilisé par { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}.
op-pack-requirement-missing = Le pack { $pack } a besoin de { $required }, que ce deck n'a pas.
op-base-required = Chaque deck garde le pack de widgets de base.
op-pack-kind-conflict = Ce deck a déjà un pack { $pack } de l'autre sorte (widgets ou layouts).
op-theme-cycle = Les thèmes s'étendent l'un l'autre en boucle : { $chain }.
op-theme-closure = Les thèmes épinglés par ce deck ne sont pas exactement son thème et ses parents ({ $namespace }).
op-unknown-param = Paramètre inconnu : { $subject }
op-param-type-because = Valeur invalide pour { $subject } : { $reason }
op-param-shape-text = { $nullable ->
    [yes] il faut un texte ou null
   *[no] il faut un texte
}
op-param-shape-choice = { $nullable ->
    [yes] il faut l'une de ses valeurs ou null
   *[no] il faut l'une de ses valeurs
}
op-param-shape-paragraphs = { $nullable ->
    [yes] il faut une liste de paragraphes ou null
   *[no] il faut une liste de paragraphes
}
op-param-shape-elements = { $nullable ->
    [yes] il faut une liste d'éléments ou null
   *[no] il faut une liste d'éléments
}
op-param-shape-flag = { $nullable ->
    [yes] il faut un booléen ou null
   *[no] il faut un booléen
}
op-param-shape-number = { $nullable ->
    [yes] il faut un nombre ou null
   *[no] il faut un nombre
}
op-param-shape-bounded-number = { $nullable ->
    [yes] il faut un nombre dans ses bornes ou null
   *[no] il faut un nombre dans ses bornes
}
op-param-shape-grid = { $nullable ->
    [yes] il faut une grille ou null
   *[no] il faut une grille
}
op-param-shape-chart-option = { $nullable ->
    [yes] il faut une option de graphique ou null
   *[no] il faut une option de graphique
}
op-param-shape-table-option = { $nullable ->
    [yes] il faut une option de tableau ou null
   *[no] il faut une option de tableau
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] il faut une option de graphique ou de tableau ou null
   *[no] il faut une option de graphique ou de tableau
}
op-param-shape-items = { $nullable ->
    [yes] il faut une liste d'items ou null
   *[no] il faut une liste d'items
}
op-param-shape-list = { $nullable ->
    [yes] il faut une liste ou null
   *[no] il faut une liste
}
op-param-shape-add-element-only = { $nullable ->
    [yes] les éléments s'ajoutent avec add_element, ou null
   *[no] les éléments s'ajoutent avec add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] la valeur se donne avec set_param, ou null
   *[no] la valeur se donne avec set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] il faut un chemin de forme (un objet à clé d) ou null
   *[no] il faut un chemin de forme (un objet à clé d)
}
op-item-not-found = Aucun item { $subject }
op-list-full = La liste { $subject } est pleine ({ $max ->
   [one] { $max } item
  *[other] { $max } items
} au plus)
op-list-minimum = La liste { $subject } doit garder au moins { $min ->
   [one] { $min } item
  *[other] { $min } items
}
op-list-cell-too-long = Une cellule de la liste { $subject } est trop longue (colonne { $column })
op-list-id-too-long = Un identifiant d'item de la liste { $subject } est trop long
op-list-too-many-items = La liste { $subject } a trop d'items ({ $max } au plus)
op-list-too-many-fields = Les items de la liste { $subject } ont trop de champs ({ $max } au plus)
op-list-field-name-invalid = Un item de la liste { $subject } a un nom de champ invalide
op-slot-rejects = { $subject } n'est pas accepté ici
op-wrong-category = { $subject } ne peut pas être utilisé ici
op-choice-out-of-range = Valeur non permise pour { $subject }
transaction-refused = Opération { $index } refusée : { $reason }

sources-unreadable = Sources illisibles
deck-inline-data = L’élément { $element } range ses données dans ses options : ce fichier de deck n’est pas au format actuel
sources-not-sources = Ce n'est pas un zip de sources Oku Slides
sources-unsupported-version = Ces sources viennent d'une version plus récente d'Oku Slides : mettez à jour l'app pour les ouvrir
sources-bad-name = Nom de fichier refusé dans les sources
sources-missing-deck = Le deck manque dans les sources
sources-too-large = Les sources de ce fichier sont trop volumineuses pour être ouvertes
sources-too-deep = Ce deck imbrique des éléments trop profondément
sources-base-refused = Un fichier de données de ce deck est endommagé ou n’a pas pu être enregistré

issue-empty-slide-id = identifiant de slide vide
issue-duplicate-slide-id = identifiant de slide en double
issue-duplicate-element-id = identifiant d'élément en double
issue-empty-element-id = identifiant vide
issue-cell-outside-grid = cellule hors de la grille
issue-empty-frame = cadre de taille nulle
issue-free-without-frame = élément libre sans cadre
issue-unknown-widget = widget inconnu : { $kind }
issue-wrong-category = { $kind } ne peut pas être utilisé ici
issue-unknown-param = paramètre inconnu : { $param }
issue-param-type = valeur invalide pour { $param }
issue-choice-out-of-range = valeur non permise pour { $param }
issue-slot-rejects = { $kind } n'est pas accepté ici
issue-placed-in-flow = élément placé avec un cadre dans une liste mise en page
issue-unknown-bind = { $param } est lié à un réglage du deck inconnu
issue-slot-too-deep = éléments imbriqués trop profondément
issue-invalid-style = valeur de style invalide : { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = asset manquant : { $asset }
issue-pack-version-mismatch = version de pack altérée, écartée : { $version }
issue-pack-version-missing = version de pack absente des sources : { $version }
issue-pack-pin-mismatch = Le pack embarqué { $pack } ne correspond pas à ce que le deck attend.
issue-pack-tokens-invalid = Le pack embarqué { $pack } a un jeton de composant invalide : { $reason }
issue-pack-kind-mismatch = Le pack embarqué { $pack } n'est pas de la sorte que le deck attend (widgets ou layouts).
issue-pack-kind-conflict = L'espace de noms { $pack } est épinglé à la fois comme pack de widgets et comme pack de layouts : un seul peut servir.
issue-pack-requirement-missing = Le pack { $pack } a besoin de { $required }, que ce deck n'a pas.
issue-theme-version-mismatch = version de thème altérée, écartée : { $version }
issue-theme-version-missing = version de thème absente des sources : { $version }
issue-theme-pin-mismatch = Le thème embarqué { $namespace } ne correspond pas à ce que le deck attend.
issue-theme-closure = Les thèmes épinglés par ce deck ne sont pas exactement son thème et ses parents ({ $namespace }).
issue-usage-line-invalid = ligne { $line } du journal d'usage illisible, écartée
issue-usage-line-forged = tour d'usage { $turn } inscrit deux fois avec un contenu différent, l'un écarté
issue-usage-too-large = journal d'usage trop volumineux, écarté
issue-usage-unreadable = journal d'usage illisible, écarté
issue-usage-lines-dropped = { $count ->
    [one] { $count } autre ligne du journal d'usage écartée
   *[other] { $count } autres lignes du journal d'usage écartées
}
usage-range-bad-date = « { $date } » n'est pas une date : utilisez AAAA-MM-JJ.
usage-range-reversed = La date de début { $since } est après la date de fin { $until }.
pack-token-entry-invalid = Jeton de composant « { $path } » invalide dans le manifeste du pack.
pack-manifest-json = Le manifeste du pack est illisible : { $reason }
pack-manifest-order = L'ordre des éléments du pack est invalide à « { $name } ».
pack-manifest-data-count = Le pack contient { $count ->
    [one] { $count } donnée
   *[other] { $count } données
}, au plus { $max }.
pack-manifest-data-base = La donnée « { $data } » du pack renvoie à un fichier externe ; les données d'un pack portent leurs propres cellules.
pack-manifest-data-cells = Les données du pack contiennent { $count ->
    [one] { $count } cellule
   *[other] { $count } cellules
}, au plus { $max }.
issue-unsupported-link = lien non pris en charge : { $link }
issue-highlight-zero = les couleurs de pastille se numérotent à partir de 1
-figure-advice = pour un mot ou un rang, utilisez un titre avec du texte, des cartes ou une comparaison
issue-key-figure-not-number = Chiffre clé { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (table de données : { $item } / { $column })
   *[param] { $param }
  } : « { $value } » n’est pas un nombre ; { -figure-advice }
issue-key-figure-not-number-more = Chiffre clé { $param } : { $count ->
    [one] { $count } autre valeur n’est pas un nombre, non listée
   *[other] { $count } autres valeurs ne sont pas des nombres, non listées
}
issue-unreadable-element = élément illisible, mis de côté
issue-slot-repaired = élément sans slot connu, rangé dans { $slot }
issue-unreadable-item = item de liste illisible, mis de côté
issue-unreadable-row = ligne de tableau illisible, mise de côté
issue-data-truncated = données « { $data } » trop grandes, tronquées à la lecture et gardées en lecture seule
issue-data-name-taken = le nom de données « { $data } » est déjà pris
issue-data-cell-type = données « { $data } » : la colonne « { $column } » contient des valeurs qui ne sont pas de type { $type }
issue-data-too-many = trop de données dans le deck ({ $count }) ; non lues : { $dropped }
issue-data-base-missing = données « { $data } » : leur fichier de base manque, gardées en lecture seule
issue-data-edits-lost = données « { $data } » : des modifications d'un tableau remplacé ont été perdues à la fusion
issue-data-inline-dropped = Élément { $element } : les données de son graphique ou tableau étaient rangées dans ses options par une ancienne version ; elles ont été retirées
issue-data-kind-unknown = données « { $data } » : type inconnu « { $kind } », peut-être d’une version plus récente ; non lues
issue-data-query-cycle = données « { $data } » : leur requête se relit elle-même, directement ou à travers d’autres requêtes ; non calculées
issue-data-query-missing-input = données « { $data } » : leur requête lit « { $input } », absent du deck ; non calculées
issue-data-query-invalid = données « { $data } » : leur requête n’est pas valide ({ $reason }) ; non calculées
issue-data-query-failed = données « { $data } » : leur requête a échoué ({ $reason }) ; pas de résultat
issue-more = autres problèmes non affichés : { $count }
op-data-deck-full = Les données du deck dépasseraient leur limite : au plus { $max } { $what ->
    [row-ids] identifiants de ligne
    [overlay] cellules modifiées
    [text] octets de texte
   *[data] données
}
op-data-missing = Donnée « { $data } » introuvable
op-data-name-taken = Le nom de données « { $name } » est déjà pris
op-data-column-in-use = La colonne « { $column } » est affichée par { $views } ; liez-les d’abord à d’autres colonnes (bind_data avec columns)
op-data-in-use = Cette donnée est affichée par { $views }{ $more ->
    [0] {""}
    [one] {" "}et { $more } autre vue
   *[other] {" "}et { $more } autres vues
}{" "}; supprimez-les ou liez-les d’abord à une autre donnée
op-data-column-missing = La donnée « { $data } » n’a pas de colonne « { $column } »
op-data-not-view = Le paramètre « { $param } » ne peut pas afficher de données : seule une option de graphique ou de tableau, ou une liste, le peut
op-data-list-nested = La colonne « { $column } » de la liste est elle-même une liste : une liste avec une liste imbriquée ne peut pas afficher de données et reste modifiée sur place
op-data-list-column = La donnée n’a pas de colonne « { $column } » d’un type adapté (attendu : { $expected ->
    [text-or-date] texte ou dates
    [bool] vrai ou faux
    [number] nombres
   *[text] texte
})
op-data-list-inline = La liste « { $param } » ne porte pas d'items en ligne : liez-la à une donnée, puis modifiez-la avec edit_list
op-data-list-too-large = La liste en ligne dépasse { $max } items
op-data-truncated = La donnée « { $data } » a été tronquée à la lecture et reste en lecture seule ; remplacer tout son tableau pour la modifier
op-data-rebind = L’élément { $subject } affiche déjà d’autres données ; utiliser bind_data pour les changer
op-data-internal = Un lot ne peut pas définir la base ni la surcouche d’un tableau
op-data-batch-too-large = Lot trop grand : nombre de cellules { $count }, au plus { $max }
op-data-inline = L’élément { $subject } porte ses données dans ses options ; ajoutez-les comme données du deck avec add_data et liez-les avec bind_data
op-data-derived = les données « { $data } » sont dérivées d’une requête : modifiez sa requête, pas ses lignes
op-data-source = Une donnée prend soit un tableau, soit une requête (sql), exactement l’un des deux
op-data-cycle = La donnée « { $data } » se relirait elle-même à travers ses requêtes ; supprimez la boucle
op-data-unknown-input = La requête lit « { $name } », qui n’est pas une donnée du deck
op-data-not-query = La donnée « { $data } » n’est pas une requête ; modifiez son tableau avec edit_data
op-data-read-by-queries = Cette donnée est lue par les requêtes { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}et affichée par { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}et { $more } autres
}{" "}; modifiez-les ou supprimez-les d’abord
op-data-rename-captured = La requête de « { $reader } » nomme déjà l’une de ses propres tables « { $name } » ; renommez cette table dans sa requête (set_query) ou choisissez un autre nom
op-data-name-ambiguous = Plusieurs données s’appellent « { $name } » et des requêtes lisent ce nom, sans qu’on sache laquelle ; modifiez d’abord ces requêtes (set_query)
rich-markdown-invalid = Texte riche invalide : { $reason ->
    [link] une adresse de lien s’écrit encodée (%20, %28, %29, %5C, %3C)
    [highlight] la couleur d’une pastille est un nombre de 0 à 255
   *[size] le texte est trop long
}
issue-tag-malformed = étiquette { $tag } illisible, mise de côté
issue-tag-unreadable = l’étiquette { $tag } désigne une version que cette copie du deck n’a pas
issue-tag-duplicate = plusieurs étiquettes s’appellent « { $tag } »
issue-tags-dropped = étiquettes écartées sans lecture : { $count }
op-not-a-figure = Chiffre clé { $subject } : « { $value } » n’est pas un nombre ; { -figure-advice }
op-tag-name = Un nom d’étiquette compte 1 à 100 caractères, sans caractère de contrôle
op-tag-duplicate = Une étiquette s’appelle déjà « { $name } » ; choisissez un autre nom
op-tag-too-many = Le deck a déjà { $max } étiquettes, le maximum ; supprimez-en une d’abord (remove_tag)
op-tag-not-alone = tag_version doit être la seule op de son lot
op-tag-in-use = L’étiquette « { $tag } » est lue par les requêtes { $data }{ $more ->
    [0] {""}
   *[other] {" "}et { $more } autres
}; modifiez-les d’abord (set_query)
op-tag-stamp-external = Une op tag_version ne peut pas donner son tampon ; l’application le pose
op-tag-unstamped = Cette op tag_version n’a pas été préparée par l’application, elle n’a donc pas de tampon
op-tag-too-large = L’historique du deck est trop grand pour être étiqueté
op-tag-missing = Le deck n’a pas d’étiquette « { $tag } »
op-data-query-unknown-tag = La requête lit à l’étiquette « { $tag } », qu’aucune étiquette du deck ne porte
op-data-query-ambiguous-tag = La requête lit à l’étiquette « { $tag } », et plusieurs étiquettes portent ce nom
op-data-query-no-previous = La requête lit à PREVIOUS, mais le deck n’a pas encore d’étiquette
issue-data-query-unknown-tag = données « { $data } » : leur requête lit à l’étiquette « { $tag } », absente du deck ; non calculées
issue-data-query-ambiguous-tag = données « { $data } » : leur requête lit à l’étiquette « { $tag } », que portent plusieurs étiquettes ; non calculées
issue-data-query-no-previous = données « { $data } » : leur requête lit à PREVIOUS, mais le deck n’a pas d’étiquette ; non calculées
issue-unreadable-slide = slide illisible, mise de côté
issue-unreadable-field = champ { $field } du deck illisible, réinitialisé
issue-knowledge-unreadable = entrée de connaissances { $id } illisible, mise de côté
issue-knowledge-entries-dropped = entrées de connaissances écartées sans lecture : { $count } ({ $cause ->
        [files] trop de fichiers à lire
        [file-bytes] fichier trop volumineux à lire
        [total-bytes] dossier trop volumineux à lire
       *[unreadable] autres entrées illisibles
    })
issue-knowledge-over-limit = dossier de connaissances au-delà d’une limite : { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (fichiers concernés : { $count }, le premier { $id }) ; tous les fichiers sont gardés ; seule la suppression de fichiers ramène le dossier sous la limite (écritures et modifications refusées d’ici là)
issue-knowledge-path-invalid = fichier de connaissances { $id } déplacé dans /recovered : { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = plusieurs fichiers de connaissances étaient à { $path } : les autres ont été renommés
issue-knowledge-invalid = fichier de connaissances { $path } invalide : { $reason ->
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
issue-knowledge-link-broken = le fichier de connaissances { $path } pointe vers { $target }, absent du paquet exporté{ $reason ->
        [not-image] {" "}(pas une image)
        [asset-missing] {" "}(asset absent du deck)
       *[missing] {""}
    }
op-invalid-chart = Graphique { $subject } : { $reason }
op-invalid-table = Tableau { $subject } : { $reason }

replica-corrupted = L'historique de la présentation dans ce fichier est abîmé
replica-too-large = L'historique de la présentation dans ce fichier est trop volumineux pour être ouvert
replica-write = L'historique de la présentation n'a pas pu être mis à jour
replica-unrelated = Ces deux présentations n'ont pas d'origine commune
replica-unsupported-version = Cette présentation utilise un format de deck que cette version d'Oku Slides ne sait pas lire
replica-newer-version = Cette présentation a été créée avec une version plus récente d'Oku Slides : mettez à jour l'app pour l'ouvrir.
replica-too-deep = Impossible d'enregistrer cette présentation : des éléments supprimés s'imbriquent trop profondément dans son historique. Annulez vos derniers déplacements, puis enregistrez de nouveau.

widget-unreadable = Les déclarations de widgets sont illisibles
widget-fault-empty-name = Widget { $widget } : un widget ou un paramètre n'a pas de nom
widget-fault-duplicate-widget = Le widget { $widget } est déclaré deux fois
widget-fault-duplicate-param = Le widget { $widget } déclare deux fois le même paramètre
widget-fault-empty-choice = Widget { $widget } : un choix n'a aucune valeur
widget-fault-default-not-in-choice = Widget { $widget } : la valeur par défaut d'un choix n'en fait pas partie
widget-fault-default-wrong-type = Widget { $widget } : une valeur par défaut ne correspond pas au type de son paramètre
widget-fault-bind-not-plain = Widget { $widget } : seul un texte simple peut être lié au deck
widget-fault-unknown-slot-kind = Widget { $widget } : un slot accepte un widget d'élément inconnu
widget-fault-empty-list = Widget { $widget } : une liste a besoin d'au moins une colonne
widget-fault-column-type = Widget { $widget } : une colonne de liste est plain, rich, number, flag, choice ou asset (ou une p.list imbriquée, sur un niveau) ; pour un contenu libre par item, utilisez p.slot avec un widget enfant
widget-fault-reserved-name = Widget { $widget } : nom réservé : id, kind, ou un nom contenant /
widget-fault-list-bounds = Widget { $widget } : le max d'une liste est sous son min
widget-fault-list-default-too-large = Widget { $widget } : le défaut d'une liste dépasse les bornes de taille des listes
widget-fault-list-depth = Widget { $widget } : une liste imbriquée ne peut pas contenir de colonne liste ; les listes ne s'imbriquent que sur un niveau
widget-fault-list-default-below-min = Widget { $widget } : le défaut d'une liste imbriquée a moins d'items que son minimum
widget-fault-slide-sizing = Widget { $widget } : c'est une slide, seuls les widgets d'élément déclarent grow ou typography
widget-fault-pack-category = Widget { $widget } : sa catégorie ne correspond pas à son pack, un pack de layouts contient des widgets de slide et un pack de widgets des widgets d'élément
widget-fault-unqualified = Widget { $widget } : il n'a pas d'espace de noms de pack
widget-fault-too-long = Widget { $widget } : un nom, un libellé, une valeur, une description ou une liste dépasse sa limite
widget-fault-figure-not-plain = Widget { $widget } : seul un texte simple non lié, de premier niveau ou colonne d’une liste non imbriquée, peut être un chiffre clé
widget-fault-figure-default = Widget { $widget } : la valeur par défaut d'un chiffre clé doit être un nombre
issue-empty-item-id = la liste { $param } a un item sans identifiant
issue-duplicate-item-id = la liste { $param } a un identifiant d'item en double
issue-invalid-item-id = la liste { $param } a un identifiant d'item qui contient une barre oblique
issue-list-bounds = la liste { $param } a trop peu ou trop d'items
issue-view-truncated = { $element } ne montre qu’une partie de ses données ({ $what ->
    [rows] lignes
   *[columns] colonnes
} : { $shown } sur { $total })
issue-render-budget = { $element } n’est pas dessiné : les vues du deck lisent plus de données qu’un rendu n’en permet
issue-data-missing = { $element } nomme les données « { $data } », absentes du deck
issue-view-column-missing = { $element } lit la colonne « { $column } », absente de ses données
issue-view-unreadable = { $element } n’est pas dessiné : ses options sont illisibles
issue-chart-row-color-stale = { $element } ne peut pas être dessiné : le rowColors de sa série nomme la ligne « { $id } », que ses données n’ont plus (clés périmées : { $count }) ; retirez-les de rowColors, ou lisez les ids de ligne avec data_read
issue-list-cut = { $element } ne liste qu’une partie de ses données (lignes : { $shown } sur { $rows })
issue-list-cell-invalid = { $element } omet le champ « { $column } » dans { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
} (première : { $row }) : ses cellules ne conviennent pas à ce champ
issue-list-pending = { $element } attend la lecture de ses données : ses items apparaîtront au prochain rendu
issue-list-inline-kept = La liste « { $param } » n'a pas pu être convertie en données : elle garde ses propres items, affichés en lecture seule
issue-list-lift-column-kept = La liste « { $param } » a une colonne « { $column } » que son widget n'a plus : elle est gardée dans ses données
issue-list-lift-column-text = Liste « { $param } » : les valeurs de « { $column } » qui ne conviennent pas au champ ont été gardées en texte dans « { $kept } »
issue-list-lift-ids-redrawn = Liste « { $param } » : { $count ->
    [one] { $count } identifiant d'item a été remplacé
   *[other] { $count } identifiants d'items ont été remplacés
}
op-replica-full = L'historique du deck approche { $max } Mio, le maximum qu'il peut rouvrir : retirez du contenu avant d'en ajouter.
issue-chart-annotation-stale = { $element } ne peut pas être dessiné : les annotations de sa série nomment la ligne « { $id } », que ses données n’ont plus (clés périmées : { $count }) ; supprimez-les, ou lisez les identifiants de lignes avec data_read
