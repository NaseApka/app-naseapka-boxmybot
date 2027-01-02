# Testi dell'app (SPEC.md §Překlady). Le chiavi sono stabili, cambia solo il testo.

language-name = Italiano

# Finestra
close = Chiudi

# Cartella dei progetti
root-title = Cartella per i tuoi progetti
root-intro = L'agente lavorerà solo con questa cartella. Ogni sua sottocartella è un progetto.
root-chosen = Cartella scelta:
root-becomes-projects = Queste sottocartelle diventeranno progetti e l'agente vi avrà accesso:
root-use = Usa questa cartella
root-choose = Scegli un'altra cartella
picker-opening = Apertura…
root-default = Usa la cartella predefinita
root-change = Cambia
root-change-note = I dati dei progetti della cartella attuale restano salvati. Se ci torni, saranno di nuovo validi.
root-cancel = Indietro
root-retry = Riprova
root-open = Apri cartella
root-open-failed = Impossibile aprire la cartella: { $reason }
root-label = Cartella dei progetti:
root-lost = La cartella dei progetti non è disponibile, ora l'agente non può lavorare con i progetti.
root-overlaps-app = Questa cartella non si può usare perché contiene anche file di BoxMyBot e l'agente potrebbe cambiarne le impostazioni. Scegli una cartella separata solo per i progetti.
root-network = Una cartella di rete non si può usare perché lì non funzionano il cestino e il monitoraggio delle modifiche. Scegli una cartella su questo computer.
root-not-folder = Questa non è una cartella. Scegli una cartella su questo computer.
root-unavailable = La cartella non è disponibile ({ $reason }). Controlla che esista e di avervi accesso.

# Progetti
projects = Progetti
projects-empty = Non c'è ancora nessun progetto. Un progetto è una sottocartella di questa cartella: creala sul computer o chiedilo all'agente.
projects-duplicate = { $path }: la cartella «{ $name }» compare due volte (cambiano solo maiuscole e minuscole)

projects-not-full-path = { $path }: al posto di «{ $name }» serve il percorso completo della cartella del progetto
project-attach-changed = Nel frattempo le cartelle sono cambiate. Scegli di nuovo la cartella.

# Informazioni sull'app
about = Informazioni
about-version = Versione { $version }
about-author = Creata da NašeApka
about-news = Novità
about-no-news = Ancora nessuna modifica
change-new = Novità
change-improvement = Miglioramento
change-change = Modifica
change-fix = Correzione

# Impostazioni
settings = Impostazioni
settings-theme = Aspetto:
theme-system = Come il sistema
theme-light = Chiaro
theme-dark = Scuro
settings-language = Lingua:
language-system = Come il sistema
settings-update-check = Controlla aggiornamenti
settings-repair = Ripara l’app…
settings-autostart = Avvia all'accesso
settings-uninstall = Disinstalla BoxMyBot

# Disinstallazione dalla finestra (Linux e macOS)
uninstall-title = Disinstalla { $app }
uninstall-text = L'app si chiuderà e verrà rimossa dal computer. Credenziali e segreti salvati vengono sempre eliminati.
uninstall-commands-run = In background girano comandi dell'agente (per esempio un server web). La disinstallazione li fermerà.
uninstall-delete-data = Elimina anche le impostazioni e Linux con tutto ciò che i progetti vi hanno salvato ({ $size })
uninstall-kept = Le cartelle dei progetti e i backup su GitHub restano.
uninstall-agents = Rimuovi tu il collegamento negli agenti: in Claude l'estensione BoxMyBot, in Codex la sezione [mcp_servers.boxmybot] nel file config.toml.
uninstall-trash = Spostare solo l'app nel cestino non elimina né i dati né le credenziali.
uninstall-confirm = Disinstalla
technical-detail = Dettaglio tecnico
uninstall-left = BoxMyBot è disinstallato, ma qualcosa è rimasto nel computer. Le cartelle dei progetti sono invariate.
uninstall-left-passwords = Non è stato possibile eliminare password e segreti salvati perché il portachiavi di sistema non è attivo o è bloccato. Eliminali nell'app Password e chiavi, il loro nome inizia con boxmybot/.
uninstall-left-passwords-macos = Non è stato possibile eliminare password e segreti salvati perché il portachiavi di sistema non è disponibile. Eliminali nell'app Accesso Portachiavi.
uninstall-left-other = Rimasto: { $item }
uninstall-failed = Disinstallazione non riuscita: { $reason }
uninstall-ok = OK
uninstall-done = { $app } è disinstallato.
uninstall-data-kept = Impostazioni e dati sono rimasti; li elimini reinstallando e disinstallando con la casella spuntata.
# Cos'altro è rimasto dopo la disinstallazione, frase propria dell'app; vuoto = niente.
uninstall-done-note = Le cartelle dei progetti sono invariate. Rimuovi il collegamento negli agenti: in Claude l'estensione BoxMyBot, in Codex la sezione [mcp_servers.boxmybot] nel file config.toml.
misplaced = BoxMyBot non si avvia così. Installalo con il comando delle istruzioni sulla pagina dell'app e avvialo dalla cartella Applicazioni.
uninstall-not-installed = L'app non è installata nella posizione abituale.

# Aggiornamenti
update-available = È disponibile la versione { $version }
update-install = Aggiorna
update-download = Scarica
update-failed = Aggiornamento non riuscito: { $reason }
update-checksum-mismatch = il checksum non corrisponde (atteso { $expected }, scaricato { $actual })
update-size-mismatch = la dimensione non corrisponde (attesa { $expected } B, scaricata { $actual } B)
update-bad-signature = la firma della release non corrisponde alla chiave di NašeApka
update-wrong-app = la descrizione della release appartiene a un'altra app ({ $app })
update-bad-package = la descrizione della release ha un pacchetto non valido { $name }
update-not-supported = su questo sistema l'app non si aggiorna da sola
update-installer-failed = impossibile avviare il programma di installazione: { $reason }
update-repair-unavailable = questa versione non si può più scaricare per questo computer
repair-title = Riparare { $app }?
repair-text = L’app scaricherà e installerà di nuovo la sua versione. Impostazioni e dati restano.
repair-confirm = Ripara
repair-failed = Riparazione non riuscita: { $reason }
repair-needs-update = Si può riparare solo la versione più recente. Aggiorna alla versione { $version }: così l’app viene anche riparata.
update-replace-failed = impossibile installare la nuova versione, resta la precedente: { $reason }

# Icona ed esecuzione in background
tray-open = Apri
tray-quit = Esci

