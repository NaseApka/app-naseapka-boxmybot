# Interface MCP

Description complète de ce que l'appli propose à l'agent via MCP. L'agent
utilise les outils lui-même, vous lui dites seulement ce que vous voulez faire.
Cette description est utile aux formateurs et à quiconque veut comprendre ce
que fait l'agent.

L'appli propose uniquement des **outils** (tools). Elle n'a pas les deux
autres types d'offre que connaît MCP : ni **resources** (ressources) ni
**prompts** (consignes prêtes à l'emploi). À la connexion, elle envoie en plus
à l'agent des règles de travail qui résument ce document.

<a id="common-rules"></a>

## Règles communes

**Demande de projet et jeton.** L'agent travaille uniquement dans les projets
que l'utilisateur lui a autorisés dans la fenêtre de l'appli. Au début du
chat, il demande un projet avec l'outil `request_project` et, après
autorisation, reçoit un **jeton** (texte commençant par `bmb_`). Chaque appel,
sauf `list_projects` et `request_project`, a un paramètre obligatoire
`token` ; le jeton ne vaut que pour son projet. L'agent retient un jeton par
projet ; l'appli ne retient aucun projet sélectionné entre les appels. Le
jeton cesse d'être valable quand l'utilisateur retire l'autorisation dans la
fenêtre ou quand il n'est pas utilisé pendant 7 jours. L'appel renvoie alors
`project_access_required` et l'agent refait la demande.

**Arrêt du travail.** La réponse `user_stopped` signifie que l'utilisateur a
arrêté tout le travail dans l'appli. L'agent ne répète pas l'appel et attend
l'utilisateur.

**Chemins.** Les outils pour les fichiers ne travaillent que dans le dossier
du projet. Le chemin s'écrit à partir de celui-ci, par exemple
`obrazky/logo.png`. `~/project/obrazky/logo.png` désigne le même endroit.
`read_file` lit en plus les fichiers temporaires de `~/tmp/`. Tout le reste
aboutit à une erreur.

**Emplacements dans Linux.** Les commandes voient plus d'emplacements que les
outils pour les fichiers :

| Emplacement | Rôle | Permanent |
|---|---|---|
| `~/project` | dossier du projet, mêmes fichiers que sous Windows | oui, il vous appartient |
| `~` (dossier personnel du projet) | outils et environnements Python, l'emplacement convenu est `~/venv` | survit au redémarrage, mais il peut disparaître |
| `~/tmp` | fichiers temporaires, sorties complètes des commandes dans `~/tmp/output/` ; en mémoire de Linux, 1 Go au maximum par projet | non, disparaît quand Linux s'éteint |

Quand l'appli a recréé vide le dossier personnel du projet (par exemple après
sa suppression), la réponse contient `home_recreated: true` avec une
explication. L'agent doit réinstaller l'environnement (`~/venv`, paquets). Cet
indicateur disparaît après le premier `run_command` réussi.

**Fichiers en lecture seule.** L'agent peut lire certains fichiers du projet
mais pas les modifier, car des programmes de l'ordinateur lancent eux-mêmes
des commandes d'après eux : `.claude`, `.mcp.json`, `.codex`, `.agents`,
`.vscode`, `.idea`, `.devcontainer` et, dans git, `hooks`, `config`,
`config.worktree` et `commondir`. Il en va de même pour les commandes dans
Linux. Vous seul pouvez les modifier, hors de l'appli.

**Longueur de la réponse.** Une réponse texte compte au maximum 20 000
caractères. L'appli raccourcit les réponses plus longues, ajoute
`"truncated": true` et indique dans `how_to_continue` comment obtenir la suite.

**Durée.** Une commande peut durer au maximum 200 secondes, 120 par défaut.
Les travaux plus longs doivent tourner en arrière-plan.

**Démarrage de Linux.** Linux ne démarre qu'à la première commande. L'appel
attend le démarrage 30 secondes au maximum, puis s'exécute directement. Si le
démarrage dure plus longtemps (typiquement la première fois après
l'installation, quand l'antivirus analyse les fichiers), l'agent reçoit une
réponse qui **n'est pas une erreur** et répète aussitôt l'appel :

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

L'appel n'a alors pas été exécuté ; l'appel répété attend de nouveau jusqu'à 30 secondes. Les outils pour les commandes et la lecture
de `~/tmp` répondent ainsi. Les outils pour les fichiers du projet n'ont pas
besoin de Linux et répondent aussitôt.

**Confirmation par l'utilisateur.** Dans cette version, l'appli ne vous
demande rien. C'est l'agent lui-même qui peut demander s'il a le droit
d'utiliser un outil.

**Simultanéité.** Plusieurs agents peuvent travailler en même temps. L'appli
applique l'une après l'autre deux modifications d'un même fichier.

**Forme de la réponse.** La réponse est composée d'un ou plusieurs textes.
Les exemples ci-dessous les montrent les uns sous les autres. Une erreur est
une réponse avec l'indicateur `isError` et une explication en anglais.

<a id="common-errors"></a>

## Erreurs communes

| Erreur | Cause et étape suivante |
|---|---|
| `project_access_required: …` | jeton absent, d'un autre projet, retiré ou expiré ; refaire la demande avec l'outil `request_project` |
| `project_closing: …` | le projet est en cours de fermeture ; attendre l’utilisateur, puis répéter l’appel |
| `the folder of project … was not found …` | le dossier d'un projet autorisé a disparu ; l'utilisateur l'associe à un autre dossier dans la fenêtre |
| `the folder for projects is not chosen yet …` | aucun dossier n'est encore choisi dans la fenêtre de l'appli ; l'utilisateur le choisit |
| `the projects folder is not available: …` | le dossier des projets a disparu ou n'est pas accessible ; l'utilisateur corrige cela dans la fenêtre |
| `the project folder cannot be opened: …` | le dossier du projet n'est pas accessible ; vérifier les droits |
| `project folder not found: …` | le dossier du projet a disparu ; le remettre en place |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | le chemin mène hors du projet ; utiliser un chemin à partir du dossier du projet |
| `invalid name "…": …` | nom refusé par Windows, par exemple avec deux-points ; en choisir un autre |
| `"…" already exists and differs only in letter case …` | le même nom existe avec d'autres majuscules ; utiliser celui-ci |
| `"…" is protected: …` | fichier en lecture seule (voir plus haut) ; seul l'utilisateur peut le modifier |
| `too many links in the path` | les liens du dossier tournent en rond ; utiliser le chemin réel |
| `the file is used by another program` | un autre programme garde le fichier ouvert ; le fermer et recommencer |
| `failed to deserialize parameters: …` | un paramètre obligatoire manque ou un paramètre inconnu est en trop ; corriger l'appel |
| `Linux cannot run: …` | Linux n'a pas démarré, le message indique pourquoi ; l'appel suivant réessaie |
| `Linux ended unexpectedly …` | Linux a planté ; répéter l'appel, qui le relance |
| `too many projects run commands at once …` | des commandes tournent dans trop de projets (30 au maximum) ; en arrêter certaines |
| `BoxMyBot ne tourne pas …` | lancer l'appli |
| `La connexion avec BoxMyBot a été interrompue …` | l'appel a peut-être abouti ; vérifier d'abord le résultat |
| `L'outil a échoué à cause d'une erreur dans l'appli.` | erreur de l'appli ; la signaler à NašeApka |

