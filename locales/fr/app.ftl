# Textes de l'appli (SPEC.md §Překlady). Les clés sont stables, seul le libellé change.

language-name = Français

# Fenêtre
close = Fermer

# Dossier des projets
root-title = Dossier de vos projets
root-intro = L'agent travaillera uniquement dans ce dossier. Chacun de ses sous-dossiers est un projet.
root-chosen = Dossier choisi :
root-becomes-projects = Ces sous-dossiers deviendront des projets et l'agent y aura accès :
root-use = Utiliser ce dossier
root-choose = Choisir un autre dossier
picker-opening = Ouverture…
root-default = Utiliser le dossier par défaut
root-change = Modifier
root-change-note = Les données des projets de l'ancien dossier restent enregistrées. Elles s'appliqueront de nouveau si vous y revenez.
root-cancel = Retour
root-retry = Réessayer
root-open = Ouvrir le dossier
root-open-failed = Impossible d'ouvrir le dossier : { $reason }
root-label = Dossier des projets :
root-lost = Le dossier des projets n'est pas disponible, l'agent ne peut pas travailler sur les projets pour l'instant.
root-overlaps-app = Ce dossier ne peut pas être utilisé, car il contient aussi des fichiers de BoxMyBot et l'agent pourrait modifier leurs réglages. Choisissez un dossier réservé aux projets.
root-network = Un dossier réseau ne peut pas être utilisé, car la corbeille et le suivi des modifications n'y fonctionnent pas. Choisissez un dossier sur cet ordinateur.
root-not-folder = Ce n'est pas un dossier. Choisissez un dossier sur cet ordinateur.
root-unavailable = Le dossier n'est pas disponible ({ $reason }). Vérifiez qu'il existe et que vous y avez accès.

# Projets
projects = Projets
projects-empty = Aucun projet pour l'instant. Un projet est un sous-dossier de ce dossier : créez-le sur l'ordinateur ou demandez-le à l'agent.
projects-duplicate = { $path } : le dossier « { $name } » figure deux fois (seules les majuscules diffèrent)

projects-not-full-path = { $path } : à la place de « { $name } », il faut le chemin complet du dossier du projet
project-attach-changed = Les dossiers ont changé entre-temps. Choisissez de nouveau le dossier.

# À propos
about = À propos
about-version = Version { $version }
about-author = Créé par NašeApka
about-news = Nouveautés
about-no-news = Aucune modification pour l'instant
change-new = Nouveauté
change-improvement = Amélioration
change-change = Modification
change-fix = Correction

# Réglages
settings = Réglages
settings-theme = Apparence :
theme-system = Comme le système
theme-light = Clair
theme-dark = Sombre
settings-language = Langue :
language-system = Comme le système
settings-update-check = Rechercher les mises à jour
settings-repair = Réparer l’app…
settings-autostart = Lancer à l'ouverture de session
settings-uninstall = Désinstaller BoxMyBot

# Désinstallation depuis la fenêtre (Linux et macOS)
uninstall-title = Désinstaller { $app }
uninstall-text = L'appli va se fermer et être supprimée de l'ordinateur. Les identifiants et secrets enregistrés sont toujours effacés.
uninstall-commands-run = Des commandes de l'agent tournent en arrière-plan (par exemple un serveur web). La désinstallation les arrêtera.
uninstall-delete-data = Supprimer aussi les réglages et Linux, avec tout ce que les projets y ont enregistré ({ $size })
uninstall-kept = Les dossiers des projets et les sauvegardes sur GitHub sont conservés.
uninstall-agents = Retirez vous-même la connexion dans les agents : dans Claude l'extension BoxMyBot, dans Codex la section [mcp_servers.boxmybot] du fichier config.toml.
uninstall-trash = Mettre simplement l'appli à la corbeille n'efface ni les données ni les identifiants.
uninstall-confirm = Désinstaller
technical-detail = Détail technique
uninstall-left = BoxMyBot est désinstallé, mais des éléments restent sur l'ordinateur. Les dossiers des projets n'ont pas changé.
uninstall-left-passwords = Impossible d'effacer les mots de passe et secrets enregistrés, car le trousseau du système ne tourne pas ou est verrouillé. Supprimez-les dans l'application Mots de passe et clés ; leur nom commence par boxmybot/.
uninstall-left-passwords-macos = Impossible d'effacer les mots de passe et secrets enregistrés, car le trousseau du système n'est pas disponible. Supprimez-les dans l'application Trousseau d'accès.
uninstall-left-other = Reste : { $item }
uninstall-failed = La désinstallation a échoué : { $reason }
uninstall-ok = OK
uninstall-done = { $app } est désinstallé.
uninstall-data-kept = Les réglages et les données sont conservés ; pour les supprimer, réinstallez puis désinstallez en cochant la case.
# Ce qui reste après la désinstallation, phrase propre à l'appli ; vide = rien.
uninstall-done-note = Les dossiers des projets n'ont pas changé. Retirez la connexion dans les agents : dans Claude l'extension BoxMyBot, dans Codex la section [mcp_servers.boxmybot] du fichier config.toml.
misplaced = BoxMyBot ne peut pas être lancé ainsi. Installez-le avec la commande du guide sur la page de l'appli et lancez-le depuis le dossier Applications.
uninstall-not-installed = L'appli n'est pas installée à l'emplacement habituel.

# Mises à jour
update-available = La version { $version } est disponible
update-install = Mettre à jour
update-download = Télécharger
update-failed = La mise à jour a échoué : { $reason }
update-checksum-mismatch = la somme de contrôle ne correspond pas (attendu { $expected }, téléchargé { $actual })
update-size-mismatch = la taille ne correspond pas (attendu { $expected } o, téléchargé { $actual } o)
update-bad-signature = la signature de la version ne correspond pas à la clé de NašeApka
update-wrong-app = la description de la version appartient à une autre appli ({ $app })
update-bad-package = la description de la version contient un paquet non valide { $name }
update-not-supported = sur ce système, l'appli ne se met pas à jour toute seule
update-installer-failed = impossible de lancer le programme d'installation : { $reason }
update-repair-unavailable = cette version ne peut plus être téléchargée pour cet ordinateur
repair-title = Réparer { $app } ?
repair-text = L’app va retélécharger et réinstaller sa version. Les paramètres et les données sont conservés.
repair-confirm = Réparer
repair-failed = La réparation a échoué : { $reason }
repair-needs-update = Seule la version la plus récente peut être réparée. Mettez à jour vers la version { $version }, ce qui répare aussi l’app.
update-replace-failed = impossible d'installer la nouvelle version, la précédente est conservée : { $reason }

# Icône et arrière-plan
tray-open = Ouvrir
tray-quit = Quitter

