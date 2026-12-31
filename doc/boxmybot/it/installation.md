# Installazione e disinstallazione

L'app si installa con un solo comando. Prima controlla se il computer
soddisfa i requisiti e solo dopo scarica l'app. Non servono diritti di amministratore.
I comandi funzionano solo dopo la prima release dell'app.

<a id="install"></a>

## Installazione per sistema

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Se l'installazione non riesce: [cosa fare](#install-failed).

<a id="install-failed"></a>

## Se l'installazione non riesce

Il messaggio finale indica il passo e il codice, per esempio «krok download-package, kód
download-failed». L'eventuale versione precedente dell'app resta. Controlla
la connessione a internet e riprova il comando. Se non basta, ricopia passo e codice,
aggiungi il tuo sistema e inviali a podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Cosa serve al computer Windows

| Requisito | Come verificarlo |
|---|---|
| Windows 11, o Windows 10 con build 17763 o successiva | premi i tasti Windows + R, scrivi `winver` e conferma |
| processore Intel o AMD, non ARM | Impostazioni → Sistema → Informazioni sul sistema, riga **Tipo di sistema**: deve esserci «x64» |
| almeno 4 core del processore | Gestione attività → Prestazioni → CPU, riga **Core** |
| almeno 8 GB di memoria | Impostazioni → Sistema → Informazioni sul sistema, riga **RAM installata** |

Non servono diritti di amministratore.

<a id="windows-steps"></a>

### Procedura in Windows

1. Apri PowerShell: premi il tasto Windows, scrivi `powershell`
   e conferma.
2. Incolla questo comando e confermalo:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Se il computer non soddisfa qualche requisito, il comando lo elenca e chiede
   se continuare. Su un computer meno potente l'app potrebbe non funzionare bene.
4. Windows può mostrare la finestra blu **Windows ha protetto il PC**,
   perché il programma non ha una firma digitale. Fai clic su **Ulteriori informazioni**
   e poi su **Esegui comunque**.
5. Dopo l'installazione l'app si apre da sola. La prossima volta la trovi nel menu Start come
   **BoxMyBot**.

La stessa installazione la fa anche il file `boxmybot-0.3.4-x86_64-windows-setup.exe`
della release dell'app.

<a id="first-start"></a>

### Primo avvio

1. La schermata iniziale ti dà il benvenuto. Con il pulsante **Mostra licenza**
   leggi la licenza, con **Continua** la accetti.
2. Scegli la cartella dei progetti:

   - L'app propone la cartella `BoxMyBot` nella tua cartella utente. Lasciala, oppure
     con il pulsante **Scegli un'altra cartella** scegline un'altra.
   - Controlla l'elenco delle sottocartelle. L'agente avrà accesso a tutte, compreso il diritto
     di modificare ed eliminare i file. Non scegliere quindi una cartella con documenti privati.
   - Conferma con il pulsante **Usa questa cartella**.

La cartella non può stare su un disco di rete e non si può usare l'intera cartella utente,
perché contiene le impostazioni dell'app.

Chiudendo la finestra l'app non si chiude. Resta attiva come icona vicino all'orologio (a volte nascosta
sotto la freccia) e la chiudi con **Esci** nel menu dell'icona. Dopo l'accesso a
Windows si avvia da sola, puoi disattivarlo in **Impostazioni**.

<a id="antivirus"></a>

### Se l'antivirus blocca l'installazione o l'avvio

Non disattivare l'antivirus. Consenti al suo interno solo BoxMyBot. La procedura te la spiega un agente,
a cui mandi questo testo aggiungendo il nome del tuo antivirus:

> Ho installato il programma BoxMyBot dell'azienda NašeApka nella cartella
> `%LOCALAPPDATA%\Programs\boxmybot`. Il mio antivirus (aggiungi il nome)
> lo blocca. Spiegami passo per passo come consentire solo questo programma.
> Non voglio disattivare l'antivirus.

<a id="windows-update"></a>

### Nuova versione in Windows

L'app segnala la nuova versione nella finestra. Avvii l'installazione da lì, oppure di nuovo
con il comando di installazione. Non disinstallare prima la vecchia versione. I comandi che
l'agente stava eseguendo si interrompono. Impostazioni, progetti e home dei progetti
in Linux restano. Se la nuova versione porta un nuovo Linux, i programmi che l'agente
ha installato in aggiunta spariscono e l'agente li chiede di nuovo; i componenti
aggiuntivi installati l'app li reinstalla da sola al primo avvio di Linux.

<a id="windows-uninstall"></a>

### Disinstallazione in Windows

1. Apri Impostazioni di Windows → App → App installate (in
   Windows 10 **App e funzionalità**), trova BoxMyBot e scegli
   **Disinstalla**.
2. Il programma di disinstallazione offre l'opzione **Elimina anche i miei dati e le impostazioni** e mostra
   quanto spazio occupano. Senza spunta restano per la prossima installazione.
