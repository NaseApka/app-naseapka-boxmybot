# Modelli di progetto

Un modello di progetto è un inizio di lavoro già pronto: file e cartelle che compaiono in un nuovo progetto. Da un modello si possono creare quanti progetti si vuole. Un modello ha delle versioni. Un progetto ricorda da quale modello e da quale versione è nato. Quando esce una versione più recente, l’app la propone al progetto e, con il consenso dell’utente, l’agente porta il progetto a quella versione.

Il modello si aggiunge solo nella finestra dell’app, da un file (scegliendo o trascinando lo zip) oppure da un link (incollando l’indirizzo). L’agente non può aggiungere un modello né caricarne una nuova versione. Prima dell’aggiunta la finestra mostra nome, versione, provenienza (un file, oppure il server del link) e contenuto del modello come albero di cartelle e file con le dimensioni.

<a id="zip"></a>

## Cosa contiene lo zip

Un modello è un file `.zip` con i file e le cartelle del progetto. Il suo contenuto compare nel nuovo progetto con la stessa struttura dello zip. Fanno eccezione i due file di descrizione del modello, `boxmybot-template.yaml` e `boxmybot-migration.md`. L’app li legge, ma non li copia nel progetto.

Per creare lo zip, mettete i file del progetto in una cartella e comprimetene il **contenuto** (non la cartella stessa). Entrambi i file di descrizione devono trovarsi nella radice dello zip.

<a id="manifest"></a>

## Descrizione del modello: identificatore, nome e versione

Nella radice dello zip deve esserci il file `boxmybot-template.yaml` in UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** è l’identificatore del modello in forma di UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, cifre esadecimali). Generatelo una volta a caso e non cambiatelo tra una versione e l’altra; è così che l’app riconosce che si tratta dello stesso modello. Potete generarlo ad esempio con il comando `uuidgen` (macOS, Linux), in PowerShell con `[guid]::NewGuid()` o in Python con `python3 -c "import uuid; print(uuid.uuid4())"`. Maiuscole e minuscole non contano.
- **`name`** è il nome del modello, da 1 a 60 caratteri, come lo vedranno gli utenti. Il nome del file zip non conta più. Due modelli diversi possono avere lo stesso nome; la finestra mostra nome e versione.
- **`version`** è il numero di versione: da 1 a 4 numeri interi non negativi separati da un punto (`2`, `2.3`, `2.3.1`). Le versioni si confrontano numericamente parte per parte e una parte mancante vale 0, quindi `2.3` equivale a `2.3.0` e `2.10` è più recente di `2.9`. Mettete il numero tra virgolette, così YAML non lo legge come numero decimale. Senza virgolette l’app rifiuta una tale versione; un numero intero (`version: 2`) lo accetta.
- **`public_key`** è la chiave pubblica dell’autore in formato OpenSSH, solo di tipo Ed25519 (la riga `ssh-ed25519 AAAA…` dal file `.pub`; un commento alla fine non dà problemi). Da essa l’app riconosce che le versioni successive provengono da voi (vedi Firma della versione).

<a id="migration"></a>

## Istruzioni per passare a una nuova versione

Per ogni versione tranne la prima, aggiungete nella radice dello zip il file `boxmybot-migration.md` (UTF-8). Contiene le istruzioni per l’agente su come portare un progetto dalla versione **precedente** a **questa**. Lo zip di ogni versione porta solo le istruzioni della propria versione. Quando un progetto salta più versioni, l’agente riceve le istruzioni di tutte quelle mancanti una dopo l’altra, a partire dalla più bassa.

Scrivete concretamente cosa è cambiato e cosa deve fare l’agente, per esempio:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Le istruzioni non devono ripetere l’elenco dei file aggiunti, modificati e rimossi. L’app lo fornisce da sé all’agente e all’utente.

<a id="signature"></a>

## Firma della versione

Ogni versione tranne la prima deve essere firmata con la vostra chiave privata. All’aggiunta del modello l’app memorizza la `public_key` della versione con cui ha aggiunto il modello e verifica ogni versione successiva rispetto a essa. Così riconosce che una versione proviene da voi, anche quando l’utente la riceve tramite un link o un file da qualcun altro.

