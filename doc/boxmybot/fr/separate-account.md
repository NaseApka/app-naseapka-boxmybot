# Compte d'ordinateur distinct

BoxMyBot donne à l'agent accès uniquement au dossier des projets et lance ses
commandes dans un Linux séparé. Pour isoler au mieux vos données de l'agent,
vous pouvez utiliser BoxMyBot dans un **compte d'ordinateur distinct**.
L'agent ne verra alors rien de votre compte habituel, même en cas de faille
dans l'appli.

Le compte habituel est plus pratique, un compte distinct plus sûr. Le choix
est proposé par l'écran d'accueil au premier lancement : le bouton **Je veux
un compte distinct** affiche un texte à copier dans Claude ou un autre
assistant IA. Celui-ci vous guidera pour créer le compte et y installer
BoxMyBot. Enfin, retirez BoxMyBot du compte d'origine avec le bouton
**Retirer BoxMyBot de ce compte**.

<a id="rules"></a>

## Règles pour le compte distinct

- **Un compte sans droits d'administrateur.** Créez un compte ordinaire
  (standard), pas administrateur. BoxMyBot n'a pas besoin des droits
  d'administrateur.
- **Ne vous y connectez pas à vos comptes.** Ne liez ni OneDrive, ni iCloud,
  ni Google Drive, ni aucun autre stockage en ligne, et ne vous connectez pas
  dans le navigateur à votre messagerie, votre banque ou vos réseaux sociaux.
  Ce qui n'est pas dans le compte, l'agent ne peut pas y accéder.
- **Ne saisissez pas le mot de passe administrateur sans raison claire.** Si
  une demande de mot de passe administrateur apparaît dans le compte distinct
  et que vous ne savez pas exactement pourquoi, annulez-la. Ni l'installation
  ni l'usage courant de BoxMyBot n'en ont besoin.
- **Le compte ne doit contenir que ce sur quoi l'agent travaille.** Copiez-y
  les fichiers du projet ; laissez les originaux dans votre compte habituel.

<a id="setup-again"></a>

## Ce qu'il faut reconfigurer dans le nouveau compte

Chaque compte a ses propres réglages. Dans le compte distinct, vous devrez
donc de nouveau :

- installer et connecter l'application d'agent, c'est-à-dire Claude ou
  ChatGPT/Codex, et vous y connecter ([Connexion à Claude et
  Codex](connecting-agents.md)) ;
- connecter GitHub, si vous voulez sauvegarder les projets.

<a id="windows"></a>

## Windows

**Créer le compte :** Paramètres → Comptes → Autres utilisateurs → Ajouter un
compte. Vous pouvez créer un compte sans compte Microsoft (option « Je ne
dispose pas des informations de connexion de cette personne », puis « Ajouter
un utilisateur sans compte Microsoft »). Laissez le type de compte sur
**Utilisateur standard**.

**Passer d'un compte à l'autre :** menu Démarrer → icône du compte → nom de
l'autre compte. Les programmes du compte d'origine continuent de tourner.
Vous revenez de la même façon.

<a id="macos"></a>

## Mac

**Créer le compte :** Réglages Système → Utilisateurs et groupes → Ajouter un
utilisateur. Laissez le type de compte sur **Standard**. Ne vous connectez pas
à iCloud dans le nouveau compte.

**Passer d'un compte à l'autre :** dans Réglages Système → Centre de contrôle,
activez **Changement rapide d'utilisateur** ; choisissez ensuite le compte
dans la barre des menus.

<a id="linux"></a>

## Linux (Ubuntu)

**Créer le compte :** Paramètres → Système → Utilisateurs → Ajouter un
utilisateur. Laissez le type de compte sur **Standard**, pas Administrateur.

**Passer d'un compte à l'autre :** menu en haut à droite → bouton
d'alimentation → Changer d'utilisateur.

<a id="what-it-does-not-protect"></a>

## Ce que la séparation ne protège pas

Un compte distinct sépare les fichiers et les réglages de chaque compte. Il ne
protège pas :

- **les dossiers partagés** accessibles à tous les comptes, par exemple Public
  ou Partagé ;
- **les disques externes et clés USB**, généralement accessibles depuis tous
  les comptes ;
- **les services qui tournent sur l'ordinateur**, comme une imprimante
  partagée, une base de données ou un autre programme à l'écoute sur le réseau
  local ;
- **les fichiers que vous copiez vous-même dans le compte.**