Quand un fichier n'existe pas ou n'est pas accessible, l'agent reçoit un
message du système, par exemple `No such file or directory (os error 2)`.
Sous Windows, le libellé est différent.

<a id="list-projects"></a>

## list_projects

Liste les noms de tous les projets et indique pour chacun si l'agent y est
autorisé.

Paramètres : aucun.

**Renvoie :** `{"projects": [{"access": true, "name": "web"}, …]}`. S'il n'y a
aucun projet, une phrase conseillant d'en demander un nouveau.

**Erreurs :** erreurs communes concernant le dossier des projets.

**Limites :** un projet est uniquement un dossier situé directement dans le
dossier des projets. Les fichiers et les liens vers d'autres dossiers ne sont
pas listés. Sans autorisation, l'agent n'apprend rien d'autre des projets que
leurs noms.

<a id="request-project"></a>

## request_project

Demande à l'utilisateur l'accès à un projet ou, avec `create: true`, la
création d'un nouveau. L'utilisateur voit la demande dans la fenêtre de
l'appli avec la justification de l'agent et choisit Autoriser ou Refuser.
L'appel attend la décision 60 s au maximum.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `name` | texte | oui | nom du projet |
| `create` | oui/non | non | `true` crée un nouveau projet ; par défaut `false` |
| `template` | texte | non | `template_id` ou nom d'un modèle de `list_templates` pour le nouveau projet (seulement avec `create: true`) |
| `reason` | texte | non | pourquoi l'agent a besoin du projet, pour l'utilisateur ; 500 caractères au maximum |

**Renvoie :** `{"status": "granted", "project": "web", "token": "bmb_…", …}`
après autorisation ; `{"status": "denied", …}` après refus ; `{"status": "pending",
"request_id": 1, …}` quand l'utilisateur n'a pas encore décidé. L'agent dit
alors à l'utilisateur de regarder la fenêtre et rappelle l'outil avec les mêmes
paramètres ; il reprend ainsi la même demande.

**Erreurs :** `unknown project "…"; …see list_projects` — le projet n'existe
pas. `project "…" already exists; …` — avec `create: true` pour un nom
existant. `invalid name "…": …` — nom refusé par Windows. `unknown template "…"` —
le modèle n'est pas ajouté ; `template needs create: true`.

**Limites :** le dossier du nouveau projet n'est créé qu'après autorisation.
Un projet issu d'un modèle reçoit le contenu du zip du modèle, git et
un premier état enregistré. Après un refus,
l'appli rejette sans demander, pendant 10 minutes, toute nouvelle demande du
même agent pour le même projet. Les majuscules du nom n'ont pas d'importance.

<a id="list-directory"></a>

## list_directory

Liste le contenu d'un dossier.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `path` | texte | non | dossier ; par défaut le dossier du projet |

**Renvoie :** des lignes avec le type (`file` fichier, `dir` dossier, `link`
lien), la taille en octets, l'heure de dernière modification (UTC) et le nom,
séparés par une tabulation. Suivies du nombre d'éléments `{"total": …}`.

**Erreurs :** communes ; un dossier inexistant renvoie un message du système.

**Limites :** ne liste pas le contenu des sous-dossiers. Au-delà de 20 000
caractères, la liste est raccourcie et l'agent doit utiliser `find_files`.

<a id="read-file"></a>

## read_file

Lit un fichier, une partie de ses lignes ou seulement sa fin.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `path` | texte | oui | fichier du projet, ou `~/tmp/…` |
| `start_line` | nombre | non | première ligne, numérotée à partir de 1 |
| `end_line` | nombre | non | dernière ligne incluse |
| `tail_lines` | nombre | non | seulement ce nombre de dernières lignes ; incompatible avec `start_line` et `end_line` |

**Renvoie :** le texte suivi du numéro de la première ligne renvoyée et du
nombre de lignes du fichier, par exemple `{"first_line": 1, "total_lines": 5}`.
Renvoie une image PNG ou JPEG de 5 Mo au maximum sous forme d'image. Pour les
autres fichiers, seulement le type et la taille, par exemple
`binary file, 1024 bytes`.

**Erreurs :** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — corriger les numéros de ligne.
Sinon communes.

**Limites :** le texte doit être encodé en UTF-8, tout autre fichier est
signalé comme binaire. Un texte plus long est raccourci par lignes entières.
Dans `~/tmp`, seuls les 20 premiers Mo d'un fichier sont lus.

<a id="write-file"></a>

## write_file

Crée un fichier ou remplace tout son contenu. Crée les dossiers manquants.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `path` | texte | oui | fichier du projet |
| `content` | texte | oui | tout le nouveau contenu |

**Renvoie :** `Written … bytes.`

**Erreurs :** communes, surtout fichier protégé, nom non valide et fichier
ouvert par un autre programme.

**Limites :** le contenu actuel est écrasé et l'appli ne le sauvegarde pas.
N'écrit que du texte et uniquement dans le projet, pas dans `~/tmp`. Le
fichier est remplacé d'un coup, il ne reste donc jamais à moitié écrit.

<a id="edit-file"></a>

## edit_file

Remplace un passage de texte d'un fichier par un autre.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `path` | texte | oui | fichier du projet |
| `old_text` | texte | oui | texte exact, présent une seule fois dans le fichier |
| `new_text` | texte | oui | texte qui le remplace |

**Renvoie :** `Edited.`

**Erreurs :** `old_text was not found …` — le passage n'est pas dans le
fichier, relire le fichier. `old_text occurs … times …` — le passage apparaît
plusieurs fois, ajouter du texte autour. `old_text must not be empty` et
`the file is not UTF-8 text`. En cas d'erreur, le fichier reste inchangé.

**Limites :** uniquement les fichiers texte en UTF-8. Les fins de ligne
Windows sont conservées.

<a id="search-text"></a>

## search_text

Recherche du texte dans les fichiers du projet.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `pattern` | texte | oui | texte recherché |
| `regex` | oui/non | non | `true` : `pattern` est une expression régulière ; par défaut `false` |
| `path` | texte | non | chercher uniquement dans ce fichier ou dossier |
| `glob` | texte | non | chercher uniquement dans les fichiers correspondant à un masque, par exemple `*.html` |

**Renvoie :** des lignes au format `fichier:ligne:texte` et le nombre de
résultats `{"total": …}`.

**Erreurs :** `invalid regular expression: …`, `invalid file pattern: …` —
corriger la saisie. Sinon communes.

**Limites :** respecte les majuscules. Ignore le dossier `.git`, les fichiers
binaires, les fichiers illisibles et les liens. D'une longue ligne, renvoie
les 500 premiers caractères.

<a id="find-files"></a>

## find_files

Trouve des fichiers d'après un masque de chemin.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `pattern` | texte | oui | masque ; `*.html` cherche uniquement directement dans le dossier, `**/*.html` aussi dans les sous-dossiers |
| `path` | texte | non | chercher uniquement dans ce dossier |

**Renvoie :** les chemins à partir du dossier du projet, un par ligne, et le
nombre de résultats `{"total": …}`.

**Erreurs :** `invalid file pattern: …` — corriger le masque. Sinon communes.

**Limites :** cherche des fichiers, pas des dossiers. Ne suit pas les liens.

<a id="run-command"></a>

## run_command

