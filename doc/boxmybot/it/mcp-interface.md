# Interfaccia MCP

Descrizione completa di ciò che l'app offre all'agente tramite MCP. Gli
strumenti li usa l'agente da solo, tu gli dici solo cosa vuoi fare. La
descrizione è utile a chi insegna e a chi vuole capire cosa fa l'agente.

L'app offre solo **strumenti** (tools). Gli altri due tipi di offerta che MCP
conosce non li ha: nessuna **resource** (risorse) né **prompt** (istruzioni
pronte). Alla connessione invia inoltre all'agente le regole di lavoro, che
riassumono questo documento.

<a id="common-rules"></a>

## Regole comuni

**Richiesta del progetto e token.** L'agente lavora solo nei progetti che
l'utente gli ha consentito nella finestra dell'app. All'inizio della chat
chiede un progetto con lo strumento `request_project` e, dopo il consenso,
riceve un **token** (testo che inizia con `bmb_`). Ogni chiamata tranne
`list_projects` e `request_project` ha il parametro obbligatorio `token`; il
token vale solo per il suo progetto. L'agente ricorda il token per ogni
progetto separatamente, l'app tra una chiamata e l'altra non ricorda nessun
progetto scelto. Il token smette di valere quando l'utente revoca il permesso
nella finestra o quando non viene usato per 7 giorni. Allora la chiamata
restituisce `project_access_required` e l'agente chiede di nuovo.

**Lavoro fermato.** La risposta `user_stopped` significa che l'utente ha
fermato tutto il lavoro nell'app. L'agente non ripete la chiamata e aspetta
l'utente.

**Percorsi.** Gli strumenti per i file lavorano solo nella cartella del
progetto. Il percorso si scrive a partire da essa, per esempio
`obrazky/logo.png`. Lo stesso posto si indica anche con
`~/project/obrazky/logo.png`. `read_file` legge inoltre i file temporanei
in `~/tmp/`. Qualsiasi altra cosa finisce con un errore.

**Posizioni in Linux.** I comandi vedono più posizioni degli strumenti per i file:

| Posizione | A cosa serve | Permanente |
|---|---|---|
| `~/project` | cartella del progetto, gli stessi file che in Windows | sì, è tua |
| `~` (home del progetto) | strumenti e ambiente Python, la posizione concordata è `~/venv` | sopravvive al riavvio, ma considera che può sparire |
| `~/tmp` | file temporanei, output completi dei comandi in `~/tmp/output/`; sta nella memoria di Linux, al massimo 1 GB per progetto | no, sparisce allo spegnimento di Linux |

Quando l'app ha ricreato vuota la home del progetto (per esempio dopo la sua
eliminazione), la risposta contiene `home_recreated: true` con un
suggerimento. L'agente deve reinstallare l'ambiente (`~/venv`, pacchetti). Il
segnale sparisce dopo il primo `run_command` riuscito.

**File di sola lettura.** Alcuni file nel progetto l'agente li legge ma non
li cambia, perché in base a essi i programmi sul computer eseguono comandi da
soli: `.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer` e in git `hooks`, `config`, `config.worktree` e `commondir`.
Lo stesso vale per i comandi in Linux. Puoi cambiarli solo tu, fuori dall'app.

**Lunghezza della risposta.** Una risposta testuale ha al massimo 20 000
caratteri. L'app accorcia quelle più lunghe, aggiunge `"truncated": true` e in
`how_to_continue` spiega come ottenere il resto.

**Tempo.** Un comando può durare al massimo 200 secondi, 120 se non indicato.
I lavori più lunghi vanno in background.

**Avvio di Linux.** Linux si avvia solo con il primo comando. La chiamata
attende l'avvio al massimo 30 secondi e poi viene eseguita subito. Se l'avvio
dura di più (di solito la prima volta dopo l'installazione, quando l'antivirus
controlla i file), l'agente riceve una risposta che **non è un errore** e
ripete subito la chiamata:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

In quel caso la chiamata non è stata eseguita; quella ripetuta attende di nuovo fino a 30 secondi. Così rispondono gli strumenti per i comandi e per la lettura
da `~/tmp`. Gli strumenti per i file del progetto non hanno bisogno di Linux e rispondono subito.

**Conferma dell'utente.** In questa versione l'app non ti chiede nulla. Può
chiedere l'agente stesso se può usare uno strumento.

**Concorrenza.** Più agenti possono lavorare insieme. Due modifiche allo
stesso file l'app le esegue una dopo l'altra.

**Forma della risposta.** La risposta è uno o più testi. Gli esempi qui sotto
li mostrano uno sotto l'altro. Un errore è una risposta con il segnale
`isError` e una spiegazione in inglese.

<a id="common-errors"></a>

## Errori comuni

| Errore | Causa e passo successivo |
|---|---|
| `project_access_required: …` | token mancante, di un altro progetto, revocato o scaduto; chiedere di nuovo con lo strumento `request_project` |
| `project_closing: …` | il progetto si sta chiudendo; attendere l’utente e ripetere la chiamata |
| `the folder of project … was not found …` | la cartella di un progetto consentito è sparita; l'utente la collega a un'altra cartella nella finestra |
| `the folder for projects is not chosen yet …` | nella finestra dell'app non è ancora scelta la cartella; la sceglie l'utente |
| `the projects folder is not available: …` | la cartella dei progetti è sparita o non è accessibile; la sistema l'utente nella finestra |
| `the project folder cannot be opened: …` | la cartella del progetto non è accessibile; controllare i permessi |
| `project folder not found: …` | la cartella del progetto è sparita; rimetterla al suo posto |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | il percorso porta fuori dal progetto; usare un percorso a partire dalla cartella del progetto |
| `invalid name "…": …` | nome non consentito da Windows, per esempio con i due punti; sceglierne un altro |
| `"…" already exists and differs only in letter case …` | esiste lo stesso nome con maiuscole/minuscole diverse; usare quello |
| `"…" is protected: …` | file di sola lettura (vedi sopra); può cambiarlo solo l'utente |
| `too many links in the path` | i collegamenti nella cartella girano in cerchio; usare il percorso reale |
| `the file is used by another program` | un altro programma tiene aperto il file; chiuderlo e riprovare |
| `failed to deserialize parameters: …` | manca un parametro obbligatorio o ce n'è uno sconosciuto in più; correggere la chiamata |
| `Linux cannot run: …` | Linux non si è avviato, il messaggio dice perché; la chiamata successiva riprova |
| `Linux ended unexpectedly …` | Linux si è bloccato; ripetere la chiamata, lo riavvia |
| `too many projects run commands at once …` | i comandi girano in troppi progetti (al massimo 30); fermarne alcuni |
| `BoxMyBot non è in esecuzione …` | avviare l'app |
| `La connessione con BoxMyBot si è interrotta …` | la chiamata potrebbe essere avvenuta; prima verificare il risultato |
| `Lo strumento non è riuscito per un errore nell'app.` | errore dell'app; segnalarlo a NašeApka |

