# BoxMyBot

Version de l'appli : 0.1.0

BoxMyBot donne à un agent d'intelligence artificielle, par exemple Claude ou
ChatGPT/Codex, accès à un seul dossier de votre ordinateur. Les commandes de
l'agent tournent à part, dans un petit Linux.

Cette documentation décrit ce que l'appli fait réellement dans cette version.
Ce qui est prévu mais pas encore utilisable est marqué **Pas encore disponible**.

> **État de cette version :** l'appli est en développement. Elle n'a pas été
> entièrement testée sur un vrai ordinateur Windows ni sur un Mac vierge.

<a id="contents"></a>

## Sommaire

- [Aperçu des fonctions](features.md)
- [Ce que l'appli sait faire ou non](capabilities.md)
- [Installation et désinstallation](installation.md)
- [Compte d'ordinateur distinct](separate-account.md)
- [Connexion à Claude et Codex](connecting-agents.md)
- [Modèles de projets](project-templates.md)
- [Sauvegarde des réglages et des mots de passe](settings-backup.md)
- [Interface MCP : tous les outils et les tâches courantes](mcp-interface.md)
- [Limites et problèmes connus](limitations.md)

<a id="problem"></a>

## Quel problème l'appli résout

Un agent comme Claude ou Codex est surtout utile quand il peut travailler sur
vos fichiers et lancer des programmes. Sur un ordinateur Windows ou un Mac
ordinaire, cela revient à lui ouvrir tout l'ordinateur : documents, photos,
mots de passe dans des fichiers et réglages du système. Une seule consigne mal
comprise suffit pour causer des dégâts loin de ce sur quoi vous travailliez.

BoxMyBot donne à l'agent uniquement ce dont il a besoin : **un dossier** que
vous choisissez et **un petit Linux séparé** où il lance ses commandes. Le reste
de l'ordinateur lui reste invisible via l'appli.

<a id="who-it-is-for"></a>

## Pour qui

Pour toute personne qui veut travailler avec un agent sur ses propres fichiers
sans lui ouvrir tout l'ordinateur. Inutile d'être dans l'informatique ou de
connaître Linux : c'est l'agent qui y lance les commandes. L'appli n'est liée
ni à une formation ni à un type de travail particulier.

<a id="comparison"></a>

## Ce qui change

| | Agent directement sur l'ordinateur | Agent avec BoxMyBot |
|---|---|---|
| Fichiers | selon ses réglages, tout l'ordinateur | uniquement les sous-dossiers du dossier choisi |
| Commandes | tournent directement sous Windows ou sur le Mac | tournent dans un Linux séparé |
| Outils comme Python | s'installent sur l'ordinateur | sont déjà dans Linux |
| Internet pour les commandes | sans restriction | uniquement les adresses autorisées |
| Vitesse | maximale | les commandes sont nettement plus lentes |

BoxMyBot surveille uniquement ce que l'agent fait par son intermédiaire. Ce que
l'agent peut faire d'autre se règle directement dans l'agent.

<a id="glossary"></a>

## Glossaire

- **Agent** — programme d'intelligence artificielle qui effectue lui-même des
  étapes : Claude, ChatGPT/Codex, etc.
- **MCP** — convention qui permet à un agent d'utiliser d'autres programmes.
  BoxMyBot est un tel programme et propose ses outils à l'agent.
- **Outil** — une action que l'agent peut demander à l'appli, par exemple lire
  un fichier.
- **Dossier des projets** — le dossier que vous choisissez au premier lancement.
- **Projet** — chaque dossier situé directement dans le dossier des projets.
- **Linux** — petit système qui tourne à l'intérieur de l'appli. L'agent y
  lance ses commandes.
- **Dossier personnel du projet** — espace dans Linux pour les éléments annexes
  du projet. Vos fichiers n'y sont pas.
- **Commande en arrière-plan** — commande qui continue de tourner pendant que
  l'agent fait autre chose, par exemple un serveur web.
- **Git** — programme qui enregistre les versions des fichiers pour que vous
  puissiez revenir en arrière.
