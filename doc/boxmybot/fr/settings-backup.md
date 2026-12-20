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
| réglages de l'appli et dossier des projets | fichiers des projets (ils ont leur propre sauvegarde) |
| projets : nom du dossier et lien vers leur sauvegarde | accès à GitHub (à reconnecter après la restauration) |
| adresses et ensembles d'adresses Internet autorisés | connexion des agents, de Claude ou de Codex |
| serveurs distants, sans mots de passe | rien du Linux des projets |
| modèles de projets ajoutés et acceptations de leurs licences | |
| noms des secrets des projets | |
| **uniquement avec le code de récupération :** mots de passe et clés des serveurs distants et valeurs des secrets des projets, chiffrés | |

L'appli crée et gère elle-même le dépôt, l'agent n'y a pas accès. Il
n'apparaît pas parmi les dépôts téléchargeables comme projet. Après chaque
changement, la sauvegarde est mise à jour dans les 30 secondes. En cas
d'échec (p. ex. sans Internet), les Réglages l'indiquent avec l'heure de la
dernière réussite et l'appli réessaie d'elle-même.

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
  secrets présents dans n'importe quelle sauvegarde antérieure. Changez-les :
  les anciennes sauvegardes restent dans l'historique du dépôt et l'ancien
  code les ouvre.

Les sauvegardes d'autres ordinateurs (voir plus bas) restent chiffrées avec
l'ancien code tant que ces ordinateurs n'ont pas sauvegardé de nouveau ; la
fenêtre les énumère. Après le changement de code, un autre ordinateur cesse de
sauvegarder les mots de passe et demande le nouveau code.

<a id="restore"></a>

## Restauration sur un nouvel ordinateur

1. Installez BoxMyBot et connectez GitHub dans la fenêtre **Sauvegarde sur
   GitHub**.
2. L'appli propose **Restaurer une sauvegarde**. S'il y a plusieurs
   sauvegardes, choisissez laquelle.
3. Saisissez le code de récupération : recopiez-le, collez-le, ou choisissez
   **Charger une image du QR** et sélectionnez une photo de la page imprimée.
   Sans code, choisissez **Continuer sans code**.
4. L'appli propose le dossier des projets qu'utilisait la sauvegarde
   (**Utiliser ce dossier**), ou vous en choisissez un autre.

Ce qui se passe :

- Les réglages de l'appli sont repris.
- Les projets sauvegardés sur GitHub sont téléchargés. Un dossier existant
  n'est pas écrasé. Les projets sans sauvegarde ne sont restaurés que si leur
  dossier existe sur l'ordinateur ; la fenêtre énumère les autres.
- Les adresses autorisées et les serveurs distants **ne s'appliquent pas tant
  que vous ne les avez pas confirmés** dans le détail du projet (tous à la fois
  ou une sélection).
- Avec le code, les mots de passe et secrets sont restaurés. **Sans code** (ou
  avec un mauvais code), la fenêtre énumère les mots de passe et secrets à
  saisir de nouveau à la main dans le détail du projet.
- Les modèles de projets et les acceptations de leurs licences sont aussi
  restaurés.

L'ordinateur restauré sauvegarde ensuite dans la sauvegarde d'où il a été
restauré.

<a id="more"></a>

## Plusieurs sauvegardes et ordinateurs

Par défaut, il y a une seule sauvegarde, **Sauvegarde principale**, dans
laquelle sauvegardent tous vos ordinateurs. L'état retenu est toujours celui
de l'ordinateur qui a sauvegardé en dernier ; les états plus anciens restent
dans l'historique du dépôt.

Pour avoir une sauvegarde par ordinateur, dans **Réglages → Sauvegarde des
réglages**, choisissez **Créer une autre sauvegarde**, saisissez un nom
(60 caractères au maximum, différent des autres) et choisissez **Créer**. Cet
ordinateur sauvegarde alors dans celle-ci. Dans la liste **Sauvegarder dans**,
vous pouvez faire passer l'ordinateur à une autre sauvegarde.

Quand vous activez la sauvegarde sur un autre ordinateur et qu'une sauvegarde
existe déjà, l'appli :

- l'utilise s'il n'y en a qu'une, et demande laquelle s'il y en a plusieurs ;
- avertit qu'un autre ordinateur a déjà sauvegardé dedans et que les
  sauvegardes s'écraseront ; elle ne l'active qu'après confirmation ;
- pour la sauvegarde des mots de passe, demande le code de récupération
  **existant** et n'en crée pas de nouveau.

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
