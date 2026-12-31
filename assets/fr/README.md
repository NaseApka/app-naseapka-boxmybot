![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · [🇩🇪 Deutsch](../de/README.md) · 🇫🇷 **Français** · [🇪🇸 Español](../es/README.md) · [🇵🇱 Polski](../pl/README.md) · [🇮🇹 Italiano](../it/README.md) · [🇵🇹 Português](../pt/README.md)

Installation : [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Site web](https://boxmybot.com/fr/)

**Un environnement unifié pour les gens qui veulent travailler avec l’IA, mais qui ne sont ni
programmeurs ni administrateurs. Les chatbots y exécutent des opérations potentiellement
dangereuses séparément de votre ordinateur et de vos données, et n’accèdent qu’à ce que vous leur autorisez.**

✅ Fonctionne avec OpenAI (ChatGPT/Codex) et Anthropic (Claude), dans leurs versions de bureau<br>
✅ Fonctionne sous Windows, Mac et Linux<br>
✅ Fonctionne même avec un utilisateur ordinaire, sans droits d’administrateur<br>
✅ S’efforce d’appliquer les bonnes pratiques du développement logiciel :<br>
&emsp;&ensp;• un environnement séparé pour chaque projet<br>
&emsp;&ensp;• des versions dans git<br>
&emsp;&ensp;• des sauvegardes sur GitHub<br>
&emsp;&ensp;• les mots de passe dans le trousseau du système<br>
✅ Ses propriétés et ses limites sont documentées<br>
✅ Ne change pas ses principes au fil du temps, et s’il le fait, vous en êtes clairement informé<br>
✅ Son code source est ouvert, vous pouvez donc vérifier vous-même comment il fonctionne

**À quoi ça sert ?**

BoxMyBot est né quand j’ai voulu former des gens au développement de sites web et que j’avais
besoin pour cela de 15 versions différentes de tutoriels, selon les systèmes d’exploitation et les
fournisseurs d’IA. Désormais, il suffit d’installer un chatbot de bureau et de lancer BoxMyBot. Dès
lors, toute la formation se déroule de la même façon pour tout le monde, et je n’ai plus à passer d’un
ordinateur à l’autre pour comprendre pourquoi quelque chose marche chez l’un et pas chez l’autre.

Pour les participants, l’environnement continue de fonctionner après la fin de la formation. Et quand
leur vieil ordinateur rend l’âme ou qu’ils doivent passer à un nouveau, ils peuvent
retrouver leurs projets et leurs réglages assez facilement à partir de la sauvegarde sur GitHub.

**À quoi ça ne sert pas ?**

❌ Ne convient pas aux utilisateurs avancés, qui ont de meilleures options de sandboxing<br>
❌ Ne convient pas à un sandbox plus performant, pour lequel une autre forme de virtualisation est préférable<br>
❌ Ne surveille pas ce que le chatbot fait en dehors de BoxMyBot<br>
❌ Ne protège pas contre des attaques très sophistiquées<br>
❌ Ne protège pas les fichiers d’un projet, le chatbot peut les écraser et les supprimer<br>
❌ Ne protège pas des conséquences de vos propres décisions

**Qu’est-ce qui est prévu ?**

🔜 Travail sur la vidéo (montage, sous-titres)<br>
🔜 Travail sur les photos et les images<br>
🔜 Travail sur les documents Office (textes, tableurs, présentations)<br>
🔜 Connexion à une boîte e-mail<br>
🔜 Connexion à des outils marketing (e-mail marketing, réseaux sociaux, fréquentation du site web)<br>
🔜 Tâches régulières qui se lancent toutes seules<br>
🔜 Prise en charge d’autres chatbots (par ex. Google Gemini)<br>
🔜 Travail à distance : un chatbot web connecté à BoxMyBot sur votre ordinateur

---

- [Description](#description)
- [Architecture](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Installation](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Vérifier l’origine du paquet](#verify-package)
    - [Quand l’antivirus bloque l’appli](#antivirus)
    - [Désinstallation](#uninstall)
- [Développement](#development)
    - [Build](#build)
    - [Lancement et vérifications](#run-and-check)
- [Licence](#license)

<a id="description"></a>

## Description

BoxMyBot permet d’utiliser l’IA en toute sécurité pour programmer, traiter des données et
faire des tâches similaires. Le chatbot, que nous appelons désormais l’agent, n’obtient que les dossiers que vous
choisissez et seulement les adresses Internet que vous autorisez. Pour le reste, il doit demander.
Il exécute les commandes dans un environnement isolé.

<a id="your-part"></a>

### Ce que l’on attend de vous

Pour que BoxMyBot vous aide et que vos données restent en sécurité, il a besoin de ceci de votre part :

- **Mettez dans le projet des copies, pas les seuls originaux, et enregistrez
  régulièrement des versions (git).** L’appli vous aide à enregistrer les versions. Une version enregistrée peut
  toujours être restaurée. Ce qui a été créé depuis la dernière version enregistrée, vous pouvez le perdre si
  l’agent l’écrase ou le supprime. Cela ne concerne toutefois que le dossier auquel vous
  lui avez donné accès ; le reste de l’ordinateur n’est pas touché.
- **Réfléchissez à l’endroit où vous laissez entrer l’agent.** L’appli ne lui donne accès qu’à ce que
  vous choisissez, alors choisissez avec discernement. Si vous avez un doute, demandez
  conseil.
- **Gardez à l’esprit que BoxMyBot ne contrôle que ce que l’agent fait par son
  intermédiaire.** Ce qu’il peut faire par ailleurs se règle directement dans l’agent.

<a id="responsibility"></a>

### Qui est responsable de quoi

Quand vous utilisez BoxMyBot conformément au mode d’emploi, l’appli est conçue pour que l’agent ne
franchisse pas de lui-même les limites qu’elle surveille. Vous êtes responsable des conséquences de vos propres décisions :
par exemple si vous autorisez l’agent à accéder à d’autres adresses Internet, le laissez
travailler en dehors de l’appli, lui ajoutez d’autres extensions, travaillez avec le code de quelqu’un d’autre ou
exécutez ou ouvrez ce que l’agent a créé.

BoxMyBot est un projet ouvert que nous mettons gratuitement à votre disposition. Nous faisons ce que nous pouvons
pour qu’il fonctionne de façon fiable et sûre, mais nous le fournissons sans garantie. Les détails
figurent dans la [licence](#license).

<a id="architecture"></a>

## Architecture

<a id="security-layers"></a>

### La sécurité, c’est comme un ogre… euh, un oignon

<img src="../media/security-layers.png" alt="Ogre avec l’inscription « Layers! »" width="224">

La bonne pratique consiste à construire la défense contre les attaques en couches : quand l’une échoue,
une autre peut arrêter l’attaque. BoxMyBot suit donc ces principes :

- **Séparer les choses.** Les commandes de l’agent ne s’exécutent pas directement sur votre ordinateur, mais
  à côté, dans une machine virtuelle avec Linux. Chaque projet y a son propre
  utilisateur.
- **Ce qui n’est pas autorisé est interdit.** L’agent n’accède qu’aux projets que vous
  autorisez, et les commandes qu’aux adresses Internet autorisées. Sans demander, seuls
  les paquets pour Python et Debian sont accessibles.
- **Donner seulement les droits strictement nécessaires.** L’appli n’a pas besoin de droits d’administrateur. Vous pouvez
  retirer à tout moment à l’agent l’accès à un projet, et il expire tout seul après 7 jours sans utilisation.
- **Tenir les mots de passe à l’écart.** Ils sont dans le trousseau du système, sur Mac dans un fichier
  chiffré avec une clé du Trousseau d’accès. Ils ne se trouvent jamais sur le disque sous une forme lisible.
- **Savoir ce qui s’est passé.** L’appli enregistre ce que l’agent a fait et ce qu’elle lui a interdit.
  Les journaux restent sur votre ordinateur et ne contiennent ni mots de passe ni contenu de fichiers.

<a id="architecture-windows"></a>

### Windows

![Couches d’isolation sous Windows: un ordinateur avec mon compte, contenant l’application de bureau ChatGPT / Claude et mes données. ChatGPT / Claude est connecté à BoxMyBot via MCP. Dans BoxMyBot, une machine virtuelle (QEMU) avec Linux (Debian) tourne dans l’isolation Windows (AppContainer). Linux fournit Python, un shell, Git, ImageMagick, curl, jq et les outils Linux standard ; l’utilisateur du projet y dispose d’un dossier du projet et exécute des commandes qui travaillent avec ce dossier. Le dossier du projet atteint les données du projet dans mes données à travers le pare-feu de BoxMyBot, et les commandes atteignent Internet à travers le pare-feu. Sur demande, Linux fournit un module navigateur (Chromium). À côté de la machine virtuelle, BoxMyBot fournit Git (GitHub) et la copie vers des serveurs (SFTP, FTPS).](../media/isolation-layers-windows.fr.svg)

<a id="architecture-macos"></a>

### Mac

![Couches d’isolation sur Mac: un ordinateur avec mon compte, contenant l’application de bureau ChatGPT / Claude et mes données. ChatGPT / Claude est connecté à BoxMyBot via MCP. Dans BoxMyBot tourne une machine virtuelle (Virtualization.framework) avec Linux (Debian). Linux fournit Python, un shell, Git, ImageMagick, curl, jq et les outils Linux standard ; l’utilisateur du projet y dispose d’un dossier du projet et exécute des commandes qui travaillent avec ce dossier. Le dossier du projet atteint les données du projet dans mes données à travers le pare-feu de BoxMyBot, et les commandes atteignent Internet à travers le pare-feu. Sur demande, Linux fournit un module navigateur (Chromium). À côté de la machine virtuelle, BoxMyBot fournit Git (GitHub) et la copie vers des serveurs (SFTP, FTPS).](../media/isolation-layers-macos.fr.svg)

<a id="architecture-linux"></a>

### Linux

![Couches d’isolation sous Linux: un ordinateur avec mon compte, contenant l’application de bureau ChatGPT / Claude et mes données. ChatGPT / Claude est connecté à BoxMyBot via MCP. Dans BoxMyBot, une machine virtuelle (QEMU, KVM) avec Linux (Debian) tourne dans l’isolation Linux (Landlock, seccomp). Linux fournit Python, un shell, Git, ImageMagick, curl, jq et les outils Linux standard ; l’utilisateur du projet y dispose d’un dossier du projet et exécute des commandes qui travaillent avec ce dossier. Le dossier du projet atteint les données du projet dans mes données à travers le pare-feu de BoxMyBot, et les commandes atteignent Internet à travers le pare-feu. Sur demande, Linux fournit un module navigateur (Chromium). À côté de la machine virtuelle, BoxMyBot fournit Git (GitHub) et la copie vers des serveurs (SFTP, FTPS).](../media/isolation-layers-linux.fr.svg)

<a id="install"></a>

## Installation

Vous n’avez pas à vérifier vous-même si votre ordinateur remplit les conditions requises. La
commande d’installation le contrôle avant même de télécharger l’appli. Si quelque chose n’est pas conforme,
elle indique quoi et demande s’il faut continuer. Sur un système ou un processeur non pris en charge,
il est impossible de continuer.

Si l’installation échoue, elle affiche l’étape et le code d’erreur, par exemple « étape download-package,
code download-failed ». Recopiez-les et envoyez-les-nous à podpora@naseapka.cz.

<a id="install-windows"></a>

### Installation sous Windows

Ouvrez PowerShell et lancez :

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Configuration requise : Windows 10 (build 17763 ou ultérieure) ou 11 sur x86-64,
Windows 11 sur ARM ; 8 Go de mémoire et 4 processeurs logiques.

L’installation ne nécessite pas de droits d’administrateur, et vous trouverez l’appli dans le menu Démarrer.

Ni l’installateur ni le programme ne sont signés numériquement, c’est pourquoi Windows peut afficher la fenêtre bleue « Windows a protégé votre ordinateur ». Dans ce cas, cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**. Si la fonction Smart App Control bloque l’appli, il est impossible d’y faire une exception pour un seul programme. Ne la désactivez pas et écrivez-nous à podpora@naseapka.cz.

**Windows 10** n’est pris en charge qu’avec les mises à jour de sécurité étendues
(ESU) activées, et au plus tard jusqu’au 12 octobre 2027. [Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates)
explique comment activer ESU.

<a id="install-macos"></a>

### Installation sur Mac

Ouvrez Terminal et lancez :

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Configuration requise : un Mac avec processeur Apple, macOS 15 ou ultérieur ; 8 Go de mémoire
et 4 processeurs logiques. L’appli s’installe dans `~/Applications` sans mot de passe
d’administrateur.

Si macOS bloque l’appli, ouvrez **Réglages Système → Confidentialité et sécurité**, repérez en bas le message concernant cette appli et cliquez sur **Ouvrir quand même**. Le Mac peut demander un mot de passe d’administrateur. Si cela n’aide pas, écrivez-nous à podpora@naseapka.cz.

<a id="install-linux"></a>

### Installation sous Linux

Ouvrez un terminal et lancez :

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Configuration requise : Linux sur x86-64 ; 8 Go de mémoire et 4 processeurs logiques. Nous le vérifions
sur Ubuntu 26.04 LTS. Sur d’autres distributions et versions, il peut aussi fonctionner, mais
nous ne le garantissons pas. Si vous voulez l’utiliser sur un autre système
ou nous aider à le vérifier, faites-le-nous savoir. L’appli s’installe dans `~/.local/lib/boxmybot/` sans
droits d’administrateur et apparaît dans la liste des applications.

<a id="verify-package"></a>

### Vérifier l’origine du paquet

Pour chaque paquet, GitHub publie une attestation prouvant qu’il a été produit à partir du code source
public de l’appli. Vous pouvez vérifier un paquet téléchargé avec [GitHub CLI](https://cli.github.com/) :

```sh
gh attestation verify <fichier> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Quand l’antivirus bloque l’appli

Ne désactivez pas l’antivirus. Autorisez-y uniquement le dossier BoxMyBot, et seulement après avoir vérifié que
le fichier vient bien de nous. Une IA peut vous guider si vous lui envoyez ce texte. Complétez les informations
entre parenthèses :

> J’ai installé le programme BoxMyBot de la société NašeApka, version (à compléter), dans le
> dossier (à compléter). Mon antivirus (indiquer son nom) bloque le fichier (à compléter).
> Les empreintes SHA-256 de tous les fichiers figurent dans la description de la version sur
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Explique-moi étape
> par étape comment vérifier d’abord que le fichier sur mon disque a la même empreinte que dans la
> version correspondant à la mienne. Seulement si elles correspondent, explique-moi comment autoriser dans l’antivirus uniquement
> le dossier BoxMyBot et comment signaler une fausse alerte à l’éditeur de l’antivirus. Je ne
> veux pas désactiver l’antivirus.

Le dossier est `%LOCALAPPDATA%\Programs\boxmybot` sous Windows,
`~/Applications/boxmybot.app` sur Mac et `~/.local/lib/boxmybot/` sous Linux.

<a id="uninstall"></a>

### Désinstallation

- **Windows :** Paramètres → Applications → Applications installées (sous Windows 10,
  **Applications et fonctionnalités**), trouvez BoxMyBot et choisissez **Désinstaller**.
- **Mac et Linux :** dans les Paramètres de l’appli, cliquez sur **Désinstaller BoxMyBot**. Sur
  Mac, il ne suffit pas de déplacer l’appli dans la corbeille : les données et les identifiants
  resteraient sur l’ordinateur.

Les identifiants et secrets enregistrés sont toujours supprimés. Les réglages et les données de l’appli ne sont
supprimés que si vous cochez cette option lors de la désinstallation. Les dossiers contenant vos projets
sont toujours conservés.

Supprimez vous-même la liaison avec l’agent :

- **Anthropic (Claude) :** dans les réglages de l’application, ouvrez les extensions et supprimez BoxMyBot.
- **OpenAI (ChatGPT/Codex) :** dans le fichier `config.toml` (sous Windows
  `%USERPROFILE%\.codex\`, sur Mac et Linux `~/.codex/`), supprimez la section `mcp_servers` qui appartient à BoxMyBot.

<a id="development"></a>

## Développement

L’appli entière est écrite avec l’aide de l’IA. Les humains décident de ce qu’elle doit savoir faire et vérifient le résultat.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<version>-x86_64-linux/, build rapide
make windows-dev  # dist/boxmybot-<version>-x86_64-windows/, build rapide

# Pour une version publiée, sur GitHub dans release.yml (pas en local) :
make linux     # dist/boxmybot-<version>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<version>-x86_64-windows.zip
               # et l’installateur …-windows-setup.exe
```

Les binaires terminés se trouvent dans `dist/` à la racine du dépôt (ignoré par git). La version est
`version` dans `Cargo.toml`.

<a id="run-and-check"></a>

### Lancement et vérifications

```sh
cargo run
make check                    # textes, format, clippy, tests
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licence

L’appli est un logiciel libre sous licence GNU GPL version 3 ou ultérieure (GPL-3.0-or-later), le texte intégral figure dans `LICENSE`.