# Menu della finestra su macOS
menu-about = Informazioni su { $app }
menu-hide = Nascondi { $app }
menu-hide-others = Nascondi altre
menu-show-all = Mostra tutte
menu-close-window = Chiudi finestra
menu-quit = Esci da { $app }
tray-error = { $app } – qualcosa non funziona
tray-stopped = { $app } – lavoro fermato
tray-stop-work = Ferma il lavoro
tray-resume = Riprendi
stop-work = Ferma il lavoro
resume-work = Riprendi
work-stopped = Il lavoro è fermo. Gli agenti non possono fare nulla e Linux è spento finché non premi Riprendi.
work-stopped-nothing = Non era in esecuzione nulla.
work-stopped-transfer = Trasferimento interrotto nel progetto { $project }: { $command } (file trasferiti: { $files }, { $size }). La destinazione può essere incompleta.
work-stopped-push = Invio interrotto nel progetto { $project }: { $command } (inviati { $size }). Il backup può essere incompleto.
work-stopped-command = Interrotto nel progetto { $project }: { $command } (in esecuzione da { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – una richiesta ti attende
notice-still-running = L'app resta attiva nell'area di notifica. La chiudi dal menu dell'icona.
notice-still-running-macos = L'app resta attiva nella barra in alto. La chiudi dal menu dell'icona.
notice-still-running-linux = L'app resta attiva in background. La chiudi con il pulsante Esci nella finestra o dal menu dell'icona, se il desktop la mostra.
window-quit = Esci
notice-window-failed = Impossibile aprire la finestra.
notice-project-request = { $request }. Consenti o rifiuta nella finestra di BoxMyBot.
project-request-open = L'agente { $client } chiede accesso al progetto { $project }
project-request-create = L'agente { $client } chiede di creare il progetto { $project }
project-request-create-template = L'agente { $client } chiede di creare il progetto { $project } dal modello { $template }
grants = Progetti consentiti
grants-empty = Nessun agente ha ancora un progetto consentito. L'agente chiede il progetto da solo e tu lo consenti qui nella finestra.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } permessi
}, consentito { $granted }, ultimo uso { $used }, scade tra { $days ->
    [one] { $days } giorno
    [many] { $days } giorni
   *[other] { $days } giorni
}
grant-revoke = Rimuovi
notice-domain-request = L'agente nel progetto { $project } chiede accesso a un indirizzo su internet. Consenti o rifiuta nella finestra di BoxMyBot.
core-lost = L'app in background ha smesso di funzionare.
core-lost-advice = Fai clic su Avvia di nuovo; se succede ancora, riavvia il computer.
core-restart = Avvia di nuovo
core-connection-failed = Connessione con l'app in background non riuscita: { $reason }
core-not-responding = L'app in esecuzione non risponde: { $reason }
previous-version-still-running = La versione precedente dell'app non si è chiusa entro un minuto. Chiudila e riavvia l'app.
core-still-running = L'app in esecuzione non si è chiusa in tempo.
core-pipe-failed = Impossibile aprire la connessione per la finestra: { $reason }
core-icon-failed = Impossibile mostrare l'icona dell'app: { $reason }
window-already-open = La finestra dell'app è già aperta.
starting-title = BoxMyBot si sta avviando…
starting-step-check-data = Controllo dei dati dell'app
starting-step-clean-up = Pulizia dopo un lavoro interrotto
starting-step-services = Avvio di Linux e del collegamento con l'agente
starting-antivirus = Il primo avvio dopo un aggiornamento può richiedere alcuni minuti perché l'antivirus controlla i nuovi file. Non deve fare nulla.
starting-slow = L’avvio richiede più tempo del solito. Non deve fare nulla.
starting-failed-title = Non è stato possibile avviare BoxMyBot
starting-failed-text = L'app ora non funziona e l'agente non può collegarsi. Chiuda la finestra e avvii di nuovo BoxMyBot.
starting-failed-detail = Dettaglio tecnico
window-failed = Impossibile aprire la finestra: { $reason }
autostart-read-failed = Impossibile verificare l'avvio all'accesso: { $reason }
autostart-write-failed = Impossibile cambiare l'avvio all'accesso: { $reason }
notifications-cleanup-failed = Impossibile eliminare la registrazione del mittente delle notifiche: { $reason }

# Riga di comando
cli-unknown-argument = Argomento sconosciuto: { $argument }
cli-no-background = Su questa piattaforma l'app non può girare in background.
cli-confirm-only = --confirm si usa solo con --quit
cli-cleanup-only = --delete-data va solo con --uninstall e --uninstall-cleanup, --report solo con --uninstall-cleanup

# File
lock-failed = Impossibile usare il lock { $path }: { $reason }
home-not-found = Impossibile trovare la cartella home dell'utente.
directory-failed = Impossibile creare la cartella { $path }: { $reason }
settings-invalid = Le impostazioni dell'app sono danneggiate, quindi non si è avviata. Correggi il file { $path } oppure eliminalo e scegli di nuovo la cartella dei progetti. Dettagli: { $reason }
settings-read-failed = Impossibile leggere le impostazioni { $path }: { $reason }
settings-write-failed = Impossibile salvare le impostazioni { $path }: { $reason }
quit-confirm-title = Uscire da { $app }?

# Segreti del progetto
secret-invalid-name = Il nome può contenere solo lettere maiuscole senza accenti, cifre e trattino basso e non può iniziare con una cifra.
secret-reserved-name = Questo nome è usato dall'app per l'ambiente. Scegline un altro.
secret-too-short = Il valore deve avere almeno 4 caratteri, uno più corto non si può nascondere in modo sicuro nell'output.
secret-too-long = Il valore è troppo lungo. Al massimo 2 560 byte (una lettera accentata ne occupa due).
secret-invalid-value = Il valore contiene un carattere non consentito.

# Server MCP locale e connettore
mcp-failed = Impossibile avviare il server MCP: { $reason }
mcp-tool-failed = Lo strumento non è riuscito per un errore nell'app.
mcp-stop-timeout = le chiamate in corso non sono terminate in tempo
connector-not-running = { $app } non è in esecuzione. Avviala e riprova.
connector-interrupted = La connessione con { $app } si è interrotta. La chiamata potrebbe essere avvenuta, verifica il risultato prima di ripetere.
connector-unsupported = Il connettore { $connector } non è utilizzabile con questa versione dell'app ({ $app }). Ricrea il collegamento seguendo le istruzioni nella finestra dell'app.
connector-session-lost = La nuova versione dell'app non continua la sessione precedente. Riavvia l'agente.

# Agenti connessi
agents = Agenti
agents-empty = Nessun agente si è ancora connesso.
agent-seen = { $name }: ultima connessione { $when }
ago-now = proprio ora
ago-minutes = { $count } min fa
ago-hours = { $count } h fa
ago-days = { $count ->
    [1] 1 giorno fa
   *[other] { $count } giorni fa
}

# Istruzioni per collegare gli agenti
agent-setup-open = Collega un agente
agent-setup-choice = Collegamento con l'agente
agent-setup-choice-text = Quale agente vuoi collegare? Puoi anche entrambi.
agent-setup-terminal = Le istruzioni valgono per l'app Claude Desktop (chat e scheda Code) e per ChatGPT/Codex. Non coprono Claude Code nel terminale.
agent-setup-title = Collegamento: { $agent }
agent-setup-next = Continua
agent-setup-back = Indietro
agent-setup-skip = Salta
agent-setup-done = Fatto
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Lavoro dell'agente sui tuoi progetti tramite BoxMyBot: file, comandi in un Linux separato e browser.
agent-setup-claude-extension = Installa l'estensione
agent-setup-claude-extension-text = L'app salva l'estensione boxmybot.mcpb in Download e te la mostra. Non aprire il file, installalo in Claude seguendo i passi qui sotto.
agent-setup-save-extension = Salva estensione
agent-setup-extension-saved = Salvato: { $path }
agent-setup-install-settings = In Claude fai clic in basso a sinistra sul tuo nome e scegli Settings.
agent-setup-install-extensions = Scegli Desktop app, poi Extensions e Advanced settings.
agent-setup-install-file = Fai clic su Install extension, in Download scegli boxmybot.mcpb e fai clic su Preview.
agent-setup-install-confirm = Fai clic su Install e conferma Install nella finestra successiva.
agent-setup-extension-not-shown = L'estensione è salvata in { $path }, ma non è stato possibile mostrarla nella cartella. ({ $reason })
agent-setup-codex-copy = Copia il blocco delle impostazioni
agent-setup-codex-copy-text = Il blocco contiene solo il collegamento con BoxMyBot; le altre opzioni del file restano come sono.
agent-setup-copy = Copia
agent-setup-copied = Copiato
agent-setup-paste = Incolla il testo nel file delle impostazioni
agent-setup-paste-text = Apri il file (crealo se manca), incolla il blocco alla fine e salva. L’app non scrive da sé nel file.
agent-setup-paste-notepad = Se Blocco note propone di creare il file, scegli Sì.
agent-setup-open-file = Apri file
agent-setup-file-missing = Il file { $path } non esiste ancora. Avvia prima l'agente, oppure crea il file in un editor di testo e incolla il testo copiato.
agent-setup-restart = Riavvia l'agente
agent-setup-restart-text = Chiudi del tutto { $agent }, anche dall'icona vicino all'orologio, e riavvialo. Poi chiedigli: «Elencami i progetti in BoxMyBot.»
agent-setup-waiting = In attesa di connessione
agent-setup-late = { $agent } non si è ancora connesso. Controlla di aver seguito tutti i passi, poi chiudi del tutto l'agente e riavvialo.
agent-setup-again = Riprova
agent-setup-connected = Collegato: { $agent }, ultima volta { $when }
agent-setup-other = Si è connesso { $agent } ({ $when }). L'app non conosce questo agente.
agent-setup-know = Da sapere
agent-setup-know-project = All'inizio della chat l'agente chiede un progetto. Consenti o rifiuti la richiesta nella finestra di BoxMyBot e puoi revocare il permesso in qualsiasi momento.
agent-setup-know-tools = L'agente può chiedere se può usare gli strumenti di BoxMyBot. Consentili.
agent-setup-know-outside = BoxMyBot controlla solo ciò che l'agente fa tramite BoxMyBot. Cos'altro può fare si imposta direttamente nell'agente.
agent-setup-know-liability = BoxMyBot non risponde delle conseguenze di ciò che consenti tu all'agente.
agent-setup-remove-claude = Rimuovi il collegamento in Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Rimuovi il collegamento cancellando la sezione [mcp_servers.boxmybot] dal file delle impostazioni.
instructions-title = Testo per le istruzioni del progetto in Claude o ChatGPT (facoltativo)
instructions-text = In questo progetto lavora tramite BoxMyBot, progetto { $project }.

request-title = L'agente chiede accesso a un indirizzo su internet
request-project = Progetto: { $project }
request-address = { $domain } · { $protocol } · porta { $port }
request-reason = Motivazione dell'agente:
request-wildcard = L'asterisco consente tutti gli indirizzi che finiscono in .{ $base }, ma non { $base } stesso.
request-risk-data = L'agente può inviare dati del progetto all'indirizzo consentito.
request-risk-ssh = Consentire il trasferimento di file via SSH permette anche di eseguire comandi su quel server, se il server lo permette.
request-risk-tcp = Con un'altra connessione TCP l'app non sa cosa viene trasferito.
request-risk-uploads = Su questi indirizzi chiunque può caricare contenuti; l'agente può scaricare qualsiasi cosa vi abbia caricato qualcuno.
request-set = L'indirizzo appartiene al gruppo { $set }: { $hosts }
request-allow = Consenti
request-deny = Rifiuta
request-allow-set = Consenti tutto il gruppo { $set }
detail-back = Torna ai progetti
detail-file-invalid = Il file projects.yaml ha un errore, vale la sua ultima versione corretta: { $reason }
detail-published = Indirizzi pubblicati
detail-published-none = L'agente non ha ancora pubblicato nessun sito.
detail-open-risk = La pagina è stata creata dall'agente; gli indirizzi consentiti non valgono per lei nel tuo browser.
detail-open = Apri
detail-unpublish = Disattiva
detail-port-occupied = La porta fissa { $port } è occupata da un altro programma. Il sito è temporaneamente su un altro indirizzo.
detail-exceptions = Indirizzi consentiti oltre l'elenco predefinito
detail-exceptions-none = Ancora nessun indirizzo consentito.
detail-from-agent = proposto dall'agente
detail-remove = Rimuovi
detail-domain-hint = per esempio example.com
detail-add = Aggiungi
detail-domain-address = Inserisci solo il dominio: { $domain }
detail-domain-ip = Non si può consentire un indirizzo numerico, inserisci un nome, per esempio example.com.
detail-domain-invalid = Dominio non valido. Inserisci un nome come example.com o *.example.com.
detail-wildcard-protocol = L'asterisco si può usare solo con i protocolli https e http.
detail-port-invalid = La porta deve essere un numero da 1 a 65535; con il protocollo tcp è obbligatoria.
detail-sets = Gruppi di indirizzi
detail-set-newer = Nuova versione del gruppo. Si aggiunge: { $added }. Si toglie: { $removed }.
detail-set-accept = Accetta la nuova versione
detail-blocked = Connessioni bloccate (spunta per consentire)
detail-blocked-none = Ancora nessuna connessione bloccata.
detail-blocked-allow = Consenti
detail-default-list = Elenco predefinito (vale per tutti i progetti)
detail-open-file = Apri il file di configurazione
reason-not-allowed = il dominio non è consentito
reason-protocol-not-allowed = il dominio è consentito solo per un altro protocollo o porta
reason-local-network = porta alla rete locale; si può consentire solo inserendo il nome esatto
reason-this-computer = l'indirizzo di questo computer non è mai raggiungibile
reason-address-without-name = connessione a un indirizzo senza nome
detail-init-git = Attiva git
detail-no-git = I file di questo progetto non sono protetti. Ciò che l'agente sovrascrive o elimina non si può recuperare in BoxMyBot. Metti nel progetto copie, non gli unici originali, e attiva il salvataggio delle versioni.
detail-secrets = Segreti
detail-secrets-warning = L'agente può ottenere questi segreti perché li ricevono i suoi comandi. Salva solo dati con permessi limitati che si possono revocare facilmente.
detail-secrets-empty = Il progetto non ha ancora nessun segreto.
detail-secrets-hint = I comandi del progetto ricevono il segreto come variabile d'ambiente con lo stesso nome. Dopo il salvataggio il valore non si vede più, si può solo sostituire o eliminare. La modifica vale per i comandi avviati dopo.
secret-name = Nome
secret-value = Valore
secret-save = Salva segreto
secret-replace = Sostituisci
secret-delete = Elimina
secrets-unavailable = L'archivio password di sistema non è disponibile, i segreti non si possono salvare né passare ai comandi.
secrets-unavailable-linux = L'archivio password di sistema non è disponibile, i segreti non si possono salvare né passare ai comandi. Sblocca il portachiavi nell'app Password e chiavi, oppure esci e rientra. Poi riapri questo progetto.
secrets-read-failed = Impossibile leggere i segreti dall'archivio password: { $reason }
detail-grants = Permessi degli agenti
detail-grants-empty = Nessun agente ha questo progetto consentito.
antivirus-blocked = Linux non si è avviato: il sistema ha bloccato una parte di BoxMyBot ({ $component }). Probabilmente l'ha bloccata l'antivirus.
installation-incomplete = Linux non si è avviato: nell'installazione di BoxMyBot manca { $component }. L'installazione è incompleta, reinstalla BoxMyBot.
antivirus-copy = Copia testo per l'AI
antivirus-copied = Il testo è negli appunti. Incollalo in Claude o in un altro assistente AI.
antivirus-unknown = il sistema non ne segnala nessuno
antivirus-sha-unknown = impossibile ricavarla, la trovi nella descrizione della release
antivirus-ai-text =
    Aiutami per favore con l'app BoxMyBot di NašeApka. Il sistema non ha avviato una sua parte, probabilmente l'ha bloccata l'antivirus.

    Parte: { $component }
    Cosa segnala il sistema: { $reason }
    Antivirus: { $antivirus }
    Cartella dell'app: { $folder }
    Versione dell'app: { $version }
    Release su GitHub: { $release }
    Impronta SHA-256 pubblicata del file: { $sha }

    Spiegami passo per passo:
    1. Come verifico che il file sul disco abbia esattamente questa impronta SHA-256 pubblicata (se il file manca, come lo ripristino reinstallando).
    2. Solo se l'impronta corrisponde: come consento nel mio antivirus solo la cartella dell'app BoxMyBot, nient'altro.
    3. Come segnalo un falso allarme al produttore dell'antivirus.
    Non voglio disattivare l'antivirus, per favore non disattivarlo nemmeno temporaneamente.
missing-title = Cartella del progetto non trovata
missing-text = La cartella del progetto { $project } è sparita. BoxMyBot non ha eliminato nulla e ha fermato il lavoro degli agenti sul progetto.
missing-path = Posizione originale: { $path }
missing-attach = Collega a «{ $folder }»
missing-attach-other = Scegli un'altra cartella…
missing-no-free = Nella cartella principale non c'è nessuna cartella senza dati propri.
missing-deleted = Ho eliminato la cartella – elimina i dati
missing-still-gone = Nel percorso originale la cartella non c'è ancora. Rimettila lì o scegli un'altra opzione.
missing-will-return = Rimetterò la cartella al suo posto
missing-cancel-hint = Annulla = deciderò dopo, l'avviso comparirà di nuovo.
missing-delete-confirm = Eliminare definitivamente i dati del progetto { $project }? Verranno eliminati impostazioni e permessi in BoxMyBot e la home e l'utente del progetto in Linux. Il backup su GitHub resta.
missing-delete-yes = Sì, elimina i dati
missing-delete-back = Indietro
missing-row = { $project } – cartella non trovata
missing-delete-data = Elimina dati
linux-disk-size = Il disco di Linux occupa { $size } sul computer.
detail-home-size = Spazio in Linux: la home del progetto occupa { $size } (rilevato { $when }).

# Diagnostica
diag-title = Verifica che tutto funzioni
diag-open = Verifica che tutto funzioni
diag-progress = Passo { $step } di { $count }
diag-waiting = in attesa
diag-again = Avvia di nuovo
diag-running = in corso…
diag-ok = ok
diag-done-ok = Tutto funziona.
diag-done-ok-not-installed = Tutto funziona. I componenti non installati non sono stati controllati; il passaggio spiega perché.
diag-done-partial = Tutto l'essenziale funziona, { $count ->
    [one] 1 passo non è stato verificato
    [many] { $count } passi non sono stati verificati
   *[other] { $count } passi non sono stati verificati
}. Il motivo è indicato al passo; avvia di nuovo la verifica.
diag-done-failed = Alcuni passi non sono riusciti. Per ognuno è indicato cosa fare.
diag-copy-ai = Copia testo per l'AI
diag-open-page = Apri la pagina di prova
diag-skipped = saltato perché il passo «{ $step }» non è riuscito
diag-step-linux = Linux
diag-step-files = File
diag-step-command = Comando
diag-step-web = Server web
diag-step-internet = Internet
diag-step-allowed = Dominio consentito
diag-step-denied = Dominio non consentito
diag-step-browser = Browser normale
diag-step-agent = Agente
diag-advice-linux = Linux in BoxMyBot non si è avviato. Riavvia il computer e avvia di nuovo la verifica; se succede ancora, copia il testo per l'AI.
diag-advice-files = Linux non vede correttamente i file. Avvia di nuovo la verifica; se succede ancora, copia il testo per l'AI.
diag-advice-command = Il comando in Linux non ha dato il risultato atteso. Avvia di nuovo la verifica; se succede ancora, copia il testo per l'AI.
diag-advice-web = Il server web in Linux non si apre su questo computer. Controlla che un altro programma non blocchi gli indirizzi locali e avvia di nuovo la verifica.
diag-advice-built-in-browser = Il server web funziona, ma il browser integrato di BoxMyBot non si è avviato o non ha mostrato la pagina, quindi l'agente non vedrà l'aspetto delle pagine. Usa Copia testo per l'AI e fatti consigliare.
diag-advice-internet = Il computer non è connesso a internet. Controlla Wi-Fi o cavo e avvia di nuovo la verifica.
diag-advice-allowed = Internet funziona, ma l'app ha bloccato la connessione da Linux. Copia il testo per l'AI e invialo all'assistenza.
diag-advice-denied = L'app ha lasciato passare una connessione verso un indirizzo non consentito. Ferma il lavoro degli agenti e contatta l'assistenza.
diag-advice-browser = La pagina di prova non ha risposto dal browser. Fai clic su Apri la pagina di prova e lasciala caricare.
diag-browser-waiting = Fai clic su Apri la pagina di prova; in attesa del browser.
diag-browser-not-clicked = non verificato: nessuno ha fatto clic su Apri la pagina di prova o la pagina non ha risposto entro 30 s
diag-advice-agent = non ancora collegato – collega Claude o Codex a BoxMyBot e avvia di nuovo la verifica
diag-work-stopped = Il lavoro è fermo, avvierai la verifica dopo aver premuto Riprendi.
diag-test-url = Apri nel browser la pagina di prova (attesa 60 s): { $url }

