# Connexion à Claude et Codex

Le guide se trouve dans l'appli : dans la fenêtre principale, cliquez sur
**Connecter un agent**. Au premier lancement, il s'ouvre tout seul, juste
après le choix du dossier des projets.

BoxMyBot surveille uniquement ce que l'agent fait par son intermédiaire. Ce que
l'agent peut faire d'autre se règle directement dans l'agent.

<a id="project-access"></a>

## Autorisation d'un projet

Au début du chat, l'agent demande le projet sur lequel vous voulez travailler,
ou la création d'un nouveau. Une demande avec sa justification apparaît dans
la fenêtre BoxMyBot et vous l'autorisez ou la refusez. Les autorisations
figurent dans la fenêtre, section **Projets autorisés**, et vous pouvez les
retirer à tout moment.

L'agent peut aussi demander l'autorisation d'utiliser les outils BoxMyBot
eux-mêmes ; autorisez-les.

<a id="claude"></a>

## Claude

Vaut pour l'application Claude Desktop, pour le chat et l'onglet Code. Le
guide ne couvre pas Claude Code dans le terminal.

1. Cliquez sur **Connecter un agent**, choisissez Claude et continuez.
2. Cliquez sur **Enregistrer l'extension**. L'appli enregistre
   `boxmybot.mcpb` dans Téléchargements et vous le montre. N'ouvrez pas le
   fichier, installez-le dans Claude : en bas à gauche, cliquez sur votre nom,
   puis **Settings**, **Desktop app**, **Extensions**, **Advanced settings**,
   **Install extension**, choisissez le fichier, cliquez sur **Preview**,
   **Install** et confirmez de nouveau **Install**.
3. Quittez complètement Claude et relancez-le.

Une extension préparée sur un système ne fonctionne pas sur un autre.

<a id="codex"></a>

## ChatGPT/Codex

1. Cliquez sur **Connecter un agent**, choisissez ChatGPT/Codex et continuez.
2. Appuyez sur **Copier** puis sur **Ouvrir le fichier**. Collez le bloc copié
   à la fin du fichier et enregistrez ; si le fichier manque, le Bloc-notes
   propose de le créer, choisissez **Oui**. Le bloc ne contient que la connexion
   à BoxMyBot, vos autres options restent. L'application n'écrit pas elle-même
   dans le fichier.
3. Quittez complètement Codex et relancez-le.

Le fichier de réglages est `%USERPROFILE%\.codex\config.toml`, sur Mac et
Linux `~/.codex/config.toml`.

L'application ne fait que lire le fichier. Si la connexion y est déjà correcte, la
fenêtre indique **Déjà configuré**. Si elle diffère, la fenêtre ne montre que la
table `[mcp_servers.boxmybot]` avec les différences marquées et un bloc corrigé
pour la remplacer. Si le fichier n'est pas valide, la fenêtre indique la ligne de
l'erreur.

<a id="tool-approval"></a>

## Autorisation des outils

L'agent peut demander s'il a le droit d'utiliser un outil BoxMyBot. C'est
normal : autorisez les outils BoxMyBot.

<a id="project-instructions"></a>

## Texte pour les instructions du projet (facultatif)

Dans le détail du projet, la fenêtre BoxMyBot propose un court texte « Dans ce
projet, travaille via BoxMyBot, projet … » avec le bouton **Copier**. Collé
dans les instructions du projet dans Claude ou ChatGPT, il incite l'agent,
dans un nouveau chat, à demander lui-même le projet et à passer par l'appli.
Le texte ne fait que conseiller, il n'impose rien et ne remplace pas
l'autorisation du projet. L'appli fonctionne aussi sans lui.

<a id="check-connection"></a>

## Vérifier la connexion

La fenêtre du guide affiche d'elle-même **Connecté** dès que l'agent se
manifeste. Vous pouvez aussi tester ainsi :

1. BoxMyBot doit tourner, son icône est près de l'horloge.
2. Demandez à l'agent : « Liste mes projets dans BoxMyBot. »
3. Il répond avec la liste de vos projets. Dans la fenêtre de l'appli, section
   **Agents**, apparaissent son nom et l'heure de sa dernière connexion.

La première commande prend plus de temps, car l'appli démarre Linux,
généralement 10 à 25 secondes. La première fois après l'installation, cela
peut dépasser une demi-minute, car l'antivirus analyse les nouveaux fichiers ;
l'agent reçoit alors un message indiquant que Linux démarre et il répète la
commande. Ce n'est pas une erreur.

<a id="troubleshooting"></a>

## Si l'agent ne se connecte pas

| Ce que vous voyez | Que faire |
|---|---|
| L'agent signale « BoxMyBot ne tourne pas » | lancez BoxMyBot depuis le menu Démarrer et réessayez |
| L'agent ne connaît pas du tout BoxMyBot | quittez complètement l'agent, y compris depuis l'icône près de l'horloge, et relancez-le ; vérifiez ensuite la connexion dans ses réglages |
| « La connexion avec BoxMyBot a été interrompue » | la dernière étape a peut-être abouti ; laissez d'abord l'agent vérifier le résultat |
| « Le connecteur … n'est pas utilisable avec cette version de l'appli … » | refaites la connexion pour la nouvelle version de l'appli |
| « La nouvelle version de l'appli ne reprend pas la session d'origine » | redémarrez l'agent |
| L'agent ne voit aucun projet | dans la fenêtre de l'appli, vérifiez le dossier des projets ; un projet en est un sous-dossier direct |

<a id="disconnect"></a>

## Retirer la connexion

- **Claude :** dans les réglages de l'application, ouvrez les extensions et
  retirez BoxMyBot.
- **Codex :** dans le fichier `config.toml`, supprimez la section
  `mcp_servers` qui concerne BoxMyBot.
