# Cosa fa l'app e cosa no

<a id="what-it-does"></a>

## Cosa fa

- Al primo avvio propone di scegliere la cartella dei progetti e mostra prima
  quali sottocartelle diventeranno progetti. La cartella si può cambiare dopo.
- Nella finestra elenca i progetti e gli agenti che si sono connessi, con
  l'ora dell'ultima connessione.
- L'agente lavora solo nei progetti che gli consenti. Chiede da solo un
  progetto (anche di crearne uno nuovo) e tu consenti o rifiuti la richiesta
  nella finestra. Vedi i permessi nella finestra e li revochi in qualsiasi
  momento; dopo 7 giorni senza lavoro scadono da soli.
- In un progetto consentito permette all'agente di leggere, scrivere,
  modificare e cercare file.
- Con il pulsante **Ferma il lavoro** nella finestra o nel menu dell'icona
  fermi subito tutto ciò che fanno gli agenti e spegni Linux. Gli agenti non
  avviano più nulla finché non premi **Riprendi**.
- Esegue i comandi dell'agente in un Linux separato (Debian). Contiene Python, uv
  (gestione degli ambienti Python), git, curl, ripgrep, jq, xmlstarlet,
  ImageMagick (conversione, ridimensionamento e rotazione di immagini
  inclusi HEIC, JPEG, PNG e WebP), exiftool e i comuni strumenti Linux. Altri programmi di Debian l'agente li
  può installare in aggiunta.
- Su richiesta avvia un comando in background, per esempio un server web, e
  permette di leggerne l'output e di fermarlo.
- Crea git nel progetto per poter salvare versioni. Modifiche e versioni
  sono visibili anche nel dettaglio del progetto.
- Apre la pagina del server del progetto in un browser senza finestra, fa uno
  screenshot per computer o cellulare e trova gli errori della pagina. Il
  browser (Chromium) non fa parte dell'installazione: è il componente
  aggiuntivo **Browser**, che l'app installa quando l'agente ne ha bisogno la
  prima volta e tu lo consenti.
- Fa il backup dei progetti in repository privati sul tuo GitHub, li scarica
  su un altro computer e fa il backup anche delle impostazioni dell'app.
- Se la cartella di un progetto sparisce (la rinomini, sposti o elimini),
  entro un minuto apre un avviso. Propone subito la cartella rinominata: dati,
  home in Linux e permessi degli agenti passano a lei. Puoi scegliere un'altra
  cartella o confermare di averla eliminata, e l'app elimina anche i dati del
  progetto.
- Mostra quanto spazio occupa nel computer il disco di Linux e, nel dettaglio
  del progetto, la sua home. Lo spazio liberato in Linux torna al computer al
  più tardi quando Linux si spegne.
- Nel dettaglio del progetto salvi segreti (password, chiave di un servizio).
  I comandi del progetto li ricevono come variabile d'ambiente con lo stesso
  nome; nell'output che vede l'agente il valore è sostituito da `***`. Il
  valore è solo in Gestione credenziali di Windows, non nei file dell'app né
  nella cartella del progetto.
- Lavora con i file sul server remoto del progetto (SFTP o FTPS cifrato): li
  elenca, scarica, carica e sincronizza una cartella. Imposti il server nel
  dettaglio del progetto (l'agente può proporlo senza password), scegli cosa
  può fare l'agente e confermi l'impronta del server. La sincronizzazione non
  elimina mai file che non ha caricato l'app.
- Nel dettaglio del progetto, dopo conferma, ripristina l'ambiente (elimina
  la home in Linux) o elimina il progetto: la cartella va nel cestino, i dati
  del progetto nell'app vengono eliminati.
- Modelli di progetto: aggiungi un file zip e da esso crei un progetto nella finestra o su richiesta dell'agente. Il progetto riceve il contenuto dello zip e git; un modello con lo stesso nome sostituisce il precedente.
- L'agente salva il lavoro in corso come modifiche, le accetta, torna a uno
  stato precedente e su tua indicazione crea versioni, tutto solo su questo
  computer.
- Al primo avvio mostra un benvenuto e una nota sulla licenza; finché non
  premi **Continua**, nessun agente si connette.