# Server remoti
remote-empty = Il progetto non ha nessun server remoto. L'agente può proporne uno, oppure aggiungilo tu.
remote-add = Aggiungi server
remote-edit = Modifica
remote-delete = Elimina
remote-test = Prova la connessione
remote-testing = Provo la connessione…
remote-test-ok = La connessione funziona.
remote-waiting = in attesa di conferma
remote-confirmed = confermato
remote-no-secret = manca password o chiave
remote-name = Nome
remote-protocol = Protocollo
remote-host = Server
remote-port = Porta
remote-user = Utente
remote-auth = Accesso
remote-auth-password = Password
remote-auth-key = Chiave
remote-password = Password
remote-password-keep = La password è salvata; compila solo per cambiarla.
remote-dir = Cartella sul server
remote-permission = L'agente può
remote-perm-read = solo leggere
remote-perm-write = leggere, caricare ed eliminare
remote-write-warning = La scrittura significa che l’agente può caricare, sovrascrivere ed eliminare file sul server. La sincronizzazione di una cartella elimina sul server anche i file che non sono nel progetto, indipendentemente da chi li ha creati.
remote-host-keys = Inserisci a mano le impronte del server (SHA256:… o righe known_hosts)
remote-host-keys-later = BoxMyBot ti mostrerà l'impronta del server da confermare alla prima connessione.
remote-dir-hint = L'agente non può uscire da questa cartella.
remote-error-name = Inserisci un nome, al massimo 60 caratteri.
remote-error-host = Inserisci l'indirizzo del server, ad es. ftp.example.cz, senza percorso né spazi.
remote-error-user = Inserisci l'utente.
remote-error-dir = Inserisci il percorso completo che inizia con una barra, ad es. /www, senza «..».
remote-error-host-keys = Le impronte non sono nel formato corretto. Ogni riga deve essere SHA256:… o una riga known_hosts.
remote-new-key = Crea chiave
remote-public-key = Inserisci la chiave pubblica sul server (in ~/.ssh/authorized_keys):
remote-copy = Copia
remote-save = Salva e conferma
remote-cancel = Annulla
remote-trust = Conferma l'impronta { $fingerprint }
remote-advice-unreachable = Il server non è raggiungibile. Controlla indirizzo e porta.
remote-advice-host-key = Il server si è presentato con un'impronta sconosciuta. Verifica l'impronta con il fornitore del server e confermala.
remote-advice-host-key-changed = L'impronta del server è cambiata! Verifica con il fornitore che il cambio sia corretto e solo dopo confermala.
remote-advice-certificate = Il server non ha un certificato valido per questo indirizzo. L'app non trasferisce su connessioni non cifrate.
remote-advice-login = Accesso non riuscito. Controlla nome e password; con la chiave, inserisci la chiave pubblica sul server.
remote-advice-missing-dir = La cartella sul server non esiste. Controlla il percorso.
remote-advice-permission = Mancano i permessi per la cartella. Verificali con il fornitore.
remote-advice-other = Connessione non riuscita. Il motivo è indicato sotto il consiglio.

