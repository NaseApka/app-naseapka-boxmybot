# Sauvegarde des réglages et des mots de passe

La sauvegarde des réglages enregistre les réglages de l'appli, la liste des
projets et leurs autorisations dans un **dépôt privé sur votre GitHub**. Les
mots de passe et secrets n'y sont enregistrés que chiffrés avec un code de
récupération. Sur un nouvel ordinateur, vous restaurez alors l'appli avec tout
ce que vous y aviez configuré.

C'est différent de la sauvegarde des projets : les fichiers de chaque projet
sont sauvegardés dans son propre dépôt (fenêtre **Sauvegarde sur GitHub**).

<a id="what"></a>

## Ce qui est sauvegardé ou non

| Sauvegardé | Non sauvegardé |
|---|---|
| réglages de l'appli (apparence, langue, mémoire pour Linux, recherche de nouvelles versions) | fichiers des projets (ils ont leur propre sauvegarde) |
| projets : nom du dossier et lien vers leur sauvegarde | accès à GitHub (à reconnecter après la restauration) |
| adresses et ensembles d'adresses Internet autorisés | connexion des agents, de Claude ou de Codex |
| serveurs distants, sans mots de passe | rien du Linux des projets |
| modèles de projets ajoutés (dernière version), pour les projets leur modèle et la version appliquée | |
| noms des secrets des projets | |
| pour chaque ordinateur : son nom, son dossier des projets et les projets qu'il contient | |
| **uniquement avec le code de récupération :** mots de passe et clés des serveurs distants, valeurs des secrets des projets, liens des modèles et profils de navigateur, chiffrés | |

L'appli crée et gère elle-même le dépôt ; l'agent n'y a pas accès. Il n'apparaît pas parmi
les dépôts téléchargeables comme projet. Après chaque modification, la sauvegarde est mise à
jour dans les 30 secondes. Les Réglages affichent « Sauvegardé » avec l'heure, « En attente
d'envoi » ou une erreur. Si l'envoi échoue (par exemple sans Internet), l'appli réessaie
d'elle-même après 1, 5 puis toutes les 30 minutes, et à chaque nouvelle modification.

<a id="turn-on"></a>

## Activation

1. Connectez GitHub dans la fenêtre **Sauvegarde sur GitHub**.
2. L'appli propose une fois la sauvegarde des réglages. Cochez **J'accepte la
   sauvegarde des réglages** et choisissez **Activer la sauvegarde**. Vous
   pouvez reporter avec le bouton **Pas maintenant** et activer la sauvegarde
   plus tard dans **Réglages → Sauvegarde des réglages**.

Tout est alors sauvegardé sauf les mots de passe et secrets. Pour ceux-ci, il
vous faut un code de récupération.

<a id="code"></a>

## Code de récupération

> **Attention :** quiconque obtient le code de récupération **et** l'accès à
> votre GitHub peut lire les mots de passe sauvegardés. Activez donc la
> validation en deux étapes sur GitHub et pour votre e-mail.

1. Dans **Réglages → Sauvegarde des mots de passe**, choisissez **Créer un
   code de récupération**. Le code compte 25 caractères en cinq groupes,
   p. ex. `7K3QD-…`.
2. Conservez-le d'une façon ou des deux :
   - **Imprimer la page** : l'appli enregistre dans Téléchargements une page
     avec le code et un QR code et l'ouvre dans le navigateur pour
     l'impression ;
   - **Ouvrir dans la messagerie** : prépare un e-mail avec le code, à vous
     envoyer à vous-même (ou **Copier le texte du message**, **Enregistrer la
     page du code dans un fichier**). L'appli n'envoie rien elle-même.
