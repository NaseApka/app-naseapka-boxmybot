# Limites et problèmes connus

Les fonctions absentes de cette version sont énumérées dans
[l'aperçu de ce qui n'est pas encore disponible](capabilities.md#not-working-yet).
Voici ce dont il faut tenir compte pour ce qui fonctionne.

<a id="security"></a>

## Sécurité

- **Quiconque obtient la clé privée de l'auteur d'un modèle peut publier une
  version que l'appli accepte comme authentique.** L'auteur protège sa clé et, en cas
  de fuite, publie à nouveau le modèle avec un nouvel identifiant.
- **L'appli ne distingue pas les programmes de votre compte.** Tout programme
  que vous lancez sur l'ordinateur avec votre compte peut accéder aux projets
  par son intermédiaire. N'autorisez pas les programmes dont vous vous méfiez :
  ne les lancez pas.
- **Dans Linux, les projets autorisés ne sont séparés que par un compte
  utilisateur Linux.** Si une commande exploitait une faille de Linux et
  obtenait les droits d'administrateur, elle verrait tous les projets autorisés
  et les dossiers personnels de tous les projets dans Linux, même non autorisés.
  Les projets que vous n'avez pas autorisés à l'agent ne sont pas transmis à
  Linux. Elle n'aurait accès à rien d'autre sur l'ordinateur.
- **L'appli ne protège pas les fichiers du projet contre les modifications.**
  Ce que l'agent écrase ou supprime ne peut pas être récupéré dans BoxMyBot,
  sauf si c'est dans l'historique git. Mettez dans le projet des copies, pas
  vos seuls originaux, et enregistrez votre travail en versions.

<a id="computer-and-installation"></a>

## Ordinateur et installation

- **Windows 10 uniquement avec les mises à jour de sécurité étendues (ESU)
  et au plus tard jusqu'au 12. 10. 2027.** Sans elles, Windows 10 ne reçoit
  plus de correctifs de sécurité.
- **Les paquets pour Windows, Mac et Linux ne sont pas signés numériquement.**
  Le système n'affiche pas d'éditeur vérifié et peut avertir lors de
  l'installation ou bloquer l'appli, sous Windows 11 surtout via Smart App
  Control. La marche à suivre est dans l'[installation](installation.md#install-windows).
- **Le programme d'installation ne détecte pas un processeur double cœur à
  quatre threads.** Un tel ordinateur ne remplit pas les conditions, mais aucun
  avertissement ne s'affiche. Vérifiez vous-même le nombre de cœurs.
- **Les Mac à processeur Intel et les systèmes antérieurs à macOS 15 ne sont
  pas pris en charge.** Le système y refuse l'appli avec son propre message.
- **Sur Mac, l'appli ne voit pas l'interdiction du lancement à l'ouverture de
  session dans Réglages Système.** L'interrupteur dans les Réglages de l'appli
  indique alors activé, même si l'appli ne se lance pas à l'ouverture de
  session.
- **Sur Mac, l'appli ne détecte pas qu'une nouvelle version plante après une
  mise à jour.** Elle ne revient à la version précédente que si le
  remplacement ou le lancement échoue immédiatement. Si la nouvelle version
  plante plus tard, réinstallez l'appli avec la commande du guide.
- Si vous désactivez le lancement de l'appli dans le Gestionnaire des tâches,
  la fenêtre de l'appli ne l'indique pas.
- Le dossier des projets ne doit pas se trouver sur un disque réseau.
- L'apparence « Comme le système » est reprise au démarrage de l'application.
  Si vous changez le mode clair ou sombre du système pendant qu'elle tourne, la
  fenêtre ne change qu'après un nouveau démarrage de l'application.

<a id="speed"></a>

## Vitesse

- **Les commandes sont plus lentes que directement sur l'ordinateur**, car
  elles tournent dans un ordinateur virtuel.
- **Sans virtualisation rapide, Linux tourne en mode logiciel lent**, plusieurs
  fois plus lentement. Sous Windows, la fonctionnalité Windows Hypervisor
  Platform l'accélère (bouton **Accélérer**, effet après redémarrage de
  Windows) ; si la virtualisation est désactivée dans les réglages BIOS/UEFI,
  il faut l'activer là. Sous Ubuntu sans KVM, Linux reste en mode lent.
  Sous Windows 10, la virtualisation rapide ne fonctionne pas dans l'isolation de l'appli ; Linux y tourne toujours en mode lent.