# Modelli
templates-title = Modelli di progetto
templates-empty = Non è ancora stato aggiunto nessun modello. Un modello è un file zip dell'autore di un corso o di un collega.
templates-add = Aggiungi modello…
templates-drop-hint = Puoi anche trascinare il file del modello nella finestra.
templates-remove = Rimuovi
templates-new-project = Nuovo progetto da modello
templates-new-name = Nome della cartella
templates-choose = Scegli un modello
templates-create = Crea progetto
templates-refused = Impossibile aggiungere il modello. { $reason }
template-new-version-refused = Impossibile caricare la nuova versione: { $reason }
template-bad-zip = Il file non è uno zip valido o è danneggiato. Scaricalo di nuovo.
template-too-big = Il modello supera 50 MB.
template-outside = Il modello contiene un file fuori dalla sua cartella ({ $name }). Un modello così non si può aggiungere in sicurezza, chiedi all'autore di correggerlo.
template-link = Il modello contiene un collegamento a un altro file ({ $name }), i collegamenti nei modelli non sono consentiti.
template-file-too-big = Il file { $name } nel modello supera 100 MB.
template-unpacked-too-big = Il modello estratto supera 1 GB.
template-git = Il modello contiene la cartella .git, che non deve esserci. Chiedi all'autore di correggerlo.
template-gone = Il modello { $template } non è più aggiunto, quindi non si può creare il progetto da esso.
templates-protected = Questi file possono eseguire comandi sul computer da soli. Spunta solo quelli di cui ti fidi; gli altri non verranno creati nel progetto:
templates-add-confirm = Aggiungi modello

# Eliminazione e ripristino
delete-project = Elimina progetto
delete-project-title = Eliminare il progetto { $name }?
delete-project-text = La cartella del progetto andrà nel cestino di sistema, da cui puoi ripristinarla (la cartella ripristinata è un nuovo progetto).
    Verranno eliminati definitivamente: home in Linux, segreti, indirizzi consentiti e connessioni bloccate, server remoti con password e chiavi, impostazioni e porte.
    Il repository su GitHub resta.
delete-project-confirm = Elimina progetto
delete-project-trash-failed = Impossibile spostare la cartella nel cestino, non è stato eliminato nulla: { $reason }
delete-project-done = Il progetto è eliminato, la cartella è nel cestino.
delete-project-unpushed = Le ultime modifiche del progetto non hanno ancora un backup su GitHub. Dopo l'eliminazione resteranno solo nella cartella nel cestino.
delete-project-maybe-unpushed = Le ultime modifiche del progetto forse non hanno ancora un backup su GitHub. Dopo l'eliminazione resteranno solo nella cartella nel cestino.
reset-env = Ripristina ambiente
reset-env-title = Ripristinare l'ambiente del progetto { $name }?
reset-env-text = Verrà eliminata la home del progetto in Linux: ambiente Python, strumenti installati del progetto e file temporanei. I comandi in esecuzione e i server pubblicati del progetto verranno fermati. La cartella del progetto sul computer resta invariata.
reset-env-confirm = Ripristina ambiente
reset-env-done = L'ambiente del progetto è ripristinato; l'agente lo ripreparerà al prossimo lavoro.
cancel = Annulla
diag-test-page = BoxMyBot: la pagina di prova funziona, puoi chiudere la finestra.

# Schermata iniziale
welcome-title = Ti diamo il benvenuto in BoxMyBot
welcome-text = BoxMyBot dà a un agente IA accesso solo alla cartella dei progetti ed esegue i suoi comandi in un Linux separato. L’agente può così lavorare da solo senza raggiungere gli altri tuoi file o il resto del computer.
welcome-license = Continuando accetti la licenza dell'app. L'app è fornita così com'è, senza garanzia.
welcome-license-show = Mostra licenza
welcome-license-title = Licenza
welcome-license-failed = Impossibile mostrare la licenza: il suo file manca nell'installazione o non è leggibile. Senza di esso l'app non è completa. Reinstalla BoxMyBot.
welcome-continue = Continua
# Stato del lavoro sul progetto
activity-idle = L'agente non sta lavorando
activity-working = Sta lavorando { $client }
activity-last = { $client } ultima volta { $ago }
activity-linux-running = Linux è attivo
activity-linux-starting = Linux si sta avviando
activity-linux-unused = Linux è attivo, questo progetto non lo usa ancora
activity-linux-work-stopped = Linux è spento, il lavoro è fermo
activity-linux-stopped = Linux è spento, si avvierà alla prossima richiesta dell'agente
activity-background = Comandi in background: { $count }
activity-connected = Agenti connessi: { $count }

# Linux nella finestra
tray-stop-linux = Spegni Linux
settings-memory = Memoria per Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = Più memoria aiuta i comandi pesanti. Ha effetto al prossimo avvio di Linux. Si offre al massimo metà della memoria del computer.
linux-title = Linux
linux-stop = Spegni Linux
linux-stop-title = Spegnere Linux?
linux-stop-text = In background girano comandi dell'agente (per esempio un server web). Spegnendo Linux si fermeranno e gli indirizzi pubblicati smetteranno di funzionare. La prossima richiesta dell'agente riavvierà Linux.
linux-stop-confirm = Spegni Linux
quit-title = Uscire da BoxMyBot?
quit-text = In background girano comandi dell'agente (per esempio un server web). Uscendo da BoxMyBot si fermeranno e gli indirizzi pubblicati smetteranno di funzionare.
quit-confirm = Esci
secret-saving = Salvataggio…
secret-save-failed = Non è stato possibile salvare o eliminare il segreto { $name }. { $reason } Codice di errore: { $code }
secret-deleting = Eliminazione…
secret-delete-title = Eliminare il segreto?
secret-delete-text = Eliminare il segreto { $name }? Il valore non si potrà recuperare, l'app non lo ha da nessun'altra parte.

## Backup su GitHub (features/github/backup.md)
github-open = Backup su GitHub
github-title = Backup su GitHub
github-intro = Puoi fare il backup dei progetti in repository privati su GitHub, con tutti gli stati salvati e le versioni. Prima collega il tuo account GitHub. Accedi nel browser; BoxMyBot non vedrà la password di GitHub.
github-no-account = Non hai ancora un account GitHub?
github-signup = Crea un account gratis
github-connect = Collega GitHub
github-starting = Preparo l'accesso…
github-code-intro = Sulla pagina di GitHub inserisci questo codice e conferma l'accesso per BoxMyBot:
github-copy-open = Copia il codice e apri GitHub
github-copied = Il codice è negli appunti, incollalo nella pagina.
github-waiting = In attesa della conferma su GitHub…
github-denied = L'accesso su GitHub non è stato consentito. Puoi riprovare.
github-expired = Il codice è scaduto prima che confermassi l'accesso. Riprova.
github-try-again = Riprova
github-connected = Account GitHub collegato: { $login }
github-connected-hint = Attivi il backup nel dettaglio del progetto.
github-disconnect = Scollega GitHub
github-disconnect-confirm = Dopo lo scollegamento i progetti non verranno più inviati a GitHub. Né i progetti né i repository su GitHub verranno eliminati.
github-back = Indietro
github-disconnected = GitHub è scollegato. Puoi revocare l'accesso anche direttamente su GitHub:
github-revoke = Apri le autorizzazioni delle app su GitHub