Quando un file non esiste o non è accessibile, l'agente riceve un messaggio
del sistema, per esempio `No such file or directory (os error 2)`. In Windows
il testo è diverso.

<a id="list-projects"></a>

## list_projects

Elenca i nomi di tutti i progetti e, per ognuno, se l'agente ha il permesso.

Parametri: nessuno.

**Restituisce:** `{"projects": [{"access": true, "name": "web"}, …]}`. Se non
c'è nessun progetto, una frase con il consiglio di chiederne uno nuovo.

**Errori:** errori comuni sulla cartella dei progetti.

**Limiti:** un progetto è solo una cartella direttamente nella cartella dei
progetti. File e collegamenti ad altre cartelle non vengono elencati. Senza
permesso l'agente non scopre dei progetti nulla oltre ai nomi.

<a id="request-project"></a>

## request_project

Chiede all'utente accesso a un progetto, con `create: true` di crearne uno
nuovo. L'utente vede la richiesta nella finestra dell'app con la motivazione
dell'agente e sceglie Consenti o Rifiuta. La chiamata attende la decisione al
massimo 60 s.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `name` | testo | sì | nome del progetto |
| `create` | sì/no | no | `true` crea un nuovo progetto; predefinito `false` |
| `template` | testo | no | `template_id` o nome di un modello da `list_templates` per il nuovo progetto (solo con `create: true`) |
| `reason` | testo | no | perché l'agente ha bisogno del progetto, per l'utente; al massimo 500 caratteri |

**Restituisce:** `{"status": "granted", "project": "web", "token": "bmb_…", …}`
dopo il consenso; `{"status": "denied", …}` dopo il rifiuto; `{"status": "pending",
"request_id": 1, …}` quando l'utente non ha ancora deciso. Allora l'agente dice
all'utente di guardare la finestra e richiama lo strumento con gli stessi
parametri; così riprende la stessa richiesta.

**Errori:** `unknown project "…"; …see list_projects` — il progetto non esiste.
`project "…" already exists; …` — con `create: true` per un nome esistente.
`invalid name "…": …` — nome non consentito da Windows. `unknown template "…"` —
il modello non è aggiunto; `template needs create: true`.

**Limiti:** la cartella del nuovo progetto nasce solo dopo il consenso. Un
progetto da modello riceve il contenuto dello zip del modello, git e il primo
stato salvato. Dopo un rifiuto
l'app respinge per 10 minuti senza chiedere un'altra richiesta per lo stesso
progetto dallo stesso agente. Maiuscole e minuscole nel nome non contano.

<a id="list-directory"></a>

## list_directory

Elenca il contenuto di una cartella.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `path` | testo | no | cartella; se omesso, la cartella del progetto |

**Restituisce:** righe con il tipo (`file` file, `dir` cartella, `link`
collegamento), la dimensione in byte, l'ora dell'ultima modifica (UTC) e il
nome, separati da tabulazione. Dopo di esse il numero di voci `{"total": …}`.

**Errori:** comuni; una cartella inesistente restituisce un messaggio del sistema.

**Limiti:** non elenca il contenuto delle sottocartelle. Oltre 20 000
caratteri l'elenco viene accorciato e l'agente deve usare `find_files`.

<a id="read-file"></a>

## read_file

Legge un file, una parte delle sue righe o solo la sua fine.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `path` | testo | sì | file nel progetto, oppure `~/tmp/…` |
| `start_line` | numero | no | prima riga, si conta da 1 |
| `end_line` | numero | no | ultima riga inclusa |
| `tail_lines` | numero | no | solo questo numero di righe finali; non si combina con `start_line` né `end_line` |

**Restituisce:** il testo e, dopo, il numero della prima riga restituita e il
numero di righe del file, per esempio `{"first_line": 1, "total_lines": 5}`. Le
immagini PNG e JPEG fino a 5 MB le restituisce come immagine. Per gli altri
file solo tipo e dimensione, per esempio
`binary file, 1024 bytes`.

**Errori:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — correggere i numeri di riga. Inoltre quelli comuni.

**Limiti:** il testo deve essere in codifica UTF-8, un altro file viene
indicato come binario. Un testo più lungo viene accorciato a righe intere. Da
`~/tmp` si leggono al massimo i primi 20 MB del file.

<a id="write-file"></a>

## write_file

Crea un file o ne sostituisce tutto il contenuto. Crea le cartelle mancanti.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `path` | testo | sì | file nel progetto |
| `content` | testo | sì | tutto il nuovo contenuto |

**Restituisce:** `Written … bytes.`

**Errori:** comuni, soprattutto file protetto, nome non valido e file aperto
da un altro programma.

**Limiti:** il contenuto precedente viene sovrascritto e l'app non ne fa una
copia. Scrive solo testo e solo nel progetto, non in `~/tmp`. Il file viene
sostituito in un colpo solo, quindi non resta scritto a metà.

<a id="edit-file"></a>

## edit_file

Sostituisce in un file un brano di testo con un altro.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `path` | testo | sì | file nel progetto |
| `old_text` | testo | sì | testo esatto, presente nel file esattamente una volta |
| `new_text` | testo | sì | testo che lo sostituisce |

**Restituisce:** `Edited.`

**Errori:** `old_text was not found …` — il brano non è nel file, rileggere il
file. `old_text occurs … times …` — il brano compare più volte, aggiungere
testo circostante. `old_text must not be empty` e `the file is not UTF-8 text`.
A ogni errore il file resta invariato.

**Limiti:** solo file di testo in UTF-8. I fine riga di Windows restano
invariati.

<a id="search-text"></a>

## search_text

Trova un testo nei file del progetto.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `pattern` | testo | sì | testo cercato |
| `regex` | sì/no | no | `true`: `pattern` è un'espressione regolare; predefinito `false` |
| `path` | testo | no | cercare solo in questo file o cartella |
| `glob` | testo | no | cercare solo nei file secondo una maschera, per esempio `*.html` |

**Restituisce:** righe nella forma `file:riga:testo` e il numero di risultati `{"total": …}`.

**Errori:** `invalid regular expression: …`, `invalid file pattern: …` — correggere
l'input. Inoltre quelli comuni.

**Limiti:** distingue maiuscole e minuscole. Salta la cartella `.git`, i file
binari, i file non leggibili e i collegamenti. Di una riga lunga restituisce i
primi 500 caratteri.

<a id="find-files"></a>

## find_files

Trova file secondo una maschera di percorso.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `pattern` | testo | sì | maschera; `*.html` cerca solo direttamente nella cartella, `**/*.html` anche nelle sottocartelle |
| `path` | testo | no | cercare solo in questa cartella |

**Restituisce:** percorsi a partire dalla cartella del progetto, ognuno sulla
sua riga, e il numero di risultati `{"total": …}`.

**Errori:** `invalid file pattern: …` — correggere la maschera. Inoltre quelli comuni.

**Limiti:** cerca file, non cartelle. Non segue i collegamenti.

<a id="run-command"></a>

