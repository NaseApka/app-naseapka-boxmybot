# Installation et désinstallation

L'appli s'installe avec une seule commande. Celle-ci vérifie d'abord que
l'ordinateur remplit les conditions, puis télécharge l'appli. Les droits
d'administrateur ne sont pas nécessaires. Les commandes ne fonctionnent
qu'à partir de la première publication de l'appli.

<a id="install"></a>

## Installation selon le système

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Si l'installation échoue : [que faire](#install-failed).

<a id="install-failed"></a>

## Si l'installation échoue

Le message final indique l'étape et le code, par exemple « étape
download-package, code download-failed ». La version actuelle de l'appli, si
vous en avez une, est conservée. Vérifiez la connexion à Internet et relancez
la commande. Si cela ne suffit pas, recopiez l'étape et le code, ajoutez votre
système et envoyez-les à podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Ce qu'il faut à un ordinateur Windows

| Condition | Comment la vérifier |
|---|---|
| Windows 11, ou Windows 10 build 17763 ou plus récent | appuyez sur Windows + R, tapez `winver` et validez |
| processeur Intel ou AMD, pas ARM | Paramètres → Système → Informations système, ligne **Type du système** : il doit y avoir « x64 » |
| au moins 4 cœurs de processeur | Gestionnaire des tâches → Performance → Processeur, ligne **Cœurs** |
| au moins 8 Go de mémoire | Paramètres → Système → Informations système, ligne **Mémoire RAM installée** |

Les droits d'administrateur ne sont pas nécessaires.

<a id="windows-steps"></a>

### Marche à suivre sous Windows

1. Ouvrez PowerShell : appuyez sur la touche Windows, tapez `powershell`
   et validez.
2. Collez cette commande et validez :

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Si l'ordinateur ne remplit pas une condition, la commande l'indique et
   demande s'il faut continuer. Sur un ordinateur moins puissant, l'appli
   risque de mal fonctionner.
4. Windows peut afficher une fenêtre bleue **Windows a protégé votre
   ordinateur**, car le programme n'est pas signé numériquement. Cliquez sur
   **Informations complémentaires**, puis sur **Exécuter quand même**.
5. L'appli s'ouvre d'elle-même après l'installation. Ensuite, vous la trouverez
   dans le menu Démarrer sous le nom **BoxMyBot**.

Le fichier `boxmybot-0.3.3-x86_64-windows-setup.exe` de la version publiée de
l'appli fait la même installation.

<a id="first-start"></a>

### Premier lancement

1. L'écran d'accueil vous souhaite la bienvenue. Le bouton **Afficher la
   licence** permet de lire la licence ; avec **Continuer**, vous l'acceptez.
2. Choisissez le dossier des projets :

   - L'appli propose le dossier `BoxMyBot` dans votre dossier utilisateur.
     Gardez-le ou choisissez-en un autre avec le bouton **Choisir un autre
     dossier**.
   - Vérifiez la liste des sous-dossiers. L'agent aura accès à tous, y compris
     le droit de modifier et de supprimer des fichiers. Ne choisissez donc pas
     un dossier contenant des documents privés.
   - Confirmez avec le bouton **Utiliser ce dossier**.

Le dossier ne doit pas se trouver sur un disque réseau et il est impossible
d'utiliser tout le dossier utilisateur, car l'appli y a ses propres réglages.

Fermer la fenêtre ne quitte pas l'appli. Elle continue sous forme d'icône près
de l'horloge (parfois cachée sous la flèche) ; quittez-la avec **Quitter**
dans le menu de l'icône. Elle se lance d'elle-même à l'ouverture de session
Windows ; vous pouvez désactiver cela dans **Réglages**.

<a id="antivirus"></a>

### Si l'antivirus bloque l'installation ou le lancement

Ne désactivez pas l'antivirus. Autorisez-y uniquement BoxMyBot. Un agent vous
indiquera la marche à suivre si vous lui envoyez ce texte en ajoutant le nom
de votre antivirus :

> J'ai installé le programme BoxMyBot de la société NašeApka dans le dossier
> `%LOCALAPPDATA%\Programs\boxmybot`. Mon antivirus (ajoutez le nom)
> le bloque. Explique-moi étape par étape comment y autoriser uniquement ce
> programme. Je ne veux pas désactiver l'antivirus.

<a id="windows-update"></a>

### Nouvelle version sous Windows

L'appli signale une nouvelle version dans la fenêtre. Lancez l'installation
depuis là, ou relancez la commande d'installation. Ne désinstallez pas
l'ancienne version au préalable. Les commandes que l'agent était en train
d'exécuter sont interrompues. Les réglages, les projets et les dossiers
personnels des projets dans Linux sont conservés. Si la nouvelle version
apporte un nouveau Linux, les programmes que l'agent avait ajoutés
disparaissent et l'agent les redemande ; l'appli réinstalle d'elle-même les
modules installés au premier démarrage de Linux.

<a id="windows-uninstall"></a>

### Désinstallation sous Windows

1. Ouvrez Paramètres Windows → Applications → Applications installées (sous
   Windows 10 **Applications et fonctionnalités**), trouvez BoxMyBot et
   choisissez **Désinstaller**.
2. Le programme de désinstallation propose l'option **Supprimer aussi mes
   données et réglages** et indique la place qu'ils occupent. Sans cocher,
   ils sont conservés pour une prochaine installation.