# Backup del progetto su GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Backup su GitHub
backup-last = Ultimo backup: { $when }
backup-never = Il backup è attivo, non è ancora stato inviato nulla.
backup-repository = Repository: { $repository }
backup-turn-on = Attiva backup
backup-turn-off = Disattiva backup
backup-off = Il backup è disattivato. L'agente non lo riattiverà da solo. Repository: { $repository }
backup-connect-first = Potrai attivare il backup dopo aver collegato GitHub nella finestra Backup su GitHub.
backup-not-connected = GitHub non è collegato, le modifiche non vengono inviate. Collegalo nella finestra Backup su GitHub.
backup-unpushed = Le ultime modifiche forse non hanno ancora un backup. Chiedi all'agente di salvarle e inviarle.
backup-copy-message = Copia il messaggio per l'agente
backup-agent-message = Nel progetto «{ $name }» salva per favore lo stato attuale e invialo al backup su GitHub.
backup-confirm-title = Attivare il backup del progetto { $name }?
backup-confirm-text = Il progetto ha già un suo git. Su GitHub verrà inviata tutta la cronologia, compresi i file già eliminati dal progetto. I collegamenti e i rami esistenti non cambiano.
backup-reading = Cerco i repository del progetto su GitHub…
backup-where = Dove fare il backup:
backup-new-repository = In un nuovo repository privato
backup-new-only = Il backup andrà in un nuovo repository privato.
backup-failed = Impossibile attivare o disattivare il backup: { $reason }
backup-request-title = L'agente chiede il backup del progetto
backup-request-text = L'agente vuole attivare il backup del progetto { $project } su GitHub. Il progetto ha un suo git, quindi decidi tu.
backup-request-open = Apri e decidi
notice-backup-request = L'agente chiede il backup del progetto { $project } su GitHub.
withheld-intro = L'app non ha scritto questi file da GitHub nella cartella. I programmi sul computer possono eseguire comandi in base a essi. Aggiungili solo se li capisci.
withheld-show = Mostra
withheld-title = File { $path } da GitHub
withheld-warning = I programmi sul computer (editor, agente) possono eseguire comandi da soli in base a questo file. Aggiungilo solo se ne capisci il contenuto e sei d'accordo.
withheld-add = Aggiungi il file al progetto
withheld-read-failed = Impossibile leggere il file: { $reason }
withheld-binary = File binario, { $size } byte. Il contenuto non si può mostrare.
withheld-failed = Impossibile aggiungere il file: { $reason }
download-open = Scarica progetti da GitHub
download-title = Scarica progetti da GitHub
download-intro = Scegli i repository. Ognuno verrà scaricato in una nuova cartella nella cartella dei progetti, con tutta la cronologia e il backup attivo. Le cartelle esistenti non cambiano.
download-reading = Carico i repository da GitHub…
download-read-failed = Impossibile caricare i repository: { $reason }
download-search = Cerca:
download-none = Nell'account non ci sono repository.
download-start = Scarica selezionati ({ $count })
download-progress = Download dei progetti
download-waiting = { $repository }: in attesa
download-running = { $repository }: download in corso…
download-done = { $repository }: scaricato
download-exists = { $repository }: saltato, esiste già una cartella con questo nome
download-failed = { $repository }: non riuscito ({ $reason })
github-token-missing = GitHub non è collegato. Ricollegalo nella finestra Backup su GitHub.
backup-missing = Il progetto non ha il backup attivo.

# Backup delle impostazioni (backup/R1, backup/R6, backup/R7)
settings-backup-title = Backup delle impostazioni
settings-backup-connect = Potrai attivare il backup delle impostazioni dopo aver collegato GitHub nella finestra Backup su GitHub.
settings-backup-working = Lavoro con GitHub…
settings-backup-off = Il backup delle impostazioni è disattivato.
settings-backup-what = L'app crea un repository privato sul tuo GitHub e vi salva l'elenco dei progetti, le eccezioni di rete e i server remoti. Password e segreti vengono salvati solo cifrati con il codice di ripristino, quando lo crei.
settings-backup-turn-on = Attiva backup
settings-backup-not-now = Non ora
settings-backup-on = Il backup delle impostazioni è attivo.
settings-backup-failed = Impossibile aggiornare il backup delle impostazioni. L'app riproverà da sola.
settings-backup-unreachable = GitHub non è raggiungibile. Controlla la connessione a internet e riprova.
settings-backup-action-failed = Non è stato possibile completare l'azione. Riprova.
settings-backup-gone = Il repository con il backup su GitHub non c'è più. L'app non lo ricreerà senza di te; disattiva e riattiva il backup.
settings-backup-retry = Riprova
settings-backup-turn-off = Disattiva backup delle impostazioni
settings-backup-off-text = Il backup verrà disattivato. Il repository su GitHub resta con la sua cronologia; puoi eliminarlo su GitHub nelle sue impostazioni (Settings → Danger zone).
# Ripristino dal backup (backup/R5)
settings-backup-offer = Hai collegato GitHub. Fare il backup delle impostazioni?
settings-backup-consent = Accetto il backup delle impostazioni
restore-title = Ripristina dal backup
restore-start = Ripristina dal backup
restore-done = Ripristino dal backup completato.
restore-templates = Modelli ripristinati: { $count }
restore-downloads = Progetti con backup in download: { $count }. L'avanzamento è visibile sopra.
restore-missing = Questi progetti non hanno backup e la loro cartella non è sul computer, quindi non sono stati ripristinati:
restore-without-code = Senza codice di ripristino password e segreti non sono stati ripristinati. Inseriscili di nuovo nel dettaglio del progetto:
restore-secret = { $name } (progetto { $project })
restore-offers-hint = Indirizzi consentiti e server remoti del backup valgono quando li confermi nel dettaglio del progetto.
restore-close = Fatto
restore-offer-title = Permessi dal backup
restore-offer-text = Il backup contiene indirizzi consentiti e server remoti di questo progetto. Valgono quando li confermi.
restore-offer-domains = Indirizzi consentiti
restore-offer-set = gruppo { $set }
restore-offer-servers = Server remoti
restore-offer-all = Conferma tutto
restore-offer-picked = Conferma selezionati

# Modifiche e versioni nel dettaglio (github/R14, github/R15, github/R16)
changes-title = Modifiche e versioni
changes-no-git = Modifiche e versioni si salvano solo nei progetti con git.
changes-init-git = Attiva versioni
changes-unknown = Lo stato delle modifiche comparirà quando Linux sarà attivo. Linux non si avvia solo per mostrarlo.
changes-stale = Ultimo stato noto ({ $when }); ora Linux non è attivo.
changes-error = Operazione non riuscita: { $reason }
changes-unusual = Git è in uno stato insolito: { $reason }
changes-current = Modifica in corso
changes-current-line = { $name } · creata { $date } · stati salvati: { $states }
changes-none = Nessuna modifica in corso.
changes-accept = Accetta
changes-postpone = Rimanda
changes-discard = Scarta
changes-conflict = Impossibile accettare la modifica per un conflitto. Il ramo principale non è cambiato. Il conflitto è nei file:
changes-conflict-message = Nel progetto «{ $name }» non si può accettare la modifica «{ $change }» per un conflitto. Risolvi per favore il conflitto, salva lo stato e accetta di nuovo la modifica.
changes-postponed = Modifiche rimandate
changes-postponed-line = { $name } · rimandata, creata { $date }
changes-resume = Riprendi
changes-versions = Versioni
changes-no-versions = Ancora nessuna versione.
changes-version-line = Versione { $number } · { $date }
changes-unversioned = Nel ramo principale ci sono modifiche accettate senza versione.
changes-create-version = Crea versione
changes-files = File del progetto
changes-restore = Torna a uno stato precedente
changes-restore-hint = Riporta i file a uno stato salvato della modifica in corso, a una modifica accettata o a una versione. Lo stato attuale viene prima salvato, quindi non si perde nulla.
changes-kind-saved = stato salvato
changes-kind-accepted = modifica accettata
changes-kind-version = versione
changes-discard-title = Scartare la modifica?
changes-discard-text = La modifica sparirà dall'elenco. I suoi stati salvati restano nella cronologia di git, quindi si possono ritrovare.
changes-restore-title = Riportare i file a uno stato precedente?
changes-restore-text = Lo stato attuale viene prima salvato. I file in .gitignore e i file protetti non cambiano.
changes-confirm = Continua
backup-unpushed-sure = Le ultime modifiche non hanno ancora un backup. Chiedi all'agente di salvarle e inviarle.

# Codice di ripristino (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – codice di ripristino del backup
code-page-why = Con questo codice ripristini password e segreti salvati su un nuovo computer. Senza codice non si possono ripristinare; NašeApka non lo conosce e non può rimandartelo.
code-page-how-title = Come ripristinare
code-page-how = Sul nuovo computer installa BoxMyBot, collega GitHub nella finestra Backup su GitHub e scegli Ripristina dal backup. Quando l'app chiede il codice, ricopialo, incollalo o carica un'immagine con questo QR.
code-page-keep = Conserva il codice altrove rispetto a questo computer, per esempio stampato a casa. Chi ottiene il codice e l'accesso al tuo GitHub può leggere le password salvate.
code-mail-body = Codice di ripristino del backup di BoxMyBot: { $code }
    Con questo codice ripristini le password salvate su un nuovo computer: in BoxMyBot collega GitHub, scegli Ripristina dal backup e inserisci il codice. Senza codice le password non si possono ripristinare.
