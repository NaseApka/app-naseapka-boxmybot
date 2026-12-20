# Panoramica delle funzioni

Tutto ciò che trovi in BoxMyBot in un unico posto: cosa fa ogni funzione, a
cosa serve e come si usa. I dettagli sono nelle guide collegate.

<a id="basics"></a>

## Base: progetti, agente e Linux

- **Cartella dei progetti.** Al primo avvio scegli una cartella, quella
  predefinita è `BoxMyBot` nella tua cartella home. Ogni sua sottocartella è
  un **progetto**. L'agente lavora solo con i file del progetto che gli
  consenti. La cartella si cambia con il pulsante **Cambia** nella finestra
  principale e si apre con il pulsante **Apri cartella**.
- **Collegamento con l'agente.** Claude o ChatGPT/Codex si connettono all'app
  tramite l'interfaccia MCP. Il pulsante **Collega un agente** nella finestra
  principale mostra la procedura ([Collegamento con Claude e
  Codex](connecting-agents.md)). L'elenco **Agenti** mostra chi si è connesso e
  quando l'ultima volta.
- **Consentire un progetto.** Quando l'agente vuole lavorare per la prima
  volta con un progetto, in alto nella finestra compare una richiesta con i
  pulsanti **Consenti** e **Rifiuta**. I progetti consentiti sono nell'elenco
  **Progetti consentiti**; con il pulsante **Rimuovi** togli l'accesso
  all'agente. L'agente sa anche creare un progetto, sempre dopo il tuo
  permesso.
- **Linux separato.** I comandi dell'agente girano in un piccolo Linux dentro
  l'app, non nel tuo sistema. Si avvia da solo con il primo comando e si
  spegne dopo un po' di inattività. Lo stato è visibile per ogni progetto; il
  pulsante **Spegni Linux** lo spegne subito. La finestra mostra quanto spazio
  occupa il disco di Linux.