**La chiave si crea una sola volta** con il comando (macOS, Linux e Windows con OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Si creano la chiave privata `boxmybot-autor` e la chiave pubblica `boxmybot-autor.pub`. Inserite il contenuto del file `.pub` in `public_key` di `boxmybot-template.yaml`. Non date la chiave privata a nessuno e non mettetela nel modello né in un repository.

**Una versione si firma** con lo script allegato (sotto). Mettete i file della versione in una cartella, compresi `boxmybot-template.yaml` ed eventualmente `boxmybot-migration.md`, ed eseguite:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

Lo script calcola un’impronta del contenuto, la firma con il programma `ssh-keygen` e crea lo zip insieme alla firma `boxmybot-signature.sig`. Gli bastano Python 3 e OpenSSH. La firma copre tutti i file dello zip, quindi dopo la firma non modificate più nulla, altrimenti la firma smette di essere valida.

**Cambio della chiave.** Se volete cambiare la chiave, createne una nuova, inserite il suo `.pub` in `public_key` della versione successiva e firmate quella versione ancora con la chiave **attuale**. L’app la accetta senza avviso e da allora verifica con la nuova chiave.

**Cosa vede l’utente.** L’app accetta senza avviso una versione firmata con la vostra chiave. Una versione senza firma (la firma manca, non si può leggere o qualcuno ha modificato un file dopo la firma) o firmata con un’altra chiave non la accetta finché l’utente non la accetta espressamente con il pulsante Accetta comunque dopo l’avviso rosso «ATTENZIONE: la versione non ha la firma dell'autore. Potrebbe non provenire dall'autore del modello.» oppure «ATTENZIONE: la versione è firmata con una chiave diversa da prima. Potrebbe non provenire dall'autore del modello.» L’agente non può influire né sulle firme né sull’accettazione.

**Se la chiave trapela**, chiunque può pubblicare una versione che l’app accetta come autentica. Proteggete quindi la chiave. In caso di fuga pubblicate di nuovo il modello con un nuovo `id` e una nuova chiave e dite agli utenti di aggiungere il nuovo modello.

<a id="sign-script"></a>

### Script per la firma

Salvatelo come `sign_template.py`:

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

## Nuova versione

**Modello da un file.** Nell’elenco dei modelli scegliete Carica nuova versione presso il modello e selezionate lo zip, oppure trascinate lo zip sull’elenco dei modelli. L’app accetta la nuova versione solo se lo zip ha lo stesso `id` e una `version` più alta dell’ultima accettata. Altrimenti la rifiuta indicando il motivo («Il file è un altro modello», «La versione 1.0 non è più recente di 1.1») e il modello resta invariato. I controlli del contenuto sono gli stessi dell’aggiunta.

**Modello da un link.** La nuova versione non si carica da nessuna parte. Basta pubblicarla sul server (vedi sotto) e l’app la trova da sola al controllo successivo.

**Cosa vede l’utente.** L’app cerca una nuova versione quando un progetto creato dal modello viene consentito a un agente, quando l’utente sceglie Cerca nuova versione nel dettaglio del progetto e quando lo chiede l’agente. Se la versione più recente è più alta di quella del progetto, in alto nella finestra principale compare una richiesta. Contiene il progetto, il modello, la provenienza, la versione del progetto, la nuova versione, le istruzioni di tutte le versioni mancanti e l’elenco dei file modificati. L’utente la conferma o la rifiuta. Rifiutarla non cambia nulla e la richiesta ricompare al controllo successivo.

**Passaggio del progetto.** Dopo la conferma l’app salva lo stato attuale del progetto, in modo che si possa tornarvi, e l’agente porta il progetto alla nuova versione per gradi, versione per versione. Per ogni file sa se l’utente lo ha modificato dalla versione precedente. Sostituisce un file non modificato con la nuova versione e unisce uno modificato in modo che le modifiche dell’utente non vadano perse; se non è sicuro, chiede. Un progetto senza git non avvia il passaggio e l’app propone di attivare git. Un passaggio in corso sopravvive al riavvio dell’app.

I progetti creati prima dal modello non cambiano mai senza la conferma dell’utente.

<a id="link"></a>

## Pubblicazione su un link

Invece che come file potete pubblicare il modello sul vostro server, per esempio per i partecipanti di un corso. L’utente incolla nell’app un link `https://` e l’app ne scarica da sola le nuove versioni. Il link può contenere un token, ad esempio `https://corso.example.it/modelli/web?token=…`. L’app lo tratta come una password: non lo mostra (nella finestra si vede solo il server del link), non lo scrive nei registri e non lo passa né all’agente né a Linux. Il link deve usare HTTPS con un certificato valido e può reindirizzare solo di nuovo a `https://`.

**Elenco delle versioni.** A una richiesta `GET` sul link il server restituisce JSON (`Content-Type: application/json`, al massimo 1 MB):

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

- `boxmybot_template_source` è la versione di questa interfaccia, per ora sempre `1`.
- `id` è l’identificatore del modello da `boxmybot-template.yaml`.
- `versions` contiene tutte le versioni scaricabili. La più recente è quella con la `version` più alta; l’ordine nell’elenco non conta.
- `url` è l’indirizzo dello zip della versione, assoluto con `https://` o relativo al link. Può portare un proprio token.
- `sha256` è il checksum dello zip (per esempio `sha256sum 1.1.zip`, in PowerShell `Get-FileHash 1.1.zip`).

**Scaricamento di una versione.** L’app scarica lo zip con una richiesta `GET` sul suo `url` e verifica che corrisponda a `sha256` e che il suo `boxmybot-template.yaml` abbia lo stesso `id` e la stessa `version` della voce dell’elenco. Rifiuta una versione difettosa indicando il motivo. Attende ogni risposta al massimo 30 secondi.

**Non cancellate le versioni precedenti.** Un progetto che ha saltato più versioni deve scaricare tutte quelle mancanti, perché ognuna porta le proprie istruzioni.

<a id="invalid-link"></a>

## Link non valido

Quando un utente deve perdere il modello, per esempio dopo essersi ritirato da un corso, rispondete sia alla richiesta dell’elenco delle versioni sia a quella dello zip con lo stato HTTP **401, 403, 404 o 410**. L’app dice allora all’utente: «Impossibile aggiornare il modello: il link non è più valido, per esempio dopo il ritiro da un corso. Il progetto è rimasto invariato.» e propone di incollare un nuovo link.

Qualsiasi altro errore, cioè un altro stato HTTP, un JSON non valido, un tempo scaduto o una rete non disponibile, significa che la fonte al momento non risponde. L’app riprova al controllo successivo e non modifica il progetto.

Un link non valido non rovina né i progetti già passati a una nuova versione né un passaggio in corso con versioni già scaricate.

Altri messaggi per un modello da un link:

- **Il link appartiene a un altro modello**: l’elenco delle versioni ha un `id` diverso dal modello. L’app si comporta come con un link non valido e chiede il link del modello giusto.
- **Il modello non ha un link salvato**: il modello è stato ripristinato da un backup senza codice di recupero. L’app non cerca nuove versioni finché il link non viene incollato di nuovo.
- **Una versione della fonte è difettosa**: lo zip non corrisponde al suo `sha256`, ha un `id` o una `version` diversi o non è valido. L’app indica il motivo, non modifica il progetto e riprova al controllo successivo.

<a id="prompt"></a>

## File consigliati

L’app non li richiede né li legge, ma in un modello sono utili:

| File | A cosa serve |
|---|---|
| `AGENTS.md` | istruzioni per l’agente: come lavorare con il progetto, cosa avviare, a cosa fare attenzione; gli agenti lo trovano e lo leggono da soli nel progetto |
| `LICENSE` | le condizioni alle quali si può usare il modello; l’app non ne verifica il rispetto |

<a id="settings"></a>

## Impostazioni del progetto

Un modello non imposta indirizzi consentiti, server remoti né segreti. Se il progetto ha bisogno di accedere a internet, scrivete in `AGENTS.md` che l’agente lo deve chiedere. L’utente vede la richiesta nella finestra e decide.

<a id="refused"></a>

## Cosa rifiuta l’app

L’app non accetta il modello o la sua versione e dice perché quando:

- lo zip è danneggiato o supera i 50 MB;
- nella radice dello zip manca `boxmybot-template.yaml`, oppure vi manca un `id`, `name`, `version` o `public_key` valido;
- lo zip non contiene nient’altro che i file di descrizione del modello;
- un percorso nello zip porta fuori da esso (contiene `..` o inizia con `/`);
- lo zip contiene un collegamento (symlink);
- un file supera i 100 MB una volta estratto, o tutti insieme 1 GB;
- lo zip contiene una cartella `.git`;
- una versione successiva non ha una firma valida della vostra chiave e l’utente non la accetta dopo l’avviso (vedi Firma della versione);
- una versione da un link non corrisponde al suo `sha256`, oppure ha un `id` o una `version` diversi dalla voce dell’elenco delle versioni.

I file che possono eseguire da soli comandi sul computer (per esempio le impostazioni dell’editor nella cartella `.vscode`) la finestra li elenca prima dell’aggiunta e prima del passaggio a una nuova versione. Quelli non confermati non vengono creati nel progetto. Un file modificato dall’utente non viene sovrascritto durante il passaggio. Il dettaglio del progetto indica che la sua nuova versione non è stata adottata e il pulsante Confronta mostra la differenza.

<a id="example"></a>

## Esempio

Un piccolo modello per un semplice sito web in Python, versione 1.0. Lo zip contiene:

```
boxmybot-template.yaml
AGENTS.md
LICENSE
app.py
requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

`AGENTS.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
Odpovídej česky.
```

`app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`requirements.txt`:

```
flask
```

`LICENSE`: qualsiasi testo di licenza, per esempio la licenza MIT.

La versione 1.1 dello stesso modello ha in `boxmybot-template.yaml` solo un numero diverso (`version: "1.1"`) e in più il file `boxmybot-migration.md` con le istruzioni per portare un progetto dalla versione 1.0 (esempio più sopra nella sezione Istruzioni per passare a una nuova versione, ed è firmata con lo script `sign_template.py`.
