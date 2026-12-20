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
| impostazioni dell'app e cartella dei progetti | file dei progetti (hanno un backup proprio) |
| progetti: nome della cartella e collegamento al loro backup | accesso a GitHub (dopo il ripristino lo ricolleghi) |
| indirizzi e gruppi di indirizzi consentiti su internet | collegamento degli agenti, né Claude né Codex |
| server remoti, senza password | nulla del Linux dei progetti |
| modelli di progetto aggiunti e accettazione delle loro licenze | |
| nomi dei segreti dei progetti | |
| **solo con il codice di ripristino:** password e chiavi dei server remoti e valori dei segreti dei progetti, cifrati | |

L'app crea e gestisce il repository da sola, l'agente non vi ha accesso. Non compare
tra i repository da scaricare come progetto. Dopo ogni modifica il backup si
aggiorna entro 30 secondi. Se non riesce (ad es. senza internet), le Impostazioni
lo mostrano con l'ora dell'ultimo successo e l'app riprova da sola.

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
  in un qualsiasi backup precedente. Cambiali: i backup più vecchi restano nella cronologia
  del repository e il vecchio codice li apre.

I backup di altri computer (vedi sotto) restano cifrati con il vecchio codice finché
non rifai il backup da quei computer; la finestra li elenca. Dopo il cambio di codice un altro computer
smette di salvare le password e chiede il nuovo codice.

<a id="restore"></a>

## Ripristino su un nuovo computer

1. Installa BoxMyBot e collega GitHub nella finestra **Backup su GitHub**.
2. L'app propone **Ripristina dal backup**. Se ci sono più backup, scegli quale.
3. Inserisci il codice di ripristino: ricopialo, incollalo o scegli **Carica immagine
   con QR** e seleziona una foto della pagina stampata. Senza codice scegli **Continua senza
   codice**.
4. L'app propone la cartella dei progetti usata dal backup
   (**Usa questa cartella**), oppure ne scegli un'altra.

Cosa succede:

- Le impostazioni dell'app vengono riprese.
- I progetti con backup su GitHub vengono scaricati. Una cartella esistente non viene sovrascritta.
  I progetti senza backup vengono ripristinati solo se la loro cartella è sul computer;
  gli altri sono elencati nella finestra.
- Indirizzi consentiti e server remoti **non valgono finché non li confermi**
  nel dettaglio del progetto (tutti insieme o quelli selezionati).
- Con il codice vengono ripristinati password e segreti. **Senza codice** (o con un codice errato)
  la finestra elenca le password e i segreti da reinserire a mano nel dettaglio del
  progetto.
- Vengono ripristinati anche i modelli di progetto e l'accettazione delle loro licenze.

Il computer ripristinato poi fa il backup nel backup da cui è stato ripristinato.

<a id="more"></a>

## Più backup e computer

Di base c'è un solo backup, **Backup principale**, in cui fanno il backup tutti i tuoi
computer. Vale sempre lo stato del computer che ha salvato per ultimo; gli stati precedenti
restano nella cronologia del repository.

Se vuoi tenere ogni computer separato, in **Impostazioni → Backup delle impostazioni** scegli
**Crea un altro backup**, inserisci un nome (al massimo 60 caratteri, diverso dagli altri)
e scegli **Crea**. Questo computer farà poi il backup lì. Nell'elenco **Backup
in** puoi passare il computer a un altro backup.

Quando attivi il backup su un altro computer e un backup esiste già, l'app:

- con un solo backup lo usa, con più backup chiede quale;
- avvisa che in quel backup ha già salvato un altro computer e che i backup si
  sovrascriveranno; lo attiva solo dopo la conferma;
- per il backup delle password chiede il codice di ripristino **esistente**, non ne crea uno nuovo.

<a id="turn-off"></a>

## Disattivazione ed eliminazione del repository

In **Impostazioni → Backup delle impostazioni** scegli **Disattiva backup**. L'app smette
di fare il backup e dimentica la chiave delle password. Il repository su GitHub resta con la cronologia,
in cui le password sono ancora cifrate.

Il repository si elimina su GitHub: apri il repository `boxmybot-settings` (eventualmente
con un numero), **Settings**, in fondo **Danger zone → Delete this repository**.

Scollegare GitHub mette in pausa il backup.