## run_command

Avvia un comando in Linux nella cartella `~/project` e ne attende la fine.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `command` | testo | sì | comando per bash |
| `timeout_seconds` | numero | no | durata massima in secondi, da 1 a 200; predefinito 120 |

**Restituisce:** il codice di uscita e la durata, per esempio
`{"duration_seconds": 0.9, "exit_code": 0}`, e a parte l'output normale
(`stdout`) e l'output di errore (`stderr`), se non sono vuoti. Un codice di
uscita diverso da 0 significa che si lamenta il programma avviato, non l'app.
Quando il tempo scade, la risposta ha `"timed_out": true` e l'output fino a
quel momento. Se durante il comando l'app ha bloccato qualche connessione, la
risposta ha `blocked_connections` con gli stessi dati di
`list_blocked_connections` e il consiglio su come chiedere l'indirizzo. Se
Linux ha terminato il comando per mancanza di memoria, la risposta ha
`"out_of_memory": true` e il consiglio di dare più memoria a Linux in Impostazioni.

Il comando riceve i segreti del progetto come variabili d'ambiente (per esempio
`$API_KEY`); ogni occorrenza del loro valore nell'output è sostituita da `***`.
Lo stesso vale per `start_background_command` e per l'output salvato in `~/tmp/output/`.

**Errori:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, quando non si può leggere Gestione credenziali; inoltre gli errori
comuni sul progetto e su Linux.

**Limiti:**

- internet solo verso indirizzi consentiti (predefiniti: pacchetti per Python e Debian),
- senza diritti di amministratore e senza poter chiedere nulla durante l'esecuzione,
- allo scadere del tempo termina il comando con tutto ciò che ha avviato,
- di un output lungo arrivano inizio e fine; quello completo, al massimo 10 MB, è in un file
  in `~/tmp/output/`, il percorso è indicato nella risposta,
- il comando può modificare ed eliminare i file del progetto.

<a id="start-background-command"></a>

## start_background_command

Avvia un comando che continua a girare anche mentre l'agente fa altro.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `command` | testo | sì | comando per bash |

**Restituisce:** l'identificativo del comando, per esempio `{"command_id": "c1"}`.

**Errori:** errori comuni sul progetto e su Linux. Un errore del comando stesso
si vede solo dal suo output.

**Limiti:** gira finché non termina, finché l'agente non lo ferma o finché
Linux non si spegne, per esempio chiudendo l'app. Senza internet. Un sito
avviato così lo vedi nel tuo browser solo dopo `publish_server`.

<a id="read-background-output"></a>

## read_background_output

Legge l'output di un comando in background e dice se è ancora in esecuzione.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `command_id` | testo | sì | identificativo da `start_background_command` |
| `offset` | numero | no | da dove leggere: `next_offset` della risposta precedente; predefinito 0, cioè dall'inizio |

**Restituisce:** lo stato (`running` in esecuzione, `ended` terminato),
`next_offset` per la lettura successiva, dopo la fine `exit_code` (`null` se
il comando è stato fermato) e l'output. Output normale e di errore sono insieme.

**Errori:** `unknown command_id "…" …` — l'identificativo non appartiene a
questo progetto o è già dimenticato. `no background command runs: Linux is turned off …` — Linux
nel frattempo si è spento, riavviare il comando.

**Limiti:** l'app tiene gli ultimi 5 MB di output; se manca la parte più
vecchia, la risposta ha `"older_part_lost": true`. Per progetto ricorda al
massimo 20 comandi terminati, dopo lo spegnimento di Linux nessuno.

<a id="stop-background-command"></a>

## stop_background_command

Ferma un comando in background e tutto ciò che ha avviato.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `command_id` | testo | sì | identificativo da `start_background_command` |

**Restituisce:** `Stopped.`, anche se il comando era già terminato prima.

**Errori:** gli stessi di `read_background_output`.

**Limiti:** ferma solo comandi dello stesso progetto.

<a id="request-domain"></a>

## request_domain

Chiede all'utente di consentire un indirizzo per il progetto. Può consentirlo
solo una persona nella finestra dell'app.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `domain` | testo | sì | dominio, per esempio `registry.npmjs.org`; `*.example.com` solo con `https` e `http` |
| `protocol` | testo | sì | `https`, `http`, `ssh` (anche SFTP), `ftps`, oppure `tcp` per un'altra connessione |
| `port` | numero | no | porta; predefinita 443 per `https`, 80 `http`, 22 `ssh`, 21 `ftps`; con `tcp` obbligatoria |
| `reason` | testo | sì | perché serve al progetto, al massimo 500 caratteri; l'utente la vede come testo dell'agente |

**Restituisce:** `{"status": "allowed"}`, `{"status": "denied"}`, oppure dopo 45
secondi senza decisione `{"status": "pending"}` con il consiglio di richiamare
con gli stessi dati. Un indirizzo già consentito restituisce `allowed` subito, senza chiedere.

**Errori:** dominio non valido, asterisco con un protocollo diverso da `https` e `http`,
`tcp` senza porta, motivazione mancante o troppo lunga; inoltre gli errori sul progetto.

**Limiti:** la finestra mostra progetto, indirizzo, protocollo, porta e
motivazione dell'agente. Se l'indirizzo appartiene a un gruppo (GitHub, npm),
offre anche di consentire tutto il gruppo. Il permesso vale per il progetto
in modo permanente, finché non lo rimuovi. Il riavvio dell'app annulla una
richiesta in attesa. Un indirizzo della rete locale non si può consentire così.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Elenca le connessioni del progetto che l'app ha bloccato nelle ultime 24 ore.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** l'elenco `blocked_connections` con dominio (o indirizzo),
porta, protocollo riconosciuto (`unknown` se non è stato possibile
riconoscerlo), motivo, sua spiegazione, numero e ora dell'ultimo tentativo.
Motivi: `not_allowed` (il dominio non è consentito), `protocol_not_allowed`
(consentito solo per un altro protocollo o porta), `local_network`,
`this_computer` e `address_without_name`. Per gli ultimi tre una richiesta non serve.

**Errori:** errori comuni sul progetto.

**Limiti:** una connessione bloccata non chiede mai nulla; il permesso deve
chiederlo l'agente da solo con `request_domain`.

<a id="publish-server"></a>

## publish_server

Rende raggiungibile su questo computer un server che gira nel progetto in
Linux. Restituisce l'indirizzo che apri nel browser, oppure l'agente lo apre
nel browser integrato della sua app.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `port` | numero | sì | porta su cui il server ascolta in Linux |

**Restituisce:** indirizzo e numero di porta su questo computer, per esempio
`{"port": 6020, "url": "http://localhost:6020/"}`. Se il numero fisso del
progetto è al momento occupato da un altro programma, l'indirizzo è
temporaneo e la risposta ha `"temporary": true` con una spiegazione.

**Errori:** `nothing listens on port … in the project …` — sulla porta non
ascolta nulla, bisogna prima avviare il server. Inoltre gli errori comuni.

