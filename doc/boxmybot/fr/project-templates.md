# Modèles de projets

Un modèle de projet est un point de départ prêt à l’emploi : des fichiers et dossiers qui apparaissent dans un nouveau projet. Un même modèle permet de créer autant de projets que vous voulez. Un modèle a des versions. Un projet retient de quel modèle et de quelle version il provient. Quand une version plus récente paraît, l’application la propose au projet et, une fois l’accord de l’utilisateur donné, l’agent fait passer le projet à cette version.

Vous ajoutez un modèle uniquement dans la fenêtre de l’application, soit depuis un fichier (en choisissant ou en glissant le zip), soit depuis un lien (en collant l’adresse). L’agent ne peut ni ajouter un modèle ni téléverser sa nouvelle version. Avant l’ajout, la fenêtre montre le nom, la version, l’origine (un fichier, ou le serveur du lien) et le contenu du modèle sous forme d’arborescence de dossiers et de fichiers avec leurs tailles.

<a id="zip"></a>

## Contenu du zip

Un modèle est un fichier `.zip` contenant les fichiers et dossiers du projet. Son contenu apparaît dans le nouveau projet avec la même structure que dans le zip. Font exception les deux fichiers de description du modèle, `boxmybot-template.yaml` et `boxmybot-migration.md`. L’application les lit, mais ne les copie pas dans le projet.

Pour créer le zip, placez les fichiers du projet dans un dossier et compressez son **contenu** (pas le dossier lui-même). Les deux fichiers de description doivent se trouver à la racine du zip.

<a id="manifest"></a>

## Description du modèle : identifiant, nom et version

La racine du zip doit contenir le fichier `boxmybot-template.yaml` en UTF-8 :

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** est l’identifiant du modèle sous forme d’UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, chiffres hexadécimaux). Générez-le une fois au hasard et ne le changez pas d’une version à l’autre ; c’est ainsi que l’application reconnaît qu’il s’agit du même modèle. Vous pouvez le générer par exemple avec la commande `uuidgen` (macOS, Linux), dans PowerShell avec `[guid]::NewGuid()` ou en Python avec `python3 -c "import uuid; print(uuid.uuid4())"`. La casse n’a pas d’importance.
- **`name`** est le nom du modèle, de 1 à 60 caractères, tel que les utilisateurs le verront. Le nom du fichier zip n’a plus d’importance. Deux modèles différents peuvent porter le même nom ; la fenêtre affiche le nom et la version.
- **`version`** est le numéro de version : 1 à 4 entiers positifs ou nuls séparés par des points (`2`, `2.3`, `2.3.1`). Les versions se comparent numériquement partie par partie et une partie manquante vaut 0 : `2.3` équivaut donc à `2.3.0`, et `2.10` est plus récente que `2.9`. Mettez le numéro entre guillemets pour que YAML ne le lise pas comme un nombre décimal. Sans guillemets, l’application refuse une telle version ; elle accepte un nombre entier (`version: 2`).
- **`public_key`** est la clé publique de l’auteur au format OpenSSH, de type Ed25519 uniquement (la ligne `ssh-ed25519 AAAA…` du fichier `.pub` ; un commentaire à la fin ne gêne pas). C’est ainsi que l’application sait que les versions suivantes viennent de vous (voir Signature de la version).

<a id="migration"></a>

## Instructions pour passer à une nouvelle version

Pour chaque version sauf la première, ajoutez à la racine du zip le fichier `boxmybot-migration.md` (UTF-8). Il contient les instructions destinées à l’agent pour faire passer un projet de la version **précédente** à **cette** version. Le zip de chaque version ne contient que les instructions de sa propre version. Quand un projet saute plusieurs versions, l’agent reçoit les instructions de toutes les versions manquantes l’une après l’autre, en commençant par la plus basse.

Décrivez concrètement ce qui a changé et ce que l’agent doit faire, par exemple :

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Les instructions n’ont pas besoin de répéter la liste des fichiers ajoutés, modifiés et supprimés. L’application la fournit elle-même à l’agent et à l’utilisateur.

<a id="signature"></a>

## Signature de la version

Chaque version sauf la première doit être signée avec votre clé privée. À l’ajout du modèle, l’application retient la `public_key` de la version avec laquelle elle a ajouté le modèle, et vérifie chaque version suivante par rapport à elle. Elle sait ainsi qu’une version vient de vous, même quand l’utilisateur la reçoit par un lien ou un fichier de quelqu’un d’autre.