3. Saisissez de nouveau le code dans la fenêtre (recopiez-le du papier ou
   collez-le depuis l'e-mail) et choisissez **Confirmer**. Ce n'est qu'alors
   que les mots de passe commencent à être sauvegardés.

Le code est créé uniquement sur votre ordinateur. NašeApka ne le connaît pas et
ne peut pas vous le renvoyer. Conservez-le ailleurs que sur l'ordinateur
sauvegardé, par exemple imprimé chez vous. L'appli n'a pas de mot de passe
principal ; le code est la seule clé des mots de passe sauvegardés.

Quand vous recopiez le code, les majuscules, espaces et tirets n'ont pas
d'importance. L'appli détecte une faute de frappe sur un caractère ou
l'inversion de deux caractères voisins et indique dans quel groupe elle se
trouve.

<a id="lost-or-leaked"></a>

## Code perdu ou divulgué

Dans **Réglages → Sauvegarde des mots de passe** :

- **Remplacer un code perdu** : un nouveau code est créé, que vous conservez et
  confirmez comme le premier. Les sauvegardes suivantes ne sont chiffrées
  qu'avec le nouveau code.
- **Le code a fuité** : en plus, la fenêtre énumère tous les mots de passe et
  secrets présents dans n'importe quelle sauvegarde antérieure, ainsi que tous
  les profils de navigateur qui y ont figuré. Changez les mots de passe et
  déconnectez-vous des services dans les profils : les anciennes sauvegardes
  restent dans l'historique du dépôt et l'ancien code les ouvre.

L'appli chiffre aussitôt les mots de passe et les profils de la sauvegarde avec
le nouveau code. Vos autres ordinateurs cessent alors de sauvegarder les mots de
passe et les profils et demandent le nouveau code dans les Réglages ; ils
continuent de synchroniser les autres réglages.

<a id="restore"></a>

## Restauration sur un nouvel ordinateur

1. Installez BoxMyBot, choisissez le dossier des projets et connectez GitHub
   dans la fenêtre **Sauvegarde sur GitHub**.
2. L'appli propose **Restaurer une sauvegarde** avec la liste des projets de la
   sauvegarde. Cochez ceux à télécharger sur cet ordinateur ; tous sont cochés
   au départ.
3. Saisissez le code de récupération : recopiez-le, collez-le, ou choisissez
   **Charger une image du QR** et sélectionnez une photo de la page imprimée.
   Sans code, choisissez **Continuer sans code**.

Ce qui se passe :

- Les réglages partagés de l'appli et les modèles de projets sont repris. Le
  dossier des projets reste celui que vous avez choisi ; les réglages des
  autres ordinateurs ne sont pas repris.
- Les projets cochés sauvegardés sur GitHub sont téléchargés. Un dossier
  existant n'est pas écrasé. Les projets sans sauvegarde ne sont rattachés qu'à
  un dossier du même nom déjà présent sur l'ordinateur ; la fenêtre énumère les
  autres.
- Les projets non cochés restent dans la sauvegarde. Téléchargez-les plus tard
  avec **Télécharger un projet depuis la sauvegarde** dans la liste des projets.
- Les adresses autorisées et les serveurs distants des projets restaurés **ne
  s'appliquent qu'après votre confirmation** dans le détail du projet (tous à
  la fois ou une sélection).
- Avec le code, les mots de passe, les secrets et les profils de navigateur sont
  restaurés (rattachés à aucun projet ; les services peuvent demander une
  nouvelle connexion). **Sans code** (ou avec un code erroné), la fenêtre
  énumère les mots de passe et secrets à ressaisir à la main dans le détail du
  projet, et les profils ne sont pas restaurés.

L'ordinateur restauré rejoint ensuite la sauvegarde comme un ordinateur de plus
(voir plus bas).

<a id="more"></a>

## Plusieurs ordinateurs

La sauvegarde a trois parties :

- **réglages de l'ordinateur** : son nom, son dossier des projets, les projets
  téléchargés dessus et les projets auxquels des profils de navigateur sont
  rattachés. Seul cet ordinateur les écrit ; les autres n'en affichent que le
  nom et l'heure ;
- **réglages partagés de l'appli** : réglages de l'appli, modèles et profils de
  navigateur ;
- **réglages partagés des projets** : adresses et ensembles autorisés, serveurs
  distants, noms et valeurs des secrets, lien vers la sauvegarde du projet et modèle du projet avec la version appliquée. Un projet téléchargé sur un autre ordinateur reçoit ainsi les propositions des versions suivantes du modèle. Un passage à une nouvelle version en cours n'appartient qu'à l'ordinateur où il a commencé.

Les réglages partagés sont les mêmes sur tous vos ordinateurs. L'appli les lit
au démarrage, puis chaque minute et avant chaque écriture, et les fusionne
élément par élément : si vous ajoutez une adresse sur un ordinateur et un modèle
sur un autre, les deux restent. Quand le même élément change sur deux
ordinateurs, la modification la plus récente l'emporte et l'autre ordinateur
affiche un avertissement, par exemple : « L'élément Apparence a été modifié sur
l'ordinateur Notebook. Votre valeur (sombre) a été remplacée. » Pour les mots de
passe et les secrets, la valeur n'est pas affichée. Un élément supprimé ne
revient pas avec l'ancien état d'un autre ordinateur.

Un modèle issu d'un lien n'est restauré sans le code de récupération qu'avec son zip ; la fenêtre invite alors à coller de nouveau le lien.

Les adresses autorisées et les serveurs venus d'un autre ordinateur
s'appliquent aussitôt. La synchronisation ne télécharge ni ne supprime jamais de
projet et ne change pas le dossier des projets. Un projet absent de cet
ordinateur reste dans la sauvegarde, prêt à être téléchargé.

Si vous activez la sauvegarde sur un autre ordinateur alors qu'une sauvegarde
existe déjà, l'appli l'utilise et fusionne avec elle les réglages de
l'ordinateur ; pour les éléments déjà présents dans la sauvegarde, c'est la
sauvegarde qui l'emporte. Pour la sauvegarde des mots de passe, l'appli demande
le code de récupération **existant** et n'en crée pas de nouveau. Dans
**Réglages → Sauvegarde des réglages**, vous voyez tous les ordinateurs qui
sauvegardent dans la sauvegarde et quand ils l'ont fait pour la dernière fois.

<a id="turn-off"></a>

## Désactivation et suppression du dépôt

Dans **Réglages → Sauvegarde des réglages**, choisissez **Désactiver la
sauvegarde**. L'appli cesse de sauvegarder et oublie la clé des mots de passe.
Le dépôt reste sur GitHub avec son historique, où les mots de passe restent
chiffrés.

Pour supprimer le dépôt sur GitHub : ouvrez le dépôt `boxmybot-settings`
(éventuellement avec un numéro), **Settings**, en bas **Danger zone → Delete
this repository**.

Déconnecter GitHub met la sauvegarde en pause.
