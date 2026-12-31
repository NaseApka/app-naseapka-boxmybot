# Testi degli script di installazione, del programma di installazione e di disinstallazione per Windows
# (SPEC.md §Lingua dell'installazione). Solo messaggi su una riga con variabili { $nome }.

## Script di installazione (install.sh, install.ps1)
install-failed = Installazione di { $app } non riuscita: { $reason }
install-failed-at = Installazione di { $app } non riuscita: { $reason } (passo { $step }, codice { $code })
install-failed-unexpected = Installazione di { $app } non riuscita (passo { $step }, codice unexpected)
install-unknown-switch = opzione sconosciuta { $switch }
install-unknown-argument = argomento sconosciuto { $argument }
install-cancelled = annullato
install-linux-processor = processore { $processor }, per Linux esiste solo la versione x86-64
install-mac-intel = Mac con processore Intel, { $app } richiede Apple Silicon
install-macos-old = richiede macOS { $required } o successivo (qui c'è { $found })
install-unsupported-system = il sistema { $system } non è supportato; per Windows c'è install.ps1
install-windows-processor = il processore { $processor } non è supportato
install-unmet-linux = { $required } o successivo (qui c'è { $found })
install-unverified-linux = Nota: su Linux { $app } è verificata solo su { $verified } (qui c'è { $found }). L'installazione prosegue.
install-unmet-windows = Windows build { $required } o successiva (qui c'è { $found })
install-unmet-memory = almeno { $required } MB di memoria (qui ci sono { $found } MB)
install-unmet-cpus = almeno { $required } processori logici (qui ci sono { $found })
install-unmet-title = Questo computer non soddisfa i requisiti di { $app }:
install-unmet-risk = Il programma potrebbe non funzionare correttamente.
install-ask-terminal = Installare comunque? [s/N]
# Risposte «sì» separate da spazi, in minuscolo; y e yes valgono sempre.
install-yes-answers = s si sì
install-unmet-no-terminal = senza terminale non si può chiedere; per installare comunque usa l'opzione { $switch }
install-missing-tool = manca il programma { $tool }
install-missing-download-tool = mancano sia curl sia wget
install-download-failed = impossibile scaricare { $address }
install-bad-signature = la firma della descrizione della versione non corrisponde alla chiave di NašeApka
install-wrong-app = la descrizione della versione appartiene a un'altra app
install-no-package = la versione { $version } non ha il pacchetto { $package }
install-bad-path = percorso del pacchetto non valido { $path }
install-downloading = Download di { $app } { $version }…
install-bad-size = la dimensione del pacchetto non corrisponde alla descrizione della versione
install-bad-checksum = il checksum del pacchetto non corrisponde alla descrizione della versione
install-app-running = { $app } in esecuzione non si è chiusa; chiudila e riprova
install-unpack-failed = impossibile estrarre il pacchetto
install-attach-failed = impossibile aprire l'immagine disco
install-copy-failed = impossibile copiare l'app
install-program-missing = nel pacchetto manca { $app }
install-replace-failed = impossibile scrivere la nuova versione in { $path }
install-register-failed = impossibile aggiungere l'app all'elenco delle applicazioni
install-done-linux = Fatto: { $app } { $version } è nell'elenco delle applicazioni.
install-done-macos = Fatto: { $app } { $version } è nella cartella Applicazioni della tua cartella Inizio.
install-record-failed = Impossibile salvare il resoconto dell'errore.
install-no-installer = la versione { $version } non ha un programma di installazione per { $processor }
install-installer-exit = il programma di installazione è terminato con codice { $number }
install-done-windows = Fatto: { $app } { $version } è nel menu Start.

## Programma di installazione per Windows (windows.nsi)
installer-report-contact = Invia a { $contact }: passo { $step }, codice { $code }.
installer-report = Per l'assistenza: passo { $step }, codice { $code }.
installer-retry-report-contact = Se non basta, invia a { $contact }: passo { $step }, codice { $code }.
installer-not-finished = L'installazione non è stata completata
installer-arm-only = Questa versione è solo per computer con processore ARM. Scarica la versione x86_64.
installer-needs-64bit = Il programma richiede un computer a 64 bit.
installer-unmet-arm = processore x86-64 (questo computer ha ARM, il programma sarà più lento o non funzionerà)
installer-ask = Installare comunque?
installer-kept-previous = Resta la versione precedente di { $app }.
installer-files-locked = I file di { $app } sono usati da un altro programma, per esempio un antivirus. Chiudi gli altri programmi e riprova.
installer-unpacking = Estrazione dei file, potrebbe richiedere alcuni minuti…
installer-write-failed = Impossibile scrivere i file. Resta lo stato precedente.

## Programma di disinstallazione per Windows (windows.nsi)
uninstaller-data-title = Dati utente
uninstaller-data-subtitle = Di solito dati e impostazioni vengono conservati.
uninstaller-delete-data = Elimina anche i miei dati e le impostazioni ({ $size })
uninstaller-size-unknown = impossibile determinare la dimensione
uninstaller-size-small = meno di 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Disinstallazione annullata, { $app } resta in esecuzione.
uninstaller-not-started = non avviato
uninstaller-exit-code = codice { $number }
uninstaller-cleanup-failed = La pulizia prima della disinstallazione non è riuscita: { $reason }
uninstaller-continue = Continuare la disinstallazione? Qualcosa del programma potrebbe restare nel computer.
uninstaller-files-left = Alcuni file sono ancora usati da un programma in esecuzione e sono rimasti in:
uninstaller-data-left = Alcuni dati non sono stati eliminati. Sono rimasti in:

## Programma di disinstallazione di BoxMyBot (pagine dell'app in windows.nsi)
uninstaller-data-note = Elimina le impostazioni e Linux con tutto ciò che i progetti vi hanno salvato. Le cartelle dei progetti con i tuoi file restano.
uninstaller-done-title = { $app } è stata disinstallata
uninstaller-done-subtitle = Le cartelle dei progetti sono rimaste invariate.
uninstaller-done-agents = Rimuovi tu i collegamenti con gli agenti:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: nel file { $file } elimina la sezione [mcp_servers.boxmybot].
uninstaller-done-guide = I passaggi sono anche nella guida da scaricare.
uninstaller-finish = Fine