**Vous créez la clé une seule fois** avec la commande (macOS, Linux et Windows avec OpenSSH) :

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Cela crée la clé privée `boxmybot-autor` et la clé publique `boxmybot-autor.pub`. Collez le contenu du fichier `.pub` dans `public_key` de `boxmybot-template.yaml`. Ne donnez la clé privée à personne et ne la mettez ni dans le modèle ni dans un dépôt.

**Vous signez une version** avec le script joint (ci-dessous). Mettez les fichiers de la version dans un dossier, y compris `boxmybot-template.yaml` et, le cas échéant, `boxmybot-migration.md`, puis lancez :

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

Le script calcule une empreinte du contenu, la signe avec le programme `ssh-keygen` et construit le zip avec la signature `boxmybot-signature.sig`. Il ne demande que Python 3 et OpenSSH. La signature couvre tous les fichiers du zip : après la signature, ne modifiez plus rien, sinon la signature cesse d’être valide.

**Changement de clé.** Pour changer de clé, créez-en une nouvelle, mettez son `.pub` dans `public_key` de la version suivante et signez cette version encore avec la clé **actuelle**. L’application l’accepte sans avertissement et vérifie ensuite avec la nouvelle clé.

**Ce que voit l’utilisateur.** L’application accepte sans avertissement une version signée avec votre clé. Une version sans signature (la signature manque, est illisible ou quelqu’un a modifié un fichier après la signature) ou signée avec une autre clé n’est acceptée que si l’utilisateur l’accepte expressément avec le bouton Accepter quand même après l’avertissement rouge « ATTENTION : la version n'a pas de signature de l'auteur. Elle ne vient peut-être pas de l'auteur du modèle. » ou « ATTENTION : la version est signée avec une autre clé qu'auparavant. Elle ne vient peut-être pas de l'auteur du modèle. » L’agent ne peut influer ni sur les signatures ni sur l’acceptation.

**Si la clé fuit**, n’importe qui peut publier une version que l’application accepte comme authentique. Protégez donc la clé. En cas de fuite, publiez à nouveau le modèle avec un nouvel `id` et une nouvelle clé, et dites aux utilisateurs d’ajouter le nouveau modèle.

<a id="sign-script"></a>

### Script de signature

Enregistrez-le sous le nom `sign_template.py` :

```python
#!/usr/bin/env python3
"""Signs a version of a BoxMyBot template and builds its zip.

Usage: python3 sign_template.py <template folder> <private key> <output zip>
"""
import hashlib
import os
import subprocess
import sys
import tempfile
import unicodedata
import zipfile

SIGNATURE = "boxmybot-signature.sig"


def files(folder):
    found = {}
    for root, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d != ".git"]
        for name in names:
            full = os.path.join(root, name)
            path = os.path.relpath(full, folder).replace(os.sep, "/")
            path = unicodedata.normalize("NFC", path)
            if path != SIGNATURE:
                found[path] = full
    return dict(sorted(found.items(), key=lambda item: item[0].encode("utf-8")))


def digest(found):
    lines = ["boxmybot-template-content-v1\n"]
    for path, full in found.items():
        with open(full, "rb") as f:
            lines.append(f"{hashlib.sha256(f.read()).hexdigest()}  {path}\n")
    return "".join(lines).encode("utf-8")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    folder, key, output = sys.argv[1:]
    found = files(folder)
    with tempfile.TemporaryDirectory() as tmp:
        content = os.path.join(tmp, "content")
        with open(content, "wb") as f:
            f.write(digest(found))
        subprocess.run(["ssh-keygen", "-Y", "sign", "-f", key,
                        "-n", "boxmybot-template", content], check=True)
        with open(content + ".sig", "rb") as f:
            signature = f.read()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as z:
        for path, full in found.items():
            z.write(full, path)
        z.writestr(SIGNATURE, signature)
    print(f"Done: {output}, {len(found)} files, signed")


if __name__ == "__main__":
    main()
```

<a id="new-version"></a>

## Nouvelle version

**Modèle depuis un fichier.** Dans la liste des modèles, choisissez Téléverser une nouvelle version pour le modèle et sélectionnez le zip, ou glissez le zip sur la liste des modèles. L’application n’accepte la nouvelle version que si le zip a le même `id` et une `version` plus élevée que la dernière version acceptée. Sinon, elle la refuse en indiquant la raison (« Le fichier est un autre modèle », « La version 1.0 n’est pas plus récente que 1.1 ») et le modèle reste inchangé. Les contrôles du contenu sont les mêmes qu’à l’ajout.

