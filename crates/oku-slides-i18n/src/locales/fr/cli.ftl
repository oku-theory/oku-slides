cli-reading = lecture de { $path }
cli-invalid-deck = deck invalide : { $path }
cli-deck-valid = deck valide : { $slides } slides
cli-deck-issue = problème { $code } : { $issue }
cli-rendered = { $pages } pages → { $out } (compilation { $compile }, SVG { $svg })
cli-asset-added = asset { $path } → { $id }
cli-saved = { $path } : { $pages } pages, PDF { $pdf } Ko, sources { $sources } Ko
cli-opened = { $path } : { $slides } slides, { $assets } assets, { $fonts } polices
cli-extracted = extrait dans { $dir }
cli-knowledge-extracted = connaissances : { $files } fichiers, { $images } images dans { $dir }
cli-stripped = { $path } : copie sans sources
cli-pdf-modified = le PDF a été modifié par un autre outil après Oku Slides
cli-tag-bases-unsaved = { $path } : enregistré sans les données des versions étiquetées { $tags } : les lire à ces étiquettes échouera dans ce fichier
cli-iterations = --iterations doit être > 0
cli-no-block = le deck n'a aucun bloc à modifier
cli-blob-missing = blob des sources introuvable
cli-roundtrip-mismatch = le deck relu diffère du deck enregistré
cli-bench-world = création du monde (polices)       { $time }
cli-bench-first = première compilation              { $time }  ({ $pages } pages)
cli-bench-same = recompilation sans changement     { $time }
cli-bench-edited-text = Texte modifié { $n }
cli-bench-edit = recompilation après set_text      { $time }
cli-bench-svg = SVG de toutes les slides          { $time }  ({ $each } par slide)
cli-bench-pdf = export PDF                        { $time }  ({ $size } Ko)
cli-bench-embed = ajout du blob des sources         { $time }
cli-bench-extract = relecture du blob                 { $time }
cli-bench-roundtrip = aller-retour du deck              identique
cli-bench-history = cran d'historique                   { $mean } ms en moyenne, p50 { $p50 } ms
cli-serving = Oku Slides (dev) sur http://{ $host }:{ $port }
cli-serving-token = ouvrez { $url } (le jeton vaut jusqu'à l'arrêt du serveur)
cli-models-dir = modèles de dictée : { $dir }
cli-stopped = serveur arrêté
cli-not-found = introuvable
cli-bad-request = requête invalide : { $reason }
cli-sse-full = trop de flux d'évènements déjà ouverts
cli-forbidden = requête refusée : elle ne vient pas de l'interface locale
cli-unauthorized = requête refusée : jeton d'accès absent ou faux
cli-exposed = écoute sur { $host } : le serveur est joignable depuis le réseau ; seuls les clients qui présentent le jeton de ce lancement sont servis. Gardez [serve] host sur 127.0.0.1 si le réseau ne vous sert pas
cli-imported = { $path } : { $slides ->
       [one] { $slides } slide
      *[other] { $slides } slides
    }, { $pages ->
       [one] { $pages } page
      *[other] { $pages } pages
    }, { $losses ->
       [one] { $losses } perte
      *[other] { $losses } pertes
    }, { $requests ->
       [one] { $requests } demande de widget
      *[other] { $requests } demandes de widget
    }
cli-import-write-failed = impossible d'écrire le deck importé { $path }
cli-import-hifi-no-target = --pack et --theme sont propres au mode retrofit : l'import haute fidélité (--mode hifi) génère son propre pack et son propre thème
cli-import-reference-hifi-only = --reference appartient au mode hifi : un import retrofit n'est pas comparé à un rendu de référence
cli-import-scored = Écart visuel à { $witness } : { $mean } en moyenne, { $above ->
    [0] aucune slide
    [one] { $above } slide
   *[other] { $above } slides
} au-delà de { $threshold }
cli-import-unscored = { $reason }

