![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · [🇩🇪 Deutsch](../de/README.md) · [🇫🇷 Français](../fr/README.md) · [🇪🇸 Español](../es/README.md) · [🇵🇱 Polski](../pl/README.md) · 🇮🇹 **Italiano** · [🇵🇹 Português](../pt/README.md)

Installazione: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Sito web](https://boxmybot.com/it/)

**Un ambiente unico per chi vuole lavorare con l'AI ma non è programmatore
né amministratore di sistema. I chatbot vi eseguono operazioni potenzialmente
pericolose separatamente dal vostro computer e dai vostri dati, e arrivano solo dove li lasciate arrivare.**

✅ Funziona con OpenAI (ChatGPT/Codex) e Anthropic (Claude), nelle versioni desktop<br>
✅ Funziona su Windows, Mac e Linux<br>
✅ Funziona anche con un normale utente, senza diritti di amministratore<br>
✅ Cerca di applicare le buone pratiche di sviluppo del software:<br>
&emsp;&ensp;• un ambiente separato per ogni progetto<br>
&emsp;&ensp;• versioni in git<br>
&emsp;&ensp;• backup su GitHub<br>
&emsp;&ensp;• password nel portachiavi di sistema<br>
✅ Ha caratteristiche e limiti documentati<br>
✅ Non cambia i suoi principi nel tempo e, se lo fa, lo comunica in modo chiaro<br>
✅ Ha il codice sorgente aperto, così potete verificare di persona come funziona

**A cosa serve?**

BoxMyBot è nato quando volevo tenere dei corsi di sviluppo di siti web e per
farlo mi servivano 15 versioni diverse delle istruzioni, per i vari sistemi
operativi e fornitori di AI. Ora basta installare un chatbot desktop e avviare
BoxMyBot. Da quel momento tutto il corso procede uguale per tutti e non devo
passare da un computer all'altro a capire perché a uno funziona qualcosa e
all'altro no.

Per i partecipanti l'ambiente continuerà a funzionare anche dopo la fine del corso. E quando il vecchio computer
smette di funzionare o devono passare a uno nuovo, possono ripristinare su di esso
progetti e impostazioni in modo abbastanza semplice dal backup su GitHub.

**A cosa non serve?**

❌ Non è adatto agli utenti avanzati, che hanno opzioni di sandboxing migliori<br>
❌ Non è adatto a una sandbox con prestazioni più elevate: per quella è meglio un'altra forma di virtualizzazione<br>
❌ Non controlla cosa fa il chatbot fuori da BoxMyBot<br>
❌ Non protegge da attacchi molto sofisticati<br>
❌ Non protegge i file del progetto: il chatbot può sovrascriverli e cancellarli<br>
❌ Non protegge dalle conseguenze delle proprie decisioni

**Cosa è in programma?**

🔜 Lavoro con i video (montaggio, sottotitoli)<br>
🔜 Lavoro con foto e grafica<br>
🔜 Lavoro con documenti Office (testi, tabelle, presentazioni)<br>
🔜 Collegamento alla casella di posta elettronica<br>
🔜 Collegamento a strumenti di marketing (e-mail marketing, social network, visite al sito web)<br>
🔜 Attività periodiche che si avviano da sole<br>
🔜 Supporto per altri chatbot (ad es. Google Gemini)<br>
🔜 Lavoro a distanza: un chatbot web collegato a BoxMyBot sul vostro computer

---

- [Descrizione](#description)
- [Architettura](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Installazione](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Verifica dell'origine del pacchetto](#verify-package)
    - [Quando l'antivirus blocca l'app](#antivirus)
    - [Disinstallazione](#uninstall)
- [Sviluppo](#development)
    - [Build](#build)
    - [Avvio e controlli](#run-and-check)
- [Licenza](#license)

<a id="description"></a>

## Descrizione

BoxMyBot permette di usare l'AI in sicurezza per programmare, elaborare dati e
lavori simili. Il chatbot, che da qui in poi chiamiamo agente, riceve solo le
cartelle che scegliete e solo gli indirizzi internet che gli consentite. Per
altri deve chiedere. I comandi li esegue in un ambiente isolato.

<a id="your-part"></a>

### Cosa ci si aspetta da voi

Perché BoxMyBot vi aiuti e i vostri dati restino al sicuro, ha bisogno di questo da voi:

- **Mettete nel progetto delle copie, non gli unici originali, e salvate
  le versioni con regolarità (git).** L'app vi aiuta a salvare le versioni. Una
  versione salvata si può sempre ripristinare. Ciò che nasce dopo l'ultima
  versione salvata potete perderlo, se l'agente lo sovrascrive o lo cancella.
  Ma questo riguarda solo la cartella che gli avete reso accessibile; il resto
  del computer non viene toccato.
- **Pensate bene dove lasciate entrare l'agente.** L'app gli rende accessibile
  solo ciò che scegliete, quindi scegliete con giudizio. Se non siete sicuri,
  fatevi consigliare.
- **Tenete presente che BoxMyBot controlla solo ciò che l'agente fa tramite
  esso.** Cos'altro gli è permesso si imposta direttamente nell'agente.

<a id="responsibility"></a>

### Chi è responsabile di cosa

Se usate BoxMyBot secondo le istruzioni, l'app è progettata in modo che l'agente
non superi da solo i limiti che essa sorveglia. Delle conseguenze delle vostre
decisioni rispondete voi: per esempio quando consentite all'agente altri
indirizzi internet, lo lasciate lavorare fuori dall'app, gli aggiungete altre
estensioni, lavorate con codice di altri oppure avviate o aprite ciò che
l'agente ha creato.

BoxMyBot è un progetto aperto che mettiamo a disposizione gratuitamente. Facciamo
quello che possiamo perché funzioni in modo affidabile e sicuro, ma lo forniamo
senza garanzia. I dettagli sono nella [licenza](#license).

<a id="architecture"></a>

## Architettura

<a id="security-layers"></a>

### La sicurezza è come un orco… ehm, una cipolla

<img src="../media/security-layers.png" alt="Orco con la scritta «Layers!»" width="224">

Una buona pratica è costruire la difesa dagli attacchi a strati: quando uno
cede, un altro può fermare l'attacco. BoxMyBot segue quindi questi principi:

- **Tenere le cose separate.** I comandi dell'agente non vengono eseguiti
  direttamente nel vostro computer, ma a parte, in una macchina virtuale con
  Linux. Ogni progetto vi ha il proprio utente.
- **Ciò che non è permesso è vietato.** L'agente accede solo ai progetti che gli
  consentite, e i comandi solo agli indirizzi internet consentiti. Senza chiedere
  sono disponibili solo i pacchetti per Python e Debian.
- **Dare solo i permessi strettamente necessari.** L'app non richiede diritti di
  amministratore. L'accesso dell'agente a un progetto potete revocarlo in
  qualsiasi momento, e dopo 7 giorni senza utilizzo scade da solo.
- **Tenere le password al riparo.** Sono nel portachiavi di sistema, su Mac in un
  file cifrato con una chiave del Portachiavi. Sul disco non sono mai in forma
  leggibile.
- **Sapere cosa è successo.** L'app registra cosa ha fatto l'agente e cosa gli ha
  vietato. I registri restano nel vostro computer e non contengono password né il
  contenuto dei file.

<a id="architecture-windows"></a>

### Windows

![Livelli di isolamento su Windows: un computer con il mio account, che contiene l’app desktop ChatGPT / Claude e i miei dati. ChatGPT / Claude è collegato a BoxMyBot tramite MCP. Dentro BoxMyBot, nell’isolamento Windows (AppContainer), gira una macchina virtuale (QEMU) con Linux (Debian). Linux offre Python, una shell, Git, ImageMagick, curl, jq e gli strumenti Linux standard; l’utente del progetto vi ha una cartella del progetto ed esegue comandi che lavorano con essa. La cartella del progetto raggiunge i dati del progetto nei miei dati attraverso il firewall di BoxMyBot, e i comandi raggiungono internet attraverso il firewall. Su richiesta, Linux offre un componente aggiuntivo browser (Chromium). Accanto alla macchina virtuale, BoxMyBot offre Git (GitHub) e la copia sui server (SFTP, FTPS).](../media/isolation-layers-windows.it.svg)

<a id="architecture-macos"></a>

### Mac

![Livelli di isolamento su Mac: un computer con il mio account, che contiene l’app desktop ChatGPT / Claude e i miei dati. ChatGPT / Claude è collegato a BoxMyBot tramite MCP. Dentro BoxMyBot gira una macchina virtuale (Virtualization.framework) con Linux (Debian). Linux offre Python, una shell, Git, ImageMagick, curl, jq e gli strumenti Linux standard; l’utente del progetto vi ha una cartella del progetto ed esegue comandi che lavorano con essa. La cartella del progetto raggiunge i dati del progetto nei miei dati attraverso il firewall di BoxMyBot, e i comandi raggiungono internet attraverso il firewall. Su richiesta, Linux offre un componente aggiuntivo browser (Chromium). Accanto alla macchina virtuale, BoxMyBot offre Git (GitHub) e la copia sui server (SFTP, FTPS).](../media/isolation-layers-macos.it.svg)

<a id="architecture-linux"></a>

### Linux

![Livelli di isolamento su Linux: un computer con il mio account, che contiene l’app desktop ChatGPT / Claude e i miei dati. ChatGPT / Claude è collegato a BoxMyBot tramite MCP. Dentro BoxMyBot, nell’isolamento Linux (Landlock, seccomp), gira una macchina virtuale (QEMU, KVM) con Linux (Debian). Linux offre Python, una shell, Git, ImageMagick, curl, jq e gli strumenti Linux standard; l’utente del progetto vi ha una cartella del progetto ed esegue comandi che lavorano con essa. La cartella del progetto raggiunge i dati del progetto nei miei dati attraverso il firewall di BoxMyBot, e i comandi raggiungono internet attraverso il firewall. Su richiesta, Linux offre un componente aggiuntivo browser (Chromium). Accanto alla macchina virtuale, BoxMyBot offre Git (GitHub) e la copia sui server (SFTP, FTPS).](../media/isolation-layers-linux.it.svg)

<a id="install"></a>

## Installazione

Non dovete accertare voi se il vostro computer soddisfa i requisiti. Il comando
di installazione lo controlla prima ancora di scaricare l'app. Se qualcosa non è
soddisfatto, scrive cosa e chiede se proseguire. Su un sistema o un processore
non supportato non si può proseguire.

Se l'installazione fallisce, mostra il passaggio e il codice dell'errore, per
esempio «passaggio download-package, codice download-failed». Copiateli e inviateli a podpora@naseapka.cz.

<a id="install-windows"></a>

### Installazione su Windows

Aprite PowerShell ed eseguite:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Requisiti: Windows 10 (build 17763 o successive) o 11 su x86-64,
Windows 11 su ARM; 8 GB di memoria e 4 processori logici.

L'installazione non richiede diritti di amministratore e l'app si trova nel menu Start.

Né il programma di installazione né il programma sono firmati digitalmente, quindi Windows può mostrare la finestra blu «Windows ha protetto il PC». In tal caso fate clic su **Ulteriori informazioni** e poi su **Esegui comunque**. Se l'app viene bloccata dalla funzione Smart App Control, non è possibile fare un'eccezione per un solo programma. Non disattivatela e scriveteci a podpora@naseapka.cz.

**Windows 10** è supportato solo con gli aggiornamenti di sicurezza estesi (ESU)
attivati e al massimo fino al 12 ottobre 2027. Come attivare ESU lo spiega
[Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Installazione su Mac

Aprite Terminale ed eseguite:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisiti: Mac con processore Apple, macOS 15 o successivo; 8 GB di memoria
e 4 processori logici. L'app si installa in `~/Applications` senza la password
di amministratore.

Se macOS blocca l'app, aprite **Impostazioni di Sistema → Privacy e sicurezza**, trovate in basso il messaggio su questa app e fate clic su **Apri comunque**. Il Mac può richiedere la password di amministratore. Se non basta, scriveteci a podpora@naseapka.cz.

<a id="install-linux"></a>

### Installazione su Linux

Aprite un terminale ed eseguite:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisiti: Linux su x86-64; 8 GB di memoria e 4 processori logici. Lo verifichiamo
su Ubuntu 26.04 LTS. Su altre distribuzioni e versioni può funzionare anche, ma
non lo garantiamo. Se volete usarlo su un altro sistema
o volete aiutarci a verificarlo, fatecelo sapere. L'app si installa in `~/.local/lib/boxmybot/` senza
diritti di amministratore e compare nell'elenco delle applicazioni.

<a id="verify-package"></a>

### Verifica dell'origine del pacchetto

GitHub pubblica per ogni pacchetto un'attestazione che è stato creato dal codice
sorgente pubblico dell'app. Il pacchetto scaricato lo verificate con lo strumento [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <file> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Quando l'antivirus blocca l'app

Non disattivate l'antivirus. Consentite in esso solo la cartella di BoxMyBot, e
solo dopo aver verificato che il file provenga davvero da noi. La procedura ve la
spiegherà un'AI a cui invierete questo testo. I dati tra parentesi
completateli:

> Ho installato il programma BoxMyBot dell'azienda NašeApka, versione (completa),
> nella cartella (completa). Il mio antivirus (completa il nome) blocca il file
> (completa). Le impronte SHA-256 di tutti i file sono nella descrizione della
> release su https://github.com/NaseApka/app-naseapka-boxmybot/releases. Scrivimi
> passo per passo come verificare prima che il file sul mio disco abbia la stessa
> impronta di quello nella release della mia versione. Solo se corrispondono,
> consigliami come consentire nell'antivirus unicamente la cartella di BoxMyBot e
> come segnalare al produttore dell'antivirus un falso positivo. Non voglio
> disattivare l'antivirus.

La cartella è `%LOCALAPPDATA%\Programs\boxmybot` su Windows,
`~/Applications/boxmybot.app` su Mac e `~/.local/lib/boxmybot/` su Linux.

<a id="uninstall"></a>

### Disinstallazione

- **Windows:** Impostazioni → App → App installate (in Windows 10
  **App e funzionalità**), trovate BoxMyBot e scegliete **Disinstalla**.
- **Mac e Linux:** nelle Impostazioni dell'app fate clic su **Disinstalla BoxMyBot**. Su
  Mac non basta spostare l'app nel cestino: nel computer resterebbero i dati e le
  credenziali di accesso.

Le credenziali di accesso e i segreti salvati vengono sempre cancellati. Le
impostazioni e i dati dell'app vengono cancellati solo se lo spuntate durante la
disinstallazione. Le cartelle con i vostri progetti restano sempre.

Il collegamento con l'agente rimuovetelo voi:

- **Anthropic (Claude):** nelle impostazioni dell'applicazione aprite le estensioni e rimuovete BoxMyBot.
- **OpenAI (ChatGPT/Codex):** nel file `config.toml` (su Windows
  `%USERPROFILE%\.codex\`, su Mac e Linux `~/.codex/`) cancellate la sezione `mcp_servers` che appartiene a BoxMyBot.

<a id="development"></a>

## Sviluppo

L'intera app è scritta con l'aiuto dell'AI. Le persone stabiliscono cosa deve saper fare e controllano il risultato.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<versione>-x86_64-linux/, build rapido
make windows-dev  # dist/boxmybot-<versione>-x86_64-windows/, build rapido

# Per un rilascio, su GitHub in release.yml (non in locale):
make linux     # dist/boxmybot-<versione>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<versione>-x86_64-windows.zip
               # e il programma di installazione …-windows-setup.exe
```

I binari pronti si trovano in `dist/` nella radice del repository (ignorata da git). La versione è
`version` di `Cargo.toml`.

<a id="run-and-check"></a>

### Avvio e controlli

```sh
cargo run
make check                    # testi, formato, clippy, test
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licenza

L'app è software libero con licenza GNU GPL versione 3 o successiva (GPL-3.0-or-later), il testo completo è in `LICENSE`.