# Menu de la fenêtre sur macOS
menu-about = À propos de { $app }
menu-hide = Masquer { $app }
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-close-window = Fermer la fenêtre
menu-quit = Quitter { $app }
tray-error = { $app } – un problème est survenu
tray-stopped = { $app } – travail arrêté
tray-stop-work = Arrêter le travail
tray-resume = Reprendre
stop-work = Arrêter le travail
resume-work = Reprendre
work-stopped = Le travail est arrêté. Les agents ne peuvent rien faire et Linux est éteint jusqu'à ce que vous cliquiez sur Reprendre.
work-stopped-nothing = Rien n'était en cours.
work-stopped-transfer = Transfert interrompu dans le projet { $project } : { $command } (fichiers transférés : { $files }, { $size }). La cible peut être incomplète.
work-stopped-push = Envoi interrompu dans le projet { $project } : { $command } ({ $size } envoyés). La sauvegarde peut être incomplète.
work-stopped-command = Interrompu dans le projet { $project } : { $command } (durée { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – une demande vous attend
notice-still-running = L'appli continue dans la zone de notification. Quittez-la depuis le menu de l'icône.
notice-still-running-macos = L'appli continue dans la barre du haut. Quittez-la depuis le menu de l'icône.
notice-still-running-linux = L'appli continue en arrière-plan. Quittez-la avec le bouton Quitter de la fenêtre ou depuis le menu de l'icône, si le bureau l'affiche.
window-quit = Quitter
notice-window-failed = Impossible d'ouvrir la fenêtre.
notice-project-request = { $request }. Autorisez ou refusez dans la fenêtre BoxMyBot.
project-request-open = L'agent { $client } demande l'accès au projet { $project }
project-request-create = L'agent { $client } demande à créer le projet { $project }
project-request-create-template = L'agent { $client } demande à créer le projet { $project } à partir du modèle { $template }
grants = Projets autorisés
grants-empty = Aucun agent n'a encore de projet autorisé. L'agent demande lui-même un projet et vous l'autorisez ici, dans la fenêtre.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } autorisations
}, autorisé { $granted }, dernière utilisation { $used }, expire dans { $days ->
    [one] { $days } jour
   *[other] { $days } jours
}
grant-revoke = Retirer
notice-domain-request = L'agent du projet { $project } demande l'accès à une adresse sur Internet. Autorisez ou refusez dans la fenêtre BoxMyBot.
core-lost = L'appli en arrière-plan s'est arrêtée.
core-lost-advice = Cliquez sur Relancer ; si cela se reproduit, redémarrez l'ordinateur.
core-restart = Relancer
core-connection-failed = La connexion à l'appli en arrière-plan a échoué : { $reason }
core-not-responding = L'appli en cours ne répond pas : { $reason }
previous-version-still-running = La version précédente de l'appli ne s'est pas fermée en une minute. Fermez-la et relancez l'appli.
core-still-running = L'appli en cours ne s'est pas fermée à temps.
core-pipe-failed = Impossible d'ouvrir la connexion pour la fenêtre : { $reason }
core-icon-failed = Impossible d'afficher l'icône de l'appli : { $reason }
window-already-open = La fenêtre de l'appli est déjà ouverte.
starting-title = BoxMyBot démarre…
starting-step-check-data = Vérification des données de l'appli
starting-step-clean-up = Nettoyage après un travail interrompu
starting-step-services = Démarrage de Linux et de la connexion à l'agent
starting-antivirus = Le premier démarrage après une mise à jour peut prendre plusieurs minutes, car l'antivirus vérifie les nouveaux fichiers. Vous n'avez rien à faire.
starting-slow = Le démarrage prend plus de temps que d’habitude. Vous n’avez rien à faire.
starting-failed-title = BoxMyBot n'a pas pu démarrer
starting-failed-text = L'appli ne fonctionne pas pour l'instant et l'agent ne peut pas s'y connecter. Fermez la fenêtre et relancez BoxMyBot.
starting-failed-detail = Détail technique
window-failed = Impossible d'ouvrir la fenêtre : { $reason }
autostart-read-failed = Impossible de savoir si l'appli se lance à l'ouverture de session : { $reason }
autostart-write-failed = Impossible de modifier le lancement à l'ouverture de session : { $reason }
notifications-cleanup-failed = Impossible de supprimer l'inscription de l'expéditeur des notifications : { $reason }

# Ligne de commande
cli-unknown-argument = Argument inconnu : { $argument }
cli-no-background = Sur cette plateforme, l'appli ne fonctionne pas en arrière-plan.
cli-confirm-only = --confirm ne s’utilise qu’avec --quit
cli-cleanup-only = --delete-data ne s'utilise qu'avec --uninstall et --uninstall-cleanup, --report qu'avec --uninstall-cleanup

# Fichiers
lock-failed = Impossible d'utiliser le verrou { $path } : { $reason }
home-not-found = Impossible de trouver le dossier personnel de l'utilisateur.
directory-failed = Impossible de créer le dossier { $path } : { $reason }
settings-invalid = Les réglages de l'appli sont endommagés, elle ne s'est donc pas lancée. Corrigez le fichier { $path }, ou supprimez-le et choisissez de nouveau le dossier des projets. Détails : { $reason }
settings-read-failed = Impossible de lire les réglages { $path } : { $reason }
settings-write-failed = Impossible d'enregistrer les réglages { $path } : { $reason }
quit-confirm-title = Quitter { $app } ?

# Secrets du projet
secret-invalid-name = Le nom ne peut contenir que des majuscules sans accents, des chiffres et le tiret bas, et ne doit pas commencer par un chiffre.
secret-reserved-name = Ce nom est utilisé par l'appli pour configurer l'environnement. Choisissez-en un autre.
secret-too-short = La valeur doit compter au moins 4 caractères ; plus courte, elle ne peut pas être masquée sans risque dans la sortie.
secret-too-long = La valeur est trop longue. Au maximum 2 560 octets (une lettre accentuée en occupe deux).
secret-invalid-value = La valeur contient un caractère non autorisé.

# Serveur MCP local et connecteur
mcp-failed = Impossible de lancer le serveur MCP : { $reason }
mcp-tool-failed = L'outil a échoué à cause d'une erreur dans l'appli.
mcp-stop-timeout = les appels en cours ne se sont pas terminés à temps
connector-not-running = { $app } ne tourne pas. Lancez-la et réessayez.
connector-interrupted = La connexion avec { $app } a été interrompue. L'appel a peut-être abouti, vérifiez le résultat avant de recommencer.
connector-unsupported = Le connecteur { $connector } n'est pas utilisable avec cette version de l'appli ({ $app }). Refaites la connexion en suivant le guide dans la fenêtre de l'appli.
connector-session-lost = La nouvelle version de l'appli ne reprend pas la session d'origine. Redémarrez l'agent.

# Agents connectés
agents = Agents
agents-empty = Aucun agent ne s'est encore connecté.
agent-seen = { $name } : dernière connexion { $when }
ago-now = à l'instant
ago-minutes = il y a { $count } min
ago-hours = il y a { $count } h
ago-days = { $count ->
    [1] il y a 1 jour
   *[other] il y a { $count } jours
}

# Guide de connexion des agents
agent-setup-open = Connecter un agent
agent-setup-choice = Connexion à un agent
agent-setup-choice-text = Quel agent voulez-vous connecter ? Vous pouvez connecter les deux.
agent-setup-terminal = Ce guide vaut pour l'application Claude Desktop (chat et onglet Code) et pour ChatGPT/Codex. Il ne couvre pas Claude Code dans le terminal.
agent-setup-title = Connexion : { $agent }
agent-setup-next = Continuer
agent-setup-back = Retour
agent-setup-skip = Passer
agent-setup-done = Terminé
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Travail de l'agent sur vos projets via BoxMyBot : fichiers, commandes dans un Linux séparé et navigateur.
agent-setup-claude-extension = Installez l'extension
agent-setup-claude-extension-text = L'appli enregistre l'extension boxmybot.mcpb dans Téléchargements et vous la montre. N'ouvrez pas le fichier, installez-le dans Claude en suivant les étapes ci-dessous.
agent-setup-save-extension = Enregistrer l'extension
agent-setup-extension-saved = Enregistré : { $path }
agent-setup-install-settings = Dans Claude, cliquez en bas à gauche sur votre nom et choisissez Settings.
agent-setup-install-extensions = Choisissez Desktop app, puis Extensions et Advanced settings.
agent-setup-install-file = Cliquez sur Install extension, choisissez boxmybot.mcpb dans Téléchargements et cliquez sur Preview.
agent-setup-install-confirm = Cliquez sur Install et confirmez Install dans la fenêtre suivante.
agent-setup-extension-not-shown = L'extension est enregistrée dans { $path }, mais impossible de l'afficher dans le dossier. ({ $reason })
agent-setup-codex-copy = Copiez le bloc de réglages
agent-setup-codex-copy-text = Le bloc ne contient que la connexion à BoxMyBot ; vos autres options du fichier restent telles quelles.
agent-setup-copy = Copier
agent-setup-copied = Copié
agent-setup-paste = Collez le texte dans le fichier de réglages
agent-setup-paste-text = Ouvrez le fichier (créez-le s’il manque), collez le bloc à la fin et enregistrez. L’application n’écrit pas elle-même dans le fichier.
agent-setup-paste-notepad = Si le Bloc-notes propose de créer le fichier, choisissez Oui.
agent-setup-open-file = Ouvrir le fichier
agent-setup-file-missing = Le fichier { $path } n'existe pas encore. Lancez d'abord l'agent, ou créez le fichier dans un éditeur de texte et collez-y le texte copié.
agent-setup-restart = Redémarrez l'agent
agent-setup-restart-text = Quittez complètement { $agent }, y compris depuis l'icône près de l'horloge, puis relancez-le. Demandez-lui ensuite : « Liste mes projets dans BoxMyBot. »
agent-setup-waiting = En attente de connexion
agent-setup-late = { $agent } ne s'est pas encore connecté. Vérifiez que vous avez suivi toutes les étapes, puis quittez complètement l'agent et relancez-le.
agent-setup-again = Réessayer
agent-setup-connected = Connecté : { $agent }, dernière fois { $when }
agent-setup-other = { $agent } s'est connecté ({ $when }). L'appli ne connaît pas cet agent.
agent-setup-know = Bon à savoir
agent-setup-know-project = Au début du chat, l'agent demande un projet. Vous autorisez ou refusez la demande dans la fenêtre BoxMyBot et pouvez retirer l'autorisation à tout moment.
agent-setup-know-tools = L'agent peut vous demander s'il a le droit d'utiliser les outils BoxMyBot. Autorisez-les.
agent-setup-know-outside = BoxMyBot surveille uniquement ce que l'agent fait par son intermédiaire. Ce que l'agent peut faire d'autre se règle directement dans l'agent.
agent-setup-know-liability = BoxMyBot n'est pas responsable des conséquences de ce que vous autorisez vous-même à l'agent.
agent-setup-remove-claude = Pour retirer la connexion dans Claude : Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Pour retirer la connexion, supprimez la section [mcp_servers.boxmybot] du fichier de réglages.
instructions-title = Texte pour les instructions du projet dans Claude ou ChatGPT (facultatif)
instructions-text = Dans ce projet, travaille via BoxMyBot, projet { $project }.

request-title = L'agent demande l'accès à une adresse sur Internet
request-project = Projet : { $project }
request-address = { $domain } · { $protocol } · port { $port }
request-reason = Justification de l'agent :
request-wildcard = L'astérisque autorise toutes les adresses se terminant par .{ $base }, mais pas { $base } elle-même.
request-risk-data = L'agent peut envoyer des données du projet à l'adresse autorisée.
request-risk-ssh = Autoriser le transfert de fichiers via SSH permet aussi d'exécuter des commandes sur ce serveur, si le serveur l'accepte.
request-risk-tcp = Pour une autre connexion TCP, l'appli ne sait pas ce qui y transite.
request-risk-uploads = N'importe qui peut déposer du contenu à ces adresses ; l'agent peut y télécharger tout ce que quelqu'un y a mis.
request-set = L'adresse fait partie de l'ensemble { $set } : { $hosts }
request-allow = Autoriser
request-deny = Refuser
request-allow-set = Autoriser tout l'ensemble { $set }
detail-back = Retour aux projets
detail-file-invalid = Le fichier projects.yaml contient une erreur, sa dernière version correcte s'applique : { $reason }
detail-published = Adresses rendues accessibles
detail-published-none = L'agent n'a encore rendu aucun site accessible.
detail-open-risk = La page a été créée par l'agent ; les adresses autorisées ne s'appliquent pas à elle dans votre navigateur.
detail-open = Ouvrir
detail-unpublish = Désactiver
detail-port-occupied = Le port fixe { $port } est occupé par un autre programme. Le site est temporairement à une autre adresse.
detail-exceptions = Adresses autorisées en plus de la liste par défaut
detail-exceptions-none = Aucune adresse autorisée pour l'instant.
detail-from-agent = proposée par l'agent
detail-remove = Retirer
detail-domain-hint = par exemple example.com
detail-add = Ajouter
detail-domain-address = Saisissez uniquement le domaine : { $domain }
detail-domain-ip = Impossible d'autoriser une adresse numérique, saisissez un nom, par exemple example.com.
detail-domain-invalid = Domaine non valide. Saisissez un nom comme example.com ou *.example.com.
detail-wildcard-protocol = L'astérisque ne s'utilise qu'avec les protocoles https et http.
detail-port-invalid = Le port doit être un nombre de 1 à 65535 ; il est obligatoire avec le protocole tcp.
detail-sets = Ensembles d'adresses
detail-set-newer = Nouvelle version de l'ensemble. Ajouts : { $added }. Retraits : { $removed }.
detail-set-accept = Accepter la nouvelle version
detail-blocked = Connexions bloquées (cocher pour autoriser)
detail-blocked-none = Aucune connexion bloquée pour l'instant.
detail-blocked-allow = Autoriser
detail-default-list = Liste par défaut (vaut pour tous les projets)
detail-open-file = Ouvrir le fichier de configuration
reason-not-allowed = le domaine n'est pas autorisé
reason-protocol-not-allowed = le domaine n'est autorisé que pour un autre protocole ou port
reason-local-network = mène au réseau local ; autorisable uniquement en saisissant le nom exact
reason-this-computer = l'adresse de cet ordinateur n'est jamais accessible
reason-address-without-name = connexion vers une adresse sans nom
detail-init-git = Activer git
detail-no-git = Les fichiers de ce projet ne sont pas protégés. Ce que l'agent écrase ou supprime ne peut pas être récupéré dans BoxMyBot. Mettez dans le projet des copies, pas vos seuls originaux, et activez l'enregistrement des versions.
detail-secrets = Secrets
detail-secrets-warning = L'agent peut obtenir ces secrets, car ses commandes les reçoivent. N'enregistrez que des identifiants aux droits limités et faciles à révoquer.
detail-secrets-empty = Le projet n'a encore aucun secret.
detail-secrets-hint = Les commandes du projet reçoivent le secret comme variable d'environnement du même nom. Une fois enregistrée, la valeur ne s'affiche plus ; vous pouvez seulement la remplacer ou la supprimer. Le changement vaut pour les commandes lancées ensuite.
secret-name = Nom
secret-value = Valeur
secret-save = Enregistrer le secret
secret-replace = Remplacer
secret-delete = Supprimer
secrets-unavailable = Le stockage des mots de passe du système n'est pas disponible : impossible d'enregistrer les secrets ou de les transmettre aux commandes.
secrets-unavailable-linux = Le stockage des mots de passe du système n'est pas disponible : impossible d'enregistrer les secrets ou de les transmettre aux commandes. Déverrouillez le trousseau dans l'application Mots de passe et clés, ou fermez puis rouvrez votre session. Rouvrez ensuite ce projet.
secrets-read-failed = Impossible de lire les secrets dans le stockage des mots de passe : { $reason }
detail-grants = Autorisations des agents
detail-grants-empty = Aucun agent n'est autorisé sur ce projet.
antivirus-blocked = Linux ne s'est pas lancé : le système a bloqué une partie de BoxMyBot ({ $component }). C'est sans doute l'antivirus.
installation-incomplete = Linux ne s'est pas lancé : il manque { $component } dans l'installation de BoxMyBot. L'installation est incomplète, réinstallez BoxMyBot.
antivirus-copy = Copier le texte pour l'IA
antivirus-copied = Le texte est dans le presse-papiers. Collez-le dans Claude ou un autre assistant IA.
antivirus-unknown = le système n'en signale aucun
antivirus-sha-unknown = introuvable, il figure dans la description de la version
antivirus-ai-text =
    Aide-moi s'il te plaît avec l'application BoxMyBot de NašeApka. Le système n'a pas lancé l'un de ses composants, sans doute bloqué par l'antivirus.

    Composant : { $component }
    Message du système : { $reason }
    Antivirus : { $antivirus }
    Dossier de l'application : { $folder }
    Version de l'application : { $version }
    Version sur GitHub : { $release }
    Empreinte SHA-256 publiée du fichier : { $sha }

    Explique-moi étape par étape :
    1. Comment vérifier que le fichier sur le disque a exactement cette empreinte SHA-256 publiée (si le fichier manque, comment le récupérer en réinstallant).
    2. Seulement si l'empreinte correspond : comment autoriser dans mon antivirus uniquement le dossier de l'application BoxMyBot, rien d'autre.
    3. Comment signaler la fausse alerte à l'éditeur de l'antivirus.
    Je ne veux pas désactiver l'antivirus, ne le désactive pas, même temporairement.
missing-title = Dossier du projet introuvable
missing-text = Le dossier du projet { $project } a disparu. BoxMyBot n'a rien supprimé et a arrêté le travail des agents sur ce projet.
missing-path = Emplacement d'origine : { $path }
missing-attach = Associer à « { $folder } »
missing-attach-other = Choisir un autre dossier…
missing-no-free = Le dossier racine ne contient aucun dossier sans données propres.
missing-deleted = J'ai supprimé le dossier – supprimer les données
missing-still-gone = Le dossier n'est toujours pas à son emplacement d'origine. Remettez-le à sa place ou choisissez une autre option.
missing-will-return = Je vais remettre le dossier en place
missing-cancel-hint = Annuler = je déciderai plus tard, l'avertissement réapparaîtra.
missing-delete-confirm = Supprimer définitivement les données du projet { $project } ? Les réglages et autorisations dans BoxMyBot ainsi que le dossier personnel et l'utilisateur du projet dans Linux seront supprimés. La sauvegarde sur GitHub est conservée.
missing-delete-yes = Oui, supprimer les données
missing-delete-back = Retour
missing-row = { $project } – dossier introuvable
missing-delete-data = Supprimer les données
linux-disk-size = Le disque de Linux occupe { $size } sur l’ordinateur.
detail-home-size = Espace dans Linux : le dossier personnel du projet occupe { $size } (mesuré { $when }).

# Diagnostic
diag-title = Vérifier que tout fonctionne
diag-open = Vérifier que tout fonctionne
diag-progress = Étape { $step } sur { $count }
diag-waiting = en attente
diag-again = Relancer
diag-running = en cours…
diag-ok = OK
diag-done-ok = Tout fonctionne.
diag-done-ok-not-installed = Tout fonctionne. Les modules non installés n’ont pas été vérifiés ; l’étape indique pourquoi.
diag-done-partial = L'essentiel fonctionne, { $count ->
    [one] { $count } étape n'a pas pu être vérifiée
   *[other] { $count } étapes n'ont pas pu être vérifiées
}. La raison est indiquée à l'étape ; relancez la vérification.
diag-done-failed = Certaines étapes ont échoué. Chacune indique quoi faire.
diag-copy-ai = Copier le texte pour l'IA
diag-open-page = Ouvrir la page de test
diag-skipped = ignorée, car l’étape « { $step } » a échoué
diag-step-linux = Linux
diag-step-files = Fichiers
diag-step-command = Commande
diag-step-web = Serveur web
diag-step-internet = Internet
diag-step-allowed = Domaine autorisé
diag-step-denied = Domaine non autorisé
diag-step-browser = Navigateur habituel
diag-step-agent = Agent
diag-advice-linux = Linux n'a pas démarré dans BoxMyBot. Redémarrez l'ordinateur et relancez la vérification ; si cela se reproduit, copiez le texte pour l'IA.
diag-advice-files = Linux ne voit pas correctement les fichiers. Relancez la vérification ; si cela se reproduit, copiez le texte pour l'IA.
diag-advice-command = La commande dans Linux n'a pas renvoyé le résultat attendu. Relancez la vérification ; si cela se reproduit, copiez le texte pour l'IA.
diag-advice-web = Impossible d'ouvrir le serveur web de Linux sur cet ordinateur. Vérifiez qu'aucun autre programme ne bloque les adresses locales et relancez la vérification.
diag-advice-built-in-browser = Le serveur web fonctionne, mais le navigateur intégré de BoxMyBot ne s'est pas lancé ou n'a pas affiché la page : l'agent ne verra pas l'aspect des pages. Utilisez Copier le texte pour l'IA pour obtenir de l'aide.
diag-advice-internet = L'ordinateur n'est pas connecté à Internet. Vérifiez le Wi-Fi ou le câble et relancez la vérification.
diag-advice-allowed = Internet fonctionne, mais l'appli a bloqué la connexion depuis Linux. Copiez le texte pour l'IA et envoyez-le à l'assistance.
diag-advice-denied = L'appli a laissé passer une connexion vers une adresse non autorisée. Arrêtez le travail des agents et contactez l'assistance.
diag-advice-browser = La page de test n'a pas répondu depuis le navigateur. Cliquez sur Ouvrir la page de test et laissez-la se charger.
diag-browser-waiting = Cliquez sur Ouvrir la page de test ; en attente du navigateur.
diag-browser-not-clicked = non vérifié : personne n'a cliqué sur Ouvrir la page de test ou la page n'a pas répondu en 30 s
diag-advice-agent = pas encore connecté – connectez Claude ou Codex à BoxMyBot et relancez la vérification
diag-work-stopped = Le travail est arrêté ; lancez la vérification après avoir cliqué sur Reprendre.
diag-test-url = Ouvrez la page de test dans le navigateur (attente de 60 s) : { $url }