3. Rimuovi tu il collegamento nell'agente, vedi
   [rimozione del collegamento](connecting-agents.md#disconnect). La procedura la mostra anche l'ultima
   pagina del programma di disinstallazione.

| Cosa | Senza spunta | Con spunta |
|---|---|---|
| programma e avvio all'accesso | eliminato | eliminato |
| password salvate e registri di attività | eliminato | eliminato |
| impostazioni, Linux e home dei progetti | resta | eliminato |
| cartella con i tuoi progetti | resta | resta |
| collegamento impostato nell'agente | resta | resta |

<a id="logs"></a>

### Registri di attività

L'app tiene nel computer registri di ciò che ha fatto e di ciò che non è riuscito. Non li
invia da nessuna parte e cancella quelli vecchi. Contengono orari, nomi dei programmi avviati, indirizzi
dei server remoti e domini. Password, contenuto dei file e output dei comandi non ci sono.

Se ti serve aiuto, apri nell'app **Impostazioni → Registri**. Con il pulsante
**Vedi il contenuto** guardi cosa c'è nei registri e con il pulsante **Salva su
file** li salvi per l'assistenza o la tua AI. La disinstallazione elimina sempre i registri.

<a id="install-linux"></a>

## Linux

L'app viene verificata e testata solo su **Ubuntu 26.04 LTS** con processore x86-64.
Su altre distribuzioni e versioni di Linux può funzionare, ma non lo garantiamo.
Se vuoi usarla su un altro sistema o aiutare a verificarla, scrivici
a podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Cosa serve al computer Linux

| Requisito | Come verificarlo |
|---|---|
| Ubuntu 26.04 LTS (altrove solo con avviso, vedi sopra) | nel terminale il comando `cat /etc/os-release` |
| processore x86-64 | comando `uname -m`, deve scrivere `x86_64` |
| almeno 4 processori logici | comando `nproc` |
| almeno 8 GB di memoria | comando `free -h`, riga **Mem**, colonna **total** |

Non servono diritti di amministratore.

<a id="linux-steps"></a>

### Procedura su Linux

1. Apri il terminale (tasti Ctrl + Alt + T).
2. Incolla questo comando e confermalo:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. Su un sistema diverso da Ubuntu 26.04 LTS il comando avvisa solo che l'app non
   vi è verificata e continua l'installazione.
4. L'app si installa in `~/.local/lib/boxmybot/`, compare nell'elenco
   delle applicazioni come **BoxMyBot** e si avvia.
   Il [primo avvio](#first-start) è uguale a Windows.

<a id="linux-update-and-uninstall"></a>

### Nuova versione e disinstallazione su Linux

La nuova versione si installa con lo stesso comando. Disinstalli con il pulsante
**Disinstalla BoxMyBot** nelle Impostazioni dell'app. Elimina il programma, le password salvate,
i registri di attività, la voce nell'elenco delle applicazioni e l'avvio all'accesso. Alla
fine una finestrella conferma che è fatto e dice cosa è rimasto; se qualcosa non si riesce
a eliminare, lo indica.

<a id="install-macos"></a>

## Mac

La versione per Mac esce a partire dalla prima versione con pacchetto `.dmg`. L'installazione con il comando
su un Mac pulito non è ancora stata provata.

<a id="macos-requirements"></a>

### Cosa serve al Mac

Processore Apple (M1 o successivo), macOS 15 o successivo, 8 GB di memoria e 4 core
del processore. Processore, memoria e versione del sistema li mostra il menu Apple nell'angolo
in alto a sinistra → **Informazioni su questo Mac**. Su un Mac con processore Intel o con macOS più vecchio
il sistema non avvia l'app e mostra un proprio messaggio.

<a id="macos-steps"></a>

### Procedura sul Mac

1. Apri il Terminale (Launchpad → Altro → Terminale) e incolla questo comando:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. Il comando verifica processore, versione di macOS, memoria e disponibilità della virtualizzazione,
   installa l'app in `~/Applications` senza password di amministratore e la avvia.
3. L'app gira come icona nella barra in alto. Facendo clic sull'icona si apre il menu,
   la finestra si apre con la voce **Apri**. Al primo avvio l'app chiede
   il permesso per le notifiche.
4. Un'app avviata direttamente dal `.dmg` scaricato o da un posto diverso dalla cartella
   Applicazioni non viene avviata da macOS; l'app mostra un messaggio che invita a installarla
   con il comando.
5. La nuova versione l'app la installa da sola con un pulsante nelle Impostazioni, oppure basta
   rieseguire il comando di installazione. Dati e collegamenti restano.
6. Disinstalla con il pulsante **Disinstalla BoxMyBot** nelle impostazioni dell'app. Spostarla
   solo nel cestino lascerebbe nel computer i dati e le credenziali salvate.
