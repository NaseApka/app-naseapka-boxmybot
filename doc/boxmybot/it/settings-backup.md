# Backup delle impostazioni e delle password

Il backup delle impostazioni salva le impostazioni dell'app, l'elenco dei progetti e i loro permessi in un
**repository privato sul tuo GitHub**. Password e segreti vi vengono
salvati solo cifrati con il codice di ripristino. Su un nuovo computer puoi poi
ripristinare l'app con tutto ciò che vi hai impostato.

È una cosa diversa dal backup dei progetti: i file di ogni progetto vanno nel
suo repository (finestra **Backup su GitHub**).

<a id="what"></a>

## Cosa entra nel backup e cosa no

| Entra nel backup | Non entra nel backup |
|---|---|
| impostazioni dell'app (aspetto, lingua, memoria per Linux, controllo delle nuove versioni) | file dei progetti (hanno un backup proprio) |
| progetti: nome della cartella e collegamento al loro backup | accesso a GitHub (dopo il ripristino lo ricolleghi) |
| indirizzi e gruppi di indirizzi consentiti su internet | collegamento degli agenti, né Claude né Codex |
| server remoti, senza password | nulla del Linux dei progetti |
| modelli di progetto aggiunti (ultima versione), per i progetti il loro modello e la versione applicata | |
| nomi dei segreti dei progetti | |
| per ogni computer: il suo nome, la sua cartella dei progetti e quali progetti contiene | |
| **solo con il codice di ripristino:** password e chiavi dei server remoti, valori dei segreti dei progetti, link dei modelli e profili del browser, cifrati | |

L'app crea e gestisce da sola il repository; l'agente non vi ha accesso. Non compare tra i
repository scaricabili come progetto. Dopo ogni modifica il backup si aggiorna entro 30
secondi. Le Impostazioni mostrano «Salvato» con l'ora, «In attesa di invio» o un errore. Se
l'invio non riesce (per esempio senza internet), l'app riprova da sola dopo 1, 5 e poi ogni
30 minuti, e a ogni ulteriore modifica.

<a id="turn-on"></a>

## Attivazione

1. Collega GitHub nella finestra **Backup su GitHub**.
2. L'app propone una volta il backup delle impostazioni. Spunta **Accetto il backup delle
   impostazioni** e scegli **Attiva backup**. Puoi rimandare con il pulsante
   **Non ora** e attivare il backup più tardi in **Impostazioni → Backup delle impostazioni**.

Così entra nel backup tutto tranne password e segreti. Per quelli serve il codice di ripristino.

<a id="code"></a>

## Codice di ripristino

> **Attenzione:** chi ottiene il codice di ripristino **e** l'accesso al tuo GitHub può leggere
> le password salvate. Attiva quindi la verifica in due passaggi su GitHub e sulla tua
> e-mail.

1. In **Impostazioni → Backup delle password** scegli **Crea codice di ripristino**. Il codice ha
   25 caratteri in cinque gruppi, ad es. `7K3QD-…`.
2. Conservalo in uno o in entrambi i modi:
   - **Stampa la pagina**: l'app salva in Download una pagina con il codice
     e un codice QR e la apre nel browser per la stampa;
   - **Apri nella posta**: prepara un'e-mail con il codice da inviare a te stesso
     (oppure **Copia il testo del messaggio**, **Salva la pagina con il codice come file**).
     L'app non invia nulla da sola.
