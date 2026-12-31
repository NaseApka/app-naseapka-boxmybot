# Collegamento con Claude e Codex

Le istruzioni sono direttamente nell'app: nella finestra principale premi
**Collega un agente**. Al primo avvio si aprono da sole, subito dopo la scelta
della cartella dei progetti.

BoxMyBot controlla solo ciò che l'agente fa tramite BoxMyBot. Cos'altro può
fare si imposta direttamente nell'agente.

<a id="project-access"></a>

## Consentire un progetto

All'inizio della chat l'agente chiede il progetto con cui vuoi lavorare, o di
crearne uno nuovo. Nella finestra di BoxMyBot compare la richiesta con la sua
motivazione e tu la consenti o la rifiuti. Trovi i permessi nella finestra
nella sezione **Progetti consentiti** e puoi revocarli in qualsiasi momento.

L'agente può chiedere anche il permesso di usare gli strumenti di BoxMyBot;
consentili.

<a id="claude"></a>

## Claude

Vale per l'app Claude Desktop, sia per la chat sia per la scheda Code. Le
istruzioni non coprono Claude Code nel terminale.

1. Premi **Collega un agente**, scegli Claude e continua.
2. Premi **Salva estensione**. L'app salva `boxmybot.mcpb` in Download e te lo
   mostra. Non aprire il file, installalo in Claude: in basso a sinistra fai
   clic sul tuo nome, poi **Settings**, **Desktop app**, **Extensions**,
   **Advanced settings**, **Install extension**, scegli il file, fai clic su
   **Preview**, **Install** e conferma di nuovo **Install**.
3. Chiudi del tutto Claude e riavvialo.

Un'estensione preparata su un sistema non funziona su un altro.

<a id="codex"></a>

## ChatGPT/Codex

1. Premi **Collega un agente**, scegli ChatGPT/Codex e continua.
2. Premi **Copia** e poi **Apri file**. Incolla il blocco copiato alla fine
   del file e salva; se il file manca, il Blocco note propone di crearlo,
   scegli **Sì**. Il blocco contiene solo il collegamento con BoxMyBot, le altre
   opzioni restano. L'app non scrive da sé nel file.
3. Chiudi del tutto Codex e riavvialo.

Il file delle impostazioni è `%USERPROFILE%\.codex\config.toml`, su Mac e
Linux `~/.codex/config.toml`.

L'app legge soltanto il file. Se il collegamento è già corretto, la finestra dice
**Già impostato**. Se è diverso, la finestra mostra solo la tabella
`[mcp_servers.boxmybot]` con le differenze evidenziate e un blocco corretto con cui
sostituirla. Se il file non è valido, la finestra mostra la riga dell'errore.

<a id="tool-approval"></a>

## Consentire gli strumenti

L'agente può chiedere se può usare uno strumento di BoxMyBot. Va bene,
consenti gli strumenti di BoxMyBot.

<a id="project-instructions"></a>

## Testo per le istruzioni del progetto (facoltativo)

Nel dettaglio del progetto nella finestra di BoxMyBot c'è un breve testo «In
questo progetto lavora tramite BoxMyBot, progetto …» con il pulsante
**Copia**. Se lo inserisci nelle istruzioni del progetto in Claude o ChatGPT,
in una nuova chat suggerisce all'agente di chiedere da solo il progetto e di
lavorare tramite l'app. Il testo dà solo un consiglio, non impone nulla e non
sostituisce il permesso del progetto. L'app funziona anche senza.

<a id="check-connection"></a>

## Verificare la connessione

La finestra con le istruzioni mostra da sola **Collegato** appena l'agente si
fa vivo. Puoi provarlo anche così:

1. BoxMyBot deve essere in esecuzione, la sua icona è vicino all'orologio.
2. Chiedi all'agente: «Elencami i progetti in BoxMyBot.»
3. Risponde con l'elenco dei tuoi progetti. Nella finestra dell'app, nella
   sezione **Agenti**, compare il suo nome con l'ora dell'ultima connessione.

Il primo comando richiede più tempo perché l'app sta avviando Linux, di solito
da 10 a 25 secondi. La prima volta dopo l'installazione può servire anche più
di mezzo minuto, perché l'antivirus controlla i file nuovi; l'agente riceve
allora un messaggio che Linux si sta ancora avviando e ripete il comando. Non è
un errore.

<a id="troubleshooting"></a>

## Se l'agente non si connette

| Cosa vedi | Cosa fare |
|---|---|
| L'agente segnala «BoxMyBot non è in esecuzione» | avvia BoxMyBot dal menu Start e riprova |
| L'agente non sa nulla di BoxMyBot | chiudi del tutto l'agente, anche dall'icona vicino all'orologio, e riavvialo; poi controlla la connessione nelle sue impostazioni |
| «La connessione con BoxMyBot si è interrotta» | l'ultimo passo potrebbe essere avvenuto; fai prima verificare il risultato all'agente |
| «Il connettore … non è utilizzabile con questa versione dell'app …» | ricrea il collegamento per la nuova versione dell'app |
| «La nuova versione dell'app non continua la sessione precedente» | riavvia l'agente |
| L'agente non vede nessun progetto | nella finestra dell'app controlla la cartella dei progetti; un progetto è una sua sottocartella diretta |

<a id="disconnect"></a>

## Rimuovere il collegamento

- **Claude:** nelle impostazioni dell'app apri le estensioni e rimuovi
  BoxMyBot.
- **Codex:** nel file `config.toml` cancella la sezione `mcp_servers` che
  appartiene a BoxMyBot.