# Serveurs distants
remote-empty = Le projet n'a aucun serveur distant. L'agent peut en proposer un, ou ajoutez-le vous-même.
remote-add = Ajouter un serveur
remote-edit = Modifier
remote-delete = Supprimer
remote-test = Tester la connexion
remote-testing = Test de la connexion…
remote-test-ok = La connexion fonctionne.
remote-waiting = en attente de confirmation
remote-confirmed = confirmé
remote-no-secret = mot de passe ou clé manquant
remote-name = Nom
remote-protocol = Protocole
remote-host = Serveur
remote-port = Port
remote-user = Utilisateur
remote-auth = Connexion
remote-auth-password = Mot de passe
remote-auth-key = Clé
remote-password = Mot de passe
remote-password-keep = Le mot de passe est enregistré ; remplissez uniquement pour le changer.
remote-dir = Dossier sur le serveur
remote-permission = L'agent peut
remote-perm-read = seulement lire
remote-perm-write = lire, envoyer et supprimer
remote-write-warning = L’écriture signifie que l’agent peut envoyer, écraser et supprimer des fichiers sur le serveur. La synchronisation d’un dossier supprime aussi sur le serveur les fichiers absents du projet, quel que soit leur auteur.
remote-host-keys = Saisir manuellement les empreintes du serveur (SHA256:… ou lignes known_hosts)
remote-host-keys-later = BoxMyBot vous montrera l'empreinte du serveur à confirmer lors de la première connexion.
remote-dir-hint = L'agent ne peut pas sortir de ce dossier.
remote-error-name = Indiquez un nom de 60 caractères au maximum.
remote-error-host = Indiquez l'adresse du serveur, p. ex. ftp.example.cz, sans chemin ni espaces.
remote-error-user = Indiquez l'utilisateur.
remote-error-dir = Saisissez le chemin complet commençant par une barre oblique, p. ex. /www, sans « .. ».
remote-error-host-keys = Les empreintes ne sont pas au bon format. Chaque ligne doit être SHA256:… ou une ligne known_hosts.
remote-new-key = Créer une clé
remote-public-key = Ajoutez la clé publique sur le serveur (dans ~/.ssh/authorized_keys) :
remote-copy = Copier
remote-save = Enregistrer et confirmer
remote-cancel = Annuler
remote-trust = Confirmer l'empreinte { $fingerprint }
remote-advice-unreachable = Le serveur est injoignable. Vérifiez l'adresse et le port.
remote-advice-host-key = Le serveur s'est présenté avec une empreinte inconnue. Vérifiez-la auprès de l'hébergeur du serveur et confirmez-la.
remote-advice-host-key-changed = L'empreinte du serveur a changé ! Vérifiez auprès de l'hébergeur que ce changement est normal, et seulement ensuite confirmez-la.
remote-advice-certificate = Le serveur n'a pas de certificat valide pour cette adresse. L'appli ne transfère rien par une connexion non chiffrée.
remote-advice-login = La connexion a échoué. Vérifiez le nom et le mot de passe ; pour une clé, ajoutez la clé publique sur le serveur.
remote-advice-missing-dir = Le dossier n'existe pas sur le serveur. Vérifiez le chemin.
remote-advice-permission = Droits insuffisants sur le dossier. Vérifiez les droits auprès de l'hébergeur.
remote-advice-other = La connexion a échoué. La raison est indiquée sous le conseil.

