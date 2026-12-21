# Limiti e problemi noti

Le funzioni che in questa versione non ci sono ancora sono elencate nella
[panoramica di ciò che non è ancora disponibile](capabilities.md#not-working-yet). Qui trovi
cosa aspettarti da ciò che funziona.

<a id="security"></a>

## Sicurezza

- **L'app non distingue i programmi del tuo account.** Qualsiasi programma che
  avvii sul computer con il tuo account può raggiungere i progetti tramite l'app.
  Ai programmi di cui non ti fidi impediscilo semplicemente non avviandoli.
- **In Linux i progetti consentiti sono separati solo dall'account utente di Linux.**
  Se un comando sfruttasse un errore di Linux e ottenesse i diritti di amministratore,
  vedrebbe tutti i progetti consentiti e le home di tutti i progetti in Linux, anche
  di quelli non consentiti. I progetti che non hai consentito all'agente non arrivano
  a Linux. Non potrebbe raggiungere nient'altro del computer.
- **L'app non protegge i file del progetto dalle modifiche.** Ciò che l'agente
  sovrascrive o elimina non si può recuperare in BoxMyBot, se non è nella cronologia
  di git. Metti nel progetto copie, non gli unici originali, e salva il lavoro in versioni.

<a id="computer-and-installation"></a>

## Computer e installazione

- **Windows 10 solo con gli aggiornamenti di sicurezza estesi (ESU)
  e al massimo fino al 12. 10. 2027.** Senza di essi Windows 10 non riceve
  correzioni di sicurezza.
- **I pacchetti per Windows, Mac e Linux non hanno firma digitale.** Il sistema
  non mostra un editore verificato e durante l'installazione può avvisare o
  bloccare l'app, in Windows 11 soprattutto la funzione Smart App Control. La procedura è nell'[installazione](installation.md#install-windows).
- **Il programma di installazione non riconosce un processore a due core con quattro thread.**
  Un computer così non soddisfa i requisiti, ma l'avviso non compare. Verifica tu il numero di core.
- **I Mac con processore Intel e i sistemi precedenti a macOS 15 non sono supportati.**
  Il sistema rifiuta l'app con un proprio messaggio.
- **Su Mac l'app non vede il divieto di avvio all'accesso nelle Impostazioni di Sistema.**
  L'interruttore nelle Impostazioni dell'app risulta allora attivo, anche se l'app
  non si avvia all'accesso.
- **Su Mac l'app non si accorge se la nuova versione si blocca dopo l'aggiornamento.**
  Ripristina la versione precedente solo se la sostituzione o l'avvio falliscono subito.
  Se la nuova versione si blocca dopo l'avvio, reinstalla l'app con il comando delle istruzioni.
- Se disattivi l'avvio dell'app in Gestione attività, la finestra dell'app non lo mostra.
- La cartella dei progetti non può stare su un disco di rete.

<a id="speed"></a>

## Velocità

- **I comandi sono più lenti che direttamente sul computer**, perché Linux gira
  in un emulatore software.
- **Scrivere molti file piccoli nel progetto è lento**, decine di millisecondi per
  file. L'agente ha l'istruzione di tenere pacchetti scaricati e file di supporto nella
  home del progetto, dove questo non vale.
- **Il primo avvio di Linux dopo l'installazione può durare di più**, se l'antivirus
  controlla i nuovi file.
- Linux si spegne dopo 30 minuti senza lavoro e il comando successivo attende un po'
  il suo avvio. I comandi in background impediscono lo spegnimento.

<a id="agent-work"></a>

## Lavoro dell'agente

- **I comandi hanno internet solo verso indirizzi consentiti.** Senza chiedere solo i
  pacchetti per Python (PyPI) e Alpine Linux. GitHub e npm vanno consentiti. L'app
  chiude subito una connessione verso un indirizzo non consentito e l'agente lo viene
  a sapere con il motivo.
- **Gli indirizzi si consentono nel dettaglio del progetto** (facendo clic sul progetto nella
  finestra), confermando la richiesta dell'agente o scrivendoli nel file `projects.yaml`.
  Protocollo, porta e connessioni bloccate si vedono solo nella modalità finestra avanzata (Impostazioni).
- **Il sito da Linux è visibile solo su questo computer.** L'agente lo pubblica all'indirizzo
  `http://localhost:<numero>/`; dal telefono o da un altro computer della rete non si apre.
  La pubblicazione termina con lo spegnimento di Linux o del server, poi l'agente lo
  ripubblica allo stesso indirizzo.
- **Nella cartella del progetto non si possono creare collegamenti a file** (symlink).
  L'agente usa una copia. Un collegamento esistente che porta fuori dal progetto viene rifiutato.
- **Non si possono avere due file che differiscono solo per maiuscole e minuscole**, per esempio
  `Obrazek.png` e `obrazek.png`.
- **Il comando `git init` nel progetto non riesce**, così come scaricarvi un repository
  esterno. Git lo crea uno strumento dell'app.
- **L'autore delle versioni salvate è `BoxMyBot user`,** finché l'agente non indica nome
  ed e-mail nel comando. Non si possono impostare in modo permanente nel progetto.
- **I programmi che osservano le modifiche ai file possono non notare un file nuovo, eliminato
  o rinominato**, se la modifica è avvenuta in Windows. L'agente deve allora riavviarli.
  Il contenuto modificato di un file lo notano entro un secondo.
- **Dopo lo spegnimento di Linux si perdono i comandi in background e il loro output.**
- L'attesa massima per un singolo comando è 200 secondi. I lavori più lunghi vanno in background.
- Una cartella rinominata o spostata viene riconosciuta entro un minuto come mancante
  e l'app propone di collegarla alla nuova cartella. Chi rifiuta ottiene dalla cartella
  rinominata un nuovo progetto con la home vuota.
- I file in `~/tmp` spariscono allo spegnimento di Linux, compresi gli output completi dei comandi.

