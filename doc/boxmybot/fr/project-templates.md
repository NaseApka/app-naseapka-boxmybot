# Modèles de projets

Un modèle de projet est un point de départ prêt à l'emploi : les fichiers du
projet, éventuellement une licence, des réglages de projet et des consignes de
départ pour l'agent. Un même modèle permet de créer autant de projets que
vous voulez. Le projet créé est indépendant du modèle : une modification
ultérieure du modèle ne l'affecte pas.

Vous ajoutez un modèle uniquement dans la fenêtre de l'appli (en choisissant
le fichier ou en le glissant). L'agent ne peut ni l'ajouter ni accepter sa
licence. Avant l'ajout, la fenêtre affiche le nom, la description, l'auteur,
la version, les consignes de départ et la licence.

<a id="zip"></a>

## Contenu du zip

Un modèle est un seul fichier `.zip`. À sa racine se trouvent :

| Élément | Obligatoire | Contenu |
|---|---|---|
| `boxmybot-template.yaml` | oui | description du modèle (voir plus bas) |
| `files/` | oui | fichiers copiés dans le nouveau projet |
| fichier de licence, p. ex. `LICENSE` | non | texte de la licence ; placé hors de `files/` |
| fichier de consignes de départ, p. ex. `PROMPT.md` | non | texte pour l'agent en Markdown |

<a id="manifest"></a>

## Description du modèle

Le fichier `boxmybot-template.yaml` est au format YAML :

| Champ | Obligatoire | Contenu |
|---|---|---|
| `id` | oui | identifiant stable composé de minuscules sans accents, de chiffres et de tirets, p. ex. `web-firmy` ; il permet à l'appli de reconnaître les versions suivantes du même modèle |
| `name` | oui | nom affiché à l'utilisateur |
| `description` | oui | courte description |
| `author` | oui | auteur |
| `version` | oui | version au format `1.0.0` |
| `license` | non | chemin du fichier de licence dans le zip, p. ex. `LICENSE` |
| `prompt` | non | chemin du fichier de consignes de départ, p. ex. `PROMPT.md` |
| `settings` | non | réglages du projet (voir plus bas) |

**Licence.** Si le modèle a une licence, l'utilisateur doit l'accepter avant
l'ajout en cochant « J'accepte la licence ». L'appli enregistre le texte et la
date de l'acceptation. Dans le nouveau projet, la licence figure dans le
fichier `TEMPLATE-LICENSE`.

**Version.** Un modèle avec le même `id` et une version supérieure remplace
l'ancien dans la liste. L'appli refuse une version inférieure ou identique. Si
le texte de la licence change, une nouvelle acceptation est nécessaire. Les
projets créés auparavant ne changent pas.

<a id="settings"></a>

## Réglages du projet

Le champ `settings` peut contenir :

| Élément | Contenu |
|---|---|
| `network` | adresses Internet auxquelles le projet a droit, p. ex. `pypi.org`, ou noms d'ensembles d'adresses prédéfinis, p. ex. `npm` |
| `remote_servers` | serveurs distants : `name`, `protocol` (`sftp` ou `ftps`), `host`, `port` (facultatif), `username`, `auth` (`password` ou `key`), `remote_dir`, `permission` (`read`, `read_write` ou `read_write_delete`) |
| `packages` | programmes pour le Linux du projet, noms de paquets Alpine Linux |
| `secrets` | noms de secrets avec description (`name`, `description`) que l'utilisateur doit compléter ; la valeur ne figure pas dans le modèle |
| `agent_notes` | consignes pour l'agent, ajoutées aux consignes de départ |

Les réglages ne s'appliquent pas d'eux-mêmes. Après la création du projet, la
fenêtre les affiche élément par élément et l'utilisateur les confirme avec le
bouton **Appliquer les réglages** ; il peut décocher des éléments. Cela vaut
aussi quand c'est l'agent qui a créé le projet. Le projet est utilisable même
avant la confirmation.

<a id="prompt"></a>

## Consignes de départ pour l'agent

Les consignes de départ indiquent à l'agent comment travailler sur le projet.
L'agent les demande au début du travail ; pour un projet issu d'un modèle,
l'appli lui signale qu'elles existent. Les consignes ne lui donnent aucun droit
supplémentaire.

<a id="refused"></a>

## Ce que l'appli refuse

L'appli n'ajoute pas le modèle, et indique pourquoi, si :

- le zip est endommagé ou dépasse 50 Mo ;
- la description `boxmybot-template.yaml` manque, est illisible ou il y
  manque un champ obligatoire ;
- un chemin du zip mène hors de celui-ci (contient `..` ou commence par `/`) ;
- le zip contient un lien (symlink) ;
- un fichier dépasse 100 Mo une fois décompressé ou l'ensemble dépasse 1 Go ;
- `files/` contient un dossier `.git` ;
- les réglages contiennent un mot de passe ou la valeur d'un secret ; seuls
  les noms sont admis.

Avant l'ajout, la fenêtre énumère les fichiers que l'appli protège (par
exemple les réglages de git). Ceux qui ne sont pas confirmés ne sont pas
copiés dans le projet.

<a id="example"></a>

## Exemple

Un petit modèle pour un site simple en Python. Le zip `web-v-pythonu.zip`
contient :

```
boxmybot-template.yaml
LICENSE
PROMPT.md
files/app.py
files/requirements.txt
```

`boxmybot-template.yaml` :

```yaml
id: web-v-pythonu
name: Jednoduchý web v Pythonu
description: Webová stránka s Flaskem, kterou agent spustí a ukáže.
author: Jana Nováková
version: 1.0.0
license: LICENSE
prompt: PROMPT.md
settings:
  network:
    - pypi.org
    - files.pythonhosted.org
  packages:
    - py3-pip
  secrets:
    - name: CONTACT_EMAIL
      description: E-mail, na který mají chodit zprávy z formuláře
  agent_notes: Odpovídej česky a změny ukazuj snímkem stránky.
```

`PROMPT.md` :

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
```

`files/app.py` :

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`files/requirements.txt` :

```
flask
```

`LICENSE` : n'importe quel texte de licence, par exemple la licence MIT.

Pour créer le zip, placez tous les éléments dans un même dossier et
compressez le **contenu** du dossier (pas le dossier lui-même), afin que
`boxmybot-template.yaml` se trouve à la racine du zip.