3. Retirez vous-même la connexion dans l'agent, voir
   [retirer la connexion](connecting-agents.md#disconnect). La dernière page du
   programme de désinstallation indique aussi la marche à suivre.

| Quoi | Sans cocher | En cochant |
|---|---|---|
| programme et lancement à l'ouverture de session | supprimé | supprimé |
| mots de passe enregistrés et journaux d'activité | supprimés | supprimés |
| réglages, Linux et dossiers personnels des projets | conservés | supprimés |
| dossier contenant vos projets | conservé | conservé |
| connexion configurée dans l'agent | conservée | conservée |

<a id="logs"></a>

### Journaux d'activité

L'appli tient sur l'ordinateur des journaux de ce qu'elle a fait et de ce qui a
échoué. Elle ne les envoie nulle part et supprime les anciens. Ils contiennent
des heures, des noms de programmes lancés, des adresses de serveurs distants
et des domaines. Ils ne contiennent ni mots de passe, ni contenu de fichiers,
ni sortie de commandes.

Si vous avez besoin d'aide, ouvrez dans l'appli **Réglages → Journaux**. Le
bouton **Voir le contenu** montre ce que contiennent les journaux et le bouton
**Enregistrer dans un fichier** les enregistre pour l'assistance ou votre IA.
La désinstallation supprime toujours les journaux.

<a id="install-linux"></a>

## Linux

L'appli est vérifiée et testée uniquement sur **Ubuntu 26.04 LTS** avec un
processeur x86-64. Elle peut fonctionner sur d'autres distributions et
versions de Linux, mais sans garantie de notre part. Si vous voulez l'utiliser
sur un autre système ou aider à la vérifier, écrivez-nous à
podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Ce qu'il faut à un ordinateur Linux

| Condition | Comment la vérifier |
|---|---|
| Ubuntu 26.04 LTS (ailleurs seulement avec un avertissement, voir ci-dessus) | dans le terminal, commande `cat /etc/os-release` |
| processeur x86-64 | commande `uname -m`, qui doit afficher `x86_64` |
| au moins 4 processeurs logiques | commande `nproc` |
| au moins 8 Go de mémoire | commande `free -h`, ligne **Mem**, colonne **total** |

Les droits d'administrateur ne sont pas nécessaires.

<a id="linux-steps"></a>

### Marche à suivre sous Linux

1. Ouvrez un terminal (touches Ctrl + Alt + T).
2. Collez cette commande et validez :

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. Sur un autre système qu'Ubuntu 26.04 LTS, la commande signale seulement que
   l'appli n'y est pas vérifiée et poursuit l'installation.
4. L'appli s'installe dans `~/.local/lib/boxmybot/`, apparaît dans la liste des
   applications sous le nom **BoxMyBot** et se lance.
   Le [premier lancement](#first-start) est identique à celui sous Windows.

<a id="linux-update-and-uninstall"></a>

### Nouvelle version et désinstallation sous Linux

Installez une nouvelle version avec la même commande. Pour désinstaller,
utilisez le bouton **Désinstaller BoxMyBot** dans les Réglages de l'appli. Il
supprime le programme, les mots de passe enregistrés, les journaux d'activité,
l'entrée dans la liste des applications et le lancement à l'ouverture de
session. À la fin, une petite fenêtre confirme que c'est terminé et indique ce
qui reste ; si quelque chose n'a pas pu être supprimé, elle le précise.

<a id="install-macos"></a>

## Mac

La version pour Mac est publiée dès la première version avec un paquet `.dmg`.
L'installation par commande n'a pas encore été testée sur un Mac vierge.

<a id="macos-requirements"></a>

### Ce qu'il faut à un Mac

Processeur Apple (M1 ou plus récent), macOS 15 ou plus récent, 8 Go de mémoire
et 4 cœurs de processeur. Le processeur, la mémoire et la version du système
s'affichent dans le menu Apple en haut à gauche → **À propos de ce Mac**. Sur
un Mac à processeur Intel ou avec un macOS plus ancien, le système ne lance
pas l'appli et affiche son propre message.

<a id="macos-steps"></a>

### Marche à suivre sur Mac

1. Ouvrez Terminal (Launchpad → Autres → Terminal) et collez cette commande :

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. La commande vérifie le processeur, la version de macOS, la mémoire et la
   disponibilité de la virtualisation, installe l'appli dans `~/Applications`
   sans mot de passe administrateur et la lance.
3. L'appli tourne sous forme d'icône dans la barre du haut. Un clic sur
   l'icône ouvre le menu ; l'élément **Ouvrir** ouvre la fenêtre. Au premier
   lancement, l'appli demande l'autorisation d'afficher des notifications.
4. macOS ne lance pas l'appli si elle est ouverte directement depuis le `.dmg`
   téléchargé ou ailleurs que dans le dossier Applications ; l'appli affiche
   alors un message invitant à l'installer avec la commande.
5. L'appli installe elle-même une nouvelle version via un bouton dans les
   Réglages, ou il suffit de relancer la commande d'installation. Les données
   et la connexion sont conservées.
6. Pour désinstaller, utilisez le bouton **Désinstaller BoxMyBot** dans les
   réglages de l'appli. Mettre simplement l'appli à la corbeille laisserait sur
   l'ordinateur les données et les identifiants enregistrés.
