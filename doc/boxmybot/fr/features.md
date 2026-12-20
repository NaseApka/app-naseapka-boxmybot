# Aperçu des fonctions

Tout ce que vous trouverez dans BoxMyBot, au même endroit : ce que fait chaque
fonction, à quoi elle sert et comment l'utiliser. Les détails sont dans les
guides cités.

<a id="basics"></a>

## Les bases : projets, agent et Linux

- **Dossier des projets.** Au premier lancement, vous choisissez un dossier ;
  par défaut `BoxMyBot` dans votre dossier personnel. Chacun de ses
  sous-dossiers est un **projet**. L'agent travaille uniquement sur les
  fichiers du projet que vous lui autorisez. Le bouton **Modifier** de la
  fenêtre principale change le dossier, **Ouvrir le dossier** l'ouvre.
- **Connexion à l'agent.** Claude ou ChatGPT/Codex se connecte à l'appli via
  l'interface MCP. Le bouton **Connecter un agent** de la fenêtre principale
  montre la marche à suivre ([Connexion à Claude et Codex](connecting-agents.md)).
  La liste **Agents** indique qui s'est connecté et quand pour la dernière fois.
- **Autorisation d'un projet.** La première fois que l'agent veut travailler
  sur un projet, une demande apparaît en haut de la fenêtre avec les boutons
  **Autoriser** et **Refuser**. Les projets autorisés figurent dans la liste
  **Projets autorisés** ; le bouton **Retirer** reprend l'accès à l'agent.
  L'agent peut aussi créer un projet, toujours après votre autorisation.
- **Linux séparé.** Les commandes de l'agent tournent dans un petit Linux à
  l'intérieur de l'appli, pas dans votre système. Il démarre tout seul à la
  première commande et s'éteint après un moment d'inactivité. Son état est
  visible pour chaque projet ; le bouton **Éteindre Linux** l'éteint aussitôt.
  La fenêtre indique la place qu'occupe le disque de Linux.