# Modèles
templates-title = Modèles de projets
templates-empty = Aucun modèle ajouté pour l'instant. Un modèle est un fichier zip fourni par l'auteur d'un cours ou par un collègue.
templates-add = Ajouter un modèle…
templates-drop-hint = Vous pouvez aussi glisser le fichier du modèle dans la fenêtre.
templates-remove = Retirer
templates-new-project = Nouveau projet à partir d'un modèle
templates-new-name = Nom du dossier
templates-choose = Choisissez un modèle
templates-create = Créer le projet
templates-refused = Impossible d'ajouter le modèle. { $reason }
template-new-version-refused = Impossible d'importer la nouvelle version : { $reason }
template-bad-zip = Le fichier n'est pas un zip valide ou il est endommagé. Téléchargez-le de nouveau.
template-too-big = Le modèle dépasse 50 Mo.
template-outside = Le modèle contient un fichier hors de son dossier ({ $name }). Impossible d'ajouter ce modèle sans risque, demandez une correction à son auteur.
template-link = Le modèle contient un lien vers un autre fichier ({ $name }) ; les liens ne sont pas autorisés dans un modèle.
template-file-too-big = Le fichier { $name } du modèle dépasse 100 Mo.
template-unpacked-too-big = Une fois décompressé, le modèle dépasse 1 Go.
template-git = Le modèle contient un dossier .git, qui n'a rien à y faire. Demandez une correction à son auteur.
template-gone = Le modèle { $template } n'est plus ajouté, impossible donc de créer un projet à partir de lui.
templates-protected = Ces fichiers peuvent lancer eux-mêmes des commandes sur l'ordinateur. Cochez uniquement ceux en qui vous avez confiance ; les autres ne seront pas créés dans le projet :
templates-add-confirm = Ajouter le modèle

# Suppression et réinitialisation
delete-project = Supprimer le projet
delete-project-title = Supprimer le projet { $name } ?
delete-project-text = Le dossier du projet ira dans la corbeille du système, d'où vous pourrez le restaurer (le dossier restauré sera un nouveau projet).
    Seront supprimés définitivement : dossier personnel dans Linux, secrets, adresses autorisées et connexions bloquées, serveurs distants avec mots de passe et clés, réglages et ports.
    Le dépôt sur GitHub est conservé.
delete-project-confirm = Supprimer le projet
delete-project-trash-failed = Impossible de mettre le dossier à la corbeille, rien n'a été supprimé : { $reason }
delete-project-done = Le projet est supprimé, le dossier est dans la corbeille.
delete-project-unpushed = Les dernières modifications du projet ne sont pas encore sauvegardées sur GitHub. Après la suppression, elles resteront seulement dans le dossier à la corbeille.
delete-project-maybe-unpushed = Les dernières modifications du projet ne sont peut-être pas encore sauvegardées sur GitHub. Après la suppression, elles resteront seulement dans le dossier à la corbeille.
reset-env = Réinitialiser l'environnement
reset-env-title = Réinitialiser l'environnement du projet { $name } ?
reset-env-text = Le dossier personnel du projet dans Linux sera supprimé : environnement Python, outils installés pour le projet et fichiers temporaires. Les commandes en cours et les serveurs rendus accessibles du projet seront arrêtés. Le dossier du projet sur l'ordinateur ne change pas.
reset-env-confirm = Réinitialiser l'environnement
reset-env-done = L'environnement du projet est réinitialisé ; l'agent le préparera de nouveau la prochaine fois.
cancel = Annuler
diag-test-page = BoxMyBot : la page de test fonctionne, vous pouvez fermer la fenêtre.

# Écran d'accueil
welcome-title = Bienvenue dans BoxMyBot
welcome-text = BoxMyBot donne à un agent IA l’accès au seul dossier des projets et exécute ses commandes dans un Linux séparé. L’agent peut ainsi travailler seul sans atteindre vos autres fichiers ni le reste de l’ordinateur.
welcome-license = En continuant, vous acceptez la licence de l'appli. L'appli est fournie telle quelle, sans garantie.
welcome-license-show = Afficher la licence
welcome-license-title = Licence
welcome-license-failed = Impossible d'afficher la licence, car son fichier manque dans l'installation ou est illisible. Sans lui, l'appli est incomplète. Réinstallez BoxMyBot.
welcome-continue = Continuer
# État du travail sur le projet
activity-idle = L'agent ne travaille pas
activity-working = { $client } travaille
activity-last = { $client }, dernière activité { $ago }
activity-linux-running = Linux tourne
activity-linux-starting = Linux démarre
activity-linux-unused = Linux tourne, ce projet ne l'utilise pas encore
activity-linux-work-stopped = Linux est éteint, le travail est arrêté
activity-linux-stopped = Linux est éteint, il démarrera à la prochaine demande de l'agent
activity-background = Commandes en arrière-plan : { $count }
activity-connected = Agents connectés : { $count }

# Linux dans la fenêtre
tray-stop-linux = Éteindre Linux
settings-memory = Mémoire pour Linux
settings-memory-mb = { $mb } Mo
settings-memory-hint = Plus de mémoire aide les commandes gourmandes. Effet au prochain démarrage de Linux. Au maximum la moitié de la mémoire de l'ordinateur.
linux-title = Linux
linux-stop = Éteindre Linux
linux-stop-title = Éteindre Linux ?
linux-stop-text = Des commandes de l'agent tournent en arrière-plan (par exemple un serveur web). Éteindre Linux les arrêtera et les adresses rendues accessibles ne fonctionneront plus. La prochaine demande de l'agent relancera Linux.
linux-stop-confirm = Éteindre Linux
quit-title = Quitter BoxMyBot ?
quit-text = Des commandes de l'agent tournent en arrière-plan (par exemple un serveur web). Quitter BoxMyBot les arrêtera et les adresses rendues accessibles ne fonctionneront plus.
quit-confirm = Quitter
secret-saving = Enregistrement…
secret-save-failed = Impossible d’enregistrer ou de supprimer le secret { $name }. { $reason } Code d’erreur : { $code }
secret-deleting = Suppression…
secret-delete-title = Supprimer le secret ?
secret-delete-text = Supprimer le secret { $name } ? La valeur ne pourra pas être récupérée, l'appli ne l'a nulle part ailleurs.

## Sauvegarde sur GitHub (features/github/backup.md)
github-open = Sauvegarde sur GitHub
github-title = Sauvegarde sur GitHub
github-intro = Vous pouvez sauvegarder vos projets dans des dépôts privés sur GitHub, avec tous les états et versions enregistrés. Connectez d'abord votre compte GitHub. Vous vous connectez dans le navigateur ; BoxMyBot ne voit pas votre mot de passe GitHub.
github-no-account = Vous n'avez pas encore de compte GitHub ?
github-signup = Créer un compte gratuit
github-connect = Connecter GitHub
github-starting = Préparation de la connexion…
github-code-intro = Sur la page GitHub, saisissez ce code et confirmez l'accès pour BoxMyBot :
github-copy-open = Copier le code et ouvrir GitHub
github-copied = Le code est dans le presse-papiers, collez-le sur la page.
github-waiting = En attente de confirmation sur GitHub…
github-denied = L'accès n'a pas été autorisé sur GitHub. Vous pouvez réessayer.
github-expired = Le code a expiré avant votre confirmation. Réessayez.
github-try-again = Réessayer
github-connected = Compte GitHub connecté : { $login }
github-connected-hint = Activez la sauvegarde dans le détail du projet.
github-disconnect = Déconnecter GitHub
github-disconnect-confirm = Après la déconnexion, les projets ne seront plus envoyés sur GitHub. Ni les projets ni les dépôts sur GitHub ne seront supprimés.
github-back = Retour
github-disconnected = GitHub est déconnecté. Vous pouvez aussi révoquer l'accès directement sur GitHub :
github-revoke = Ouvrir les autorisations des applications sur GitHub