cli-about = Rendu et stockage des decks Oku Slides
cli-arg-fonts = Dossier de polices supplémentaires (TTF/OTF) ; défaut : paths.fonts des réglages
cli-cmd-check = Vérifie un deck et sa base de connaissances
cli-arg-deck = Deck (JSON ou .oku-slides.pdf)
cli-cmd-render = Rend chaque slide en SVG, avec les boîtes des éléments
cli-arg-input = deck.json ou fichier .oku-slides.pdf
cli-arg-out = Dossier de sortie
cli-arg-theme = Remplace le thème du deck : un thème intégré ou de la bibliothèque, par son espace de noms, son id ou son nom
cli-cmd-save = Enregistre un deck en .oku-slides.pdf (PDF + blob des sources)
cli-arg-output = Fichier à écrire
cli-arg-assets = Dossier d'assets : chaque fichier devient un asset sha256:…
cli-arg-embed-fonts = Joint aussi les polices de --fonts aux sources
cli-cmd-open = Rouvre un .oku-slides.pdf : extrait le deck, ses assets et sa base de connaissances
cli-arg-extract = Dossier où écrire deck.json, assets/, fonts/ et la base de connaissances (knowledge/) ; les fichiers existants sont écrasés, aucun n'est supprimé
cli-cmd-strip = Copie d'un .oku-slides.pdf, sans le blob des sources
cli-cmd-bench = Mesure les temps de compilation et d'export
cli-arg-iterations = Mesures par étape
cli-cmd-schema = Affiche le schéma JSON des opérations
cli-cmd-serve = Serveur de développement : l'interface dans un navigateur, sans Tauri
cli-arg-serve-input = Deck à ouvrir (.oku-slides.pdf ou .json)
cli-arg-port = Port d'écoute ; défaut : serve.port des réglages
cli-arg-ui = Dossier de l'interface compilée (ui/dist)
cli-cmd-usage = Additionner l'usage de l'agent enregistré dans des decks
cli-arg-usage-decks = Decks (.oku-slides.pdf ou JSON) ; un tour présent dans plusieurs compte une fois
cli-arg-usage-by = Regrouper les lignes par jour, mois, modèle, agent, onglet ou deck (jours UTC)
cli-arg-usage-since = Premier jour UTC gardé (AAAA-MM-JJ)
cli-arg-usage-until = Dernier jour UTC gardé (AAAA-MM-JJ)
cli-arg-usage-json = Afficher le rapport en JSON
cli-cmd-import = Importe une présentation PowerPoint (.pptx) en deck .oku-slides.pdf
cli-arg-pptx = Présentation PowerPoint (.pptx)
cli-arg-mode = retrofit : le contenu sur un pack et un thème existants ; hifi : copie fidèle, sur un pack et un thème générés pour elle
cli-arg-pack = Pack de layouts pour retrofit (espace de noms, id ou dossier) ; répétable, essentiel par défaut
cli-arg-import-theme = Thème cible : un thème intégré ou de la bibliothèque, par son espace de noms, son id ou son nom ; défaut : le thème par défaut
cli-arg-report = Écrit aussi le rapport d'import (JSON) : pertes, replis, couverture
cli-arg-no-system-fonts = En mode hifi, ne cherche pas les polices de la présentation parmi celles du système
cli-arg-reference = En mode hifi, comparer chaque slide à un rendu de référence de la présentation : auto (le défaut : [import] witness, sinon office2pdf), office2pdf, soffice (LibreOffice) ou non (none)