**Modèle depuis un lien.** Vous ne téléversez la nouvelle version nulle part. Il suffit de la publier sur le serveur (voir plus bas) et l’application la trouve elle-même au contrôle suivant.

**Ce que voit l’utilisateur.** L’application cherche une nouvelle version quand un projet issu du modèle est autorisé pour un agent, quand l’utilisateur choisit Rechercher une nouvelle version dans le détail du projet, et quand l’agent le demande. Si la version la plus récente est plus élevée que celle du projet, une demande apparaît en haut de la fenêtre principale. Elle contient le projet, le modèle, l’origine, la version du projet, la nouvelle version, les instructions de toutes les versions manquantes et la liste des fichiers modifiés. L’utilisateur la confirme ou la refuse. Refuser ne change rien, et la demande réapparaît au contrôle suivant.

**Passage du projet.** Après confirmation, l’application enregistre l’état actuel du projet pour qu’on puisse y revenir, et l’agent fait passer le projet progressivement, version par version. Pour chaque fichier, il apprend si l’utilisateur l’a modifié depuis la version précédente. Il remplace un fichier non modifié par la nouvelle version et fusionne un fichier modifié de façon à ne pas perdre les modifications de l’utilisateur ; en cas de doute, il demande. Un projet sans git ne commence pas le passage et l’application propose d’activer git. Un passage en cours survit au redémarrage de l’application.

Les projets créés auparavant à partir du modèle ne changent jamais sans la confirmation de l’utilisateur.

<a id="link"></a>

## Publication sur un lien

Au lieu d’un fichier, vous pouvez publier le modèle sur votre propre serveur, par exemple pour les participants d’un cours. L’utilisateur colle un lien `https://` dans l’application, qui télécharge elle-même les nouvelles versions. Le lien peut contenir un jeton, par exemple `https://cours.example.fr/modeles/web?token=…`. L’application le traite comme un mot de passe : elle ne l’affiche pas (la fenêtre ne montre que le serveur du lien), ne l’écrit pas dans les journaux et ne le transmet ni à l’agent ni à Linux. Le lien doit utiliser HTTPS avec un certificat valide et ne peut rediriger que vers `https://`.

**Liste des versions.** À une requête `GET` sur le lien, le serveur renvoie du JSON (`Content-Type: application/json`, 1 Mo au plus) :

```json
{
  "boxmybot_template_source": 1,
  "id": "b5c29f0e-a192-4e75-a416-8d7685c06619",
  "versions": [
    { "version": "1.0", "url": "1.0.zip", "sha256": "<64 šestnáctkových číslic>" },
    { "version": "1.1", "url": "https://kurz.example.cz/sablony/web/1.1.zip?token=…", "sha256": "<64 šestnáctkových číslic>" }
  ]
}
```

- `boxmybot_template_source` est la version de cette interface, pour l’instant toujours `1`.
- `id` est l’identifiant du modèle tiré de `boxmybot-template.yaml`.
- `versions` contient toutes les versions téléchargeables. La plus récente est celle qui a la `version` la plus élevée ; l’ordre dans la liste n’a pas d’importance.
- `url` est l’adresse du zip de la version, soit absolue en `https://`, soit relative au lien. Elle peut porter son propre jeton.
- `sha256` est la somme de contrôle du zip (par exemple `sha256sum 1.1.zip`, dans PowerShell `Get-FileHash 1.1.zip`).

**Téléchargement d’une version.** L’application télécharge le zip par une requête `GET` sur son `url` et vérifie qu’il correspond à `sha256` et que son `boxmybot-template.yaml` a le même `id` et la même `version` que l’entrée de la liste. Elle refuse une version défectueuse en indiquant la raison. Elle attend chaque réponse 30 secondes au plus.

**Ne supprimez pas les anciennes versions.** Un projet qui a sauté plusieurs versions doit télécharger toutes celles qui manquent, car chacune porte ses propres instructions.

<a id="invalid-link"></a>

## Lien non valide

Quand un utilisateur doit perdre le modèle, par exemple après s’être désinscrit d’un cours, répondez à la requête de la liste des versions comme à celle du zip par le statut HTTP **401, 403, 404 ou 410**. L’application dit alors à l’utilisateur : « Impossible de mettre à jour le modèle : le lien n’est plus valide, par exemple après une désinscription d’un cours. Le projet est resté inchangé. » et propose de coller un nouveau lien.