restore-code = Inserisci il codice di ripristino (ricopialo, incollalo dall'e-mail o carica un'immagine con il QR):
restore-code-picture = Carica immagine con QR
restore-code-picture-failed = Nell'immagine non è stato trovato il codice di ripristino. Prova con una foto più nitida o ricopia il codice.
restore-without-code-button = Continua senza codice
restore-secrets-done = Password e segreti ripristinati: { $count }
code-typo-group = Nel codice c'è un errore di battitura, probabilmente nel gruppo { $group }.
code-bad-character = Il carattere «{ $character }» non può stare nel codice di ripristino.
code-typo = Il codice ha una lunghezza diversa o contiene più errori. Controllalo tutto.
code-not-this = Il codice è scritto correttamente, ma non appartiene a questo backup. Hai un codice più recente?
code-none = Il backup non ha ancora un codice di ripristino.

# Backup delle password (backup/R2, backup/R3, backup/R4)
passwords-title = Backup delle password
passwords-off = Password e segreti non vengono ancora salvati nel backup. Attivi il backup delle password con il codice di ripristino.
passwords-warning = Chi ottiene il codice di ripristino e l'accesso al tuo GitHub può leggere le password salvate. Consigliamo di attivare la verifica in due passaggi su GitHub e sull'e-mail.
passwords-create = Crea codice di ripristino
passwords-existing = Il backup ha già un codice di ripristino da un altro computer. Inseriscilo, non se ne crea uno nuovo:
passwords-code-intro = Codice di ripristino per recuperare le password. Conservalo, puoi usare entrambi i modi:
passwords-print = Stampa la pagina
passwords-mail = Apri nella posta
passwords-copy = Copia il testo del messaggio
passwords-save = Salva la pagina con il codice come file
passwords-no-sending = L'app non invia e-mail da sola. Invia il messaggio dal programma di posta.
passwords-saved = La pagina con il codice è salvata: { $path }
passwords-type-back = Inserisci il codice dall'e-mail o dalla carta:
passwords-confirm = Conferma
passwords-wrong = Il codice non corrisponde. Controlla di non aver sbagliato qualche carattere. Il backup delle password non è ancora attivo.
passwords-on = Password e segreti vengono salvati cifrati con il codice di ripristino.
passwords-replace = Sostituisci il codice perso
passwords-leak = Il codice è trapelato
passwords-code-new = Il codice corrisponde. Il backup delle password è attivo con il nuovo codice; il vecchio codice non apre i nuovi backup.
passwords-code-first = Il codice corrisponde. Il backup delle password è attivo.
passwords-leaked = I backup precedenti restano nella cronologia del repository. Cambia quindi queste password:
vault-keyring = Il portachiavi di sistema è bloccato, non è in esecuzione o manca un portachiavi predefinito, quindi le password non possono essere salvate né lette. Sbloccalo nell'app Password e chiavi, oppure creane uno nuovo e impostalo come predefinito; poi riprova.
vault-unreadable = Impossibile leggere password e segreti salvati (manca la chiave nel Portachiavi o il file è danneggiato). In Impostazioni puoi eliminarli e inserirli di nuovo.
vault-delete = Elimina password e segreti salvati
linux-slow = Linux gira in una modalità software più lenta perché l'app non ha accesso alla virtualizzazione del processore (/dev/kvm). I comandi dell'agente funzionano allo stesso modo, solo più lentamente.
linux-slow-understood = Ho capito

# Registri di attività
logs-title = Registri
logs-text = I registri restano su questo computer. Non vengono inviati da nessuna parte e quelli vecchi si eliminano da soli.
logs-preview = Vedi il contenuto
logs-preview-title = Contenuto dei registri
logs-contains = I registri non contengono password, contenuto dei file né output dei comandi. Contengono orari, nomi dei programmi avviati, indirizzi dei server remoti e domini.
logs-save = Salva su file
logs-saved = Il file è salvato. Puoi passarlo all'assistenza o alla tua AI.
logs-disk-full = Non c'è abbastanza spazio sul disco. Libera spazio e riprova.
logs-save-failed = Impossibile salvare il file. Scegli un'altra posizione e riprova. ({ $reason })
logs-read-failed = Impossibile leggere i registri. Riprova. ({ $reason })
logs-file-type = Registri BoxMyBot (*.jsonl)
logs-try-again = Riprova

# Parti dell'app non funzionanti
problem-core-crashed = L'ultima volta BoxMyBot si è chiuso inaspettatamente. I comandi in corso dell'agente si sono interrotti, ora funziona di nuovo. Se succede ancora, avvia la diagnostica.
problem-window-crashed = La finestra di BoxMyBot si è chiusa inaspettatamente. L'agente potrebbe aver continuato a lavorare. Se succede ancora, avvia la diagnostica.
problem-linux-crashed = Linux si è chiuso inaspettatamente e i comandi dell'agente si sono interrotti. Si riavvierà alla prossima richiesta dell'agente. Se succede ancora, avvia la diagnostica.
problem-linux-not-responding = Linux non risponde da due minuti, i comandi dell'agente probabilmente sono bloccati. Attendi un po' o spegni Linux; si riavvierà alla prossima richiesta dell'agente.
problem-browser-crashed = Il browser integrato si è chiuso inaspettatamente, quindi l'agente non ha ricevuto lo screenshot della pagina. Può riprovare. Se succede ancora, avvia la diagnostica.
problem-browser-out-of-memory = Linux ha chiuso il browser integrato per mancanza di memoria. Il browser ha bisogno di almeno 1024 MB di memoria per Linux; aumentala nelle Impostazioni (Linux si riavvia).
problem-open-settings = Apri Impostazioni
problem-repeated = In BoxMyBot si ripete lo stesso errore e qualche parte probabilmente non funziona. La diagnostica mostrerà cosa fare.
repaired-system-disk = La parte di sistema di Linux era danneggiata, quindi l’ho ricreata. I tuoi progetti e le cartelle home sono rimasti invariati. I componenti aggiuntivi si stanno reinstallando; i pacchetti chiesti dall’agente, l’agente li chiederà di nuovo.
repaired-system-swap = La sostituzione della parte di sistema di Linux è stata interrotta. L’ho ricreata; progetti e cartelle home sono rimasti invariati e i componenti aggiuntivi si stanno reinstallando.
repaired-addon-install = L’installazione di un componente aggiuntivo è stata interrotta. Ho annullato le modifiche incomplete; puoi installare di nuovo il componente.
repaired-addon-uninstall = La disinstallazione di un componente aggiuntivo è stata interrotta. Ho annullato le modifiche incomplete; il componente resta installato.
repaired-install-package = L’installazione di un pacchetto per l’agente è stata interrotta. Ho annullato le modifiche incomplete; l’agente può chiedere di nuovo il pacchetto.
repaired-app-install = L’installazione di BoxMyBot è stata interrotta. Il programma è rimasto in una versione completa e continua a funzionare.
problem-system-repair-failed = La parte di sistema di Linux è danneggiata e ricrearla non è servito. Avvia la diagnostica e prova Ripara.
problem-diagnostics = Avvia diagnostica