- **Ce que l'agent peut faire via l'appli :** lire et modifier les fichiers du
  projet, y chercher, lancer des commandes et des programmes en arrière-plan,
  installer des programmes dans Linux, lancer un serveur web et faire une
  capture de page, enregistrer des modifications et des versions, transférer
  des fichiers vers des serveurs distants. La description complète est dans
  [Interface MCP](mcp-interface.md), ce que l'appli ne garantit pas dans
  [Ce que l'appli sait faire ou non](capabilities.md).

<a id="main-window"></a>

## Fenêtre principale

- **Arrêter le travail** (bouton rouge en haut, aussi dans le menu de
  l'icône) : arrête immédiatement toutes les commandes, tous les transferts et
  envois vers GitHub, et éteint Linux. L'agent ne peut alors plus rien faire
  jusqu'à ce que vous cliquiez sur **Reprendre** ; cela vaut aussi après un
  redémarrage de l'appli. La fenêtre indique ce qui a été interrompu. La
  vérification « tout fonctionne » ne peut pas être lancée quand le travail est
  arrêté.
- **Demandes de l'agent** en haut de la fenêtre : pour un projet, une adresse
  sur Internet, l'activation de la sauvegarde, un serveur distant ou des
  réglages issus d'un modèle. Vous autorisez ou refusez chacune.
- **Erreurs avec conseil** : quand quelque chose ne fonctionne plus (Linux
  s'arrête de manière inattendue ou ne répond pas, la même erreur se répète),
  la fenêtre le signale et propose une vérification.
- **Projets** : pour chacun, on voit si l'agent travaille ou quand il a
  travaillé pour la dernière fois, l'état de Linux, les commandes en
  arrière-plan et un avertissement si la sauvegarde n'est pas envoyée. Un clic
  sur le nom ouvre le détail du projet. Un dossier manquant est signalé en
  rouge avec les boutons **Choisir un autre dossier…** et **Supprimer les
  données**.
- **Modèles de projets** : **Ajouter un modèle…** (ou glisser un zip dans la
  fenêtre), **Nouveau projet à partir d'un modèle**, retrait d'un modèle
  ([Modèles de projets](project-templates.md)).
- **Vérifier que tout fonctionne** : teste étape par étape Linux, les fichiers,
  une commande, le serveur web, Internet, une adresse autorisée et une non
  autorisée, votre navigateur et la connexion avec l'agent. En cas d'erreur,
  donne un conseil et propose de **Copier** un texte pour l'IA. On peut aussi
  la lancer avec la commande `boxmybot --test`.
- **Sauvegarde sur GitHub** : connexion du compte GitHub, téléchargement des
  projets depuis GitHub (**Télécharger des projets depuis GitHub**) et
  déconnexion.
- **Réglages** et **À propos** (version et nouveautés).

<a id="project-detail"></a>

## Détail du projet

- **Adresses autorisées** : les adresses sur Internet auxquelles le projet a
  droit en plus de la liste par défaut. Vous ajoutez ou retirez une adresse ;
  les **ensembles d'adresses** (p. ex. GitHub ou npm) s'ajoutent en un clic. En
  mode avancé, s'affichent aussi le protocole, le port et la liste des
  connexions bloquées, que l'on peut autoriser en les cochant.
- **Modifications et versions** : l'agent travaille dans des modifications
  nommées et enregistre des états. Vous pouvez **Accepter**, **Mettre de
  côté** ou **Abandonner** une modification, **Revenir à un état antérieur**,
  **Créer une version**. Un projet sans git affiche un avertissement et le
  bouton **Activer git**.
- **Sauvegarde** : activation et désactivation de la sauvegarde du projet dans
  un dépôt privé sur GitHub, heure de la dernière sauvegarde et fichiers non
  sauvegardés.
- **Serveurs distants** : ajout d'un serveur (SFTP ou FTPS), confirmation d'un
  serveur proposé par l'agent, **Tester la connexion**. Les mots de passe
  restent sur l'ordinateur, l'agent ne les voit pas.
- **Adresses rendues accessibles** : sites que l'agent a lancés dans Linux et
  rendus accessibles dans votre navigateur, avec les boutons **Ouvrir** et
  **Désactiver**.
- **Secrets** : mots de passe et clés que les commandes de l'agent reçoivent
  comme variables d'environnement. L'agent peut les obtenir : n'enregistrez que
  des identifiants aux droits limités.
- **Espace dans Linux** : place occupée par le dossier personnel du projet
  dans Linux.
- **Autorisations des agents** : qui a accès au projet, avec le bouton
  **Retirer**.
- **Texte pour les instructions du projet** : texte facultatif pour Claude ou
  Codex avec un bouton Copier ; l'agent sait alors qu'il doit passer par
  BoxMyBot.
- **Réinitialiser l'environnement** (supprime le dossier personnel du projet
  dans Linux, les fichiers du projet restent) et **Supprimer le projet**.

<a id="settings"></a>

## Réglages

- **Apparence** (clair, sombre, comme le système) et **Mode de la fenêtre** :
  le mode débutant masque les détails techniques, le mode avancé les affiche.
- **Lancer à l'ouverture de session** : activé dès l'installation, pour que
  l'agent puisse se connecter à tout moment.
- **Rechercher les mises à jour.** Installation automatique d'une nouvelle
  version : **Pas encore disponible** ; installez la nouvelle version avec la
  commande du [guide](installation.md).
- **Mémoire pour Linux** : au maximum la moitié de la mémoire de l'ordinateur ;
  effet au prochain démarrage de Linux.
- **Sauvegarde des réglages** et **Sauvegarde des mots de passe** : réglages,
  projets et mots de passe sur GitHub ([Sauvegarde des réglages et des mots de
  passe](settings-backup.md)).
- **Journaux** : ce que l'appli a fait ; **Voir le contenu** et **Enregistrer
  dans un fichier** pour l'assistance ou votre IA. Ils ne contiennent ni mots
  de passe ni contenu de fichiers ([Installation et
  désinstallation](installation.md)).
- Sous Linux, **Désinstaller BoxMyBot**.

<a id="tray"></a>

## Icône dans la zone de notification

L'appli tourne en arrière-plan même fenêtre fermée. L'icône indique l'état
(tout va bien, un problème est survenu, travail arrêté, une demande vous
attend) et le nombre d'agents connectés. Menu : **Ouvrir**, **Arrêter le
travail** / **Reprendre**, **Éteindre Linux**, **Quitter**. Une nouvelle
demande, une erreur ou une nouvelle version arrive sous forme de notification
du système.

<a id="first-start"></a>

## Écran d'accueil et compte distinct

Au premier lancement, l'appli demande si vous voulez l'utiliser dans ce compte
d'ordinateur ou dans un compte distinct. En continuant, vous acceptez la
licence (**Afficher la licence**). Le choix **Je veux un compte distinct**
prépare un texte pour une IA qui vous guidera dans la création du compte
([Compte d'ordinateur distinct](separate-account.md)).
