# Account del computer separato

BoxMyBot dà all'agente accesso solo alla cartella dei progetti ed esegue i suoi comandi
in un Linux separato. Chi vuole separare il più possibile i propri dati dall'agente può
usare BoxMyBot in un **account del computer separato**. L'agente non vedrà allora nulla
del tuo account abituale, nemmeno se l'app avesse un errore.

Nell'account abituale il lavoro è più comodo, in quello separato più sicuro. La scelta
è offerta dalla schermata iniziale al primo avvio: il pulsante **Voglio un account separato** mostra
un testo da copiare in Claude o in un altro assistente AI, che ti guiderà a
creare l'account e a installarvi BoxMyBot. Infine rimuovi BoxMyBot dall'account originale
con il pulsante **Rimuovi BoxMyBot da questo account**.

<a id="rules"></a>

## Regole per l'account separato

- **Account senza diritti di amministratore.** Crea un account normale (standard), non amministratore.
  BoxMyBot non ha bisogno dei diritti di amministratore.
- **Non accedere lì ai tuoi account.** Non collegare OneDrive, iCloud,
  Google Drive o altri archivi cloud e non accedere nel browser
  a e-mail, banca o social network. Ciò che non è nell'account, l'agente
  non lo può raggiungere.
- **Non inserire la password di amministratore senza un motivo chiaro.** Se nell'account
  separato compare una richiesta della password di amministratore e non sai esattamente perché, annullala.
  Né l'installazione né il normale lavoro con BoxMyBot ne hanno bisogno.
- **Nell'account va solo ciò su cui lavora l'agente.** Copiaci i file del progetto;
  lascia gli originali nel tuo account abituale.

<a id="setup-again"></a>

## Cosa va reimpostato nel nuovo account

Ogni account ha le proprie impostazioni. Nell'account separato quindi di nuovo:

- installi e colleghi l'app dell'agente, cioè Claude o
  ChatGPT/Codex, e vi accedi ([Collegamento con Claude e
  Codex](connecting-agents.md));
- colleghi GitHub, se vuoi fare il backup dei progetti.

<a id="windows"></a>

## Windows

**Creare l'account:** Impostazioni → Account → Altri utenti → Aggiungi account. Puoi
creare un account senza account Microsoft (opzione «Non ho le informazioni di accesso di questa persona»
e poi «Aggiungi un utente senza account Microsoft»). Lascia il tipo di account **Utente
standard**.

**Passare da un account all'altro:** menu Start → icona dell'account → nome dell'altro account.
I programmi nell'account originale continuano a girare. Torni indietro allo stesso modo.

<a id="macos"></a>

## Mac

**Creare l'account:** Impostazioni di Sistema → Utenti e gruppi → Aggiungi utente.
Lascia il tipo di account **Standard**. Non accedere a iCloud nel nuovo account.

**Passare da un account all'altro:** in Impostazioni di Sistema → Centro di Controllo attiva
**Cambio rapido utente**; poi scegli l'account dalla barra dei menu.

<a id="linux"></a>

## Linux (Ubuntu)

**Creare l'account:** Impostazioni → Sistema → Utenti → Aggiungi utente. Lascia il tipo
di account **Standard**, non Amministratore.

**Passare da un account all'altro:** menu nell'angolo in alto a destra → pulsante di spegnimento → Cambia
utente.

<a id="what-it-does-not-protect"></a>

## Cosa la separazione non protegge

L'account separato separa i file e le impostazioni dei singoli account. Non protegge:

- **cartelle condivise** accessibili a tutti gli account, per esempio Pubblica o Condivisa;
- **dischi esterni e chiavette USB**, di solito accessibili da ogni account;
- **servizi in esecuzione sul computer**, come una stampante condivisa, un database o un altro
  programma in ascolto nella rete locale;
- **file che copi tu nell'account.**
