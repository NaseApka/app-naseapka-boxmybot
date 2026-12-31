# Ce que l'appli sait faire ou non

<a id="what-it-does"></a>

## Ce qu'elle fait

- Au premier lancement, elle propose de choisir le dossier des projets et
  montre à l'avance quels sous-dossiers deviendront des projets. Le dossier
  peut être changé plus tard.
- Dans la fenêtre, elle liste les projets et les agents qui se sont connectés,
  avec l'heure de leur dernière connexion.
- L'agent travaille uniquement dans les projets que vous lui autorisez. Il
  demande lui-même un projet (ou la création d'un nouveau) et vous autorisez ou
  refusez la demande dans la fenêtre. Vous voyez les autorisations dans la
  fenêtre et pouvez les retirer à tout moment ; elles expirent d'elles-mêmes
  après 7 jours sans activité.
- Dans un projet autorisé, elle permet à l'agent de lire, écrire, modifier et
  rechercher des fichiers.
- Le bouton **Arrêter le travail** de la fenêtre ou du menu de l'icône arrête
  immédiatement tout ce que font les agents et éteint Linux. Les agents ne
  lancent alors plus rien jusqu'à ce que vous cliquiez sur **Reprendre**.
- Elle lance les commandes de l'agent dans un Linux séparé (Debian). Il contient
  Python, uv (gestion des environnements Python), git, curl, ripgrep, jq,
  xmlstarlet, ImageMagick (conversion, réduction et rotation d'images, y
  compris HEIC, JPEG, PNG et WebP), exiftool et les outils Linux courants.
  L'agent peut ajouter d'autres programmes de Debian.
- Sur demande, elle lance une commande en arrière-plan, par exemple un serveur
  web, et permet de lire sa sortie et de l'arrêter.
- Elle crée git dans le projet pour pouvoir enregistrer des versions. Le
  détail du projet affiche aussi les modifications et les versions.
- Elle ouvre la page du serveur du projet dans un navigateur sans fenêtre,
  fait une capture pour ordinateur ou mobile et relève les erreurs de la page.
  Le navigateur (Chromium) ne fait pas partie de l'installation : c'est le
  module **Navigateur**, que l'appli installe quand l'agent en a besoin pour la
  première fois et que vous l'autorisez.
- Elle sauvegarde les projets dans des dépôts privés sur votre GitHub, les
  télécharge sur un autre ordinateur et sauvegarde aussi les réglages de
  l'appli.
- Quand le dossier d'un projet disparaît (renommé, déplacé ou supprimé), elle
  affiche un avertissement dans la minute. Elle propose directement le dossier
  renommé : les données, le dossier personnel dans Linux et les autorisations
  des agents passent à ce dossier. Vous pouvez choisir un autre dossier ou
  confirmer que vous l'avez supprimé ; l'appli supprime alors aussi les
  données du projet.
- Elle indique la place qu'occupe sur l'ordinateur le disque de Linux et, dans
  le détail du projet, son dossier personnel. L'espace libéré dans Linux est
  rendu à l'ordinateur au plus tard à son extinction.
- Dans le détail du projet, vous enregistrez des secrets (mot de passe, clé
  d'un service). Les commandes du projet le reçoivent comme variable
  d'environnement du même nom ; dans la sortie que voit l'agent, sa valeur est
  remplacée par `***`. La valeur se trouve uniquement dans le Gestionnaire
  d'identification de Windows, ni dans les fichiers de l'appli ni dans le
  dossier du projet.
- Elle travaille avec les fichiers du serveur distant du projet (SFTP ou FTPS
  chiffré) : les liste, les télécharge, les envoie et synchronise un dossier.
  Vous configurez le serveur dans le détail du projet (l'agent peut le
  proposer sans mot de passe), choisissez ce que l'agent peut faire et
  confirmez l'empreinte du serveur. La synchronisation ne supprime jamais les
  fichiers que l'appli n'a pas envoyés sur le serveur.
- Dans le détail du projet, après confirmation, elle réinitialise
  l'environnement (supprime le dossier personnel dans Linux) ou supprime le
  projet : le dossier va à la corbeille, les données du projet dans l'appli
  sont supprimées.
- Modèles de projets : vous ajoutez un fichier zip et créez un projet à partir de lui dans la fenêtre ou à la demande de l'agent. Le projet reçoit le contenu du zip et git ; un modèle du même nom remplace le précédent.
- L'agent enregistre le travail en cours sous forme de modifications, les
  accepte, revient à un état antérieur et, sur votre demande, publie des
  versions, le tout uniquement sur cet ordinateur.
- Au premier lancement, elle affiche un message de bienvenue et une note sur
  la licence ; aucun agent ne se connecte avant que vous cliquiez sur
  **Continuer**.
- Le bouton « Vérifier que tout fonctionne » (ou `--test` en ligne de
  commande) teste Linux, les fichiers, les commandes, le serveur web,
  Internet, les adresses autorisées et non autorisées, le navigateur habituel
  et la connexion de l'agent. En cas d'erreur, elle indique quoi faire et
  propose un texte pour l'IA sans noms, secrets ni contenu de fichiers.
- Elle continue de tourner sous forme d'icône près de l'horloge, même fenêtre
  fermée.

<a id="guarantees"></a>

## Ce sur quoi vous pouvez compter

- **Via l'appli, l'agent n'accède qu'aux projets que vous lui autorisez.**
  Sans autorisation, il ne voit que leurs noms. Un chemin hors du dossier du
  projet aboutit à une erreur, même s'il passe par un lien vers un autre
  dossier.
- **Les commandes tournent à part.** Linux n'a pas de carte réseau et ne voit
  que les fichiers de l'ordinateur que l'appli lui transmet : les dossiers des
  projets autorisés sur lesquels l'agent travaille à ce moment.
  Si la séparation ne peut pas être garantie, Linux ne démarre pas. Le module
  Navigateur tourne lui aussi uniquement dans Linux, dans le réseau du projet
  et sous son propre utilisateur, jamais directement sur l'ordinateur.
- **Les commandes n'accèdent qu'aux adresses autorisées.** Sans demande,
  uniquement aux paquets Python et Debian. Toute autre adresse, c'est
  vous qui l'autorisez, pour un projet : domaine, protocole (par exemple
  `https` ou `ssh`) et port. L'agent peut la demander ; seul un humain peut
  l'autoriser dans la fenêtre de l'appli. Les commandes n'accèdent ni au
  réseau local ni à cet ordinateur, sauf si vous saisissez vous-même le nom
  exact d'une adresse du réseau local.
- **L'agent ne modifie pas les fichiers d'après lesquels des programmes de
  l'ordinateur lancent eux-mêmes des commandes.** Il s'agit des réglages des
  agents et des éditeurs et d'une partie des réglages de git. Il peut les lire.
  La liste est dans l'[interface MCP](mcp-interface.md).
- **L'agent n'obtient pas les secrets via l'appli,** mais ses commandes les
  reçoivent, donc l'agent peut délibérément les afficher autrement (par
  exemple dans un fichier). N'enregistrez que des identifiants aux droits
  limités et faciles à révoquer.