# Sauvegarde du projet sur GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Sauvegarde sur GitHub
backup-last = Dernière sauvegarde : { $when }
backup-never = La sauvegarde est activée, rien n'a encore été envoyé.
backup-repository = Dépôt : { $repository }
backup-turn-on = Activer la sauvegarde
backup-turn-off = Désactiver la sauvegarde
backup-off = La sauvegarde est désactivée. L'agent ne la réactivera pas de lui-même. Dépôt : { $repository }
backup-connect-first = Vous pourrez activer la sauvegarde après avoir connecté GitHub dans la fenêtre Sauvegarde sur GitHub.
backup-not-connected = GitHub n'est pas connecté, les modifications ne sont pas envoyées. Connectez-le dans la fenêtre Sauvegarde sur GitHub.
backup-unpushed = Les dernières modifications ne sont peut-être pas encore sauvegardées. Demandez à l'agent de les enregistrer et de les envoyer.
backup-copy-message = Copier le message pour l'agent
backup-agent-message = Dans le projet « { $name } », enregistre s'il te plaît l'état actuel et envoie-le dans la sauvegarde sur GitHub.
backup-confirm-title = Activer la sauvegarde du projet { $name } ?
backup-confirm-text = Le projet a déjà son propre git. Tout l'historique sera envoyé sur GitHub, y compris les fichiers déjà supprimés du projet. Les liaisons et branches existantes ne changent pas.
backup-reading = Recherche des dépôts du projet sur GitHub…
backup-where = Où sauvegarder :
backup-new-repository = Dans un nouveau dépôt privé
backup-new-only = La sauvegarde ira dans un nouveau dépôt privé.
backup-failed = Impossible d'activer ou de désactiver la sauvegarde : { $reason }
backup-request-title = L'agent demande la sauvegarde du projet
backup-request-text = L'agent veut activer la sauvegarde du projet { $project } sur GitHub. Le projet a son propre git, c'est donc à vous de décider.
backup-request-open = Ouvrir et décider
notice-backup-request = L'agent demande la sauvegarde du projet { $project } sur GitHub.
withheld-intro = L'appli n'a pas écrit ces fichiers de GitHub dans le dossier. Des programmes de l'ordinateur peuvent s'en servir pour lancer eux-mêmes des commandes. Ajoutez-les seulement si vous les comprenez.
withheld-show = Afficher
withheld-title = Fichier { $path } de GitHub
withheld-warning = Des programmes de l'ordinateur (éditeur, agent) peuvent lancer eux-mêmes des commandes d'après ce fichier. Ajoutez-le seulement si vous comprenez son contenu et l'approuvez.
withheld-add = Ajouter le fichier au projet
withheld-read-failed = Impossible de lire le fichier : { $reason }
withheld-binary = Fichier binaire, { $size } octets. Impossible d'afficher le contenu.
withheld-failed = Impossible d'ajouter le fichier : { $reason }
download-open = Télécharger des projets depuis GitHub
download-title = Télécharger des projets depuis GitHub
download-intro = Choisissez des dépôts. Chacun sera téléchargé dans un nouveau dossier du dossier racine des projets, avec tout son historique et la sauvegarde activée. Les dossiers existants ne changent pas.
download-reading = Chargement des dépôts depuis GitHub…
download-read-failed = Impossible de charger les dépôts : { $reason }
download-search = Rechercher :
download-none = Le compte n'a aucun dépôt.
download-start = Télécharger la sélection ({ $count })
download-progress = Téléchargement des projets
download-waiting = { $repository } : en attente
download-running = { $repository } : téléchargement…
download-done = { $repository } : téléchargé
download-exists = { $repository } : ignoré, un dossier de ce nom existe déjà
download-failed = { $repository } : échec ({ $reason })
github-token-missing = GitHub n'est pas connecté. Reconnectez-le dans la fenêtre Sauvegarde sur GitHub.
backup-missing = La sauvegarde n'est pas activée pour ce projet.

# Sauvegarde des réglages (backup/R1, backup/R6, backup/R7)
settings-backup-title = Sauvegarde des réglages
settings-backup-connect = Vous pourrez activer la sauvegarde des réglages après avoir connecté GitHub dans la fenêtre Sauvegarde sur GitHub.
settings-backup-working = Échange avec GitHub…
settings-backup-off = La sauvegarde des réglages est désactivée.
settings-backup-what = L'appli crée un dépôt privé sur votre GitHub et y enregistre la liste des projets, les exceptions réseau et les serveurs distants. Les mots de passe et secrets ne sont sauvegardés que chiffrés avec un code de récupération, une fois celui-ci créé.
settings-backup-turn-on = Activer la sauvegarde
settings-backup-not-now = Pas maintenant
settings-backup-on = La sauvegarde des réglages est activée.
settings-backup-failed = Impossible de mettre à jour la sauvegarde des réglages. L'appli réessaiera d'elle-même.
settings-backup-unreachable = GitHub est inaccessible. Vérifiez la connexion internet et réessayez.
settings-backup-action-failed = L'action n'a pas pu aboutir. Réessayez.
settings-backup-gone = Le dépôt de sauvegarde manque sur GitHub. L'appli ne le recréera pas sans vous ; désactivez puis réactivez la sauvegarde.
settings-backup-retry = Réessayer
settings-backup-turn-off = Désactiver la sauvegarde des paramètres
settings-backup-off-text = La sauvegarde sera désactivée. Le dépôt reste sur GitHub avec son historique ; vous pouvez le supprimer sur GitHub dans ses réglages (Settings → Danger zone).
# Restauration depuis une sauvegarde (backup/R5)
settings-backup-offer = Vous avez connecté GitHub. Sauvegarder les réglages ?
settings-backup-consent = J'accepte la sauvegarde des réglages
restore-title = Restaurer une sauvegarde
restore-start = Restaurer la sauvegarde
restore-done = La restauration est terminée.
restore-templates = Modèles restaurés : { $count }
restore-downloads = Projets sauvegardés en cours de téléchargement : { $count }. La progression est affichée plus haut.
restore-missing = Ces projets n'ont pas de sauvegarde et leur dossier n'est pas sur l'ordinateur, ils n'ont donc pas été restaurés :
restore-without-code = Sans code de récupération, les mots de passe et secrets n'ont pas été restaurés. Saisissez-les de nouveau dans le détail du projet :
restore-secret = { $name } (projet { $project })
restore-offers-hint = Les adresses autorisées et serveurs distants de la sauvegarde s'appliquent une fois confirmés dans le détail du projet.
restore-close = Terminé
restore-offer-title = Autorisations de la sauvegarde
restore-offer-text = La sauvegarde contient des adresses autorisées et des serveurs distants pour ce projet. Ils s'appliquent une fois confirmés.
restore-offer-domains = Adresses autorisées
restore-offer-set = ensemble { $set }
restore-offer-servers = Serveurs distants
restore-offer-all = Tout confirmer
restore-offer-picked = Confirmer la sélection

# Modifications et versions dans le détail (github/R14, github/R15, github/R16)
changes-title = Modifications et versions
changes-no-git = Les modifications et versions ne sont enregistrées que pour un projet avec git.
changes-init-git = Activer les versions
changes-unknown = L'état des modifications s'affichera quand Linux tournera. Linux n'est pas lancé juste pour l'affichage.
changes-stale = Dernier état connu ({ $when }) ; Linux ne tourne pas actuellement.
changes-error = L'opération a échoué : { $reason }
changes-unusual = Git est dans un état inhabituel : { $reason }
changes-current = Modification en cours
changes-current-line = { $name } · créée { $date } · états enregistrés : { $states }
changes-none = Aucune modification en cours.
changes-accept = Accepter
changes-postpone = Mettre de côté
changes-discard = Abandonner
changes-conflict = Impossible d'accepter la modification à cause d'un conflit. La branche principale n'a pas changé. Le conflit concerne les fichiers :
changes-conflict-message = Dans le projet « { $name } », la modification « { $change } » ne peut pas être acceptée à cause d'un conflit. Résous le conflit s'il te plaît, enregistre l'état et accepte de nouveau la modification.
changes-postponed = Modifications mises de côté
changes-postponed-line = { $name } · mise de côté, créée { $date }
changes-resume = Reprendre
changes-versions = Versions
changes-no-versions = Aucune version pour l'instant.
changes-version-line = Version { $number } · { $date }
changes-unversioned = La branche principale contient des modifications acceptées sans version.
changes-create-version = Créer une version
changes-files = Fichiers du projet
changes-restore = Revenir à un état antérieur
changes-restore-hint = Ramène les fichiers à un état enregistré de la modification en cours, à une modification acceptée ou à une version. L'état actuel est d'abord enregistré, rien n'est donc perdu.
changes-kind-saved = état enregistré
changes-kind-accepted = modification acceptée
changes-kind-version = version
changes-discard-title = Abandonner la modification ?
changes-discard-text = La modification disparaîtra de la liste. Ses états enregistrés restent dans l'historique git, on peut donc les retrouver.
changes-restore-title = Ramener les fichiers à un état antérieur ?
changes-restore-text = L'état actuel sera d'abord enregistré. Les fichiers de .gitignore et les fichiers protégés ne changent pas.
changes-confirm = Continuer
backup-unpushed-sure = Les dernières modifications ne sont pas encore sauvegardées. Demandez à l'agent de les enregistrer et de les envoyer.

# Code de récupération (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – code de récupération de la sauvegarde
code-page-why = Ce code permet de restaurer les mots de passe et secrets sauvegardés sur un nouvel ordinateur. Sans lui, impossible de les restaurer ; NašeApka ne le connaît pas et ne peut pas vous le renvoyer.
code-page-how-title = Comment restaurer
code-page-how = Sur le nouvel ordinateur, installez BoxMyBot, connectez GitHub dans la fenêtre Sauvegarde sur GitHub et choisissez Restaurer une sauvegarde. Quand l'appli demande le code, recopiez-le, collez-le ou chargez une image de ce QR.
code-page-keep = Conservez le code ailleurs que sur cet ordinateur, par exemple imprimé chez vous. Quiconque obtient le code et l'accès à votre GitHub peut lire les mots de passe sauvegardés.
code-mail-body = Code de récupération de la sauvegarde BoxMyBot : { $code }
    Ce code permet de restaurer les mots de passe sauvegardés sur un nouvel ordinateur : dans BoxMyBot, connectez GitHub, choisissez Restaurer une sauvegarde et saisissez le code. Sans code, impossible de restaurer les mots de passe.