# Add-ons (features/app/addons.md)
addon-browser-name = Browser
addon-browser-description = Chromium in Linux, in cui l’agente cattura una pagina del progetto e ne trova gli errori. Occupa circa 750 MB.
addon-request = L’agente { $client } nel progetto { $project } ha bisogno del componente { $addon }
notice-addon-request = { $request }. Installalo o rifiuta nella finestra di BoxMyBot.
addon-install = Installa
addon-deny = Rifiuta
addon-uninstall = Disinstalla
addon-retry = Riprova
addon-install-again = Installa di nuovo
addon-interrupted-turned-off = L'installazione è stata interrotta dallo spegnimento di Linux.
addon-interrupted-restarted = L'installazione è stata interrotta da un riavvio di Linux.
addon-interrupted-stopped-work = L'installazione è stata interrotta dall'interruzione del lavoro.
addon-interrupted-app-ended = L'installazione è stata interrotta dalla chiusura dell'app.
addon-interrupted-crashed = L'installazione è stata interrotta da una chiusura imprevista di Linux.
addon-stop-interrupts = È in corso l'installazione del componente { $addon }. Lo spegnimento la interrompe e il componente resta non installato.
addon-installing-wait = Ci sto lavorando. Attendi un momento; l’agente aspetta che il componente sia pronto.
addon-done = Fatto
addon-stopped = Il lavoro è fermo; i componenti si potranno cambiare dopo Riprendi.
addon-state-not-installed = non installato
addon-state-installing = installazione in corso
addon-state-uninstalling = disinstallazione in corso
addon-state-installed = installato
addon-state-installed-size = installato, occupa { $size }
addon-state-failed = non riuscito
addon-state-waiting = in attesa del termine dell'installazione di { $addon }
addon-uninstall-failed = La disinstallazione non è riuscita: { $reason }
addon-uninstall-failed-disk-full = Non c'è abbastanza spazio sul disco.
addon-uninstall-failed-other = Il sistema dei pacchetti ha rifiutato la disinstallazione.
addon-failed-no-internet = L’installazione non è riuscita: il computer non è connesso a internet. Riprova quando sei online.
addon-failed-repository-error = L’installazione non è riuscita: il repository Debian non ha fornito i pacchetti. Riprova più tardi.
addon-failed-disk-full = L’installazione non è riuscita: non c’è abbastanza spazio sul disco. Libera spazio e riprova.
addon-failed-check-failed = Il componente è stato installato ma non funzionava, quindi è stato rimosso. Riprova.
settings-addons = Componenti aggiuntivi
diag-browser-not-installed = saltato – il componente Browser non è installato; installalo nelle Impostazioni solo se ti serve
diag-addon-installing = Il componente { $addon } si sta installando proprio ora; al termine esegui di nuovo il controllo.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux funziona con la virtualizzazione veloce.
acceleration-slow = Linux funziona nella modalità software lenta.
acceleration-slow-off = Linux funzionerà nella modalità software lenta.
acceleration-fast-off = Linux funzionerà con la virtualizzazione veloce.
acceleration-enable = Accelera
acceleration-offer = Linux può funzionare molto più velocemente con la funzionalità Windows Hypervisor Platform. Windows chiede i diritti di amministratore e dopo serve un riavvio del computer, che pianifichi tu.
acceleration-enabling = Attivazione dell’accelerazione; conferma la richiesta di Windows dei diritti di amministratore.
acceleration-restart = L’accelerazione parte dopo il riavvio di Windows. Fino ad allora Linux funziona in modalità lenta.
acceleration-firmware-off = La virtualizzazione è disattivata nelle impostazioni BIOS/UEFI del computer. Attivala lì; senza, Linux è più lento.
acceleration-failed = Non è stato possibile attivare l’accelerazione ({ $reason }). Linux resta in modalità lenta.
acceleration-refused = Windows non ha ricevuto il consenso dell'amministratore, l'accelerazione non è stata attivata. Linux funzionerà in modalità lenta; puoi attivarla più tardi nelle Impostazioni.
acceleration-unusable = Windows Hypervisor Platform è attiva, ma Linux non ha potuto usarla perché non si è avviato con essa. Linux funziona quindi in modalità lenta.
acceleration-on = Windows Hypervisor Platform è attiva.
settings-acceleration = Accelerazione di Linux
acceleration-turn-on = Attiva
acceleration-not-now = Non ora
acceleration-later = Puoi attivarlo anche più tardi nelle Impostazioni.
details = Dettagli
template-empty = Il modello è vuoto, non contiene alcun file.
templates-content = Contenuto del modello: { $files } file, { $size } in totale. Ecco come apparirà in un nuovo progetto:
templates-more = … e altri { $count } elementi
agent-setup-codex-done = Già impostato.
agent-setup-codex-show = Mostra impostazioni
agent-setup-codex-differs = Il file { $path } contiene un collegamento con BoxMyBot, ma è diverso in: { $keys }. Sostituisci questa tabella con il blocco corretto qui sotto.
agent-setup-codex-current = Ora nel file:
agent-setup-codex-invalid = Il file { $path } non è un’impostazione valida; l’errore è alla riga { $line }. Correggilo e poi incolla il blocco.
agent-setup-codex-unreadable = Il file { $path } non si può leggere ({ $reason }). Quando si potrà aprire, incolla il blocco.
agent-setup-paste-replace = Apri il file, sostituisci la tabella [mcp_servers.boxmybot] con il blocco copiato e salva. L’app non scrive da sé nel file.
detail-home-size-none = Spazio in Linux: la dimensione della home del progetto non è ancora misurata.
remote-row = Server remoti ({ $count })
remote-row-waiting = L’agente ha proposto un server; attende la tua conferma
remote-request = L’agente ha proposto il server remoto { $server } nel progetto { $project }; attende la tua conferma.
remote-request-show = Mostra

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Salvato { $when }.
settings-backup-pending = In attesa di invio.
settings-backup-code-changed = Su un altro computer è stato creato un nuovo codice di ripristino. Le password e i profili del browser di questo computer non vengono salvati finché non inserisci il nuovo codice qui sotto. Le altre impostazioni continuano a sincronizzarsi.
settings-backup-computers = Computer che salvano nel backup:
settings-backup-computer = { $name }, l'ultima volta { $when }
settings-backup-this-computer = (questo computer)
backup-notice = La voce { $item } è stata modificata sul computer { $computer }. Il tuo valore { $value } è stato sovrascritto.
backup-notice-secret = La voce { $item } è stata modificata sul computer { $computer }. Il tuo valore è stato sovrascritto.
backup-notice-ok = Ho capito
backup-item-update-check = Controllo delle nuove versioni
backup-item-theme = Aspetto
backup-item-language = Lingua
backup-item-vm-memory-mb = Memoria per Linux
backup-item-template = modello { $name }
backup-item-profile = profilo del browser { $name }
backup-item-secret = segreto { $name } (progetto { $project })
backup-item-password = password del server { $name } (progetto { $project })
backup-item-domain = indirizzo consentito { $name } (progetto { $project })
backup-item-set = insieme di indirizzi { $name } (progetto { $project })
backup-item-server = server remoto { $name } (progetto { $project })
backup-value-deleted = (eliminato)
backup-value-default = (predefinito)
backup-value-present = (impostato)
passwords-leaked-profiles = Questi profili del browser erano nel backup. Esci dai servizi al loro interno (nel browser del profilo, oppure chiudi tutte le sessioni sul servizio):
restore-found = Su GitHub c'è un backup delle impostazioni. Questo computer ne prende le impostazioni condivise dell'app.
restore-projects = Scegli i progetti da scaricare su questo computer:
restore-projects-later = I progetti non scelti restano nel backup; scaricali più tardi con Scarica progetto dal backup nell'elenco dei progetti.
restore-project-backup = { $name } (backup su GitHub { $repository })
restore-project-no-backup = { $name } (senza backup su GitHub, si collega solo una cartella esistente con lo stesso nome)
later-download = Scarica progetto dal backup
later-none = Tutti i progetti del backup sono già su questo computer.
later-start = Scarica i selezionati

# Chiusura di un progetto (projects/R19)
close-project = Chiudi progetto
close-project-running = Chiusura del progetto…
close-project-done = Il progetto è chiuso. L’agente mantiene l’accesso e riusa il progetto alla prossima richiesta.
close-project-done-no-agent = Il progetto è chiuso. Al momento nessun agente ha un permesso per esso.
close-project-no-commands = Non era in esecuzione nessun comando.
close-project-commands = Comandi terminati ({ $count }): { $list }
close-project-published = I server pubblicati sulle porte { $ports } sono terminati.
close-project-browser = Il browser del progetto si è chiuso.
close-project-profile-saved = Il profilo del browser «{ $name }» è salvato nel backup e scollegato.
close-project-profile-detached = Il profilo del browser «{ $name }» è scollegato, ma non è stato salvato nel backup.
close-project-git = File non salvati: { $unsaved }, stati non inviati a GitHub: { $unpushed }.
close-project-git-no-backup = File non salvati: { $unsaved }. Il backup su GitHub non è attivo.
close-project-no-git = Il progetto non ha git.
close-project-git-unknown = Non è stato possibile conoscere lo stato di git.
close-project-not-saved = BoxMyBot non salva né invia queste modifiche.
close-project-failed = Impossibile chiudere il progetto: { $reason }

## Profili del browser (browser/R10–R13)
profiles-title = Profili del browser
profiles-empty = Ancora nessun profilo. Un profilo conserva gli accessi ai servizi per il browser di un progetto.
profiles-col-name = Profilo
profiles-col-mode = Modalità per l’agente
profiles-col-project = Collegato al progetto
profiles-col-backup = Backup
profiles-not-attached = non collegato
profiles-local-only = I profili sono solo su questo computer. Se il computer va perso, gli accessi al loro interno non verranno ripristinati.
profiles-backup-link = Gestione del backup su GitHub
profiles-selected = Profilo selezionato: { $name }
profiles-new = Nuovo profilo
profiles-rename = Rinomina
profiles-rename-save = Salva nome
profiles-delete = Elimina
profiles-name = Nome del profilo
profiles-create = Crea
profile-mode = Modalità per l’agente
profile-mode-view-only = Solo visualizzazione
profile-mode-full-control = Controllo completo
profile-mode-view-only-text = Solo visualizzazione: l’agente può aprire indirizzi e fare istantanee. Una pagina può inviare qualcosa da sola già al caricamento.
profile-mode-full-control-text = Controllo completo: l’agente può anche fare clic e compilare moduli.
profile-backup-local-only = solo qui
profile-backup-done = nel backup
profile-backup-done-at = nel backup { $when }
profile-backup-pending = in attesa di invio
profile-backup-too-large = troppo grande per il backup ({ $size })
profile-restored-notice = Il profilo { $name } è stato ripristinato dal backup. Nel frattempo i servizi potrebbero aver invalidato gli accessi. In tal caso, accedi di nuovo nel profilo.
profile-name-length = Il nome del profilo deve avere da 1 a { $max } caratteri.
profile-name-taken = Esiste già un profilo chiamato { $name }.
profile-delete-attached = Il profilo { $name } non si può eliminare, è collegato al progetto { $project }. Scollegalo nel dettaglio del progetto oppure chiudi il progetto.
profile-attached-elsewhere = Il profilo { $name } è collegato al progetto { $project }. Non si può collegare qui. Scollegalo nel progetto { $project } oppure chiudi lì il progetto.
profile-project-has-one = Al progetto è già collegato il profilo { $name }. Scollegalo prima.
profile-attach = Collega
profile-detach = Scollega
detail-browser = Browser del progetto
detail-profile-choose = Profilo del browser:
detail-profile-none = Scegli un profilo
detail-profile-name = Profilo: { $name }
detail-profile-mode = Modalità per l’agente: { $mode }
detail-profile-attached = Collegato a questo progetto.
detail-profile-without = Un progetto senza profilo usa un browser senza dati salvati.
detail-profile-make-in-settings = Crea un profilo in Impostazioni, nella sezione Profili del browser.
detail-browser-open = Apri browser
detail-browser-opens = Si apre in una scheda del tuo browser abituale.
detail-browser-addon-install = Installa il componente Browser
detail-browser-addon-installing = Il componente Browser si sta installando…
delete-project-profile-stays = Il profilo del browser collegato { $name } resta in Impostazioni e viene scollegato.
delete-project-profile = Elimina anche il profilo del browser { $name }
browser-window-title = Browser del progetto { $project }
browser-window-profile = Profilo: { $name }
browser-window-no-profile = senza profilo, i dati non vengono salvati
browser-window-agent-not-using = L’agente non usa il browser
browser-window-starting = Linux si sta avviando…
browser-window-preparing = Preparazione del browser… Il componente aggiuntivo Browser è in installazione; la finestra si aprirà al termine.
browser-window-failed = Non è stato possibile avviare il browser:
browser-window-closed = Il browser è chiuso. Riaprilo nel dettaglio del progetto.
close-project-git-last-known = Ultimo stato noto di { $when } (i file possono essere cambiati da allora):
close-project-git-not-known = Stato di git non rilevato. Verrà rilevato al prossimo lavoro nel progetto.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = I dati dell'app provengono da una versione precedente
format-outdated-text = Questa versione di BoxMyBot non legge i dati salvati da una versione precedente o diversa (il primo: { $path }), quindi non si avvia su di essi.
format-outdated-safe = Ricomincia sposta i dati dell'app in una cartella backup-<ora> accanto a loro e l'app riparte da zero. Non viene eliminato nulla e le cartelle dei progetti restano invariate.
format-start-over = Ricomincia
format-close = Chiudi
format-start-over-failed = Non è stato possibile spostare i dati, non è cambiato nulla: { $reason }
format-start-over-kept = Il BoxMyBot in esecuzione resta attivo, i dati non sono stati spostati.