- Con il pulsante «Verifica che tutto funzioni» (o `--test` da riga di
  comando) controlla Linux, file, comandi, server web, internet, indirizzi
  consentiti e non consentiti, il browser normale e la connessione
  dell'agente. In caso di errore dice cosa fare e offre un testo per l'AI
  senza nomi, segreti né contenuto dei file.
- Resta attiva come icona vicino all'orologio anche se chiudi la finestra.

<a id="guarantees"></a>

## Su cosa puoi contare

- **Tramite l'app l'agente entra solo nei progetti che gli consenti.** Senza
  permesso ne conosce solo i nomi. Un percorso fuori dalla cartella del
  progetto finisce con un errore, anche se passa da un collegamento a
  un'altra cartella.
- **I comandi girano separati.** Linux non ha scheda di rete e dei file del
  computer vede solo quelli che l'app gli passa: le cartelle dei progetti
  consentiti in cui l'agente sta lavorando.
  Se la separazione non si può garantire, Linux non si avvia. Anche il
  componente aggiuntivo Browser gira solo in Linux, nella rete del progetto e
  con un proprio utente, mai direttamente sul computer.
- **I comandi raggiungono solo indirizzi consentiti.** Senza chiedere solo i
  pacchetti per Python e per Debian. Ogni altro indirizzo lo consenti tu, per
  un singolo progetto: dominio, protocollo (per esempio `https` o `ssh`) e
  porta. L'agente può chiederlo; consentirlo può solo una persona nella
  finestra dell'app. I comandi non raggiungono la rete locale né questo
  computer, a meno che tu stesso inserisca un indirizzo della rete locale con
  il nome esatto.
- **L'agente non cambia i file in base ai quali i programmi del computer
  eseguono comandi da soli.** Si tratta delle impostazioni di agenti ed
  editor e di parte delle impostazioni di git. Può leggerli. L'elenco è
  nell'[interfaccia MCP](mcp-interface.md).
- **L'agente non ottiene i segreti tramite l'app,** ma i suoi comandi li
  ricevono, quindi l'agente può volutamente mostrarli in altro modo (per
  esempio in un file). Salva solo dati con permessi limitati che si possono
  revocare facilmente.
- **L'app non scrive nelle impostazioni di Claude né di Codex.**
- **Possono connettersi solo programmi che hai avviato su questo computer con
  il tuo account.** Da internet, dalla rete locale o da un altro account non
  ci si può connettere.

<a id="not-working-yet"></a>

## Cosa non è ancora disponibile

Queste parti sono previste, ma in questa versione **non sono ancora
disponibili**:

- versione per Ubuntu: è pronta, ma non ancora provata su un computer reale.

<a id="not-guaranteed"></a>

## Cosa non fa e non garantisce

- **Non controlla l'agente al di fuori di sé.** Claude e Codex sanno leggere
  file ed eseguire comandi anche per conto proprio. Cosa possono fare si
  imposta direttamente nell'agente.
  Lo stesso vale per altre estensioni e server MCP che aggiungi all'agente.
- **Non controlla cosa scrive l'agente nel progetto.** Dentro il progetto può
  modificare ed eliminare file e l'app non ne fa il backup. Fai il backup
  delle cartelle importanti o usa git.
- **Non risponde dei file che avvii o apri tu.** Un programma creato
  dall'agente o scaricato altrove, una volta avviato, gira in Windows senza
  protezione.
- **Non verifica la correttezza del lavoro dell'agente.** Controlla sempre il
  risultato.
- Non funziona sui Mac con processore Intel e non è previsto.
- I pacchetti per Windows, Mac e Linux non sono firmati digitalmente, il
  sistema non mostra un editore verificato.

<a id="responsibility"></a>

### Chi risponde di cosa

L'app protegge i confini descritti sopra, se la usi secondo le istruzioni.
Delle conseguenze delle tue decisioni rispondi tu: per esempio se permetti
all'agente di lavorare fuori dall'app, gli aggiungi altre estensioni, lavori
con codice altrui o avvii ciò che l'agente ha creato.