3. Reinserisci il codice nella finestra (ricopialo dalla carta o incollalo dall'e-mail)
   e scegli **Conferma**. Solo allora le password iniziano a entrare nel backup.

Il codice nasce solo sul tuo computer. NašeApka non lo conosce e non può rimandartelo.
Conservalo altrove rispetto al computer di cui fai il backup, per esempio stampato
a casa. L'app non ha nessuna password principale; il codice è l'unica chiave per le password salvate.

Quando ricopi il codice, maiuscole, spazi e trattini non contano.
Un errore in un carattere o lo scambio di due caratteri vicini viene riconosciuto e l'app ti dice
in quale gruppo si trova.

<a id="lost-or-leaked"></a>

## Codice perso o trapelato

In **Impostazioni → Backup delle password**:

- **Sostituisci il codice perso**: nasce un nuovo codice, da conservare e confermare
  come il primo. I backup successivi sono cifrati solo con il nuovo codice.
- **Il codice è trapelato**: inoltre la finestra elenca tutte le password e i segreti presenti
  in un qualsiasi backup precedente e tutti i profili del browser che ci sono mai stati. Cambia
  le password ed esci dai servizi nei profili: i backup più vecchi restano nella cronologia del
  repository e il vecchio codice li apre.

L'app cifra subito di nuovo con il nuovo codice password e profili nel backup. Gli altri tuoi
computer smettono allora di salvare password e profili e nelle Impostazioni chiedono il nuovo
codice; le altre impostazioni continuano a sincronizzarle.

<a id="restore"></a>

## Ripristino su un nuovo computer

1. Installa BoxMyBot, scegli la cartella dei progetti e collega GitHub nella finestra
   **Backup su GitHub**.
2. L'app propone **Ripristina dal backup** con l'elenco dei progetti del backup. Spunta quelli da
   scaricare su questo computer; all'inizio sono spuntati tutti.
3. Inserisci il codice di ripristino: ricopialo, incollalo o scegli **Carica immagine
   con QR** e seleziona una foto della pagina stampata. Senza codice scegli **Continua senza
   codice**.

Cosa succede:

- Vengono riprese le impostazioni condivise dell'app e i modelli di progetto. La cartella dei
  progetti resta quella che hai scelto; le impostazioni degli altri computer non vengono riprese.
- I progetti spuntati con backup su GitHub vengono scaricati. Una cartella esistente non viene
  sovrascritta. I progetti senza backup vengono collegati solo a una cartella con lo stesso nome già
  presente sul computer; gli altri sono elencati nella finestra.
- I progetti non spuntati restano nel backup. Li scarichi più tardi con **Scarica progetto dal
  backup** nell'elenco dei progetti.
- Indirizzi consentiti e server remoti dei progetti ripristinati **non valgono finché non li
  confermi** nel dettaglio del progetto (tutti insieme o quelli selezionati).
- Con il codice vengono ripristinati password, segreti e profili del browser (non collegati a nessun
  progetto; i servizi potrebbero chiedere un nuovo accesso). **Senza codice** (o con un codice errato)
  la finestra elenca le password e i segreti da reinserire a mano nel dettaglio del progetto, e i
  profili non vengono ripristinati.

Il computer ripristinato si aggiunge poi al backup come un altro computer (vedi sotto).

<a id="more"></a>

## Più computer

Il backup ha tre parti:

- **impostazioni del computer**: nome del computer, la sua cartella dei progetti, quali progetti vi
  sono scaricati e a quali progetti sono collegati i profili del browser. Le scrive solo quel
  computer; gli altri ne mostrano solo il nome e l'ora;
- **impostazioni condivise dell'app**: impostazioni dell'app, modelli e profili del browser;
- **impostazioni condivise dei progetti**: indirizzi e gruppi consentiti, server remoti, nomi e
  valori dei segreti, il collegamento al backup del progetto e il modello del progetto con la versione applicata. Un progetto scaricato su un altro computer riceve così le proposte delle versioni successive del modello. Un passaggio a una nuova versione in corso appartiene solo al computer dove è iniziato.

Le impostazioni condivise sono uguali su tutti i tuoi computer. L'app le legge all'avvio, poi ogni
minuto e prima di ogni scrittura, e le unisce voce per voce: se aggiungi un indirizzo su un computer
e un modello su un altro, restano entrambi. Quando la stessa voce cambia su due computer, vale la
modifica più recente e l'altro computer mostra un avviso, per esempio: «La voce Aspetto è stata
modificata sul computer Notebook. Il tuo valore (scuro) è stato sovrascritto.» Per password e
segreti il valore non viene mostrato. Una voce eliminata non torna con lo stato più vecchio di un
altro computer.

Un modello da un link senza il codice di ripristino viene ripristinato solo con il suo zip; la finestra chiede allora di incollare di nuovo il link.

Indirizzi consentiti e server che arrivano da un altro computer valgono subito. La sincronizzazione
non scarica né elimina mai progetti e non cambia la cartella dei progetti. Un progetto che non è su
questo computer resta nel backup, pronto da scaricare.

Quando attivi il backup su un altro computer e un backup esiste già, l'app lo usa e vi unisce le
impostazioni del computer; per le voci già presenti nel backup vale il backup. Per il backup delle
password l'app chiede il codice di ripristino **esistente** e non ne crea uno nuovo. In
**Impostazioni → Backup delle impostazioni** vedi tutti i computer che salvano nel backup e quando
l'hanno fatto l'ultima volta.

<a id="turn-off"></a>

## Disattivazione ed eliminazione del repository

In **Impostazioni → Backup delle impostazioni** scegli **Disattiva backup**. L'app smette
di fare il backup e dimentica la chiave delle password. Il repository su GitHub resta con la cronologia,
in cui le password sono ancora cifrate.

Il repository si elimina su GitHub: apri il repository `boxmybot-settings` (eventualmente
con un numero), **Settings**, in fondo **Danger zone → Delete this repository**.

Scollegare GitHub mette in pausa il backup.