- **L'appli n'écrit pas dans les réglages de Claude ni de Codex.**
- **Seuls les programmes que vous avez lancés sur cet ordinateur avec votre
  compte peuvent se connecter.** Impossible de se connecter depuis Internet,
  le réseau local ou un autre compte.

<a id="not-working-yet"></a>

## Ce qui n'est pas encore disponible

Ces parties sont prévues, mais **pas encore disponibles** dans cette version :

- version pour Ubuntu : elle est prête, mais pas encore testée sur un vrai
  ordinateur.

<a id="not-guaranteed"></a>

## Ce qu'elle ne fait pas et ne garantit pas

- **Elle ne surveille pas l'agent en dehors d'elle.** Claude et Codex savent
  lire des fichiers et lancer des commandes par leurs propres moyens. Ce que
  l'agent peut faire se règle directement dans l'agent.
  Il en va de même pour les autres extensions et serveurs MCP que vous ajoutez
  à l'agent.
- **Elle ne surveille pas ce que l'agent écrit dans le projet.** Dans le
  projet, il peut modifier et supprimer des fichiers, et l'appli ne les
  sauvegarde pas. Sauvegardez les dossiers importants ou utilisez git.
- **Elle ne répond pas des fichiers que vous lancez ou ouvrez vous-même.** Un
  programme créé par l'agent ou téléchargé ailleurs tourne sans protection une
  fois lancé sous Windows.
- **Elle ne vérifie pas la justesse du travail de l'agent.** Relisez toujours
  le résultat.
- Elle ne fonctionne pas sur les Mac à processeur Intel et ce n'est pas prévu.
- Les paquets pour Windows, Mac et Linux ne sont pas signés numériquement ; le
  système n'affiche pas d'éditeur vérifié.

<a id="responsibility"></a>

### Qui est responsable de quoi

L'appli garde les limites décrites ci-dessus si vous l'utilisez selon le
guide. Vous êtes responsable des conséquences de vos propres décisions : par
exemple si vous autorisez l'agent à travailler hors de l'appli, lui ajoutez
d'autres extensions, travaillez avec du code d'autrui ou lancez ce que l'agent
a créé.