**Limiti:** l'indirizzo è raggiungibile solo da questo computer, non da altri
dispositivi in rete. Ogni progetto ha un numero fisso da 6020 in su, uguale
anche dopo il riavvio e l'aggiornamento dell'app; un altro server
contemporaneo del progetto riceve il numero successivo. La pubblicazione
termina quando il server smette di ascoltare o Linux si spegne; allora
l'agente lo pubblica di nuovo e l'indirizzo sarà lo stesso. L'app non apre
mai il browser da sola.

<a id="take-screenshot"></a>

## take_screenshot

Apre la pagina del server del progetto in un browser senza finestra e salva
uno screenshot PNG in `~/tmp/screenshots/`.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `port` | numero | sì | porta del server del progetto in Linux |
| `path` | testo | no | percorso della pagina, predefinito `/` |
| `device` | testo | no | `desktop` (1280 × 800, predefinito), oppure `mobile` (390 × 844, densità 3, touch, browser mobile) |
| `width` | numero | no | larghezza della pagina in pixel CSS, 320–3840; sostituisce `device` |
| `height` | numero | no | altezza della pagina in pixel CSS, 240–2160; sostituisce `device` |
| `full_page` | sì/no | no | tutta la lunghezza della pagina, al massimo 16 000 px |

**Restituisce:** il percorso dello screenshot, larghezza e altezza in pixel.
L'agente guarda lo screenshot con lo strumento `read_file`. Se la pagina si
stava ancora caricando dopo 30 s, la risposta ha `still_loading`. Una pagina
più lunga la ritaglia e indica `cut_at_px`. Le connessioni bloccate sono in
`blocked_connections`.

**Componente aggiuntivo Browser.** Il browser (Chromium) non fa parte
dell'installazione, è un componente aggiuntivo. Se manca, l'app mostra nella
finestra una richiesta con i pulsanti Installa e Rifiuta e la chiamata attende
al massimo 30 s. Se il componente è pronto entro quel tempo, la chiamata viene
eseguita subito. Altrimenti restituisce un risultato normale, non un errore:
`{"status": "addon_preparing", "message": …}`. L'agente ripete subito la
chiamata e continua a provare per almeno 5 minuti. Il browser gira solo in
Linux, nella rete del progetto e con un proprio utente, mai direttamente sul
computer.

