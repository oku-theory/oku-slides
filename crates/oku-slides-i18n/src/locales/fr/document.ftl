pdf-unreadable = PDF illisible
pdf-unsupported-version = Ce PDF vient d'une version plus récente d'Oku Slides
pdf-corrupted = Les sources de ce PDF sont abîmées
pdf-write = Le PDF n'a pas pu être écrit

render-compile = Le rendu du deck a échoué
render-pdf = L'export PDF a échoué
render-no-page = Cette page n'existe pas
render-setup = Le rendu n'a pas pu démarrer
render-image = L'image de la slide n'a pas pu être produite
render-missing-image = image manquante
diagnostic-error = erreur
diagnostic-warning = avertissement
diagnostic = { $level } ({ $place }) : { $message }
diagnostic-unplaced = { $level } : { $message }
diagnostic-hint = indice : { $hint }
diagnostic-unknown-color = le thème n’a pas de couleur « { $name } » : elle est dessinée en ink-muted
diagnostic-recolor-failed = l’image ne peut pas être recolorée ({ $mode }) : elle est dessinée telle quelle
render-chart-failed = graphique impossible à dessiner

registry-bad-pack-id = Identifiant de pack invalide : { $id }
registry-base-pack-broken = Le pack intégré est endommagé ({ $file }) ; réinstallez l'app.
registry-duplicate-pack = Deux packs de la présentation partagent { $pack }.
registry-compile = Les widgets du pack ne compilent pas
registry-missing = Le pack ne déclare pas ses widgets
render-timeout = Le rendu a pris plus de { $seconds } s ; il a été interrompu
render-out-of-memory = Le rendu a demandé plus de { $mib } Mio de mémoire ; il a été interrompu
render-worker-lost = Le processus de rendu s'est arrêté : { $reason }
render-frame = Message illisible du processus de rendu : { $reason }
render-page-too-large = Cette slide est trop grande pour l'aperçu (plus de { $mib } Mio, souvent à cause d'une très grande image). Elle s'exporte encore en PDF ou en PNG.
render-stale = Le rendu a été remplacé ; réessayez
render-pack-disabled = Les widgets du pack « { $pack } » sont désactivés pour cette session
render-protocol = Le processus de rendu appartient à une autre version d'Oku Slides ; relancez l'application
render-chart-ink = Ce thème sombre ne définit pas de couleur « { $color } » utilisable : ses graphiques seraient illisibles
render-remote = Le processus de rendu n'a pas pu traiter la demande : { $reason }
registry-schema-remote = Registre des widgets invalide : { $message }
probe-not-probed = Pas encore vérifié : le temps accordé aux widgets du pack est écoulé. Il le sera au prochain rendu.
probe-too-many-files = Le pack a plus de { $max } fichiers de widgets : celui-ci n'est pas chargé.
probe-too-large = Plus de { $max } Kio : non chargé.

