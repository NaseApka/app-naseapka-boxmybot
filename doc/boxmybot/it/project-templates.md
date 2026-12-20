# Modelli di progetto

Un modello di progetto è un inizio di lavoro già pronto: i file del progetto, eventualmente
una licenza, le impostazioni del progetto e le istruzioni iniziali per l'agente. Da un solo modello si possono
creare quanti progetti si vuole. Il progetto creato è indipendente dal modello,
una modifica successiva del modello non lo influenza.

Il modello si aggiunge solo nella finestra dell'app (scegliendo il file o trascinandolo). L'agente
non può aggiungerlo né accettarne la licenza. Prima dell'aggiunta la finestra mostra
nome, descrizione, autore, versione, istruzioni iniziali e licenza.

<a id="zip"></a>

## Cosa contiene lo zip

Il modello è un unico file `.zip`. Nella sua radice ci sono:

| Voce | Obbligatoria | Contenuto |
|---|---|---|
| `boxmybot-template.yaml` | sì | descrizione del modello (sotto) |
| `files/` | sì | file che vengono copiati nel nuovo progetto |
| file di licenza, ad es. `LICENSE` | no | testo della licenza; sta fuori da `files/` |
| file con le istruzioni iniziali, ad es. `PROMPT.md` | no | testo per l'agente in Markdown |

<a id="manifest"></a>

## Descrizione del modello

Il file `boxmybot-template.yaml` è in formato YAML:

| Campo | Obbligatorio | Contenuto |
|---|---|---|
| `id` | sì | identificativo stabile fatto di lettere minuscole senza accenti, cifre e trattini, ad es. `web-firmy`; da esso l'app riconosce le versioni successive dello stesso modello |
| `name` | sì | nome che vede l'utente |
| `description` | sì | breve descrizione |
| `author` | sì | autore |
| `version` | sì | versione nel formato `1.0.0` |
| `license` | no | percorso del file di licenza nello zip, ad es. `LICENSE` |
| `prompt` | no | percorso del file con le istruzioni iniziali, ad es. `PROMPT.md` |
| `settings` | no | impostazioni del progetto (sotto) |

**Licenza.** Se il modello ha una licenza, l'utente deve accettarla prima dell'aggiunta
spuntando «Accetto la licenza». L'app salva il testo e la data dell'accettazione.
Nel nuovo progetto la licenza è il file `TEMPLATE-LICENSE`.

**Versione.** Un modello con lo stesso `id` e una versione più alta sostituisce nell'elenco quello più vecchio.
Una versione più bassa o uguale l'app la rifiuta. Se cambia il testo della licenza, serve
una nuova accettazione. I progetti creati prima non cambiano.

<a id="settings"></a>

## Impostazioni del progetto

Il campo `settings` può contenere:

| Voce | Contenuto |
|---|---|
| `network` | indirizzi su internet a cui il progetto può accedere, ad es. `pypi.org`, o nomi di gruppi di indirizzi già pronti, ad es. `npm` |
| `remote_servers` | server remoti: `name`, `protocol` (`sftp` o `ftps`), `host`, `port` (facoltativo), `username`, `auth` (`password` o `key`), `remote_dir`, `permission` (`read`, `read_write` o `read_write_delete`) |
| `packages` | programmi per il Linux del progetto, nomi di pacchetti di Alpine Linux |
| `secrets` | nomi dei segreti con descrizione (`name`, `description`) che l'utente deve aggiungere; il valore non si scrive nel modello |
| `agent_notes` | istruzioni per l'agente, si aggiungono a quelle iniziali |

Le impostazioni non valgono da sole. Dopo la creazione del progetto la finestra le mostra voce per voce
e l'utente le conferma con il pulsante **Applica impostazioni**; può togliere la spunta
alle singole voci. Vale anche quando il progetto l'ha creato l'agente. Il progetto si può usare
anche prima della conferma.

<a id="prompt"></a>

## Istruzioni iniziali per l'agente

Le istruzioni iniziali dicono all'agente come lavorare con il progetto. L'agente le chiede
all'inizio del lavoro; per un progetto da modello l'app gli dice che esistono. Le istruzioni
non gli danno alcun permesso in più.

<a id="refused"></a>

## Cosa rifiuta l'app

L'app non aggiunge il modello e spiega perché, quando:

- lo zip è danneggiato o supera 50 MB;
- la descrizione `boxmybot-template.yaml` manca, non si può leggere o vi manca
  un campo obbligatorio;
- un percorso nello zip porta fuori da esso (contiene `..` o inizia con `/`);
- lo zip contiene un collegamento (symlink);
- un file estratto supera 100 MB o tutti insieme superano 1 GB;
- in `files/` c'è la cartella `.git`;
- le impostazioni contengono una password o il valore di un segreto; si indicano solo i nomi.

I file che l'app protegge (per esempio le impostazioni di git) la finestra li elenca prima dell'aggiunta.
Quelli non confermati non vengono copiati nel progetto.

<a id="example"></a>

## Esempio

Un piccolo modello per un semplice sito in Python. Lo zip `web-v-pythonu.zip` contiene:

```
boxmybot-template.yaml
LICENSE
PROMPT.md
files/app.py
files/requirements.txt
```

`boxmybot-template.yaml`:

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

`PROMPT.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
```

`files/app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`files/requirements.txt`:

```
flask
```

`LICENSE`: un qualsiasi testo di licenza, per esempio la licenza MIT.

Per creare lo zip metti tutte le voci in una cartella e comprimi il **contenuto**
della cartella (non la cartella stessa), così `boxmybot-template.yaml` sta nella radice dello zip.