cli-cmd-replay = Rejoue les consignes d'un scénario avec un agent, étape par étape
cli-cmd-replay-run = Rejoue les étapes du scénario avec un agent : images des slides, point de reprise, réponses et coût de chaque étape
cli-arg-replay-scenario = Fichier du scénario (scenario.toml)
cli-arg-replay-agent = Préréglage d'agent des réglages, avec un modèle facultatif (préréglage:modèle) ; deux joints par + (simple+complexe) font passer l'aiguilleur de tours entre eux ; défaut : les cibles des réglages
cli-arg-replay-steps = Étapes à rejouer : 23..60, 23 ou 23..
cli-arg-replay-from = Rejoue de cette étape jusqu'à la fin, en reprenant au point de reprise de --base
cli-arg-replay-base = Dossier d'agent d'une exécution précédente dont le point de reprise sert de départ
cli-arg-replay-variant = Dossier dont instructions/ et packs/ sont installés pour l'exécution
cli-arg-replay-keep-pins = Garder les packs et thèmes épinglés par le deck de départ ou le point de reprise, au lieu de les passer à la version courante de la bibliothèque avant la première étape
cli-arg-replay-fulfilment-judge = Juge de complétude du run, en preset ou preset:modèle ; son preset doit déclarer confine ; désactivé sauf indication, jamais repris des réglages de l’app
cli-arg-replay-out = Dossier des exécutions ; défaut : runs/ à côté du scénario
cli-arg-replay-step-timeout = Temps accordé à chaque étape, en millisecondes
cli-cmd-replay-judge = Juger de nouveau un dossier d'exécution, sur place, selon la grille
cli-arg-replay-run-dir = Dossier d'agent de l'exécution à juger
cli-arg-replay-judge-final-only = Ne juger que la présentation finale ; les anciens verdicts des étapes sont supprimés
cli-arg-replay-judge = Commande du juge, découpée comme une ligne de shell mais jamais lancée par un shell ; par défaut : claude -p
cli-arg-replay-judge-model = Modèle de la commande du juge par défaut
cli-arg-replay-judge-samples = Appels du juge par passe, moyennés (au moins 1)
cli-arg-replay-final-judge-samples = Appels au juge sur la présentation finale, moyennés (par défaut : --judge-samples)
cli-arg-replay-judge-timeout = Temps accordé au juge pour chaque étape, en secondes
cli-arg-replay-final-judge-timeout = Temps accordé au juge pour le deck final, en secondes
cli-arg-replay-no-judge = Ne pas juger l'exécution
cli-replay-step = Étape { $step } terminée en { $seconds } s, slides modifiées : { $changed }
cli-replay-packs-updated = Mises à jour de packs et de thèmes adoptées au départ, épingles déplacées : { $count }
cli-replay-model-not-used = { $used ->
    [none] L’agent ne propose aucun choix de modèle : le modèle { $asked } n’a pas été utilisé.
   *[other] L’agent a tourné sur le modèle { $used }, pas sur { $asked } : donnez un identifiant de modèle que l’agent propose.
}
cli-replay-done = Exécution écrite dans { $dir }. Étapes : { $steps }, coût connu : { $cost } USD, étapes au coût inconnu : { $unknown }, réponses signalées : { $flagged }
cli-replay-judge-step = Étape { $step } jugée : { $headline }/5
cli-replay-judge-step-unjudged = Étape { $step } non jugée : { $reason }
cli-replay-judge-final = Deck final jugé : { $headline }/5
cli-replay-judge-final-unjudged = Deck final non jugé : { $reason }
cli-replay-judged = Exécution { $dir } jugée de nouveau. Coût connu : { $cost } USD, passes au coût inconnu : { $unknown }
cli-replay-no-manifest = pas de manifest.json dans le dossier du pack
cli-replay-stack-closed = l'agent a cessé d'envoyer des événements avant la fin du tour
cli-replay-no-tab = l'espace de travail du rejeu n'a aucun onglet
cli-replay-error-read = Impossible de lire { $path } : { $message }
cli-replay-error-toml = { $path } n'est pas un scénario valide : { $message }
cli-replay-error-missing-file = Fichier { $path } de l'étape { $step } introuvable
cli-replay-error-path-outside-scenario = Le chemin { $path } de l'étape { $step } sort du dossier du scénario
cli-replay-error-unsorted-steps = L'étape { $step } n'est pas à sa place : les numéros d'étape doivent croître
cli-replay-error-empty-scenario = Le scénario { $path } n'a aucune étape
cli-replay-error-bad-range = Plage d'étapes invalide « { $text } » : attendu 23..60, 23 ou 23..
cli-replay-error-bad-weights = Poids des notes invalides : { $reason }
cli-replay-error-unanswered-ask = Aucune règle ni valeur par défaut ne répond à la question de l'agent « { $question } »
cli-replay-error-choice-not-offered = La réponse à « { $question } » ne fait pas partie de ses options : { $labels }
cli-replay-error-rule-kind-mismatch = La règle { $rule } pour « { $question } » fixe { $field }, que n'accepte pas une question { $ask }
cli-replay-error-bad-agent = Agent invalide « { $text } » : attendu préréglage, préréglage:modèle, ou deux de ceux-ci joints par +
cli-replay-error-run-record-invalid = Relevé d'exécution invalide { $path } : { $message }
cli-replay-error-write = Impossible d'écrire { $path } : { $message }
cli-replay-error-unknown-preset = Aucun préréglage d'agent « { $preset } » ; préréglages connus : { $known }
cli-replay-error-pack-refused = Pack { $pack } refusé : { $diagnostics }
cli-replay-error-out-dir-tracked = Le dossier de sortie { $path } est dans un dépôt git et n'est pas ignoré : ajoutez-le à .gitignore ou choisissez un autre dossier
cli-replay-error-out-dir-check = Impossible de savoir si git suit le dossier de sortie { $path } : { $message }
cli-replay-error-missing-checkpoint = Reprise impossible : le point de reprise de l'étape { $step } manque ({ $path })
cli-replay-error-step-failed = Échec de l'étape { $step } : { $error } ; run.json garde les étapes faites
cli-replay-error-theme-refused = Le thème « { $theme } » ne peut pas être appliqué : { $message }
cli-replay-error-pack-update-refused = Le deck de départ a refusé une mise à jour de pack ou de thème : { $message }
cli-replay-error-no-step-in-range = Aucune étape du scénario dans { $range }
cli-replay-error-run-exists = Le dossier d'exécution { $path } existe déjà
cli-replay-error-verdict-parse = La réponse du juge n'est pas un verdict valide : { $message }
cli-replay-error-judge-error = Échec du juge : { $message }
cli-replay-error-judge-timeout = Le juge n'a pas répondu en { $seconds } s
cli-replay-error-child-timeout = La commande ne s'est pas terminée en { $seconds } s
cli-replay-error-child-failed = Échec de la commande ({ $status }) : { $stderr }
cli-replay-error-child-output-too-large = La commande a écrit plus de { $limit } octets
cli-replay-error-child-spawn = Impossible de lancer { $program } : { $message }
cli-replay-error-bad-judge-command = Commande du juge « { $text } » invalide : { $message }
cli-replay-error-judge-not-found = Programme du juge { $program } introuvable
cli-replay-error-scenario-mismatch = L'exécution { $run } n'est pas une exécution du scénario { $scenario } : { $reason }
cli-replay-error-duplicate-agent = L'agent { $agent } est donné deux fois : chaque agent a besoin de son propre dossier d'exécution
cli-replay-error-agents-failed = Agents en échec : { $agents }
cli-replay-error-router-unavailable = L'aiguilleur de tours ne peut pas démarrer : { $message }
cli-cmd-replay-compare = Comparer des exécutions côte à côte dans une page HTML : notes, écarts avec la première exécution, coût et images des diapositives
cli-arg-replay-compare-runs = Dossiers d'agent des exécutions à comparer (au moins deux) ; la première sert de référence aux écarts
cli-arg-replay-compare-out = Fichier HTML à écrire ; défaut : compare.html à côté du dossier de la première exécution
cli-replay-compare-row = { $agent } : note globale { $headline } ({ $delta } par rapport à la première), moyenne des étapes { $steps }, coût { $cost } USD, tours de coût inconnu : { $unknown }, réponses signalées : { $flagged }
cli-replay-compare-routes = { $agent } : simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } repli
   *[other] { $fallbacks } replis
}
cli-replay-compare-cache = { $agent } : { $share } % de l’entrée lue depuis le cache du prompt
cli-replay-compare-cache-unknown = { $agent } : part lue du cache inconnue (une étape sans compte de cache)
cli-replay-compared = Comparaison écrite dans { $path }
cli-replay-agent-failed = { $agent } a échoué : { $error }
cli-replay-error-compare-too-few = Il faut au moins deux exécutions pour les comparer
cli-replay-error-compare-mismatch = Ces exécutions ne sont pas comparables : elles diffèrent par { $field }
replay-report-started = démarrée { $at }
replay-report-judge = juge { $model } · grille { $rubric }
replay-report-not-judged = non jugée
replay-report-resumed = Reprise à l'étape { $step } depuis le point de contrôle { $checkpoint } de { $run }
replay-report-totals = Totaux
replay-report-cost = coût { $cost } USD
replay-report-unknown-turns = { $unknown } tours de coût inconnu
replay-report-duration-flagged = durée { $seconds } s · réponses signalées : { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = lu du cache { $share } %
replay-report-fulfilment = { $agent } : juge de complétude, coût { $cost } USD ({ $share } % du coût de l’agent et du juge, { $unknown } de coût inconnu), trouvé { $found }, rien { $nothing }, échoué { $failed }, non reconnu { $other }
replay-report-step = Étape { $id }
replay-report-skipped = ignorée
replay-report-manual-edit = modification manuelle
replay-report-step-unknown = (étape absente du scénario)
replay-report-reference-text = Texte de référence
replay-report-reference = Référence
replay-report-substitutions = Substitutions
replay-report-slides = Diapositives
replay-report-judge-title = Juge
replay-report-answers = Réponses
replay-report-warning = avertissement : { $text }
replay-report-stopped = arrêtée : { $reason }
replay-report-error = erreur : { $text }
replay-report-deck = Deck
replay-report-final-deck = Deck final
replay-report-verdict = note { $headline }/5 · écart { $spread } · échantillons { $samples }
replay-report-sample = Échantillon { $n }
replay-report-slide-comment = diapositive { $slide } : { $comment }
replay-report-unjudged = non jugée : { $reason }
replay-report-raw-output = Sortie brute du juge
replay-report-layout-richness = richesse des mises en page
replay-report-widget-craft = qualité des widgets
replay-report-hierarchy-polish = soin de la hiérarchie
replay-report-defects = défauts
replay-report-instruction-fidelity = respect des consignes
replay-report-fact-fidelity = exactitude des faits
replay-report-picture-unavailable = { $caption } (image indisponible)
replay-report-flagged = signalée (par défaut)
replay-report-comparison = Comparaison
replay-report-comparison-title = Comparaison - { $scenario }
replay-report-vs-first = Notes par rapport à la première exécution
replay-report-col-agent = agent
replay-report-col-headline = note
replay-report-col-steps-mean = moyenne des étapes
replay-report-col-cost = coût (USD)
replay-report-col-duration = durée
replay-report-col-flagged = réponses signalées
replay-report-col-routes = aiguillage
replay-report-routes = simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } repli
   *[other] { $fallbacks } replis
}
replay-report-col-lint = lint des diapositives
replay-report-col-cache = lu du cache
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] lint des diapositives : aucun défaut
   *[other] lint des diapositives : { $counts }
}
replay-report-lint-blocking = { $errors } bloquants
replay-report-step-missing = étape absente de cette exécution
replay-report-final-decks = Decks finaux
replay-report-cost-unknown = { $cost } (+{ $unknown } tours de coût inconnu)
replay-report-train-title = Entraînement
replay-report-train-best = meilleure variante { $path }
replay-report-train-curve = Score d'entraînement par itération
replay-report-train-iterations = Itérations
replay-report-train-col-train = { $agent } entraînement
replay-report-train-col-holdout = { $agent } contrôle
replay-report-train-col-kept = gardée
replay-report-train-col-reason = raison
replay-report-train-col-rationale = justification
replay-report-train-diff = Meilleure variante comparée à la variante de départ
replay-report-train-binary = Fichier binaire, non affiché
replay-report-train-unchanged = La meilleure variante est la variante de départ
cli-replay-error-variant-layout = Variante { $path } refusée : { $reason }
cli-replay-error-bad-train-config = Option d'entraînement invalide : { $reason }
cli-replay-error-baseline-failed = Le rejeu de référence n'a donné aucun score : { $reason }
cli-replay-error-train-not-resumable = L'entraînement ne peut pas reprendre : { $reason ->
       [no-setup] son train.json est antérieur à --resume et n'enregistre aucune configuration
       [older-format] son train.json a été écrit par une version plus ancienne, dont celle-ci ne peut pas lire les scores
       [scenario-differs] le scénario diffère de celui de l'entraînement
       [train-range-differs] la plage d'entraînement diffère de celle enregistrée
       [holdout-range-differs] la plage de contrôle diffère de celle de l'entraînement
       [start-variant-differs] la variante de départ diffère de celle de l'entraînement
       [judge-differs] le juge diffère de celui de l'entraînement
       [judge-samples-differ] le nombre d'échantillons du juge diffère de celui de l'entraînement
       [final-judge-samples-differ] le nombre d'échantillons du juge sur le deck final diffère de celui de l'entraînement
       [rubric-differs] la grille diffère de celle de l'entraînement
       [pins-frozen-in-training] l'entraînement a figé ses pins : reprenez-le avec --keep-pins
       [pins-adopted-in-training] l'entraînement a adopté les pins de la bibliothèque : reprenez-le sans --keep-pins
       [train-base-differs] le point de reprise de la plage d'entraînement diffère de celui enregistré
       [holdout-base-differs] le point de reprise de la plage de contrôle diffère de celui de l'entraînement
       [agents-differ] les agents diffèrent de ceux de l'entraînement
       [baseline-scores-missing] ses scores de référence manquent
       [scores-mismatch] ses scores ne correspondent pas à ses agents
       [note-missing] sa note { $path } manque
      *[best-variant-changed] la meilleure variante { $path } a changé depuis qu'elle a été retenue
    }