import-unreadable = Cette présentation est illisible
import-not-a-presentation = Ce fichier n'est pas une présentation PowerPoint
import-protected = Cette présentation est chiffrée ou à l'ancien format .ppt : enregistrez-la d'abord en .pptx
import-too-large = Cette présentation est trop volumineuse pour être importée
import-output-too-large = Le deck obtenu dépasserait la taille admise pour un import
import-no-profiles = Les packs de layouts choisis ne proposent aucun profil.
import-generated-registry = Les layouts générés pour cet import ne sont pas valides.
import-generated-pack = Le manifeste des layouts générés pour cet import ne peut pas être écrit.
import-plan-refused = Le deck construit pour cet import n'est pas valide.
import-loss-list-levels = Niveaux de liste ramenés à un seul
import-loss-merged-cells = Cellules fusionnées séparées
import-loss-percent-stacked = Graphique empilé à 100 % rendu en empilé simple
import-loss-chart-format = Format des nombres { $format } du graphique non gardé
import-loss-run-style = { $effect ->
    [underline] Soulignement perdu
    [strike] Barré perdu
    [baseline] Exposant ou indice perdu
    [caps] Capitales perdues
    [font] Police d'un passage remplacée par celle de la boîte
    [tracking] Espacement des lettres d'un passage remplacé par celui de la boîte
    [weight] Passage maigre rendu gras comme la boîte
    [slant] Passage droit rendu en italique comme la boîte
   *[highlight] Surlignage perdu
}
import-loss-transform = Rotation, miroir ou rognage perdus
import-loss-color-dropped = La couleur { $color } n'a pas de couleur proche dans le thème : couleur du thème utilisée
import-loss-text-truncated = Texte raccourci pour tenir dans les limites
import-loss-table-truncated = Tableau raccourci pour tenir dans les limites
import-loss-chart-truncated = Données du graphique raccourcies pour tenir dans les limites
import-loss-opaque = { $reason ->
    [media] Vidéo ou son non importé (pas d'image de repli)
    [ole] Objet incorporé non importé (pas d'image de repli)
    [math] Équation non importée (pas d'image de repli)
    [smartart] SmartArt non importé (pas d'image de repli)
   *[unknown] Objet non pris en charge non importé (pas d'image de repli)
}
import-loss-smartart-layout = SmartArt sans son dessin : son texte est posé en cartes, la disposition du diagramme est perdue
import-loss-unsupported-image = Image au format { $format } non importée
import-loss-hidden-slide = Slide masquée importée comme visible
import-loss-effects = Ombres, reflets et effets 3D perdus
import-loss-series-dropped = Un graphique en secteurs ne montre qu'une série : { $kept } gardée, { $dropped } écartées
import-loss-repeated-decor = { $slides ->
   [one] En-tête ou pied « { $text } » répété sur { $slides } slide omis : le thème dessine les siens
  *[other] En-tête ou pied « { $text } » répété sur { $slides } slides omis : le thème dessine les siens
}
import-loss-no-slot = Contenu omis : le layout choisi n'a pas de place pour lui
import-loss-moved-to-notes = Texte déplacé dans les notes de l'orateur : la couverture n'a pas de place pour lui
import-loss-items-dropped = Trop d'éléments sur la slide : { $dropped } éléments omis
import-loss-page-fitted = Page source de { $width } × { $height } pt, d'un autre format que 16:9 : contenu mis à l'échelle et centré
import-loss-paragraph-style = Alignement, interligne, espacement ou retrait d'un paragraphe ramené à celui de la boîte
import-loss-shape-style = { $effect ->
    [gradient] Dégradé rendu en couleur unie
    [picture] Image de remplissage étirée au cadre de la forme
    [dash] Trait en tirets rendu continu
    [arrow] Pointes de flèche du trait non dessinées
   *[geometry] Forme inconnue rendue en rectangle
}
import-loss-layout-dropped = Trop de layouts pour un pack : « { $layout } » n'a pas de widget, ses slides prennent le widget vierge et reçoivent son décor en éléments
import-loss-decor-truncated = { $omitted ->
    [one] Décor coupé pour tenir dans la taille d'un fichier de pack : { $omitted } élément omis
   *[other] Décor coupé pour tenir dans la taille d'un fichier de pack : { $omitted } éléments omis
}
import-loss-table-style = Style du tableau approché : ses fonds de cellule, bordures, largeurs de colonnes, hauteurs de lignes ou tailles de texte propres sont perdus
import-loss-overflow = L'élément « { $element } » dépasse le bord de la slide
import-loss-empty-data = Tableau ou graphique sans données : rien n'est posé
import-reference-unavailable = Pas d'écart visuel : { $cause ->
    [timeout] le rendu de référence a pris trop de temps
    [memory] le rendu de référence a demandé trop de mémoire
    [pages] le rendu de référence a { $reference ->
        [one] { $reference } page
       *[other] { $reference } pages
    } pour { $deck } dans le deck
    [missing] LibreOffice (soffice) est introuvable ; indiquez son chemin dans import.soffice
    [refused] LibreOffice est trouvé mais ne peut pas tourner ici ; indiquez son binaire dans import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), pas un script
   *[failed] le témoin n'a pas pu lire la présentation
}
import-region-suspect = Écart mis de côté, erreur connue du témoin : { $limit ->
    [autofit] il rétrécit un texte ajusté à sa boîte quand PowerPoint n'a enregistré aucune échelle
    [tracking] il dessine plus large un texte interlettré
    [chart] il ne dessine les graphiques qu'à peu près
    [default_font] il dessine dans sa police de repli un texte dont seuls les défauts de la présentation nomment la police
    [no_substitute] il n'a pas de substitut pour cette police et en dessine une autre
    [smart_art_style] il dessine le texte des SmartArt dans son propre style
   *[smart_art] il dessine le texte des SmartArt trop petit
}
import-font-substituted = { $family } remplacée par { $by }, aux métriques compatibles
import-font-missing = { $family } introuvable : le texte prend { $by }
import-font-restricted = { $family } : sa licence interdit d'embarquer certaines de ses faces dans le deck ; le texte de ces styles prend ses autres faces
import-font-restricted-substituted = { $family } ne peut pas être embarquée dans le deck (licence) : remplacée par { $by }, aux métriques compatibles
import-font-restricted-missing = { $family } ne peut pas être embarquée dans le deck (licence) : le texte prend { $by }
import-font-too-large = { $family } : fichiers trop gros pour être embarqués dans le deck ; le texte prend { $by }
import-font-missing-no-fallback = { $family } introuvable, comme la police du corps du thème : le texte est rendu avec la police par défaut du moteur
import-font-too-large-no-fallback = { $family } : fichiers trop gros pour être embarqués dans le deck, et la police du corps du thème est introuvable : le texte est rendu avec la police par défaut du moteur
import-font-restricted-no-fallback = { $family } ne peut pas être embarquée dans le deck (licence), et la police du corps du thème est introuvable : le texte est rendu avec la police par défaut du moteur
import-warning-effect-ignored = Effet non importé : { $detail }
import-warning-approximated = Rendu approché : { $detail }
import-warning-unreadable-item = Élément illisible ignoré : { $detail }
import-warning-unreadable-part = Partie illisible : { $detail }
import-warning-missing-part = Partie manquante : { $detail }
import-warning-unsupported-chart = Graphique non pris en charge : { $detail }
import-warning-unsupported-image = Format d'image non pris en charge : { $detail }
import-warning-oversized-image = Image trop grande pour être importée (nombre de pixels) : { $detail }
import-warning-external-image = Image liée hors du fichier, non importée : { $detail }
import-warning-unsafe-svg = Image SVG nettoyée de son contenu risqué, ou écartée : { $detail }
import-warning-unknown-table-style = Style de tableau inconnu : { $detail }
import-warning-unsafe-link = Lien refusé : { $detail }
import-warning-nesting-too-deep = Imbrication trop profonde, coupée : { $detail }
import-warning-font-embedded-unreadable = Police incorporée illisible : { $detail }
import-warning-truncated = Trop d'avertissements : les suivants sont omis
render-chart-too-many-values = trop de valeurs à dessiner ({ $count }, au plus { $max })

lint-at-slide = diapositive { $number } ({ $slide })
lint-at-element = diapositive { $number } ({ $slide }), élément { $element }
lint-underfilled = { $at } : le contenu ne remplit que { $fill } % de la zone de corps ; ajoutez du contenu, agrandissez-le ou prenez une mise en page plus aérée
lint-empty-body = { $at } : { $kind ->
    [headings] son corps ne contient que des lignes de titre et aucun contenu ; écrivez le contenu dessous, ou supprimez la diapositive
   *[empty] son corps est vide sous le titre ; écrivez le contenu que le titre annonce, ou supprimez la diapositive
}
lint-overflow = { $at } : { $side ->
    [page] déborde sur une autre page ; raccourcissez le texte ou scindez la diapositive
    [right] dépasse le bord droit de { $pt } pt ; raccourcissez-le ou rétrécissez-le
   *[bottom] dépasse le bord bas de { $pt } pt ; raccourcissez le texte ou scindez la diapositive
}
lint-overlap = { $at } : son texte est dessiné sur { $with } ({ $pct } % du plus petit) ; déplacez ou redimensionnez l’un des deux
lint-placeholder = { $at } : { $field } contient encore le texte provisoire « { $text } » ; écrivez le vrai texte
lint-title-count = { $at } : son titre annonce { $said }, mais aucun groupe de son contenu n’en compte autant (le plus grand en a { $shown }) ; accordez le titre et la slide
lint-param-weights-count = { $at } : son ratio { $param } a { $parts ->
    [one] { $parts } part
   *[other] { $parts } parts
    } pour { $columns ->
    [one] { $columns } colonne
   *[other] { $columns } colonnes
    }, les colonnes sont donc égales ; choisissez un ratio à { $columns ->
    [one] { $columns } part
   *[other] { $columns } parts
    }, ou equal
lint-param-zero-total = { $at } : les valeurs de { $param } ont un total nul, l’élément est donc dessiné vide ; donnez à un segment au moins une valeur positive
lint-param-negative-value = { $at } : une valeur de { $param } est négative, l’élément est donc dessiné vide ; utilisez zéro ou plus
lint-param-missing-target = { $at } : le mode progression n’a pas de { $param }, la barre est donc dessinée vide ; indiquez la valeur qui la remplit
lint-param-target-not-positive = { $at } : son { $param } n’est pas supérieur à zéro, la barre est donc dessinée vide ; indiquez une cible supérieure à zéro
lint-param-unknown-endpoint = { $at } : un lien de { $param } va de « { $from } » à « { $to } », mais l’une de ces clés n’appartient à aucun item, il n’est donc pas dessiné ; utilisez la clé d’un item existant
lint-param-self-link = { $at } : un lien de { $param } relie « { $key } » à lui-même, il n’est donc pas dessiné ; reliez deux items différents
lint-param-duplicate-link = { $at } : le lien de { $param } de « { $from } » à « { $to } » est donné deux fois, il n’est donc dessiné qu’une fois ; supprimez la copie
lint-param-cycle = { $at } : le lien de { $param } de « { $from } » à « { $to } » ferme une boucle, il n’est donc pas dessiné ; orientez les liens dans un seul sens
lint-param-duplicate-key = { $at } : plusieurs items de { $param } ont la clé « { $key } », seul le premier est donc dessiné ; donnez à chaque item sa propre clé
lint-param-missing-cells = { $at } : une ligne de { $param } a { $found ->
    [one] { $found } valeur
   *[other] { $found } valeurs
    } pour { $expected ->
    [one] { $expected } colonne
   *[other] { $expected } colonnes
    }, les valeurs manquantes sont donc dessinées vides ; ajoutez les valeurs manquantes
lint-param-extra-cells = { $at } : une ligne de { $param } a { $found ->
    [one] { $found } valeur
   *[other] { $found } valeurs
    } pour { $expected ->
    [one] { $expected } colonne
   *[other] { $expected } colonnes
    }, les valeurs en trop ne sont donc pas dessinées ; supprimez-les
lint-param-several-recommended = { $at } : { $count ->
    [one] { $count } item de { $param } est marqué recommandé
   *[other] { $count } items de { $param } sont marqués recommandés
    }, seul le premier est donc mis en avant ; n’en gardez qu’un
lint-param-span-columns = { $at } : son { $param } couvre { $span ->
    [one] { $span } colonne
   *[other] { $span } colonnes
    } alors qu’il n’y a que { $columns ->
    [one] { $columns } colonne
   *[other] { $columns } colonnes
    }, la première cellule est donc dessinée à taille simple ; ajoutez des colonnes, ou choisissez une valeur qui n’en couvre qu’une
lint-unchanged-slides = { $slides } : le rendu n’a pas changé, donc rien de ce que voit l’utilisateur n’a changé ; ne l’annoncez pas comme fait ; vérifiez que la mise en page ou le widget lit ce qui a été réglé (un cadre dans un emplacement en flux, un paramètre que son mode ignore)
lint-unchanged-deck = l’apparence de la présentation a changé mais le rendu d’aucune diapositive, donc rien de ce que voit l’utilisateur n’a changé ; ne l’annoncez pas comme fait ; vérifiez qu’une diapositive lit ce qui a été réglé (un jeton qu’aucun widget n’utilise, un thème déjà en vigueur)
lint-unavailable = L’écriture est faite, mais le lint des diapositives n’a pas pu s’exécuter ({ $reason }) : aucun constat n’est rapporté ; vérifiez la présentation avec deck_outline avant de la dire propre.
lint-reason-stale = le dernier rendu de la présentation n’a pas abouti
lint-review-unavailable = La revue de la présentation n’a pas pu s’exécuter ({ $reason }) : on ne sait rien de ses avertissements ; vérifiez la présentation avec deck_outline avant de la dire propre.
review-text-gone = Retiré de la présentation sans que ce soit demandé : { $tokens }. Vérifiez que c’était voulu.
review-text-gone-more = Retiré de la présentation sans que ce soit demandé : { $tokens } et { $more } autres. Vérifiez que c’était voulu.
review-text-stale = « { $old } » est devenu « { $new } » sur { $done }, mais l’ancien texte figure encore sur { $left }. Appliquez-y aussi le changement si la demande le couvre.
review-list-more = { $list } et { $more } autres
lint-count-2 = deux
lint-count-3 = trois
lint-count-4 = quatre
lint-count-5 = cinq
lint-count-6 = six
lint-count-7 = sept
lint-count-8 = huit
# Left empty on purpose: "neuf" also means "new", so it would raise false counts.
lint-count-9 = { "" }
lint-count-10 = dix
lint-count-measures = ans, an, années, année, mois, semaines, semaine, jours, jour, heures, heure, h, minutes, minute, min, secondes, millions, million, milliards, milliard, mille, k, m, md, fois, kg, km, go, to, mo, eur, euros, euro, usd, dollars, janvier, février, mars, avril, mai, juin, juillet, août, septembre, octobre, novembre, décembre
lint-count-labels = étape, phase, partie, chapitre, page, slide, diapositive, section, niveau, tour, version, jour, semaine, année, trimestre, n°, no, sur, module, leçon, annexe, figure, tableau, point, numéro, acte, saison, épisode
lint-count-ranks = top, meilleur, meilleurs, meilleures, pires
lint-param-short-trend = { $at } : une tendance de { $param } n’a qu’un nombre, donc aucune courbe n’est dessinée ; donnez au moins deux nombres, ou retirez-la
lint-param-gauge-range = { $at } : une jauge de { $param } a un maximum qui n’est pas au-dessus de son minimum, donc seule sa piste est dessinée ; fixez un maximum au-dessus du minimum