Lance une commande dans Linux, dans le dossier `~/project`, et attend sa fin.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `command` | texte | oui | commande pour bash |
| `timeout_seconds` | nombre | non | durée maximale d'exécution en secondes, de 1 à 200 ; par défaut 120 |

**Renvoie :** le code de retour et la durée d'exécution, par exemple
`{"duration_seconds": 0.9, "exit_code": 0}`, et séparément la sortie standard
(`stdout`) et la sortie d'erreur (`stderr`), si elles ne sont pas vides. Un
code de retour différent de 0 signifie que c'est le programme lancé qui se
plaint, pas l'appli. Quand le délai expire, la réponse contient
`"timed_out": true` et la sortie obtenue jusque-là. Si l'appli a bloqué une
connexion pendant la commande, la réponse contient `blocked_connections` avec
les mêmes données que `list_blocked_connections` et un conseil pour demander
l'adresse. Si Linux a arrêté la commande faute de mémoire, la réponse contient
`"out_of_memory": true` et le conseil d'attribuer plus de mémoire à Linux dans
les Réglages.

La commande reçoit les secrets du projet comme variables d'environnement (par
exemple `$API_KEY`) ; chaque occurrence de leur valeur dans la sortie est
remplacée par `***`. Il en va de même pour `start_background_command` et la
sortie enregistrée dans `~/tmp/output/`.

**Erreurs :** `timeout_seconds must be 1 to 200 …` ; `cannot read secrets of the
project: …`, quand le Gestionnaire d'identification est illisible ; sinon
erreurs communes concernant le projet et Linux.

**Limites :**

- Internet uniquement vers les adresses autorisées (par défaut : paquets
  Python et Debian),
- sans droits d'administrateur et sans possibilité de poser une question
  pendant l'exécution,
- quand le délai expire, la commande s'arrête avec tout ce qu'elle a lancé,
- d'une longue sortie arrivent le début et la fin ; la sortie complète, 10 Mo
  au maximum, est dans un fichier de `~/tmp/output/`, dont la réponse indique
  le chemin,
- la commande peut modifier et supprimer des fichiers du projet.

<a id="start-background-command"></a>

## start_background_command

Lance une commande qui continue de tourner pendant que l'agent fait autre
chose.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `command` | texte | oui | commande pour bash |

**Renvoie :** l'identifiant de la commande, par exemple `{"command_id": "c1"}`.

**Erreurs :** erreurs communes concernant le projet et Linux. Une erreur de la
commande elle-même ne se voit que dans sa sortie.

**Limites :** tourne jusqu'à ce qu'elle se termine, que l'agent l'arrête ou
que Linux s'éteigne, par exemple quand l'appli est quittée. Sans Internet. Un
site lancé ainsi n'est visible dans votre navigateur qu'après
`publish_server`.

<a id="read-background-output"></a>

## read_background_output

Lit la sortie d'une commande en arrière-plan et indique si elle tourne encore.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `command_id` | texte | oui | identifiant issu de `start_background_command` |
| `offset` | nombre | non | où commencer la lecture : `next_offset` de la réponse précédente ; par défaut 0, donc depuis le début |

**Renvoie :** l'état (`running` en cours, `ended` terminée), `next_offset`
pour la lecture suivante, une fois terminée `exit_code` (`null` si la commande
a été arrêtée) et la sortie. La sortie standard et la sortie d'erreur sont
réunies.

**Erreurs :** `unknown command_id "…" …` — l'identifiant n'appartient pas à ce
projet ou est déjà oublié. `no background command runs: Linux is turned off …`
— Linux s'est éteint entre-temps, relancer la commande.

**Limites :** l'appli garde les 5 derniers Mo de sortie ; s'il manque une
partie plus ancienne, la réponse contient `"older_part_lost": true`. Pour un
projet, elle retient au maximum 20 commandes terminées, aucune après
l'extinction de Linux.

<a id="stop-background-command"></a>

## stop_background_command

Arrête une commande en arrière-plan et tout ce qu'elle a lancé.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `command_id` | texte | oui | identifiant issu de `start_background_command` |

**Renvoie :** `Stopped.`, même si la commande s'était déjà terminée.

**Erreurs :** les mêmes que `read_background_output`.

**Limites :** n'arrête qu'une commande du même projet.

<a id="request-domain"></a>

## request_domain

Demande à l'utilisateur d'autoriser une adresse pour le projet. Seul un humain
peut l'autoriser, dans la fenêtre de l'appli.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `domain` | texte | oui | domaine, par exemple `registry.npmjs.org` ; `*.example.com` uniquement avec `https` et `http` |
| `protocol` | texte | oui | `https`, `http`, `ssh` (y compris SFTP), `ftps`, ou `tcp` pour une autre connexion |
| `port` | nombre | non | port ; par défaut 443 pour `https`, 80 `http`, 22 `ssh`, 21 `ftps` ; obligatoire avec `tcp` |
| `reason` | texte | oui | pourquoi le projet en a besoin, 500 caractères au maximum ; l'utilisateur le voit comme texte de l'agent |

**Renvoie :** `{"status": "allowed"}`, `{"status": "denied"}` ou, après 45
secondes sans décision, `{"status": "pending"}` avec le conseil de rappeler
avec les mêmes données. Une adresse déjà autorisée renvoie `allowed`
aussitôt, sans demande.

**Erreurs :** domaine non valide, astérisque avec un autre protocole que
`https` et `http`, `tcp` sans port, justification absente ou trop longue ;
sinon erreurs concernant le projet.