Toute autre erreur, c’est-à-dire un autre statut HTTP, un JSON non valide, un délai dépassé ou un réseau indisponible, signifie que la source ne répond pas pour le moment. L’application réessaie au contrôle suivant et ne modifie pas le projet.

Un lien non valide n’abîme ni les projets déjà passés à une nouvelle version, ni un passage en cours dont les versions sont déjà téléchargées.

Autres messages pour un modèle issu d’un lien :

- **Le lien appartient à un autre modèle** : la liste des versions a un autre `id` que le modèle. L’appli se comporte comme pour un lien non valide et demande le lien du bon modèle.
- **Le modèle n’a pas de lien enregistré** : le modèle a été restauré depuis une sauvegarde sans code de récupération. L’appli ne cherche pas de nouvelles versions tant que le lien n’est pas recollé.
- **Une version de la source est défectueuse** : le zip ne correspond pas à son `sha256`, a un autre `id` ou `version`, ou n’est pas valide. L’appli donne la raison, ne modifie pas le projet et réessaie à la vérification suivante.

<a id="prompt"></a>

## Fichiers recommandés

L’application ne les exige ni ne les lit, mais ils sont utiles dans un modèle :

| Fichier | À quoi il sert |
|---|---|
| `AGENTS.md` | instructions pour l’agent : comment travailler avec le projet, quoi lancer, à quoi faire attention ; les agents le trouvent et le lisent eux-mêmes dans le projet |
| `LICENSE` | les conditions d’utilisation du modèle ; l’application ne vérifie pas leur respect |

<a id="settings"></a>

## Réglages du projet

Un modèle ne définit ni adresses autorisées, ni serveurs distants, ni secrets. Si le projet a besoin d’accéder à Internet, écrivez dans `AGENTS.md` que l’agent doit le demander. L’utilisateur voit la demande dans la fenêtre et décide.

<a id="refused"></a>

## Ce que l’application refuse

L’application n’accepte pas le modèle ou sa version et indique pourquoi quand :

- le zip est endommagé ou dépasse 50 Mo ;
- la racine du zip ne contient pas `boxmybot-template.yaml`, ou celui-ci n’a pas d’`id`, de `name`, de `version` ou de `public_key` valide ;
- le zip ne contient rien d’autre que les fichiers de description du modèle ;
- un chemin du zip mène hors de celui-ci (contient `..` ou commence par `/`) ;
- le zip contient un lien (symlink) ;
- un fichier dépasse 100 Mo une fois décompressé, ou tous ensemble 1 Go ;
- le zip contient un dossier `.git` ;
- une version suivante n’a pas de signature valide de votre clé et l’utilisateur ne l’accepte pas après l’avertissement (voir Signature de la version) ;
- une version issue d’un lien ne correspond pas à son `sha256`, ou a un autre `id` ou une autre `version` que l’entrée de la liste des versions.

Les fichiers capables d’exécuter eux-mêmes des commandes sur l’ordinateur (par exemple les réglages de l’éditeur dans le dossier `.vscode`) sont énumérés par la fenêtre avant l’ajout et avant le passage à une nouvelle version. Ceux qui ne sont pas confirmés ne sont pas créés dans le projet. Un fichier modifié par l’utilisateur n’est pas écrasé lors du passage. Le détail du projet indique que sa nouvelle version n’a pas été reprise, et le bouton Comparer montre la différence.

<a id="example"></a>

## Exemple

Un petit modèle pour un site web simple en Python, version 1.0. Le zip contient :

```
boxmybot-template.yaml
AGENTS.md
LICENSE
app.py
requirements.txt
```

`boxmybot-template.yaml` :

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

`AGENTS.md` :

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
Odpovídej česky.
```

`app.py` :

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`requirements.txt` :

```
flask
```

`LICENSE` : n’importe quel texte de licence, par exemple la licence MIT.

La version 1.1 du même modèle n’a qu’un autre numéro dans `boxmybot-template.yaml` (`version: "1.1"`) et, en plus, le fichier `boxmybot-migration.md` avec les instructions pour faire passer un projet depuis la version 1.0 (exemple plus haut dans la section Instructions pour passer à une nouvelle version, et elle est signée avec le script `sign_template.py`.