cli-replay-error-unknown-cost = { $turns } tours ou appels ont un coût inconnu : passez --allow-unknown-cost pour continuer l'entraînement
cli-replay-error-optimizer-wrote-outside = L'optimiseur a modifié { $path }, hors de son dossier de variante : entraînement arrêté
cli-replay-error-optimizer-failed = L'optimiseur a échoué : { $message }
cli-replay-error-child-io = Impossible de lire la sortie de { $program } : { $message }
cli-replay-error-guard-too-many-files = { $root } contient plus de { $limit } entrées à surveiller pendant l'entraînement
cli-replay-error-judge-samples-too-few = L’entraînement demande au moins 2 échantillons du juge sur la présentation finale, pas { $samples }
cli-replay-error-base-step-failed = L'étape { $step } de l'exécution de base { $path } a échoué : impossible d'en repartir
cli-cmd-replay-train = Entraîner des variantes d'instructions et de packs : un optimiseur les propose, les rejeux et le juge les notent
cli-arg-replay-train-base = Dossier d'agent d'une exécution antérieure dont les points de reprise servent aux deux plages
cli-arg-replay-train-train = Étapes sur lesquelles les variantes sont entraînées : 23..60, 23 ou 23..
cli-arg-replay-train-holdout = Étapes mises de côté pour vérifier qu'une variante ne régresse pas
cli-arg-replay-train-iterations = Nombre maximal d'itérations après la référence
cli-arg-replay-train-max-cost = Plafond de coût en USD : aucune itération ne démarre une fois atteint
cli-arg-replay-train-out = Dossier de l'entraînement ; par défaut : train/ à côté du scénario
cli-arg-replay-train-variant = Dossier de la variante de départ (instructions/ et packs/) ; par défaut : les instructions intégrées
cli-arg-replay-train-optimizer = Commande de l'optimiseur, découpée comme une ligne de shell mais jamais lancée par un shell ; par défaut : claude -p
cli-arg-replay-train-optimizer-timeout = Temps accordé à l'optimiseur pour chaque proposition, en secondes
cli-arg-replay-train-final-judge-samples = Appels au juge sur la présentation finale de chaque plage, moyennés (au moins 2)
cli-arg-replay-train-allow-unknown-cost = Continuer l'entraînement quand des appels n'indiquent pas leur coût
cli-arg-replay-train-resume = Reprendre l'entraînement déjà présent dans le dossier de sortie, en réutilisant ses rejeux terminés et jugés
cli-replay-train-done = Entraînement écrit dans { $dir }. Itérations : { $iterations }, meilleure variante : { $best }, coût connu : { $cost } USD, appels de coût inconnu : { $unknown }
cli-replay-error-bad-optimizer-command = Commande de l'optimiseur « { $text } » invalide : { $message }
cli-replay-error-optimizer-not-found = Programme de l'optimiseur { $program } introuvable