restore-code = Saisissez le code de récupération (recopiez-le, collez-le depuis l'e-mail ou chargez une image du QR) :
restore-code-picture = Charger une image du QR
restore-code-picture-failed = Aucun code de récupération trouvé dans l'image. Essayez une photo plus nette ou recopiez le code.
restore-without-code-button = Continuer sans code
restore-secrets-done = Mots de passe et secrets restaurés : { $count }
code-typo-group = Le code contient une faute de frappe, sans doute dans le groupe { $group }.
code-bad-character = Le caractère « { $character } » ne peut pas figurer dans un code de récupération.
code-typo = Le code n'a pas la bonne longueur ou contient plusieurs fautes de frappe. Vérifiez-le en entier.
code-not-this = Le code est correctement saisi, mais il n'appartient pas à cette sauvegarde. Avez-vous un code plus récent ?
code-none = La sauvegarde n'a pas encore de code de récupération.

# Sauvegarde des mots de passe (backup/R2, backup/R3, backup/R4)
passwords-title = Sauvegarde des mots de passe
passwords-off = Les mots de passe et secrets ne sont pas encore sauvegardés. Activez leur sauvegarde avec un code de récupération.
passwords-warning = Quiconque obtient le code de récupération et l'accès à votre GitHub peut lire les mots de passe sauvegardés. Nous recommandons d'activer la validation en deux étapes sur GitHub et pour votre e-mail.
passwords-create = Créer un code de récupération
passwords-existing = La sauvegarde a déjà un code de récupération créé sur un autre ordinateur. Saisissez-le, aucun nouveau code n'est créé :
passwords-code-intro = Code de récupération des mots de passe. Conservez-le ; vous pouvez utiliser les deux moyens :
passwords-print = Imprimer la page
passwords-mail = Ouvrir dans la messagerie
passwords-copy = Copier le texte du message
passwords-save = Enregistrer la page du code dans un fichier
passwords-no-sending = L'appli n'envoie pas d'e-mails elle-même. Envoyez le message depuis votre messagerie.
passwords-saved = La page du code est enregistrée : { $path }
passwords-type-back = Saisissez le code de l'e-mail ou du papier :
passwords-confirm = Confirmer
passwords-wrong = Le code ne correspond pas. Vérifiez que vous n'avez pas mal recopié un caractère. La sauvegarde des mots de passe n'est pas encore activée.
passwords-on = Les mots de passe et secrets sont sauvegardés chiffrés avec le code de récupération.
passwords-replace = Remplacer un code perdu
passwords-leak = Le code a fuité
passwords-code-new = Le code correspond. La sauvegarde des mots de passe est activée avec le nouveau code ; l'ancien code n'ouvre pas les nouvelles sauvegardes.
passwords-code-first = Le code correspond. La sauvegarde des mots de passe est activée.
passwords-leaked = Les anciennes sauvegardes restent dans l'historique du dépôt. Changez donc ces mots de passe :
vault-keyring = Le trousseau du système est verrouillé, ne fonctionne pas ou n'a pas de trousseau par défaut, les mots de passe ne peuvent donc être ni enregistrés ni lus. Déverrouillez-le dans l'application Mots de passe et clés, ou créez-y un nouveau trousseau et définissez-le par défaut ; puis réessayez.
vault-unreadable = Impossible de lire les mots de passe et secrets enregistrés (clé absente du Trousseau ou fichier endommagé). Vous pouvez les supprimer dans Réglages et les saisir de nouveau.
vault-delete = Supprimer les mots de passe et secrets enregistrés
linux-slow = Linux tourne dans un mode logiciel plus lent, car l'appli n'a pas accès à la virtualisation du processeur (/dev/kvm). Les commandes de l'agent fonctionnent de la même façon, mais prennent plus de temps.
linux-slow-understood = Compris

# Journaux d'activité
logs-title = Journaux
logs-text = Les journaux restent sur cet ordinateur. Ils ne sont envoyés nulle part et les anciens sont supprimés automatiquement.
logs-preview = Voir le contenu
logs-preview-title = Contenu des journaux
logs-contains = Les journaux ne contiennent ni mots de passe, ni contenu de fichiers, ni sortie de commandes. Ils contiennent des heures, des noms de programmes lancés, des adresses de serveurs distants et des domaines.
logs-save = Enregistrer dans un fichier
logs-saved = Le fichier est enregistré. Vous pouvez le transmettre à l'assistance ou à votre IA.
logs-disk-full = Pas assez d'espace sur le disque. Libérez de l'espace et réessayez.
logs-save-failed = Impossible d'enregistrer le fichier. Choisissez un autre emplacement et réessayez. ({ $reason })
logs-read-failed = Impossible de lire les journaux. Réessayez. ({ $reason })
logs-file-type = Journaux BoxMyBot (*.jsonl)
logs-try-again = Réessayer

# Parties de l'appli en panne
problem-core-crashed = BoxMyBot s'est arrêté de manière inattendue la dernière fois. Les commandes en cours de l'agent ont été interrompues, elles tournent de nouveau. Si cela se reproduit, lancez le diagnostic.
problem-window-crashed = La fenêtre BoxMyBot s'est fermée de manière inattendue. L'agent a pu continuer à travailler. Si cela se reproduit, lancez le diagnostic.
problem-linux-crashed = Linux s'est arrêté de manière inattendue et les commandes de l'agent ont été interrompues. Il redémarrera à la prochaine demande de l'agent. Si cela se reproduit, lancez le diagnostic.
problem-linux-not-responding = Linux ne répond plus depuis deux minutes, les commandes de l'agent sont sans doute bloquées. Patientez un peu ou éteignez Linux ; il redémarrera à la prochaine demande de l'agent.
problem-browser-crashed = Le navigateur intégré s'est arrêté de manière inattendue, l'agent n'a donc pas reçu la capture de la page. Il peut réessayer. Si cela se reproduit, lancez le diagnostic.
problem-browser-out-of-memory = Linux a arrêté le navigateur intégré faute de mémoire. Le navigateur a besoin d'au moins 1024 Mo de mémoire pour Linux ; augmentez-la dans les Paramètres (Linux redémarre).
problem-open-settings = Ouvrir les Paramètres
problem-repeated = La même erreur se répète dans BoxMyBot et une partie ne fonctionne sans doute pas. Le diagnostic indiquera quoi faire.
repaired-system-disk = La partie système de Linux était endommagée, je l’ai donc recréée. Vos projets et dossiers personnels sont restés inchangés. Les modules complémentaires se réinstallent ; les paquets demandés par l’agent, il les redemandera.
repaired-system-swap = Le remplacement de la partie système de Linux a été interrompu. Je l’ai recréée ; vos projets et dossiers personnels sont restés inchangés et les modules complémentaires se réinstallent.
repaired-addon-install = L’installation d’un module complémentaire a été interrompue. J’ai annulé les modifications inachevées ; vous pouvez réinstaller le module.
repaired-addon-uninstall = La désinstallation d’un module complémentaire a été interrompue. J’ai annulé les modifications inachevées ; le module reste installé.
repaired-install-package = L’installation d’un paquet pour l’agent a été interrompue. J’ai annulé les modifications inachevées ; l’agent peut redemander le paquet.
repaired-app-install = L’installation de BoxMyBot a été interrompue. Le programme est resté dans une version complète et continue de fonctionner.
problem-system-repair-failed = La partie système de Linux est endommagée et sa recréation n’a pas aidé. Lancez le diagnostic et essayez Réparer.
problem-diagnostics = Lancer le diagnostic

# Add-ons (features/app/addons.md)
addon-browser-name = Navigateur
addon-browser-description = Chromium dans Linux, dans lequel l’agent prend une capture d’une page du projet et trouve ses erreurs. Occupe environ 750 Mo.
addon-request = L’agent { $client } dans le projet { $project } a besoin du module { $addon }
notice-addon-request = { $request }. Installez-le ou refusez dans la fenêtre BoxMyBot.
addon-install = Installer
addon-deny = Refuser
addon-uninstall = Désinstaller
addon-retry = Réessayer
addon-install-again = Réinstaller
addon-interrupted-turned-off = L'installation a été interrompue par l'arrêt de Linux.
addon-interrupted-restarted = L'installation a été interrompue par un redémarrage de Linux.
addon-interrupted-stopped-work = L'installation a été interrompue par l'arrêt du travail.
addon-interrupted-app-ended = L'installation a été interrompue par la fermeture de l'app.
addon-interrupted-crashed = L'installation a été interrompue par un arrêt inattendu de Linux.
addon-stop-interrupts = Le module { $addon } est en cours d'installation. L'arrêt l'interrompt et le module reste non installé.
addon-installing-wait = J’y travaille. Patientez un instant ; l’agent attend que le module soit prêt.
addon-done = Terminé
addon-stopped = Le travail est arrêté ; les modules pourront être modifiés après Reprendre.
addon-state-not-installed = non installé
addon-state-installing = installation en cours
addon-state-uninstalling = désinstallation en cours
addon-state-installed = installé
addon-state-installed-size = installé, occupe { $size }
addon-state-failed = échec
addon-state-waiting = attend la fin de l'installation de { $addon }
addon-uninstall-failed = La désinstallation a échoué : { $reason }
addon-uninstall-failed-disk-full = L'espace disque est insuffisant.
addon-uninstall-failed-other = Le système de paquets a refusé la désinstallation.
addon-failed-no-internet = L’installation a échoué : l’ordinateur n’est pas connecté à Internet. Réessayez une fois connecté.
addon-failed-repository-error = L’installation a échoué : le dépôt Debian n’a pas fourni les paquets. Réessayez plus tard.
addon-failed-disk-full = L’installation a échoué : il n’y a pas assez d’espace disque. Libérez de l’espace et réessayez.
addon-failed-check-failed = Le module a été installé mais ne fonctionnait pas, il a donc été retiré. Réessayez.
settings-addons = Modules
diag-browser-not-installed = ignoré – le module Navigateur n’est pas installé ; installez-le dans les Paramètres seulement si vous en avez besoin
diag-addon-installing = Le module { $addon } est en cours d’installation ; relancez la vérification une fois terminé.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux fonctionne avec la virtualisation rapide.
acceleration-slow = Linux fonctionne en mode logiciel lent.
acceleration-slow-off = Linux fonctionnera en mode logiciel lent.
acceleration-fast-off = Linux fonctionnera avec la virtualisation rapide.
acceleration-enable = Accélérer
acceleration-offer = Linux peut fonctionner bien plus vite avec la fonctionnalité Windows Hypervisor Platform. Windows demande les droits d’administrateur et un redémarrage sera ensuite nécessaire, que vous planifiez vous-même.
acceleration-enabling = Activation de l’accélération ; confirmez la demande de Windows pour les droits d’administrateur.
acceleration-restart = L’accélération démarrera après le redémarrage de Windows. D’ici là, Linux fonctionne en mode lent.
acceleration-firmware-off = La virtualisation est désactivée dans les réglages BIOS/UEFI de l’ordinateur. Activez-la là ; sans elle, Linux est plus lent.
acceleration-failed = Impossible d’activer l’accélération ({ $reason }). Linux reste en mode lent.
acceleration-refused = Windows n'a pas reçu l'accord de l'administrateur, l'accélération n'a pas été activée. Linux fonctionnera en mode lent ; vous pourrez l'activer plus tard dans les Paramètres.
acceleration-unusable = Windows Hypervisor Platform est activée, mais Linux n'a pas pu l'utiliser car il n'a pas démarré avec elle. Linux fonctionne donc en mode lent.
acceleration-on = Windows Hypervisor Platform est activée.
settings-acceleration = Accélération de Linux
acceleration-turn-on = Activer
acceleration-not-now = Pas maintenant
acceleration-later = Vous pouvez aussi l’activer plus tard dans les Paramètres.
details = Détails
template-empty = Le modèle est vide, il ne contient aucun fichier.
templates-content = Contenu du modèle : { $files } fichiers, { $size } au total. Voici comment il apparaîtra dans un nouveau projet :
templates-more = … et { $count } éléments de plus
agent-setup-codex-done = Déjà configuré.
agent-setup-codex-show = Afficher les réglages
agent-setup-codex-differs = Le fichier { $path } contient une connexion à BoxMyBot, mais elle diffère sur : { $keys }. Remplacez cette table par le bloc corrigé ci-dessous.
agent-setup-codex-current = Actuellement dans le fichier :
agent-setup-codex-invalid = Le fichier { $path } n’est pas un réglage valide ; l’erreur est à la ligne { $line }. Corrigez-la, puis collez-y le bloc.
agent-setup-codex-unreadable = Le fichier { $path } ne peut pas être lu ({ $reason }). Dès qu’il pourra être ouvert, collez-y le bloc.
agent-setup-paste-replace = Ouvrez le fichier, remplacez la table [mcp_servers.boxmybot] par le bloc copié et enregistrez. L’application n’écrit pas elle-même dans le fichier.
detail-home-size-none = Espace dans Linux : la taille du dossier personnel du projet n’est pas encore mesurée.
remote-row = Serveurs distants ({ $count })
remote-row-waiting = L’agent a proposé un serveur ; il attend votre confirmation
remote-request = L’agent a proposé le serveur distant { $server } dans le projet { $project } ; il attend votre confirmation.
remote-request-show = Afficher

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Sauvegardé { $when }.
settings-backup-pending = En attente d'envoi.
settings-backup-code-changed = Un nouveau code de récupération a été créé sur un autre ordinateur. Les mots de passe et les profils de navigateur de cet ordinateur ne sont pas sauvegardés tant que vous n'avez pas saisi le nouveau code ci-dessous. Les autres réglages continuent de se synchroniser.
settings-backup-computers = Ordinateurs qui sauvegardent dans la sauvegarde :
settings-backup-computer = { $name }, dernière fois { $when }
settings-backup-this-computer = (cet ordinateur)
backup-notice = L'élément { $item } a été modifié sur l'ordinateur { $computer }. Votre valeur { $value } a été remplacée.
backup-notice-secret = L'élément { $item } a été modifié sur l'ordinateur { $computer }. Votre valeur a été remplacée.
backup-notice-ok = Compris
backup-item-update-check = Recherche de nouvelles versions
backup-item-theme = Apparence
backup-item-language = Langue
backup-item-vm-memory-mb = Mémoire pour Linux
backup-item-template = modèle { $name }
backup-item-profile = profil de navigateur { $name }
backup-item-secret = secret { $name } (projet { $project })
backup-item-password = mot de passe du serveur { $name } (projet { $project })
backup-item-domain = adresse autorisée { $name } (projet { $project })
backup-item-set = ensemble d'adresses { $name } (projet { $project })
backup-item-server = serveur distant { $name } (projet { $project })
backup-value-deleted = (supprimé)
backup-value-default = (par défaut)
backup-value-present = (défini)
passwords-leaked-profiles = Ces profils de navigateur étaient dans la sauvegarde. Déconnectez-vous des services qu'ils contiennent (dans le navigateur du profil, ou fermez toutes les sessions sur le service) :
restore-found = Il existe une sauvegarde des réglages sur GitHub. Cet ordinateur en reprend les réglages partagés de l'application.
restore-projects = Choisissez les projets à télécharger sur cet ordinateur :
restore-projects-later = Les projets non choisis restent dans la sauvegarde ; téléchargez-les plus tard avec Télécharger un projet depuis la sauvegarde dans la liste des projets.
restore-project-backup = { $name } (sauvegarde sur GitHub { $repository })
restore-project-no-backup = { $name } (sans sauvegarde sur GitHub, seul un dossier existant du même nom est rattaché)
later-download = Télécharger un projet depuis la sauvegarde
later-none = Tous les projets de la sauvegarde sont déjà sur cet ordinateur.
later-start = Télécharger la sélection

# Fermeture d’un projet (projects/R19)
close-project = Fermer le projet
close-project-running = Fermeture du projet…
close-project-done = Le projet est fermé. L’agent garde son accès et réutilise le projet à sa prochaine demande.
close-project-done-no-agent = Le projet est fermé. Aucun agent n’a actuellement d’autorisation pour lui.
close-project-no-commands = Aucune commande n’était en cours.
close-project-commands = Commandes arrêtées ({ $count }) : { $list }
close-project-published = Les serveurs publiés sur les ports { $ports } sont arrêtés.
close-project-browser = Le navigateur du projet s’est fermé.
close-project-profile-saved = Le profil de navigateur « { $name } » est enregistré dans la sauvegarde et détaché.
close-project-profile-detached = Le profil de navigateur « { $name } » est détaché, mais il n’a pas été enregistré dans la sauvegarde.
close-project-git = Fichiers non enregistrés : { $unsaved }, états non envoyés sur GitHub : { $unpushed }.
close-project-git-no-backup = Fichiers non enregistrés : { $unsaved }. La sauvegarde sur GitHub n’est pas activée.
close-project-no-git = Le projet n’a pas de git.
close-project-git-unknown = Impossible de connaître l’état de git.
close-project-not-saved = BoxMyBot n’enregistre ni n’envoie ces modifications.
close-project-failed = Impossible de fermer le projet : { $reason }

## Profils du navigateur (browser/R10–R13)
profiles-title = Profils du navigateur
profiles-empty = Aucun profil pour l’instant. Un profil conserve les connexions aux services pour le navigateur d’un projet.
profiles-col-name = Profil
profiles-col-mode = Mode pour l’agent
profiles-col-project = Rattaché au projet
profiles-col-backup = Sauvegarde
profiles-not-attached = non rattaché
profiles-local-only = Les profils ne sont que sur cet ordinateur. Si l’ordinateur est perdu, les connexions qu’ils contiennent ne seront pas restaurées.
profiles-backup-link = Gestion de la sauvegarde sur GitHub
profiles-selected = Profil sélectionné : { $name }
profiles-new = Nouveau profil
profiles-rename = Renommer
profiles-rename-save = Enregistrer le nom
profiles-delete = Supprimer
profiles-name = Nom du profil
profiles-create = Créer
profile-mode = Mode pour l’agent
profile-mode-view-only = Consultation seule
profile-mode-full-control = Contrôle complet
profile-mode-view-only-text = Consultation seule : l’agent peut ouvrir des adresses et faire des captures. Une page peut elle-même envoyer quelque chose dès son chargement.
profile-mode-full-control-text = Contrôle complet : l’agent peut aussi cliquer et remplir des formulaires.
profile-backup-local-only = ici seulement
profile-backup-done = sauvegardé
profile-backup-done-at = sauvegardé { $when }
profile-backup-pending = en attente d’envoi
profile-backup-too-large = trop volumineux pour la sauvegarde ({ $size })
profile-restored-notice = Le profil { $name } a été restauré depuis la sauvegarde. Les services ont pu invalider les connexions entre-temps. Dans ce cas, reconnectez-vous dans le profil.
profile-name-length = Le nom du profil doit compter de 1 à { $max } caractères.
profile-name-taken = Un profil nommé { $name } existe déjà.
profile-delete-attached = Le profil { $name } ne peut pas être supprimé, il est rattaché au projet { $project }. Détachez-le dans le détail du projet, ou fermez le projet.
profile-attached-elsewhere = Le profil { $name } est rattaché au projet { $project }. Il ne peut pas être rattaché ici. Détachez-le dans le projet { $project }, ou fermez-y le projet.
profile-project-has-one = Le profil { $name } est déjà rattaché au projet. Détachez-le d’abord.
profile-attach = Rattacher
profile-detach = Détacher
detail-browser = Navigateur du projet
detail-profile-choose = Profil du navigateur :
detail-profile-none = Choisissez un profil
detail-profile-name = Profil : { $name }
detail-profile-mode = Mode pour l’agent : { $mode }
detail-profile-attached = Rattaché à ce projet.
detail-profile-without = Un projet sans profil utilise un navigateur sans données enregistrées.
detail-profile-make-in-settings = Créez un profil dans les Réglages, section Profils du navigateur.
detail-browser-open = Ouvrir le navigateur
detail-browser-opens = Il s’ouvre dans un onglet de votre navigateur habituel.
detail-browser-addon-install = Installer le module Navigateur
detail-browser-addon-installing = Le module Navigateur s’installe…
delete-project-profile-stays = Le profil du navigateur rattaché { $name } reste dans les Réglages et est détaché.
delete-project-profile = Supprimer aussi le profil du navigateur { $name }
browser-window-title = Navigateur du projet { $project }
browser-window-profile = Profil : { $name }
browser-window-no-profile = sans profil, les données ne sont pas enregistrées
browser-window-agent-not-using = L’agent n’utilise pas le navigateur
browser-window-starting = Linux démarre…
browser-window-preparing = Préparation du navigateur… Le module Navigateur est en cours d'installation ; la fenêtre s'ouvrira ensuite.
browser-window-failed = Le navigateur n’a pas pu démarrer :
browser-window-closed = Le navigateur est fermé. Rouvrez-le dans le détail du projet.
close-project-git-last-known = Dernier état connu de { $when } (les fichiers ont pu changer depuis) :
close-project-git-not-known = État de git inconnu. Il sera connu lors du prochain travail dans le projet.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = Les données de l'application proviennent d'une version plus ancienne
format-outdated-text = Cette version de BoxMyBot ne lit pas les données enregistrées par une version plus ancienne ou différente (la première : { $path }), elle ne démarre donc pas avec elles.
format-outdated-safe = Recommencer déplace les données de l'application dans un dossier backup-<heure> à côté d'elles et l'application repart de zéro. Rien n'est supprimé et les dossiers des projets restent inchangés.
format-start-over = Recommencer
format-close = Fermer
format-start-over-failed = Les données n'ont pas pu être déplacées, rien n'a changé : { $reason }
format-start-over-kept = Le BoxMyBot en cours d'exécution continue de fonctionner, les données n'ont pas été déplacées.

browser-memory-low = Le navigateur a besoin d’au moins 1024 Mo de mémoire pour Linux. Avec moins, Linux l’arrête.
browser-memory-raise = Augmenter la mémoire de Linux à 1024 Mo
browser-memory-raise-confirm = Linux redémarre et les commandes en cours des projets s’arrêtent. Vous pourrez modifier la mémoire plus tard dans les Paramètres.
browser-memory-raise-commands = Les commandes en arrière-plan de ces projets s’arrêteront :
browser-memory-raise-continue = Augmenter et redémarrer
browser-window-ended = Le navigateur dans Linux s’est arrêté. Rouvrez-le dans le détail du projet.
diag-advice-browser-memory = Linux a arrêté le navigateur intégré de BoxMyBot faute de mémoire. Augmentez la mémoire de Linux dans les Paramètres (au moins 1024 Mo) et relancez la vérification.
diag-advice-addon-failed = L'installation du module Navigateur a échoué, aucune capture n'a donc été tentée. Réinstallez le module dans Paramètres › Modules (Réessayer).

notice-template-request = Le projet { $project } peut recevoir une nouvelle version du modèle { $template }. Décidez dans la fenêtre BoxMyBot.
backup-item-template-link = Lien du modèle { $name }
backup-item-project-template = Modèle du projet { $project }
template-link-invalid = Le modèle ne peut pas être mis à jour : le lien n'est plus valable, par exemple après la désinscription d'un cours. Le projet n'a pas été modifié.
template-source-unavailable = La source du modèle ne répond pas pour le moment. L'application réessaiera lors de la prochaine vérification.
template-version-bad = La version { $version } de la source est défectueuse : { $reason }.
template-link-not-https = Le lien doit commencer par https:// et contenir l'adresse d'un serveur.
template-sha-mismatch = le zip ne correspond pas à la somme de contrôle sha256 de la liste des versions.
template-record-mismatch = boxmybot-template.yaml du zip a un autre id ou une autre version que la liste des versions.
template-no-git = Le projet n'a pas git, la nouvelle version du modèle ne peut donc pas être intégrée. Activez git et confirmez à nouveau.
template-status-removed = Le modèle a été retiré de la liste ; le projet ne recevra plus de versions.
template-saved-state = Avant l'intégration du modèle { $name } { $version }
template-save-failed = L'état du projet n'a pas pu être enregistré, l'intégration n'a pas commencé : { $reason }
template-already-added = Le modèle { $name } est déjà dans la liste.
template-other = Le fichier est un autre modèle.
template-link-other = Le lien appartient à un autre modèle. Collez le lien du modèle { $name }.
template-not-newer = La version { $new } n'est pas plus récente que { $old }.
template-manifest-bad = Le fichier boxmybot-template.yaml du modèle n'est pas un YAML valide en UTF-8. Demandez à l'auteur de le corriger.
template-manifest-id = boxmybot-template.yaml n'a pas d'id valide au format UUID. Demandez à l'auteur de le corriger.
template-manifest-name = boxmybot-template.yaml n'a pas de name, ou il dépasse 60 caractères. Demandez à l'auteur de le corriger.
template-manifest-version = boxmybot-template.yaml n'a pas de version valide (par exemple "1.0" entre guillemets). Demandez à l'auteur de le corriger.
template-manifest-key = boxmybot-template.yaml n'a pas de public_key valide (la clé publique ssh-ed25519 de l'auteur). Demandez à l'auteur de le corriger.
template-signature-unsigned-warning = ATTENTION : la version n'a pas de signature de l'auteur. Elle ne vient peut-être pas de l'auteur du modèle.
template-signature-other-key-warning = ATTENTION : la version est signée avec une autre clé qu'auparavant. Elle ne vient peut-être pas de l'auteur du modèle.
template-signature-author = signée par l'auteur
template-signature-unsigned = sans signature
template-signature-other-key = signée avec une autre clé
template-signature-result = Signature de la version { $version } : { $result }
template-signature-version-warning = Version { $version } : { $warning }
template-signature-accept-anyway = Accepter quand même
template-signature-needs-user = La version n'a pas de signature de l'auteur ; seul Accepter quand même l'accepte.
template-no-manifest = La racine du zip n'a pas de boxmybot-template.yaml avec l'identifiant, le nom et la version du modèle. Demandez à l'auteur de le corriger.
templates-origin-file = depuis un fichier
templates-origin-link = depuis le lien { $host }
templates-version = version { $version }
templates-about = { $origin }, { $size }, ajouté le { $date }
templates-new-version = Charger une nouvelle version…
templates-new-version-confirm = Charger la nouvelle version
templates-link-missing = Le modèle n'a pas de lien enregistré. Collez-le à nouveau.
templates-paste-link = Coller un nouveau lien
templates-save-link = Enregistrer le lien
templates-link-label = Modèle depuis un lien :
templates-link-reading = Lecture du lien…
templates-link-add = Ajouter depuis le lien…
template-request-title = Nouvelle version du modèle { $template } pour le projet { $project }
template-request-versions = Le projet a la version { $applied }, la nouvelle est { $newest } ({ $origin }). Versions à intégrer : { $missing }.
template-request-changes = Afficher les modifications
template-request-version = Version { $version }
template-request-no-instructions = Sans instructions de migration.
template-request-added = Fichiers ajoutés : { $files }
template-request-changed = Fichiers modifiés : { $files }
template-request-removed = Fichiers retirés : { $files }
template-request-protected = Ces fichiers peuvent lancer eux-mêmes des commandes sur l'ordinateur : { $files }
template-request-protected-confirm = Je leur fais confiance, les reprendre du modèle
template-request-confirm = Confirmer
templates-preview-about = Version { $version } { $origin }
templates-updates = Nouvelle version du modèle { $name }, jusqu'ici { $version }.
template-detail-title = Modèle
template-detail-applied = { $name }, version intégrée { $version }
template-detail-check = Rechercher une nouvelle version
template-detail-migrating = Intégration en cours : { $done } sur { $total } intégrées, versions restantes : { $versions }. L'état du projet avant l'intégration est enregistré et vous pouvez y revenir.
template-detail-waiting = Une nouvelle version attend la confirmation.
template-detail-up-to-date = Le modèle est à jour.
template-detail-kept = Vous avez modifié { $path }, l'application n'a donc pas repris sa nouvelle version { $version }.
template-detail-compare = Comparer
template-compare-about = − fichier actuel, + version { $version } du modèle
template-first-state = Projet à partir du modèle { $name } { $version }
missing-row-downloading = { $project } – téléchargement depuis la sauvegarde
changes-linux-restarted = Linux a redémarré entre-temps. Veuillez réessayer.
diag-repair = Réparer
repair-app = Réparer l’app…
report-problem = Signaler un problème
report-text = Envoyez le message au support depuis votre propre messagerie ; BoxMyBot n’envoie rien lui-même. Le message ne contient ni mots de passe ni contenu de fichiers.
report-attach = Joindre le fichier des journaux
report-mail = Ouvrir l’e-mail
report-copy = Copier le texte
report-no-mail = La messagerie ne peut pas être ouverte. Copiez le texte et envoyez-le à podpora@naseapka.cz ; enregistrez le fichier des journaux avec Enregistrer dans un fichier.
report-attach-sentence = Veuillez joindre le fichier { $file } que BoxMyBot a enregistré dans { $folder }.
project-broken = Les commandes du projet ne démarrent pas : un interpréteur manque ou l’environnement Python est cassé.
repair-project-title = Réparer l’environnement du projet { $name } ?
repair-project-text = Le dossier personnel du projet sera supprimé (bibliothèques installées, caches, historique des commandes). Les fichiers du dossier du projet sont conservés.