- **Sous Windows, la lecture de gros fichiers du projet est plus lente** : depuis Linux, environ 9 fois plus lente que directement sous Windows (autour de 45 Mo/s) ; l'écriture environ 1,5 fois plus lente. La conversion de vidéos n'en est pas freinée, c'est le processeur qui décide ; les opérations sans conversion sur de gros fichiers (copie, découpe) le sont. `git status` sur un projet de milliers de fichiers prend plusieurs secondes sous Windows.
- **L'écriture de nombreux petits fichiers dans le projet est lente**, des
  dizaines de millisecondes par fichier. L'agent a pour consigne de garder les
  paquets téléchargés et les fichiers annexes dans le dossier personnel du
  projet, où ce n'est pas le cas.
- **Le premier démarrage de Linux après l'installation peut être plus long**
  si l'antivirus analyse les nouveaux fichiers.
- Linux s'éteint après 30 minutes sans activité et la commande suivante attend
  un peu son démarrage. Les commandes en arrière-plan empêchent l'extinction.
- **Au plus un navigateur fonctionne à la fois dans Linux** (capture,
  fenêtre ou navigateur de l'agent). Un autre projet l'attend au plus 30 s,
  puis reçoit la réponse de réessayer dans un moment.

<a id="agent-work"></a>

## Travail de l'agent

- **Les commandes n'ont accès à Internet que pour les adresses autorisées.**
  Sans demande, uniquement les paquets Python (PyPI) et Debian. GitHub et
  npm doivent être autorisés. L'appli coupe aussitôt une connexion vers une
  adresse non autorisée et l'agent en est informé, avec la raison.
- **Vous autorisez les adresses dans le détail du projet** (en cliquant sur le
  projet dans la fenêtre), en confirmant une demande de l'agent ou en les
  écrivant dans le fichier `projects.yaml`. Le protocole, le port et les connexions bloquées se trouvent dans le détail du projet, après avoir déplié **Détails**.
- **Un site lancé dans Linux n'est visible que sur cet ordinateur.** L'agent le
  rend accessible à l'adresse `http://localhost:<numéro>/` ; il ne s'ouvre ni
  depuis un téléphone ni depuis un autre ordinateur du réseau. L'accès prend
  fin quand Linux ou le serveur s'arrête ; l'agent le rend alors de nouveau
  accessible à la même adresse.
- **Impossible de créer des liens vers des fichiers** (liens symboliques) dans
  le dossier du projet. L'agent utilise une copie. L'appli refuse un lien
  existant qui mène hors du projet.
- **Impossible d'avoir deux fichiers qui ne diffèrent que par les
  majuscules**, par exemple `Obrazek.png` et `obrazek.png`.
- **La commande `git init` échoue dans le projet**, tout comme le
  téléchargement d'un dépôt externe dedans. C'est l'outil de l'appli qui crée
  git.
- **L'auteur des versions enregistrées est `BoxMyBot user`** tant que l'agent
  n'indique pas de nom et d'e-mail dans la commande. On ne peut pas les définir
  durablement dans le projet.
- **Les programmes qui surveillent les fichiers peuvent ne pas remarquer un
  fichier nouveau, supprimé ou renommé** si le changement vient de Windows.
  L'agent doit alors les redémarrer. Un contenu de fichier modifié est
  détecté en moins d'une seconde.
- **Quand Linux s'éteint, les commandes en arrière-plan et leur sortie sont
  oubliées.**
- **Les programmes ajoutés par l'agent disparaissent après une mise à jour de
  l'appli qui apporte un nouveau Linux.** Ils survivent à un redémarrage de
  Linux ; après la mise à jour, l'agent les redemande. Les dossiers personnels
  des projets sont conservés.
- **Le module Navigateur se télécharge depuis Internet** et occupe environ
  750 Mo. Sans Internet, il ne peut pas être installé.
- L'attente maximale pour une commande est de 200 secondes. Les travaux plus
  longs doivent tourner en arrière-plan.
- Dans la minute, l'appli détecte un dossier renommé ou déplacé comme manquant
  et propose de l'associer au nouveau dossier. Sinon, le dossier renommé
  devient un nouveau projet avec un dossier personnel vide.
- Les fichiers de `~/tmp` disparaissent quand Linux s'éteint, y compris les
  sorties complètes des commandes.