**Limites :** la fenêtre affiche le projet, l'adresse, le protocole, le port
et la justification de l'agent. Si l'adresse fait partie d'un ensemble
(GitHub, npm), elle propose aussi d'autoriser tout l'ensemble. L'autorisation
vaut durablement pour le projet, jusqu'à ce que vous la retiriez. Un
redémarrage de l'appli annule une demande en attente. Une adresse du réseau
local ne peut pas être autorisée ainsi.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Liste les connexions du projet que l'appli a bloquées au cours des dernières
24 heures.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** la liste `blocked_connections` avec le domaine (ou l'adresse),
le port, le protocole reconnu (`unknown` s'il n'a pas pu être reconnu), la
raison, son explication, le nombre et l'heure de la dernière tentative.
Raisons : `not_allowed` (domaine non autorisé), `protocol_not_allowed`
(autorisé seulement pour un autre protocole ou port), `local_network`,
`this_computer` et `address_without_name`. Pour les trois dernières, une
demande n'y changera rien.

**Erreurs :** erreurs communes concernant le projet.

**Limites :** une connexion bloquée ne pose jamais de question ; l'agent doit
demander lui-même l'autorisation via `request_domain`.

<a id="publish-server"></a>

## publish_server

Rend accessible sur cet ordinateur un serveur qui tourne dans le Linux du
projet. Renvoie l'adresse à ouvrir dans le navigateur, ou que l'agent ouvre
dans le navigateur intégré de son application.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `port` | nombre | oui | port sur lequel le serveur écoute dans Linux |

**Renvoie :** l'adresse et le numéro de port sur cet ordinateur, par exemple
`{"port": 6020, "url": "http://localhost:6020/"}`. Si le numéro fixe du
projet est occupé à ce moment par un autre programme, l'adresse est
temporaire et la réponse contient `"temporary": true` avec une explication.

**Erreurs :** `nothing listens on port … in the project …` — rien n'écoute sur
le port, il faut d'abord lancer le serveur. Sinon erreurs communes.

**Limites :** l'adresse n'est accessible que depuis cet ordinateur, pas depuis
d'autres appareils du réseau. Chaque projet a un numéro fixe à partir de 6020,
le même après un redémarrage et une mise à jour de l'appli ; un autre serveur
simultané du projet reçoit le numéro suivant. L'accès prend fin quand le
serveur cesse d'écouter ou que Linux s'éteint ; l'agent le rend alors de
nouveau accessible et l'adresse reste la même. L'appli n'ouvre jamais le
navigateur d'elle-même.

<a id="take-screenshot"></a>

## take_screenshot

Ouvre la page du serveur du projet dans un navigateur sans fenêtre et
enregistre une capture PNG dans `~/tmp/screenshots/`.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `port` | nombre | oui | port du serveur du projet dans Linux |
| `path` | texte | non | chemin de la page, par défaut `/` |
| `device` | texte | non | `desktop` (1280 × 800, par défaut), ou `mobile` (390 × 844, densité 3, tactile, navigateur mobile) |
| `width` | nombre | non | largeur de la page en pixels CSS, 320–3840 ; remplace `device` |
| `height` | nombre | non | hauteur de la page en pixels CSS, 240–2160 ; remplace `device` |
| `full_page` | oui/non | non | toute la longueur de la page, 16 000 px au maximum |

**Renvoie :** le chemin de la capture, la largeur et la hauteur en pixels.
L'agent regarde la capture avec l'outil `read_file`. Si la page était encore
en chargement après 30 s, la réponse contient `still_loading`. Une page plus
longue est rognée et `cut_at_px` est indiqué. Les connexions bloquées sont
dans `blocked_connections`.

**Module Navigateur.** Le navigateur (Chromium) ne fait pas partie de
l'installation, c'est un module. S'il manque, l'appli affiche dans la fenêtre
une demande avec les boutons Installer et Refuser, et l'appel attend au
maximum 30 s. Si le module est prêt d'ici là, l'appel s'exécute aussitôt.
Sinon, il renvoie un résultat normal, pas une erreur :
`{"status": "addon_preparing", "message": …}`. L'agent relance alors l'appel
tout de suite et réessaie pendant au moins 5 minutes. Le navigateur tourne
uniquement dans Linux, dans le réseau du projet et sous son propre
utilisateur, jamais directement sur l'ordinateur.

**Erreurs :** valeurs non autorisées de `device`, `width`, `height` et `path` ;
`addon_denied` si l'utilisateur a refusé l'installation du module (l'agent ne
réessaie pas et dit à l'utilisateur que le module peut être installé dans les
Paramètres de l'appli ; l'appli ne propose plus un module refusé) ;
`addon_install_failed` avec la raison `no_internet` (pas d'Internet),
`repository_error` (le dépôt Debian n'a pas fourni les paquets), `disk_full`
(manque d'espace disque) ou `check_failed` (le module ne fonctionnait pas après
l'installation) ; erreurs communes concernant le projet et Linux. Si le
serveur ne tourne pas, la réponse contient `navigation_error`.

**Limites :** la page n'atteint que les serveurs de ce projet (adresse
`localhost`) et les domaines autorisés pour le projet ; un autre projet, un
autre port de l'ordinateur, les fichiers locaux et les téléchargements sont
impossibles. Chaque appel lance un nouveau navigateur avec le profil rattaché au projet, ou sans profil avec un profil temporaire vide, qui se ferme après le résultat. Au plus un navigateur fonctionne à la fois dans Linux ([outils du navigateur](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Ouvre la page du serveur du projet dans un navigateur sans fenêtre et décrit
ce qui s'y est passé. Ne fait pas de capture.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `port` | nombre | oui | port du serveur du projet dans Linux |
| `path` | texte | non | chemin de la page, par défaut `/` |
| `device` | texte | non | `desktop` (par défaut), ou `mobile` |
| `width` | nombre | non | largeur de la page ; remplace `device` |
| `height` | nombre | non | hauteur de la page ; remplace `device` |

**Renvoie :** le statut HTTP, le titre, les erreurs et avertissements de la
console, les exceptions non gérées et les Promise rejetées avec la source et
la ligne, les requêtes en échec (`failed_requests`) et les connexions bloquées
(`blocked_connections`).

**Module Navigateur :** comme pour `take_screenshot`, y compris le résultat
`addon_preparing`.

**Erreurs :** les mêmes que pour `take_screenshot`, y compris `addon_denied`
et `addon_install_failed`.

**Limites :** les mêmes que pour `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot et autres outils du navigateur

Un navigateur du projet qui reste ouvert entre les appels. Il utilise le
profil du navigateur que l'utilisateur a rattaché au projet dans son détail,
et son mode pour l'agent. Sans profil, il fonctionne avec un profil
temporaire vide et l'agent a le contrôle complet. Tous les outils prennent
`token` et ont besoin du module Navigateur comme `take_screenshot`.

| Outil | Autres paramètres | Mode | Ce qu'il fait |
|---|---|---|---|
| `browser_open` | `url` | consultation | ouvre une adresse `http` ou `https` (`localhost:<port>` est un serveur du projet) et renvoie la même chose que `browser_snapshot` |
| `browser_snapshot` | – | consultation | adresse, titre et texte de la page ; les liens et les commandes ont des repères `e<N>` |
| `browser_screenshot` | `full_page` | consultation | capture de la page dans `~/tmp/screenshots/` |
| `browser_page_status` | – | consultation | adresse et titre de la page et connexions bloquées |
| `browser_back` | – | consultation | retour dans l'historique |
| `browser_click` | `ref` | contrôle complet | clique sur l'élément `e<N>` du dernier `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | contrôle complet | vide le champ et saisit le texte ; `submit: true` appuie ensuite sur Entrée |
| `browser_select` | `ref`, `option` | contrôle complet | choisit un élément d'une liste par sa valeur ou son texte |
| `browser_download` | `ref` | contrôle complet | télécharge un fichier depuis un lien dans `~/tmp/downloads/`, au plus 1 Go et 5 minutes ; renvoie le chemin et la taille |
| `browser_close` | – | – | ferme le navigateur |

**Mode :** en « consultation seule », les outils du contrôle complet
renvoient `browser/view_only` et la page ne reçoit aucune saisie.
L'utilisateur active le contrôle complet dans les Réglages, au profil. Même
l'ouverture d'une page ne garantit pas que rien ne change sur un service.

**Erreurs :** `browser/stale_ref` (la page a changé depuis le dernier
`browser_snapshot` ; rappelez-le), `browser/in_use_by_user` (l'utilisateur
utilise le navigateur du projet dans sa fenêtre), `browser/out_of_memory` (Linux n’a pas assez de mémoire pour le navigateur ; l’utilisateur l’augmente à au moins 1024 Mo dans les Paramètres), `browser/busy` (un autre
projet utilise le navigateur ; réessayez dans un moment ; si la session de navigateur de ce projet tourne, `take_screenshot` et `get_page_status` renvoient tout de suite `browser/busy` – faites la capture dans la session avec `browser_screenshot`, ou terminez-la avec `browser_close`), `browser/bad_url`
(un schéma autre que `http` et `https`), les erreurs de téléchargement avec
la taille et les erreurs communes.

**Limites :** seules les règles réseau du projet limitent les adresses ; un
domaine non autorisé se termine par une connexion bloquée. Après 10 minutes
sans appel, le navigateur se ferme. Au plus un navigateur fonctionne à la
fois dans Linux.

<a id="browser-open"></a>

## browser_open

Ouvre une adresse dans le navigateur du projet. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `url` | texte | oui | une adresse `http` ou `https` ; `localhost:<port>` est un serveur du projet |

**Renvoie :** l'adresse, le titre et le texte de la page avec les repères comme `browser_snapshot`, et les connexions bloquées.

**Erreurs :** `browser/bad_url` pour un schéma autre que `http` et `https` ; sinon comme les autres outils du navigateur.

**Limites :** Un domaine non autorisé se termine par une connexion bloquée. Même l'ouverture d'une page ne garantit pas que rien ne change sur un service.

<a id="browser-snapshot"></a>

## browser_snapshot

Décrit la page actuelle du navigateur du projet. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** l'adresse, le titre et le texte de la page issus de l'arbre d'accessibilité ; les liens et les commandes ont des repères `e<N>`.

**Erreurs :** `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Les repères ne valent que jusqu'au prochain changement de la page.

<a id="browser-screenshot"></a>

## browser_screenshot

Enregistre une capture de la page actuelle dans `~/tmp/screenshots/`. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `full_page` | oui/non | non | toute la longueur de la page, 16 000 px au maximum |

**Renvoie :** le chemin de la capture, la largeur et la hauteur ; l'agent la regarde avec `read_file`.

**Erreurs :** `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Une page plus longue est coupée à 16 000 px, avec `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Indique sur quelle page se trouve le navigateur du projet. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** l'adresse et le titre de la page et les connexions bloquées depuis le dernier appel.

**Erreurs :** `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Ne recharge pas la page.

<a id="browser-back"></a>

## browser_back

Revient d'une page dans l'historique du navigateur du projet. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** l'adresse et le titre de la page précédente.

**Erreurs :** `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Sans page précédente, renvoie `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Clique au milieu d'un élément du dernier `browser_snapshot`. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `ref` | texte | oui | le repère `e<N>` d'un élément du dernier `browser_snapshot` |

**Renvoie :** l'adresse et le titre de la page après le clic.

**Erreurs :** `browser/view_only` en consultation seule, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Nécessite le contrôle complet dans le profil du projet ; sans profil, l'agent l'a toujours.

<a id="browser-fill"></a>

## browser_fill

Remplit un champ du dernier `browser_snapshot`. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `ref` | texte | oui | le repère `e<N>` d'un élément du dernier `browser_snapshot` |
| `value` | texte | oui | le texte saisi dans le champ ; le champ est vidé d'abord |
| `submit` | oui/non | non | appuie ensuite sur Entrée |

**Renvoie :** l'adresse et le titre de la page ensuite.

**Erreurs :** `browser/view_only` en consultation seule, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` et les erreurs communes.

**Limites :** Nécessite le contrôle complet dans le profil du projet ; sans profil, l'agent l'a toujours.

<a id="browser-select"></a>

## browser_select

Choisit un élément d'une liste du dernier `browser_snapshot`. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `ref` | texte | oui | le repère `e<N>` d'un élément du dernier `browser_snapshot` |
| `option` | texte | oui | la valeur ou le texte visible d'un élément de la liste |

**Renvoie :** l'adresse et le titre de la page ensuite.

**Erreurs :** `browser/view_only` en consultation seule, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` et les erreurs communes ; `browser/no_option` si la liste n'a pas cet élément.

**Limites :** Nécessite le contrôle complet dans le profil du projet ; sans profil, l'agent l'a toujours.

<a id="browser-download"></a>

## browser_download

Clique sur un lien et attend le téléchargement d'un fichier. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `ref` | texte | oui | le repère `e<N>` d'un élément du dernier `browser_snapshot` |

**Renvoie :** le chemin du fichier dans `~/tmp/downloads/` et sa taille.

**Erreurs :** `browser/view_only` en consultation seule, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` et les erreurs communes ; une erreur avec la taille si le fichier ne tient pas dans `~/tmp`, dépasse 1 Go ou ne se télécharge pas en 5 minutes.

**Limites :** Nécessite le contrôle complet dans le profil du projet ; sans profil, l'agent l'a toujours.

<a id="browser-close"></a>

## browser_close

Ferme le navigateur du projet ouvert par les outils du navigateur. Voir [outils du navigateur](#browser-tools).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** `closed` : si le navigateur fonctionnait.

**Erreurs :** les erreurs communes sur le projet.

**Limites :** Les données d'un navigateur sans profil disparaissent ; un profil rattaché est enregistré si la sauvegarde est activée.

<a id="init-git"></a>

## init_git

Crée git dans le projet pour pouvoir enregistrer des versions des fichiers.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** `created`, ou `already_exists` si le projet a déjà git. Rien ne
change alors.

**Erreurs :** communes.

**Limites :** n'enregistre pas de version et n'envoie rien nulle part ; c'est
l'agent qui enregistre avec la commande `git commit`. Crée la branche `main`
et le fichier `.gitignore` s'il manque. Celui-ci exclut des versions les mots
de passe, les clés, les paquets téléchargés et les fichiers temporaires. La
commande `git init` échoue dans le projet, d'où cet outil.

<a id="enable-backup"></a>

## enable_backup

Active la sauvegarde du projet dans un nouveau dépôt privé sur le GitHub de
l'utilisateur.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** `enabled`, ou `already_enabled` si la sauvegarde tourne déjà.
Rien ne change alors. Si le projet a son propre git ou si l'utilisateur a
désactivé la sauvegarde, c'est l'utilisateur qui décide dans la fenêtre :
l'outil attend 45 s au maximum et renvoie `enabled`, `denied` ou `pending`
avec le conseil de le rappeler plus tard (la demande reste dans la fenêtre).

**Erreurs :** GitHub n'est pas connecté (l'utilisateur le connecte dans la
fenêtre Sauvegarde sur GitHub) ; erreur de GitHub. Sinon erreurs communes
concernant le projet et Linux.

**Limites :** nécessite Linux. Si le projet n'a pas git, le crée avec la
branche `main` et le `.gitignore` par défaut, enregistre un premier état et
l'envoie. Chaque `git push` suivant du projet va dans la sauvegarde ; la
réécriture de l'historique, la suppression d'une branche et la modification
d'une étiquette sont refusées. Le jeton GitHub ne se trouve jamais dans
Linux.

<a id="close-project"></a>

## close_project

Ferme le projet, par exemple quand l’utilisateur dit « on s’arrête pour
aujourd’hui ». Arrête ses commandes, y compris en arrière-plan, le
navigateur, les serveurs publiés et la connexion avec Linux, et déconnecte
le dossier du projet. N’enregistre et n’envoie rien.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet obtenu par `request_project` |

**Renvoie :** `status: "closed"`, les commandes arrêtées (`ended_commands`),
les ports des serveurs publiés arrêtés (`ended_published_servers`), si le
navigateur s’est fermé (`browser_ended`), ce qu’il est advenu du profil de
navigateur (`profile`) et l’état de git (`git` : nombre de fichiers non
enregistrés `unsaved_files` et d’états non envoyés sur GitHub
`unpushed_states`). S’il y en a, `git.note` précise que l’application ne
les enregistre ni ne les envoie.

**Erreurs :** erreurs communes liées au projet ; `project_closing` pendant
la fermeture du projet.

**Limites :** ne démarre pas Linux. Enregistrez avant l’appel le travail à
conserver. L’autorisation reste : l’appel suivant avec le même jeton
réutilise aussitôt le projet. Si le projet ne tourne pas, l’état de git est
le dernier connu de la fenêtre.

Le dernier état connu de git porte l'heure où il a été relevé (`last_known_at`) ; s'il n'y en a pas, la réponse contient `git_status: "unknown"` et l'état sera connu au prochain travail dans le projet. Linux ne démarre pas pour la fermeture, le profil est seulement détaché.

<a id="get-environment"></a>

## get_environment

Décrit l'environnement du projet. N'attend pas le démarrage de Linux.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** les chemins (`paths` : projet, dossier personnel, `~/tmp`) et
lesquels sont permanents ; la version de Python (`python`), ou
`not_known_yet` si Linux ne tourne pas ; les domaines autorisés
(`allowed_domains` : par défaut, exceptions du projet, ensembles) ; les noms
des secrets (`secret_names`, jamais les valeurs) ; les paquets ajoutés
(`installed_packages`) ; les outils préinstallés de l'image avec version et
description (`tools`) ; les commandes en arrière-plan en cours ; les serveurs
rendus accessibles ;
l'état de la sauvegarde ; `home_recreated` si le dossier personnel a été
recréé vide.

Il renvoie aussi le modèle du projet (`template`) avec la version appliquée et le même état que `check_template_update` ; rien pour un projet sans modèle.

**Erreurs :** erreurs communes concernant le projet.

**Limites :** l'état de la sauvegarde (`backup`) indique si elle est activée,
le dépôt, le dépôt distant dans git, l'heure du dernier envoi et si
l'utilisateur l'a désactivée.

<a id="install-package"></a>

## install_package

Installe un paquet Debian (par exemple `ffmpeg`) depuis le dépôt officiel de
Debian dans la partie système de Linux. Le paquet est commun à tous les
projets.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `name` | texte | oui | nom du paquet Debian : minuscules, chiffres et `+ _ . -`, commençant par une lettre ou un chiffre ; sans options, versions ni adresses |

**Renvoie :** `{"installed": "ffmpeg"}` ; un paquet déjà installé est aussi un
succès.

**Erreurs :** refuse un nom contenant une option, une adresse ou d'autres
caractères ; `Linux refused …` si le paquet n'existe pas. Sinon erreurs
communes concernant le projet et Linux.

**Limites :** un paquet installé survit à un redémarrage de Linux. Après une
mise à jour de l'appli qui apporte un nouveau Linux, la partie système est
remplacée et les paquets de `install_package` disparaissent ; l'agent les
réinstalle. Les dossiers personnels des projets sont conservés.

<a id="get-git-status"></a>

## get_git_status

Indique l'état des modifications et des versions du projet.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** lecture seule ; nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="start-change"></a>

## start_change

Crée une modification (branche `change/<datum>-<název>`) et y bascule. Enregistre et met d'abord de côté la modification en cours ; transfère dans la nouvelle modification les changements non enregistrés de la branche principale.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `name` | texte | oui | nom compréhensible de la modification |

**Renvoie :** `{"started": "change/…"}` et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="save-state"></a>

## save_state

Enregistre l'état de la modification en cours (tous les changements) avec une description compréhensible.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `message` | texte | oui | ce que contient l'état |
| `change_name` | texte | non | si aucune modification n'est en cours, la crée d'abord |

**Renvoie :** `{"saved": true}`, ou `false` avec la raison s'il n'y avait rien à enregistrer ; et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** sans modification en cours ni `change_name`, erreur avec le conseil de créer une modification ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="show-diff"></a>

## show_diff

Montre les différences par rapport à la branche principale, ou à un état enregistré ou une version donnés. Les changements non enregistrés sont à part.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `against` | texte | non | état enregistré (commit), `main` ou `v<N>` |
| `include_content` | oui/non | non | aussi le contenu des différences, pas seulement les fichiers |

**Renvoie :** des listes de fichiers avec le nombre de lignes ajoutées et retirées (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), en option `content` ; et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** un long contenu est raccourci selon la longueur de la réponse ; nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="postpone-change"></a>

## postpone_change

Enregistre la modification en cours et bascule sur la branche principale.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** erreur s'il n'y a pas de modification en cours ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="resume-change"></a>

## resume_change

Enregistre et met de côté la modification en cours et bascule sur la modification mise de côté choisie.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `change` | texte | oui | nom ou branche de la modification issu de `get_git_status` |

**Renvoie :** le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** modification inconnue ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="accept-change"></a>

## accept_change

Enregistre la modification en cours et l'accepte dans la branche principale (fusion avec le message `Accept change: <název>`).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite. En cas de conflit, `accepted: false`, `conflict_files` et la marche à suivre ; la branche principale et la modification restent inchangées.

**Erreurs :** erreur s'il n'y a pas de modification en cours ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="discard-change"></a>

## discard_change

Abandonne une modification. Ses états enregistrés restent dans l'historique, dans la branche `discarded/<název>`.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `change` | texte | oui | nom ou branche de la modification |

**Renvoie :** `discarded` et `kept_in` ; et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** modification inconnue ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="restore-state"></a>

## restore_state

Ramène les fichiers du projet à un état enregistré, à la branche principale ou à une version, sous forme de nouvel état enregistré ; l'historique n'est pas réécrit, le retour peut être annulé.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `target` | texte | oui | état enregistré (commit), `main` ou `v<N>` |

**Renvoie :** `restored_to`, éventuellement `protected_files_unchanged` avec les fichiers non modifiés parce que protégés ; et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** cible inconnue ; refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** les fichiers exclus par `.gitignore` et les fichiers protégés ne changent pas ; nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="create-version"></a>

## create_version

Publie une version : l'étiquette `v<N>` sur le dernier état de la branche principale. L'agent ne l'appelle que sur demande de l'utilisateur.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** `{"created": "v3"}`, ou `false` avec la raison si le dernier état est déjà une version ; et le résultat de l'opération et `project_git_status` : branche principale, modification en cours (nom, branche, date, nombre d'états enregistrés), modifications mises de côté, nombre de fichiers non enregistrés et d'états non envoyés, dernière version, présence dans la branche principale de modifications acceptées sans version, et `next_steps` avec une recommandation pour la suite.

**Erreurs :** refuse un projet sans git en conseillant d'appeler `init_git` ; refuse une fusion en cours ou un `HEAD` détaché en décrivant comment les terminer. Sinon erreurs communes concernant le projet et Linux.

**Limites :** nécessite Linux ; la date dans le nom de la modification suit l'heure de Linux (UTC). Rien n'est envoyé automatiquement sur GitHub ; avec la sauvegarde activée, l'agent envoie les états avec la commande `git push`.

<a id="remote-list"></a>

## remote_list

Liste les fichiers du serveur distant du projet.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `server` | texte | oui | nom du serveur distant du projet |
| `path` | texte | non | dossier relatif au dossier du serveur ; vide = dossier du serveur |
| `recursive` | oui/non | non | tous les fichiers en dessous, avec leurs chemins |

**Renvoie :** le projet, le serveur, le dossier sur le serveur (`remote_dir`) et le dossier local (`local_dir`) et `entries` avec nom, type, taille et heure de modification.

**Erreurs :** `unknown_server` si le projet n'a pas de serveur de ce nom (impossible d'utiliser le serveur d'un autre projet) ; serveur en attente de confirmation par l'utilisateur ; `unknown_host_key` avec l'empreinte, que seul l'utilisateur peut confirmer dans la fenêtre ; serveur injoignable, connexion refusée, certificat FTPS non valide ; chemin hors du dossier du serveur ou du projet ; droits insuffisants sur le serveur. Sinon erreurs communes concernant le projet.

**Limites :** l'appli effectue le transfert hors de Linux, directement depuis le réseau de l'ordinateur ; les règles d'adresses autorisées de Linux ne s'y appliquent pas, seul le serveur configuré en fixe la portée. L'agent ne reçoit jamais le mot de passe ni la clé.

<a id="remote-download"></a>

## remote_download

Télécharge un fichier du serveur distant dans le dossier du projet.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `server` | texte | oui | nom du serveur distant du projet |
| `remote_path` | texte | oui | fichier relatif au dossier du serveur |
| `local_path` | texte | oui | fichier dans le dossier du projet |

**Renvoie :** le projet, le serveur, le dossier sur le serveur (`remote_dir`) et le dossier local (`local_dir`), le nombre de fichiers et d'octets.

**Erreurs :** `unknown_server` si le projet n'a pas de serveur de ce nom (impossible d'utiliser le serveur d'un autre projet) ; serveur en attente de confirmation par l'utilisateur ; `unknown_host_key` avec l'empreinte, que seul l'utilisateur peut confirmer dans la fenêtre ; serveur injoignable, connexion refusée, certificat FTPS non valide ; chemin hors du dossier du serveur ou du projet ; droits insuffisants sur le serveur. Sinon erreurs communes concernant le projet.

**Limites :** impossible d'écrire les fichiers protégés du projet ; l'appli effectue le transfert hors de Linux, directement depuis le réseau de l'ordinateur ; les règles d'adresses autorisées de Linux ne s'y appliquent pas, seul le serveur configuré en fixe la portée. L'agent ne reçoit jamais le mot de passe ni la clé.

<a id="remote-upload"></a>

## remote_upload

Envoie un fichier du projet sur le serveur distant ; écrase un fichier existant.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `server` | texte | oui | nom du serveur distant du projet |
| `local_path` | texte | oui | fichier dans le dossier du projet |
| `remote_path` | texte | oui | fichier relatif au dossier du serveur |

**Renvoie :** le projet, le serveur, le dossier sur le serveur (`remote_dir`) et le dossier local (`local_dir`), le nombre de fichiers et d'octets.

**Erreurs :** `unknown_server` si le projet n'a pas de serveur de ce nom (impossible d'utiliser le serveur d'un autre projet) ; serveur en attente de confirmation par l'utilisateur ; `unknown_host_key` avec l'empreinte, que seul l'utilisateur peut confirmer dans la fenêtre ; serveur injoignable, connexion refusée, certificat FTPS non valide ; chemin hors du dossier du serveur ou du projet ; droits insuffisants sur le serveur. Sinon erreurs communes concernant le projet.

**Limites :** uniquement avec un serveur autorisé en lecture et envoi ; le fichier est envoyé sous un nom temporaire et renommé une fois complet ; l'appli effectue le transfert hors de Linux, directement depuis le réseau de l'ordinateur ; les règles d'adresses autorisées de Linux ne s'y appliquent pas, seul le serveur configuré en fixe la portée. L'agent ne reçoit jamais le mot de passe ni la clé.

<a id="remote-sync"></a>

## remote_sync

Synchronise un dossier du serveur avec un dossier du projet : envoie uniquement les fichiers modifiés (d'après la taille et l'heure de modification).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `server` | texte | oui | nom du serveur distant du projet |
| `local_dir` | texte | non | dossier du projet ; vide = tout le projet |
| `version` | texte | non | version `v<N>` à la place de `local_dir` ; le dossier du projet ne change pas, nécessite Linux |
| `remote_dir` | texte | non | dossier relatif au dossier du serveur |
| `dry_run` | oui/non | non | seulement indiquer ce qui se passerait |

**Renvoie :** le projet, le serveur, le dossier sur le serveur (`remote_dir`) et le dossier local (`local_dir`) et `result` : fichiers envoyés, nombre de fichiers ignorés, éléments supprimés (fichiers et dossiers vides), erreurs et octets.

**Erreurs :** `unknown_server` si le projet n'a pas de serveur de ce nom (impossible d'utiliser le serveur d'un autre projet) ; serveur en attente de confirmation par l'utilisateur ; `unknown_host_key` avec l'empreinte, que seul l'utilisateur peut confirmer dans la fenêtre ; serveur injoignable, connexion refusée, certificat FTPS non valide ; chemin hors du dossier du serveur ou du projet ; droits insuffisants sur le serveur. Sinon erreurs communes concernant le projet.

**Limites :** uniquement avec un serveur autorisé en lecture et envoi (`read_write`) ; avec `read`, se termine par `permission_denied` avant tout transfert ; après l'envoi, supprime dans le dossier cible du serveur tous les fichiers et dossiers vides absents de la source, quel que soit leur auteur ; `dry_run` se contente de les lister ; l'appel suivant termine une synchronisation interrompue ; `local_dir` et `version` ensemble sont une erreur ; avec `version`, à taille égale, c'est le contenu du fichier qui décide ; l'appli effectue le transfert hors de Linux, directement depuis le réseau de l'ordinateur ; les règles d'adresses autorisées de Linux ne s'y appliquent pas, seul le serveur configuré en fixe la portée. L'agent ne reçoit jamais le mot de passe ni la clé.

<a id="remote-delete"></a>

## remote_delete

Supprime un fichier sur le serveur distant.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `server` | texte | oui | nom du serveur distant du projet |
| `remote_path` | texte | oui | fichier relatif au dossier du serveur |

**Renvoie :** le projet, le serveur, le dossier sur le serveur (`remote_dir`) et le dossier local (`local_dir`) et `deleted: true`.

**Erreurs :** `unknown_server` si le projet n'a pas de serveur de ce nom (impossible d'utiliser le serveur d'un autre projet) ; serveur en attente de confirmation par l'utilisateur ; `unknown_host_key` avec l'empreinte, que seul l'utilisateur peut confirmer dans la fenêtre ; serveur injoignable, connexion refusée, certificat FTPS non valide ; chemin hors du dossier du serveur ou du projet ; droits insuffisants sur le serveur. Sinon erreurs communes concernant le projet.

**Limites :** uniquement avec un serveur ayant l'autorisation `read_write` ; l'appli effectue le transfert hors de Linux, directement depuis le réseau de l'ordinateur ; les règles d'adresses autorisées de Linux ne s'y appliquent pas, seul le serveur configuré en fixe la portée. L'agent ne reçoit jamais le mot de passe ni la clé.

<a id="propose-remote-server"></a>

## propose_remote_server

Propose un serveur distant pour le projet, sans mot de passe. L'utilisateur complète le mot de passe ou la clé dans la fenêtre et confirme le serveur ; d'ici là, il est inutilisable.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `name` | texte | oui | nom du serveur dans le projet |
| `protocol` | texte | oui | `sftp` ou `ftps` |
| `host` | texte | oui | domaine ou adresse |
| `port` | nombre | non | par défaut 22 (SFTP), 21 (FTPS) |
| `username` | texte | oui | utilisateur sur le serveur |
| `auth` | texte | non | `password` (par défaut) ou `key` (SFTP uniquement) |
| `remote_dir` | texte | oui | dossier absolu sur le serveur, dont l'agent ne peut pas sortir |
| `permission` | texte | non | `read` ou `read_write` (par défaut ; envoi, écrasement et suppression) |

**Renvoie :** `{"status": "pending"}` avec le conseil de demander la confirmation à l'utilisateur.

**Erreurs :** données non valides (dossier relatif, clé avec FTPS, nom vide). Sinon erreurs communes concernant le projet.

**Limites :** proposer à nouveau un serveur du même nom le modifie et exige une nouvelle confirmation.

<a id="list-templates"></a>

## list_templates

Liste les modèles de projets que l'utilisateur a ajoutés dans la fenêtre.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| – | | | |

**Renvoie :** `templates` avec `template_id`, nom, dernière version, source (`file` ou `url` ; jamais le lien lui-même), taille en octets et date d'ajout.

**Erreurs :** aucune en particulier.

**Limites :** seul l'utilisateur ajoute un modèle, dans la fenêtre ; l'agent ne peut pas l'ajouter.

<a id="check-template-update"></a>

## check_template_update

Vérifie si le modèle du projet a une version plus récente. Pour un modèle issu d'un lien, l'application télécharge la liste des versions ; pour un modèle issu d'un fichier, elle compare les versions acceptées.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** l'état (`status`) :

| État | Signification et étape suivante |
|---|---|
| `up_to_date` | le projet a la version la plus récente |
| `awaiting_user` | une nouvelle version attend la confirmation de l'utilisateur dans la fenêtre ; l'agent ne reçoit pas encore le contenu des modifications, attendre l'utilisateur |
| `migration_pending` | l'utilisateur a confirmé, une version est à appliquer ; continuer avec `get_template_update` |
| `invalid_link` | le lien du modèle n'est plus valide ; le projet ne change pas, l'utilisateur colle un nouveau lien |
| `unavailable` | la source du modèle ne répond pas pour le moment ; réessayer plus tard |
| `no_template` | le projet n'a pas été créé à partir d'un modèle |
| `template_removed` | l'utilisateur a retiré le modèle de la liste ; il n'y aura plus de versions |

**Erreurs :** erreurs communes concernant le projet.

**Limites :** la vérification se fait aussi d'elle-même à chaque autorisation du projet. L'agent ne reçoit jamais le lien du modèle.

<a id="get-template-update"></a>

## get_template_update

Renvoie la version du modèle à appliquer. Ne fonctionne qu'après la confirmation de l'utilisateur (état `migration_pending`).

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |

**Renvoie :** le modèle, la version appliquée, la version à appliquer, ses instructions (`boxmybot-migration.md`) et les fichiers modifiés entre la version précédente et celle-ci, chacun avec un type :

| Type | Que faire |
|---|---|
| `added` | nouveau dans le modèle ; le créer |
| `removed` | supprimé du modèle ; le retirer, sauf si les instructions ou l'utilisateur veulent autre chose |
| `unchanged_by_user` | l'utilisateur ne l'a pas modifié depuis la version précédente ; le remplacer par le nouveau contenu |
| `changed_by_user` | l'utilisateur l'a modifié ou il manque ; fusionner sans perdre ses modifications et, en cas de doute, demander à l'utilisateur |
| `protected` | fichier protégé (par exemple `.vscode`) ; l'application l'écrit elle-même après `complete_template_version`, seulement si l'utilisateur l'a confirmé |

**Erreurs :** erreurs communes concernant le projet; rien à appliquer tant que l'utilisateur n'a pas confirmé.

**Limites :** les versions s'appliquent l'une après l'autre, toujours la plus basse en attente.

<a id="read-template-file"></a>

## read_template_file

Lit un fichier d'une version enregistrée du modèle, par exemple pour le fusionner avec le fichier de l'utilisateur.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `version` | texte | oui | version du modèle, y compris la précédente (appliquée) |
| `path` | texte | oui | chemin du fichier dans le modèle |

**Renvoie :** le contenu du fichier avec les mêmes règles que `read_file`.

**Erreurs :** erreurs communes concernant le projet; version ou chemin inconnus.

**Limites :** seulement les versions enregistrées du modèle du projet ; les fichiers de description du modèle et les fichiers hors du modèle ne sont pas renvoyés.

<a id="complete-template-version"></a>

## complete_template_version

Signale que la version à appliquer est appliquée.

| Paramètre | Type | Obligatoire | Signification |
|---|---|---|---|
| `token` | texte | oui | jeton du projet issu de `request_project` |
| `version` | texte | oui | la version à appliquer |

**Renvoie :** la nouvelle version appliquée et ce qui reste. L'application écrit les fichiers protégés confirmés de cette version ; un fichier modifié par l'utilisateur reste inchangé et l'utilisateur voit la différence dans le détail du projet.

**Erreurs :** erreurs communes concernant le projet; seule la version à appliquer peut être signalée ; l'erreur indique laquelle.

**Limites :** après la dernière version, le modèle du projet est à jour. Une application en cours survit au redémarrage de l'application et au retrait de l'autorisation.

<a id="get-template-prompt"></a>

## get_template_prompt (supprimé)

Cet outil n'existe plus. Un modèle n'est qu'un zip avec les fichiers du projet ; les
instructions pour l'agent se trouvent généralement dans le fichier `AGENTS.md` du projet.

<a id="typical-tasks"></a>

## Tâches courantes

Les exemples proviennent d'une exécution réelle de l'appli avec le projet
`web`. Pour chaque appel figurent le nom de l'outil et les paramètres, avec la
réponse en dessous.

<a id="task-environment"></a>

### Connaître l'environnement

Il n'existe pas encore d'outil dédié ; l'agent pose la question par une
commande.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

À la première commande, la réponse n'arrive qu'après le démarrage de Linux, généralement en 10 à 25 secondes.

<a id="task-edit-file"></a>

### Lire et modifier un fichier

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Si le passage n'est pas dans le fichier, rien ne change et l'agent reçoit une
erreur :

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Script Python

Le projet contient le tableau `ceny.csv`. L'agent écrit un script et le lance :

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Un paquet Python se télécharge sans demande, les adresses de PyPI sont dans la
liste par défaut :

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Demander l'accès à Internet

Une commande qui a besoin d'une adresse non autorisée échoue et la réponse de
`run_command` contient `blocked_connections` avec le domaine, le port, le
protocole et la raison. L'agent appelle alors `request_domain` avec une
justification. En haut de la fenêtre de l'appli apparaît une demande avec les
boutons Autoriser et Refuser, et une notification du système arrive. Après
autorisation, l'agent répète la commande.

<a id="task-web-server"></a>

### Serveur web en arrière-plan

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

L'agent voit l'aspect de la page avec l'outil `take_screenshot` et ses erreurs
avec l'outil `get_page_status`. La première fois, l'appli propose d'installer
le module Navigateur.

<a id="task-save-version"></a>

### Enregistrer une version

```text
init_git {"token": "bmb_…"}

created
```

L'agent indique le nom et l'e-mail de l'auteur directement dans la commande ;
sinon l'auteur sera `BoxMyBot user` :

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Sans sauvegarde activée, la version n'est enregistrée que dans le dossier du projet ; avec la sauvegarde, l'agent l'envoie avec la commande `git push`.