- **Cosa sa fare l'agente tramite l'app:** leggere e modificare i file del
  progetto, cercarvi, eseguire comandi e programmi in background, installare
  programmi in Linux, avviare un server web e fare uno screenshot della
  pagina, salvare modifiche e versioni, trasferire file su server remoti. La
  descrizione completa è in [Interfaccia MCP](mcp-interface.md), cosa l'app
  non garantisce in [Cosa fa l'app e cosa no](capabilities.md).

<a id="main-window"></a>

## Finestra principale

- **Ferma il lavoro** (pulsante rosso in alto, anche nel menu dell'icona):
  ferma subito tutti i comandi, i trasferimenti e gli invii a GitHub e spegne
  Linux. L'agente non può fare nulla finché non premi **Riprendi**; vale anche
  dopo il riavvio dell'app. La finestra elenca cosa si è interrotto. Con il
  lavoro fermo non si può avviare la verifica che tutto funzioni.
- **Richieste dell'agente** in alto nella finestra: per un progetto, un
  indirizzo su internet, l'attivazione del backup, un server remoto e le
  impostazioni da un modello. Ognuna la consenti o la rifiuti.
- **Errori con consiglio**: quando qualcosa smette di funzionare (Linux si
  chiude inaspettatamente o non risponde, lo stesso errore si ripete), la
  finestra lo dice e propone una verifica.
- **Progetti**: per ognuno si vede se l'agente sta lavorando o quando l'ultima
  volta, lo stato di Linux, i comandi in background e l'avviso di backup non
  inviato. Facendo clic sul nome apri il dettaglio del progetto. Una cartella
  mancante è segnata in rosso con i pulsanti **Scegli un'altra cartella…** e
  **Elimina dati**.
- **Modelli di progetto**: **Aggiungi modello…** (o trascina uno zip nella
  finestra), **Nuovo progetto da modello**, rimozione del modello
  ([Modelli di progetto](project-templates.md)).
- **Verifica che tutto funzioni**: prova passo per passo Linux, file, comando,
  server web, internet, indirizzo consentito e non consentito, il tuo browser
  e la connessione con l'agente. In caso di errore dà un consiglio e offre
  **Copia** del testo per l'AI. Lo stesso si avvia con il comando
  `boxmybot --test`.
- **Backup su GitHub**: collegamento dell'account GitHub, download dei progetti
  da GitHub (**Scarica progetti da GitHub**) e scollegamento.
- **Impostazioni** e **Informazioni** (versione e novità).

<a id="project-detail"></a>

## Dettaglio del progetto

- **Indirizzi consentiti**: a quali indirizzi su internet può accedere il
  progetto oltre all'elenco predefinito. Aggiungi o rimuovi un indirizzo; i
  **gruppi di indirizzi** (ad es. GitHub o npm) li aggiungi con un clic. In
  modalità avanzata ci sono anche protocollo, porta e l'elenco delle
  connessioni bloccate, che puoi consentire spuntandole.
- **Modifiche e versioni**: l'agente lavora in modifiche con un nome e salva
  stati. Per una modifica: **Accetta**, **Rimanda** o **Scarta**; per i file:
  **Torna a uno stato precedente**; poi **Crea versione**. Un progetto senza git ha un avviso e il pulsante **Attiva git**.
- **Backup**: attivazione e disattivazione del backup del progetto in un
  repository privato su GitHub, ora dell'ultimo backup e file esclusi dal
  backup.
- **Server remoti**: aggiunta di un server (SFTP o FTPS), conferma di un
  server proposto dall'agente, **Prova la connessione**. Le password restano
  nel computer, l'agente non le vede.
- **Indirizzi pubblicati**: siti che l'agente ha avviato in Linux e reso
  accessibili nel tuo browser, con i pulsanti **Apri** e **Disattiva**.
- **Segreti**: password e chiavi che i comandi dell'agente ricevono come
  variabili d'ambiente. L'agente può ottenerle, quindi salva solo dati con
  permessi limitati.
- **Spazio in Linux**: quanto occupa la home del progetto in Linux.
- **Permessi degli agenti**: chi ha accesso al progetto, con il pulsante
  **Rimuovi**.
- **Testo per le istruzioni del progetto**: testo facoltativo per Claude o
  Codex con il pulsante Copia; così l'agente sa da solo che deve lavorare
  tramite BoxMyBot.
- **Ripristina ambiente** (elimina la home del progetto in Linux, i file del
  progetto restano) ed **Elimina progetto**.

<a id="settings"></a>

## Impostazioni

- **Aspetto** (chiaro, scuro, come il sistema) e **Modalità finestra**:
  principiante nasconde i dettagli tecnici, avanzata li mostra.
- **Avvia all'accesso**: attivo dall'installazione, così l'agente può
  connettersi in qualsiasi momento.
- **Controlla aggiornamenti.** Installazione automatica della nuova versione:
  **Non ancora disponibile**; installi la nuova versione con il comando delle
  [istruzioni](installation.md).
- **Memoria per Linux**: al massimo metà della memoria del computer, ha
  effetto al prossimo avvio di Linux.
- **Backup delle impostazioni** e **Backup delle password**: impostazioni,
  progetti e password su GitHub ([Backup delle impostazioni e delle
  password](settings-backup.md)).
- **Registri**: cosa ha fatto l'app; **Vedi il contenuto** e **Salva su file**
  per l'assistenza o la tua AI. Non contengono password né contenuto dei file
  ([Installazione e disinstallazione](installation.md)).
- Su Linux **Disinstalla BoxMyBot**.

<a id="tray"></a>

## Icona nell'area di notifica

L'app gira in background anche con la finestra chiusa. L'icona mostra lo stato
(tutto ok, qualcosa non funziona, lavoro fermato, una richiesta ti attende) e
il numero di agenti connessi. Menu: **Apri**, **Ferma il lavoro** /
**Riprendi**, **Spegni Linux**, **Esci**. Una nuova richiesta, un errore o una
nuova versione arrivano come notifica di sistema.

<a id="first-start"></a>

## Schermata iniziale e account separato

Al primo avvio l'app chiede se vuoi usarla in questo account del computer o in
uno separato. Continuando accetti la licenza (**Mostra licenza**). La scelta
**Voglio un account separato** prepara un testo per l'AI, che ti guida a creare
l'account ([Account del computer
separato](separate-account.md)).