**Errori:** valori non consentiti di `device`, `width`, `height` e `path`;
`addon_denied`, se l'utente ha rifiutato l'installazione del componente
(l'agente non riprova e dice all'utente che il componente si può installare
nelle Impostazioni dell'app; un componente rifiutato l'app non lo propone
più); `addon_install_failed` con il motivo `no_internet` (niente internet),
`repository_error` (il repository Debian non ha fornito i pacchetti),
`disk_full` (poco spazio sul disco) o `check_failed` (il componente dopo
l'installazione non funzionava); errori comuni sul progetto e su Linux. Se il
server non gira, la risposta ha `navigation_error`.

**Limiti:** la pagina raggiunge solo i server di questo progetto (indirizzo
`localhost`) e i domini consentiti al progetto; altri progetti, altre porte
del computer, file locali e download non sono possibili. Per ogni chiamata si avvia un nuovo browser con il profilo collegato al progetto, oppure senza profilo con un profilo temporaneo vuoto, che termina dopo il risultato. In Linux funziona al massimo un browser alla volta ([strumenti del browser](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Apre la pagina del server del progetto in un browser senza finestra e
descrive cosa è successo. Non fa screenshot.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `port` | numero | sì | porta del server del progetto in Linux |
| `path` | testo | no | percorso della pagina, predefinito `/` |
| `device` | testo | no | `desktop` (predefinito), oppure `mobile` |
| `width` | numero | no | larghezza della pagina; sostituisce `device` |
| `height` | numero | no | altezza della pagina; sostituisce `device` |

**Restituisce:** stato HTTP, titolo, errori e avvisi della console, eccezioni
non gestite e Promise rifiutate con sorgente e riga, richieste non riuscite
(`failed_requests`) e connessioni bloccate (`blocked_connections`).

**Componente aggiuntivo Browser:** come per `take_screenshot`, incluso il
risultato `addon_preparing`.

**Errori:** gli stessi di `take_screenshot`, inclusi `addon_denied`
e `addon_install_failed`.

**Limiti:** gli stessi di `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot e altri strumenti del browser

Un browser del progetto che resta aperto tra le chiamate. Usa il profilo del
browser che l'utente ha collegato al progetto nel suo dettaglio e la sua
modalità per l'agente. Senza profilo funziona con un profilo temporaneo vuoto
e l'agente ha il controllo completo. Tutti gli strumenti hanno `token`
e richiedono il componente Browser come `take_screenshot`.

| Strumento | Altri parametri | Modalità | Cosa fa |
|---|---|---|---|
| `browser_open` | `url` | visualizzazione | apre un indirizzo `http` o `https` (`localhost:<port>` è un server del progetto) e restituisce lo stesso di `browser_snapshot` |
| `browser_snapshot` | – | visualizzazione | indirizzo, titolo e testo della pagina; link e controlli hanno riferimenti `e<N>` |
| `browser_screenshot` | `full_page` | visualizzazione | istantanea della pagina in `~/tmp/screenshots/` |
| `browser_page_status` | – | visualizzazione | indirizzo e titolo della pagina e connessioni bloccate |
| `browser_back` | – | visualizzazione | indietro nella cronologia |
| `browser_click` | `ref` | controllo completo | fa clic sull'elemento `e<N>` dell'ultimo `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | controllo completo | svuota il campo e scrive il testo; `submit: true` preme poi Invio |
| `browser_select` | `ref`, `option` | controllo completo | sceglie una voce di un elenco per valore o testo |
| `browser_download` | `ref` | controllo completo | scarica un file da un link in `~/tmp/downloads/`, al massimo 1 GB e 5 minuti; restituisce percorso e dimensione |
| `browser_close` | – | – | chiude il browser |

**Modalità:** in «solo visualizzazione» gli strumenti del controllo completo
restituiscono `browser/view_only` e la pagina non riceve alcun input. Il
controllo completo lo attiva l'utente in Impostazioni, nel profilo. Nemmeno la
sola apertura di una pagina garantisce che su un servizio non cambi nulla.

**Errori:** `browser/stale_ref` (la pagina è cambiata dall'ultimo
`browser_snapshot`; richiamalo), `browser/in_use_by_user` (l'utente sta
usando il browser del progetto nella sua finestra), `browser/out_of_memory` (Linux non ha memoria sufficiente per il browser; l’utente la aumenta ad almeno 1024 MB nelle Impostazioni), `browser/busy` (un altro
progetto usa il browser; riprova tra poco; se la sessione del browser di questo progetto è in corso, `take_screenshot` e `get_page_status` restituiscono subito `browser/busy`: fai lo screenshot nella sessione con `browser_screenshot` o chiudila con `browser_close`), `browser/bad_url` (uno schema
diverso da `http` e `https`), gli errori di download con la dimensione e gli
errori comuni.

**Limiti:** gli indirizzi sono limitati solo dalle regole di rete del
progetto; un dominio non consentito finisce con una connessione bloccata. Dopo
10 minuti senza chiamate il browser si chiude. In Linux funziona al massimo un
browser alla volta.

<a id="browser-open"></a>

## browser_open

Apre un indirizzo nel browser del progetto. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `url` | testo | sì | un indirizzo `http` o `https`; `localhost:<port>` è un server del progetto |

**Restituisce:** indirizzo, titolo e testo della pagina con riferimenti come `browser_snapshot`, e le connessioni bloccate.

**Errori:** `browser/bad_url` per uno schema diverso da `http` e `https`; per il resto come gli altri strumenti del browser.

**Limiti:** Un dominio non consentito finisce con una connessione bloccata. Nemmeno l'apertura di una pagina garantisce che su un servizio non cambi nulla.

<a id="browser-snapshot"></a>

## browser_snapshot

Descrive la pagina attuale del browser del progetto. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** indirizzo, titolo e testo della pagina dall'albero di accessibilità; link e controlli hanno riferimenti `e<N>`.

**Errori:** `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** I riferimenti valgono solo fino al prossimo cambiamento della pagina.

<a id="browser-screenshot"></a>

## browser_screenshot

Salva un'istantanea della pagina attuale in `~/tmp/screenshots/`. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `full_page` | sì/no | no | tutta la lunghezza della pagina, al massimo 16 000 px |

**Restituisce:** percorso dell'istantanea, larghezza e altezza; l'agente la guarda con `read_file`.

**Errori:** `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** Una pagina più lunga viene tagliata a 16 000 px, con `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Dice su quale pagina si trova il browser del progetto. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** indirizzo e titolo della pagina e connessioni bloccate dall'ultima chiamata.

**Errori:** `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** Non ricarica la pagina.

<a id="browser-back"></a>

## browser_back

Torna indietro di una pagina nella cronologia del browser del progetto. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** indirizzo e titolo della pagina precedente.

**Errori:** `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** Senza pagina precedente restituisce `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Fa clic al centro di un elemento dell'ultimo `browser_snapshot`. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `ref` | testo | sì | il riferimento `e<N>` di un elemento dell'ultimo `browser_snapshot` |

**Restituisce:** indirizzo e titolo della pagina dopo il clic.

**Errori:** `browser/view_only` in solo visualizzazione, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** Richiede il controllo completo nel profilo del progetto; senza profilo l'agente lo ha sempre.

<a id="browser-fill"></a>

## browser_fill

Compila un campo dell'ultimo `browser_snapshot`. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `ref` | testo | sì | il riferimento `e<N>` di un elemento dell'ultimo `browser_snapshot` |
| `value` | testo | sì | il testo scritto nel campo; prima il campo viene svuotato |
| `submit` | sì/no | no | preme poi Invio |

**Restituisce:** indirizzo e titolo della pagina dopo.

**Errori:** `browser/view_only` in solo visualizzazione, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e gli errori comuni.

**Limiti:** Richiede il controllo completo nel profilo del progetto; senza profilo l'agente lo ha sempre.

<a id="browser-select"></a>

## browser_select

Sceglie una voce di un elenco dell'ultimo `browser_snapshot`. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `ref` | testo | sì | il riferimento `e<N>` di un elemento dell'ultimo `browser_snapshot` |
| `option` | testo | sì | il valore o il testo visibile di una voce dell'elenco |

**Restituisce:** indirizzo e titolo della pagina dopo.

**Errori:** `browser/view_only` in solo visualizzazione, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e gli errori comuni; `browser/no_option` se l'elenco non ha la voce.

**Limiti:** Richiede il controllo completo nel profilo del progetto; senza profilo l'agente lo ha sempre.

<a id="browser-download"></a>

## browser_download

Fa clic su un link e attende il download di un file. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `ref` | testo | sì | il riferimento `e<N>` di un elemento dell'ultimo `browser_snapshot` |

**Restituisce:** percorso del file in `~/tmp/downloads/` e la sua dimensione.

**Errori:** `browser/view_only` in solo visualizzazione, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e gli errori comuni; un errore con la dimensione se il file non entra in `~/tmp`, supera 1 GB o non si scarica entro 5 minuti.

**Limiti:** Richiede il controllo completo nel profilo del progetto; senza profilo l'agente lo ha sempre.

<a id="browser-close"></a>

## browser_close

Chiude il browser del progetto aperto dagli strumenti del browser. Vedi [strumenti del browser](#browser-tools).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** `closed`: se il browser era in funzione.

**Errori:** gli errori comuni sul progetto.

**Limiti:** I dati di un browser senza profilo spariscono; un profilo collegato viene salvato con il backup attivo.

<a id="init-git"></a>

## init_git

Crea git nel progetto, per poter salvare le versioni dei file.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** `created`, oppure `already_exists` se il progetto ha già git.
In quel caso non cambia nulla.

**Errori:** comuni.

**Limiti:** non salva versioni e non invia nulla da nessuna parte, la versione
la salva l'agente con il comando `git commit`. Crea il ramo `main` e il file
`.gitignore`, se manca. Quest'ultimo esclude dalle versioni password, chiavi,
pacchetti scaricati e file temporanei. Il comando `git init` nel progetto non
riesce, per questo esiste questo strumento.

<a id="enable-backup"></a>

## enable_backup

Attiva il backup del progetto in un nuovo repository privato sul GitHub dell'utente.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** `enabled`, oppure `already_enabled` se il backup è già attivo.
In quel caso non cambia nulla. Se il progetto ha un suo git o l'utente ha
disattivato il backup, decide l'utente nella finestra: lo strumento attende al
massimo 45 s e restituisce `enabled`, `denied`, oppure `pending` con il
consiglio di richiamarlo più tardi (la richiesta nella finestra resta).

**Errori:** GitHub non è collegato (l'utente lo collega nella finestra Backup
su GitHub); errore di GitHub. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux. Se il progetto non ha git, lo crea con il ramo
`main` e il `.gitignore` predefinito, salva il primo stato e lo invia. Ogni
successivo `git push` del progetto va nel backup; riscrittura della
cronologia, eliminazione di rami e modifica di tag vengono rifiutate. Il token
di GitHub non è mai in Linux.

<a id="close-project"></a>

## close_project

Chiude il progetto, per esempio quando l’utente dice «per oggi abbiamo
finito». Termina i suoi comandi, anche quelli in background, il browser, i
server pubblicati e la connessione con Linux, e scollega la cartella del
progetto. Non salva e non invia nulla.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** `status: "closed"`, i comandi terminati (`ended_commands`),
le porte dei server pubblicati terminati (`ended_published_servers`), se il
browser si è chiuso (`browser_ended`), che cosa è successo al profilo del
browser (`profile`) e lo stato di git (`git`: file non salvati
`unsaved_files` e stati non inviati a GitHub `unpushed_states`). Se ce ne
sono, `git.note` dice che l’app non li salva né li invia.

**Errori:** errori comuni del progetto; `project_closing` mentre il
progetto si sta chiudendo.

**Limiti:** non avvia Linux. Salvate prima della chiamata il lavoro da
conservare. Il permesso resta: la chiamata successiva con lo stesso token
riusa subito il progetto. Se il progetto non è in esecuzione, lo stato di
git è l’ultimo noto alla finestra.

L'ultimo stato noto di git ha l'ora in cui è stato rilevato (`last_known_at`); se non c'è, la risposta ha `git_status: "unknown"` e lo stato verrà rilevato al prossimo lavoro nel progetto. Linux non si avvia per la chiusura, il profilo viene solo scollegato.

<a id="get-environment"></a>

## get_environment

Descrive l'ambiente del progetto. Non attende l'avvio di Linux.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** percorsi (`paths`: progetto, home, `~/tmp`) e quali sono
permanenti; versione di Python (`python`), oppure `not_known_yet` se Linux non
è attivo; domini consentiti (`allowed_domains`: predefiniti, eccezioni del
progetto, gruppi); nomi dei segreti (`secret_names`, mai i valori); pacchetti
aggiunti (`installed_packages`); strumenti preinstallati nell'immagine con
versione e descrizione (`tools`); comandi in background in esecuzione; server
pubblicati; stato del backup; `home_recreated` se la home è stata ricreata vuota.

Restituisce anche il modello del progetto (`template`) con la versione applicata e lo stesso stato di `check_template_update`; niente per un progetto senza modello.

**Errori:** errori comuni sul progetto.

**Limiti:** lo stato del backup (`backup`) indica se è attivo, il repository,
il repository remoto in git, l'ora dell'ultimo invio e se l'ha disattivato l'utente.

<a id="install-package"></a>

## install_package

Installa un pacchetto Debian (per esempio `ffmpeg`) dal repository ufficiale
di Debian nella parte di sistema di Linux. Il pacchetto è comune a tutti i
progetti.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `name` | testo | sì | nome del pacchetto Debian: lettere minuscole, cifre e `+ _ . -`, all'inizio una lettera o una cifra; senza opzioni, versioni e indirizzi |

**Restituisce:** `{"installed": "ffmpeg"}`; anche un pacchetto già installato
è un successo.

**Errori:** rifiuta un nome con opzioni, indirizzi o altri caratteri; `Linux refused
…` se il pacchetto non esiste. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** un pacchetto installato sopravvive al riavvio di Linux. Dopo un
aggiornamento dell'app che porta un nuovo Linux, la parte di sistema viene
sostituita e i pacchetti di `install_package` spariscono; l'agente li
reinstalla. Le home dei progetti restano.

<a id="get-git-status"></a>

## get_git_status

Dice in che stato sono le modifiche e le versioni del progetto.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** solo lettura; richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="start-change"></a>

## start_change

Crea una modifica (ramo `change/<datum>-<název>`) e passa a essa. Prima salva e rimanda la modifica in corso, le correzioni non salvate del ramo principale le porta nella nuova modifica.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `name` | testo | sì | nome comprensibile della modifica |

**Restituisce:** `{"started": "change/…"}` e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="save-state"></a>

## save_state

Salva lo stato della modifica in corso (tutte le correzioni) con una descrizione comprensibile.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `message` | testo | sì | cosa contiene lo stato |
| `change_name` | testo | no | se nessuna modifica è in corso, prima la crea |

**Restituisce:** `{"saved": true}`, oppure `false` con il motivo, se non c'era nulla da salvare; e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** senza modifica in corso e senza `change_name` errore con il consiglio di creare la modifica; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="show-diff"></a>

## show_diff

Mostra le differenze rispetto al ramo principale, oppure rispetto a uno stato salvato o a una versione indicata. Le correzioni non salvate sono a parte.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `against` | testo | no | stato salvato (commit), `main` oppure `v<N>` |
| `include_content` | sì/no | no | anche il contenuto delle differenze, non solo i file |

**Restituisce:** elenchi di file con il numero di righe aggiunte e rimosse (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), facoltativamente `content`; e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** un contenuto lungo viene accorciato secondo la lunghezza della risposta; richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="postpone-change"></a>

## postpone_change

Salva la modifica in corso e passa al ramo principale.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** senza modifica in corso errore; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="resume-change"></a>

## resume_change

Salva e rimanda la modifica in corso e passa alla modifica rimandata scelta.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `change` | testo | sì | nome o ramo della modifica da `get_git_status` |

**Restituisce:** il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** modifica sconosciuta; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="accept-change"></a>

## accept_change

Salva la modifica in corso e la accetta nel ramo principale (merge con il messaggio `Accept change: <název>`).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo. In caso di conflitto `accepted: false`, `conflict_files` e la procedura; il ramo principale e la modifica restano invariati.

**Errori:** senza modifica in corso errore; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="discard-change"></a>

## discard_change

Scarta una modifica. I suoi stati salvati restano nella cronologia nel ramo `discarded/<název>`.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `change` | testo | sì | nome o ramo della modifica |

**Restituisce:** `discarded` e `kept_in`; e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** modifica sconosciuta; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="restore-state"></a>

## restore_state

Riporta i file del progetto a uno stato salvato, al ramo principale o a una versione come nuovo stato salvato; la cronologia non viene riscritta, il ritorno si può annullare.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `target` | testo | sì | stato salvato (commit), `main` oppure `v<N>` |

**Restituisce:** `restored_to`, eventualmente `protected_files_unchanged` con i file che non sono cambiati perché protetti; e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** destinazione sconosciuta; un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** i file esclusi in `.gitignore` e i file protetti non cambiano; richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="create-version"></a>

## create_version

Pubblica una versione: il tag `v<N>` sull'ultimo stato del ramo principale. L'agente la chiama solo su indicazione dell'utente.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** `{"created": "v3"}`, oppure `false` con il motivo, se l'ultimo stato è già una versione; e il risultato dell'operazione e `project_git_status`: ramo principale, modifica in corso (nome, ramo, data, numero di stati salvati), modifiche rimandate, numero di file non salvati e di stati non inviati, ultima versione, se nel ramo principale ci sono modifiche accettate senza versione, e `next_steps` con il consiglio su cosa fare dopo.

**Errori:** un progetto senza git viene rifiutato con il consiglio di chiamare `init_git`; un merge in corso o un `HEAD` scollegato viene rifiutato con la descrizione di come completarlo. Inoltre gli errori comuni sul progetto e su Linux.

**Limiti:** richiede Linux; la data nel nome della modifica segue l'ora di Linux (UTC). Su GitHub non si invia nulla da solo; con il backup attivo gli stati li invia l'agente con il comando `git push`.

<a id="remote-list"></a>

## remote_list

Elenca i file sul server remoto del progetto.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `server` | testo | sì | nome del server remoto del progetto |
| `path` | testo | no | cartella relativa alla cartella del server; vuoto è la cartella del server |
| `recursive` | sì/no | no | tutti i file sotto di essa con i percorsi |

**Restituisce:** progetto, server, cartella sul server (`remote_dir`) e cartella locale (`local_dir`) ed `entries` con nome, tipo, dimensione e ora di modifica.

**Errori:** `unknown_server`, quando il progetto non ha un server con quel nome (il server di un altro progetto non si può usare); server in attesa di conferma dell'utente; `unknown_host_key` con l'impronta, che può confermare solo l'utente nella finestra; server non raggiungibile, accesso rifiutato, certificato FTPS non valido; percorso fuori dalla cartella del server o del progetto; permessi del server insufficienti. Inoltre gli errori comuni sul progetto.

**Limiti:** il trasferimento lo fa l'app fuori da Linux, direttamente dalla rete del computer; le regole sugli indirizzi consentiti di Linux non si applicano, l'ambito lo determina solo il server impostato. L'agente non riceve mai password né chiave.

<a id="remote-download"></a>

## remote_download

Scarica un file dal server remoto nella cartella del progetto.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `server` | testo | sì | nome del server remoto del progetto |
| `remote_path` | testo | sì | file relativo alla cartella del server |
| `local_path` | testo | sì | file nella cartella del progetto |

**Restituisce:** progetto, server, cartella sul server (`remote_dir`) e cartella locale (`local_dir`), numero di file e di byte.

**Errori:** `unknown_server`, quando il progetto non ha un server con quel nome (il server di un altro progetto non si può usare); server in attesa di conferma dell'utente; `unknown_host_key` con l'impronta, che può confermare solo l'utente nella finestra; server non raggiungibile, accesso rifiutato, certificato FTPS non valido; percorso fuori dalla cartella del server o del progetto; permessi del server insufficienti. Inoltre gli errori comuni sul progetto.

**Limiti:** i file protetti del progetto non si possono scrivere; il trasferimento lo fa l'app fuori da Linux, direttamente dalla rete del computer; le regole sugli indirizzi consentiti di Linux non si applicano, l'ambito lo determina solo il server impostato. L'agente non riceve mai password né chiave.

<a id="remote-upload"></a>

## remote_upload

Carica un file del progetto sul server remoto; sovrascrive un file esistente.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `server` | testo | sì | nome del server remoto del progetto |
| `local_path` | testo | sì | file nella cartella del progetto |
| `remote_path` | testo | sì | file relativo alla cartella del server |

**Restituisce:** progetto, server, cartella sul server (`remote_dir`) e cartella locale (`local_dir`), numero di file e di byte.

**Errori:** `unknown_server`, quando il progetto non ha un server con quel nome (il server di un altro progetto non si può usare); server in attesa di conferma dell'utente; `unknown_host_key` con l'impronta, che può confermare solo l'utente nella finestra; server non raggiungibile, accesso rifiutato, certificato FTPS non valido; percorso fuori dalla cartella del server o del progetto; permessi del server insufficienti. Inoltre gli errori comuni sul progetto.

**Limiti:** solo con un server con permesso di leggere e caricare; il file viene caricato con un nome temporaneo e rinominato solo quando è completo; il trasferimento lo fa l'app fuori da Linux, direttamente dalla rete del computer; le regole sugli indirizzi consentiti di Linux non si applicano, l'ambito lo determina solo il server impostato. L'agente non riceve mai password né chiave.

<a id="remote-sync"></a>

## remote_sync

Allinea la cartella sul server con la cartella del progetto: carica solo i file cambiati (secondo dimensione e ora di modifica).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `server` | testo | sì | nome del server remoto del progetto |
| `local_dir` | testo | no | cartella del progetto; vuoto è tutto il progetto |
| `version` | testo | no | versione `v<N>` al posto di `local_dir`; la cartella del progetto non cambia, richiede Linux |
| `remote_dir` | testo | no | cartella relativa alla cartella del server |
| `dry_run` | sì/no | no | dire solo cosa succederebbe |

**Restituisce:** progetto, server, cartella sul server (`remote_dir`) e cartella locale (`local_dir`) e `result`: caricati, numero di saltati, eliminati (file e cartelle vuote), errori e byte.

**Errori:** `unknown_server`, quando il progetto non ha un server con quel nome (il server di un altro progetto non si può usare); server in attesa di conferma dell'utente; `unknown_host_key` con l'impronta, che può confermare solo l'utente nella finestra; server non raggiungibile, accesso rifiutato, certificato FTPS non valido; percorso fuori dalla cartella del server o del progetto; permessi del server insufficienti. Inoltre gli errori comuni sul progetto.

**Limiti:** solo con un server con permesso di lettura e caricamento (`read_write`); con `read` termina con `permission_denied` prima di trasferire qualsiasi cosa; dopo il caricamento elimina nella cartella di destinazione sul server tutti i file e le cartelle vuote che non sono nella sorgente, indipendentemente da chi li ha creati; `dry_run` li elenca soltanto; un allineamento interrotto lo completa la chiamata successiva; `local_dir` e `version` insieme sono un errore; con `version`, a parità di dimensione decide il contenuto del file; il trasferimento lo fa l'app fuori da Linux, direttamente dalla rete del computer; le regole sugli indirizzi consentiti di Linux non si applicano, l'ambito lo determina solo il server impostato. L'agente non riceve mai password né chiave.

<a id="remote-delete"></a>

## remote_delete

Elimina un file sul server remoto.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `server` | testo | sì | nome del server remoto del progetto |
| `remote_path` | testo | sì | file relativo alla cartella del server |

**Restituisce:** progetto, server, cartella sul server (`remote_dir`) e cartella locale (`local_dir`) e `deleted: true`.

**Errori:** `unknown_server`, quando il progetto non ha un server con quel nome (il server di un altro progetto non si può usare); server in attesa di conferma dell'utente; `unknown_host_key` con l'impronta, che può confermare solo l'utente nella finestra; server non raggiungibile, accesso rifiutato, certificato FTPS non valido; percorso fuori dalla cartella del server o del progetto; permessi del server insufficienti. Inoltre gli errori comuni sul progetto.

**Limiti:** solo con un server con il permesso `read_write`; il trasferimento lo fa l'app fuori da Linux, direttamente dalla rete del computer; le regole sugli indirizzi consentiti di Linux non si applicano, l'ambito lo determina solo il server impostato. L'agente non riceve mai password né chiave.

<a id="propose-remote-server"></a>

## propose_remote_server

Propone un server remoto del progetto senza password. L'utente nella finestra aggiunge password o chiave e conferma il server; fino ad allora non si può usare.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `name` | testo | sì | nome del server nel progetto |
| `protocol` | testo | sì | `sftp` oppure `ftps` |
| `host` | testo | sì | dominio o indirizzo |
| `port` | numero | no | predefinita 22 (SFTP), 21 (FTPS) |
| `username` | testo | sì | utente sul server |
| `auth` | testo | no | `password` (predefinito) oppure `key` (solo SFTP) |
| `remote_dir` | testo | sì | cartella assoluta sul server, fuori dalla quale l'agente non può andare |
| `permission` | testo | no | `read` o `read_write` (predefinito; caricamento, sovrascrittura ed eliminazione) |

**Restituisce:** `{"status": "pending"}` con il consiglio di chiedere conferma all'utente.

**Errori:** dati non validi (cartella relativa, chiave con FTPS, nome vuoto). Inoltre gli errori comuni sul progetto.

**Limiti:** una nuova proposta di un server con lo stesso nome lo modifica e richiede una nuova conferma.

<a id="list-templates"></a>

## list_templates

Elenca i modelli di progetto che l'utente ha aggiunto nella finestra.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| – | | | |

**Restituisce:** `templates` con `template_id`, nome, ultima versione, fonte (`file` o `url`; mai il link stesso), dimensione in byte e momento dell'aggiunta.

**Errori:** nessuno in particolare.

**Limiti:** un modello lo aggiunge solo l'utente nella finestra; l'agente non può aggiungerlo.

<a id="check-template-update"></a>

## check_template_update

Verifica se il modello del progetto ha una versione più recente. Per un modello da un link l'app scarica l'elenco delle versioni, per un modello da un file confronta le versioni accettate.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** lo stato (`status`):

| Stato | Significato e passo successivo |
|---|---|
| `up_to_date` | il progetto ha la versione più recente |
| `awaiting_user` | una nuova versione attende la conferma dell'utente nella finestra; l'agente non riceve ancora il contenuto delle modifiche, attendere l'utente |
| `migration_pending` | l'utente ha confermato, una versione è in attesa di essere applicata; proseguire con `get_template_update` |
| `invalid_link` | il link del modello non è più valido; il progetto non cambia, l'utente incolla un nuovo link |
| `unavailable` | la fonte del modello al momento non risponde; riprovare più tardi |
| `no_template` | il progetto non è nato da un modello |
| `template_removed` | l'utente ha rimosso il modello dall'elenco; non ci saranno altre versioni |

**Errori:** errori comuni sul progetto.

**Limiti:** la verifica avviene anche da sola a ogni autorizzazione del progetto. L'agente non riceve mai il link del modello.

<a id="get-template-update"></a>

## get_template_update

Restituisce la versione del modello in attesa di essere applicata. Funziona solo dopo la conferma dell'utente (stato `migration_pending`).

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |

**Restituisce:** il modello, la versione applicata, la versione in attesa, le sue istruzioni (`boxmybot-migration.md`) e i file cambiati tra la versione precedente e questa, ciascuno con un tipo:

| Tipo | Cosa farne |
|---|---|
| `added` | nuovo nel modello; crearlo |
| `removed` | eliminato dal modello; rimuoverlo, salvo che le istruzioni o l'utente vogliano altrimenti |
| `unchanged_by_user` | l'utente non l'ha modificato dalla versione precedente; sostituirlo con il nuovo contenuto |
| `changed_by_user` | l'utente l'ha modificato o manca; unirlo in modo da non perdere le sue modifiche e, nel dubbio, chiedere all'utente |
| `protected` | file protetto (per esempio `.vscode`); lo scrive l'app dopo `complete_template_version`, solo se l'utente l'ha confermato |

**Errori:** errori comuni sul progetto; niente da applicare finché l'utente non conferma.

**Limiti:** le versioni si applicano una alla volta, sempre la più bassa in attesa.

<a id="read-template-file"></a>

## read_template_file

Legge un file di una versione salvata del modello, per esempio per unirlo al file dell'utente.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `version` | testo | sì | versione del modello, anche la precedente (applicata) |
| `path` | testo | sì | percorso del file nel modello |

**Restituisce:** il contenuto del file con le stesse regole di `read_file`.

**Errori:** errori comuni sul progetto; versione o percorso sconosciuti.

**Limiti:** solo le versioni salvate del modello del progetto; i file di descrizione del modello e i file fuori dal modello non vengono restituiti.

<a id="complete-template-version"></a>

## complete_template_version

Segnala che la versione in attesa è applicata.

| Parametro | Tipo | Obbligatorio | Significato |
|---|---|---|---|
| `token` | testo | sì | token del progetto da `request_project` |
| `version` | testo | sì | la versione in attesa |

**Restituisce:** la nuova versione applicata e cosa resta. L'app scrive i file protetti confermati di questa versione; un file modificato dall'utente resta invariato e l'utente vede la differenza nel dettaglio del progetto.

**Errori:** errori comuni sul progetto; si può segnalare solo la versione in attesa; l'errore indica quale.

**Limiti:** dopo l'ultima versione il modello del progetto è aggiornato. Un'applicazione in corso sopravvive al riavvio dell'app e alla revoca dell'autorizzazione.

<a id="get-template-prompt"></a>

## get_template_prompt (rimosso)

Questo strumento non esiste più. Un modello è solo uno zip con i file del progetto; le
istruzioni per l'agente sono di solito nel file `AGENTS.md` del progetto.

<a id="typical-tasks"></a>

## Attività tipiche

Gli esempi vengono da un'esecuzione reale dell'app con il progetto `web`. Per
ogni chiamata ci sono il nome dello strumento e i parametri, sotto la risposta.

<a id="task-environment"></a>

### Scoprire l'ambiente

Per ora non esiste uno strumento apposito, l'agente chiede con un comando.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

Al primo comando la risposta arriva solo dopo l'avvio di Linux, di solito in 10–25 secondi.

<a id="task-edit-file"></a>

### Leggere e modificare un file

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Se il brano non è nel file, non cambia nulla e l'agente riceve un errore:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Script in Python

Nel progetto c'è la tabella `ceny.csv`. L'agente scrive uno script e lo avvia:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Un pacchetto per Python si scarica senza chiedere, gli indirizzi di PyPI sono nell'elenco predefinito:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Richiesta di accesso a internet

Un comando che ha bisogno di un indirizzo non consentito finisce con un
errore e la risposta di `run_command` ha `blocked_connections` con dominio,
porta, protocollo e motivo. L'agente allora chiama `request_domain` con una
motivazione. Nella finestra dell'app compare in alto la richiesta con i
pulsanti Consenti e Rifiuta e arriva una notifica di sistema. Dopo il consenso
l'agente ripete il comando.

<a id="task-web-server"></a>

### Server web in background

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

L'aspetto della pagina l'agente lo scopre con lo strumento `take_screenshot`,
gli errori nella pagina con lo strumento `get_page_status`. La prima volta
l'app propone di installare il componente aggiuntivo Browser.

<a id="task-save-version"></a>

### Salvare una versione

```text
init_git {"token": "bmb_…"}

created
```

Nome ed e-mail dell'autore l'agente li indica direttamente nel comando,
altrimenti l'autore sarà `BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Senza il backup attivo la versione è salvata solo nella cartella del progetto; con il backup l'agente la invia con il comando `git push`.