browser-memory-low = Il browser ha bisogno di almeno 1024 MB di memoria per Linux. Con meno, Linux lo chiude.
browser-memory-raise = Aumenta la memoria di Linux a 1024 MB
browser-memory-raise-confirm = Linux si riavvia e i comandi in esecuzione dei progetti terminano. Puoi cambiare la memoria più tardi nelle Impostazioni.
browser-memory-raise-commands = Termineranno i comandi in background di questi progetti:
browser-memory-raise-continue = Aumenta e riavvia
browser-window-ended = Il browser in Linux si è chiuso. Riaprilo nel dettaglio del progetto.
diag-advice-browser-memory = Linux ha chiuso il browser integrato di BoxMyBot per mancanza di memoria. Aumenta la memoria di Linux nelle Impostazioni (almeno 1024 MB) ed esegui di nuovo il controllo.
diag-advice-addon-failed = L'installazione del componente Browser non è riuscita, quindi lo screenshot non è stato provato. Installa di nuovo il componente in Impostazioni › Componenti (Riprova).

notice-template-request = Il progetto { $project } può ricevere una nuova versione del modello { $template }. Decidi nella finestra di BoxMyBot.
backup-item-template-link = Link del modello { $name }
backup-item-project-template = Modello del progetto { $project }
template-link-invalid = Il modello non può essere aggiornato: il link non è più valido, ad esempio dopo la disiscrizione da un corso. Il progetto è rimasto invariato.
template-source-unavailable = La fonte del modello ora non risponde. L'app riproverà al prossimo controllo.
template-version-bad = La versione { $version } della fonte è difettosa: { $reason }.
template-link-not-https = Il link deve iniziare con https:// e contenere l'indirizzo di un server.
template-sha-mismatch = lo zip non corrisponde al checksum sha256 dell'elenco delle versioni.
template-record-mismatch = boxmybot-template.yaml nello zip ha un id o una version diversi dall'elenco delle versioni.
template-no-git = Il progetto non ha git, quindi la nuova versione del modello non può essere applicata. Attiva git e conferma di nuovo.
template-status-removed = Il modello è stato rimosso dall'elenco; il progetto non riceverà altre versioni.
template-saved-state = Prima di applicare il modello { $name } { $version }
template-save-failed = Non è stato possibile salvare lo stato del progetto, l'applicazione non è iniziata: { $reason }
template-already-added = Il modello { $name } è già nell'elenco.
template-other = Il file è un altro modello.
template-link-other = Il link appartiene a un altro modello. Incolla il link al modello { $name }.
template-not-newer = La versione { $new } non è più recente di { $old }.
template-manifest-bad = Il file boxmybot-template.yaml del modello non è YAML valido in UTF-8. Chiedi all'autore di correggerlo.
template-manifest-id = In boxmybot-template.yaml manca un id valido in forma di UUID. Chiedi all'autore di correggerlo.
template-manifest-name = In boxmybot-template.yaml manca name, oppure supera i 60 caratteri. Chiedi all'autore di correggerlo.
template-manifest-version = In boxmybot-template.yaml manca una version valida (ad esempio "1.0" tra virgolette). Chiedi all'autore di correggerlo.
template-manifest-key = In boxmybot-template.yaml manca un public_key valido (la chiave pubblica ssh-ed25519 dell'autore). Chiedi all'autore di correggerlo.
template-signature-unsigned-warning = ATTENZIONE: la versione non ha la firma dell'autore. Potrebbe non provenire dall'autore del modello.
template-signature-other-key-warning = ATTENZIONE: la versione è firmata con una chiave diversa da prima. Potrebbe non provenire dall'autore del modello.
template-signature-author = firmata dall'autore
template-signature-unsigned = senza firma
template-signature-other-key = firmata con un'altra chiave
template-signature-result = Firma della versione { $version }: { $result }
template-signature-version-warning = Versione { $version }: { $warning }
template-signature-accept-anyway = Accetta comunque
template-signature-needs-user = La versione non ha la firma dell'autore; solo Accetta comunque la accetta.
template-no-manifest = Nella radice dello zip manca boxmybot-template.yaml con identificatore, nome e versione del modello. Chiedi all'autore di correggerlo.
templates-origin-file = da un file
templates-origin-link = dal link { $host }
templates-version = versione { $version }
templates-about = { $origin }, { $size }, aggiunto il { $date }
templates-new-version = Carica una nuova versione…
templates-new-version-confirm = Carica la nuova versione
templates-link-missing = Il modello non ha un link salvato. Incollalo di nuovo.
templates-paste-link = Incolla un nuovo link
templates-save-link = Salva il link
templates-link-label = Modello da un link:
templates-link-reading = Lettura del link…
templates-link-add = Aggiungi dal link…
template-request-title = Nuova versione del modello { $template } per il progetto { $project }
template-request-versions = Il progetto ha la versione { $applied }, la nuova è { $newest } ({ $origin }). Versioni da applicare: { $missing }.
template-request-changes = Mostra le modifiche
template-request-version = Versione { $version }
template-request-no-instructions = Senza istruzioni di migrazione.
template-request-added = File aggiunti: { $files }
template-request-changed = File modificati: { $files }
template-request-removed = File rimossi: { $files }
template-request-protected = Questi file possono eseguire comandi da soli sul computer: { $files }
template-request-protected-confirm = Mi fido, prendili dal modello
template-request-confirm = Conferma
templates-preview-about = Versione { $version } { $origin }
templates-updates = Nuova versione del modello { $name }, finora { $version }.
template-detail-title = Modello
template-detail-applied = { $name }, versione applicata { $version }
template-detail-check = Cerca una nuova versione
template-detail-migrating = Applicazione in corso: applicate { $done } di { $total }, versioni rimanenti: { $versions }. Lo stato del progetto prima dell'applicazione è salvato e puoi tornarci.
template-detail-waiting = Una nuova versione attende la conferma.
template-detail-up-to-date = Il modello è aggiornato.
template-detail-kept = Hai modificato { $path }, quindi l'app non ha preso la sua nuova versione { $version }.
template-detail-compare = Confronta
template-compare-about = − file attuale, + versione { $version } dal modello
template-first-state = Progetto dal modello { $name } { $version }
missing-row-downloading = { $project } – download dal backup in corso
changes-linux-restarted = Nel frattempo Linux è stato riavviato. Riprovi ancora una volta.
diag-repair = Ripara
repair-app = Ripara l’app…
report-problem = Segnala un problema
report-text = Invia il messaggio al supporto dal tuo programma di posta; BoxMyBot non invia nulla da solo. Il messaggio non contiene password né contenuto di file.
report-attach = Allega il file dei registri
report-mail = Apri e-mail
report-copy = Copia testo
report-no-mail = Il programma di posta non si apre. Copia il testo e invialo a podpora@naseapka.cz; salva il file dei registri con Salva su file.
report-attach-sentence = Allega per favore il file { $file } che BoxMyBot ha salvato in { $folder }.
project-broken = I comandi del progetto non partono: manca un interprete o l’ambiente Python è rotto.
repair-project-title = Riparare l’ambiente del progetto { $name }?
repair-project-text = Verrà eliminata la cartella home del progetto (librerie installate, cache, cronologia dei comandi). I file nella cartella del progetto restano.
