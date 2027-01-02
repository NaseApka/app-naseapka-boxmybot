# Nálezy UX testů

Naposledy testované sestavení: kandidát 0.2.0-rc.1 z 24. 12. 2026 (lokální dist/, Linux boxmybot SHA-256 50fa3744…, Windows adresář boxmybot-0.2.0-x86_64-windows). Starší: 0.1.0 ze 17. 12. 2026.


## U-92 „Spouštět po přihlášení“ vypadá jako součást Doplňků
Stav: ověřeno
Kde: Nastavení, scénáře nastaveni S1 a doplnky S4; Linux (kontejner i Ubuntu 26.04); 1366×768 i 1920×1080; en i de; kandidát 0.2.0-rc.1
Problém: Zaškrtávací pole „Start after login“ / „Nach Anmeldung starten“ je hned pod tlačítkem Install doplňku Prohlížeč, bez nadpisu a bez oddělovače. Uživatel si ho přečte jako volbu doplňku („spustit prohlížeč po přihlášení“), ne jako spouštění appky.
Návrh: Přesunout volbu nad oddíl Doplňky mezi obecné volby (k Nach Updates suchen) nebo ji od Doplňků oddělit čarou jako ostatní oddíly.

## U-93 install_package bez internetu vrátí agentovi surový výstup apt
Stav: ověřeno (0.3.0-rc.2)
Kde: žádosti agenta / doplnky S6, Linux (kontejner bez internetu), kandidát 0.2.0-rc.1
Problém: Agent dostane „Linux refused `/usr/lib/boxmybot/system-apt install jq`:“ a desítky řádků Ign/W: z apt (SSL chyby, IP adresy), na konci interní značku „BOXMYBOT-APT no_internet“. Doplněk ve stejné situaci vrací srozumitelné `addon_install_failed (no_internet)` s radou. Agent pak uživateli neřekne jednoduše „počítač není připojený k internetu“ a výstup zbytečně spotřebuje kontext.
Návrh: Stejně jako u doplňků vracet kód a radu (např. `package_install_failed (no_internet)`: počítač není připojený k internetu, řekni to uživateli) a technický výstup zkrátit na posledních pár řádků; interní značku nevypisovat.

## U-94 Snímek stránky hlásí zablokovaná spojení samotného Chromia
Stav: ověřeno (0.3.0-rc.2)
Kde: doplnky S2, `take_screenshot` lokální stránky bez externích zdrojů; Linux (Ubuntu 26.04); kandidát 0.2.0-rc.1
Problém: Stránka `localhost:8000` s jedním nadpisem nic externího nenačítá, a přesto agent v odpovědi dostane `blocked_connections` start.duckduckgo.com, accounts.google.com a 2× update.googleapis.com s radou požádat o ně přes `request_domain`. Je to provoz prohlížeče na pozadí, ne stránky. Agent tak může uživatele zbytečně žádat o povolení domén Googlu a skutečně zablokované zdroje stránky se v šumu ztratí.
Návrh: Spouštět Chromium bez provozu na pozadí (bez kontroly aktualizací, přihlášení, výchozí vyhledávač apod.), případně tato spojení do výsledku snímku a do seznamu zablokovaných spojení projektu nepočítat.

## U-95 Doplněk Prohlížeč „zabírá asi 400 MB“, skutečně 728 MB
Stav: ověřeno
Kde: žádost o doplněk v hlavním okně a Nastavení → Doplňky, doplnky S2 a S4; Linux (Ubuntu 26.04, kontejner) a popis ve Windows; 1366×768; kandidát 0.2.0-rc.1
Problém: Popis doplňku slibuje „Takes about 400 MB“, po instalaci Nastavení ukáže „installed, takes up 728 MB“ a disk Linuxu vzrostl z 22 MB na 1,2 GB. Uživatel se rozhoduje o instalaci podle čísla, které je skoro poloviční.
Návrh: V popisu uvést skutečnou velikost (asi 750 MB), nejlépe odvozenou z naměřené velikosti doplňku při buildu.

## U-96 V Linuxu mají všechny soubory projektu právo spouštění, git hlásí změnu u každého souboru
Stav: ověřeno (0.3.0-rc.2)
Kde: soubory-v-linuxu S1, uzavreni-projektu S1; Linux (kontejner) i Windows 11 (projekt uxwin50: nový soubor 755); 0.3.0-rc.1
Problém: Soubor s právy 644 na počítači vidí agent v `~/project` jako 755 (i nově vytvořený po `chmod 644`). V repozitáři s 5 000 soubory `git status` ukáže všech 5 000 jako změněné (`old mode 100644 / new mode 100755`); uzavření projektu pak hlásí „Unsaved files: 5004“. Agent by mohl změnu práv uložit do verze a uživatel nevidí skutečné změny.
Návrh: Datový port má předávat skutečná práva souborů (aspoň bit spouštění), nebo git v projektu nastavit `core.fileMode=false`; v kontrole ověřit, že čerstvě naklonovaný projekt má po připojení čistý `git status`.

## U-97 Po pádu připojení složky projektu zůstane projekt rozbitý, dokud se neuzavře
Stav: ověřeno (0.3.0-rc.2)
Kde: soubory-v-linuxu S3 (pád project-mount), Linux (kontejner); 0.3.0-rc.1
Problém: Když proces připojení (`sshfs`) projektu skončí (agent ho v testu ukončil `pkill -9 sshfs`), každý další `run_command` vrací jen „/usr/lib/boxmybot/run: 6: cd: can't cd to /home/beta/project“ (kód 126), ani po minutě se nic neobnoví a okno nic neukazuje. Opraví to až `close_project`/Uzavřít projekt. `write_file` přes appku mezitím funguje, takže stav je nekonzistentní.
Návrh: Před příkazem ověřit živé připojení `~/project` a při jeho ztrátě projekt znovu připojit; nejde-li to, vrátit agentovi srozumitelnou chybu s radou. Agent by neměl mít možnost proces připojení ukončit (běží pod uživatelem projektu).

## U-98 Neúspěšná instalace doplňku Prohlížeč skončí bez hlášení
Stav: ověřeno (0.3.0-rc.2)
Kde: Detail projektu → Prohlížeč projektu, Nastavení → Doplňky; Linux bez internetu, 1366×768; 0.3.0-rc.1
Problém: Po kliknutí na „Install the Browser add-on“ se ukáže „being installed…“ a po chvíli se vrátí tlačítko Install a „not installed“ bez jakékoli chyby. Uživatel neví, že se to nepovedlo ani proč (bez internetu).
Návrh: Ukázat chybu u doplňku (např. „Instalace se nepovedla: počítač není připojen k internetu.“) s tlačítkem Zkusit znovu, v detailu projektu i v Nastavení.

## U-99 Okno „Data appky jsou ze starší verze“ je tmavé i ve světlém režimu
Stav: ověřeno (0.3.0-rc.5)
Kde: první start nad daty 0.2.0; Linux (kontejner i Ubuntu 26.04), 1366×768 a 1680×1050; 0.3.0-rc.1
Problém: Okno s volbou „Start over“ má tmavé pozadí, malá nízkokontrastní tlačítka a velkou prázdnou plochu pod nimi, zatímco hned potom se appka ukáže světlá podle systému. Působí jako jiná appka.
Návrh: Stejný vzhled jako zbytek appky (systémový režim, běžná tlačítka), okno velké podle obsahu.

Doplněno 0.3.0-rc.3 (Ubuntu): stejně tmavé a bez stylu je i závěrečné okno „BoxMyBot is uninstalled“ po odinstalaci z Nastavení.

Ověřeno 0.3.0-rc.4: na Ubuntu je okno světlé podle systému (barvy opraveny); na Windows i Ubuntu je ale okno dál vysoké přes celou obrazovku s prázdnou plochou pod tlačítky (část návrhu „okno velké podle obsahu“). Ve Windows navíc „Začít znovu“ padá, viz U-118.

Ověřeno 0.3.0-rc.5: okno Začít znovu má na Windows i Ubuntu velikost podle obsahu a vzhled appky; závěrečné okno odinstalace na Ubuntu je světlé.

## U-100 Seznam projektů ukazuje „agent is working“ i u uzavřeného projektu a při vypnutém Linuxu
Stav: ověřeno (0.3.0-rc.4)
Kde: Hlavní okno → Projekty; Linux (kontejner), 1366×768; 0.3.0-rc.1
Problém: Po uzavření projektu a i po vypnutí Linuxu zůstává u projektu „claude is working · Linux is off“, případně „claude is working · Linux is running, this project isn't using it yet“. Uživatel nepozná, jestli agent opravdu něco dělá.
Návrh: „is working“ ukazovat jen při běžícím volání nebo příkazu; jinak „<agent> naposledy před X min“.

## U-101 Odmítnutí smazání připojeného profilu se ukáže pod oknem Nastavení
Stav: ověřeno (0.3.0-rc.2)
Kde: Nastavení → Profily prohlížeče → Delete u připojeného profilu; Linux (kontejner), 1366×768; 0.3.0-rc.1
Problém: Po kliknutí na Delete se v okně Nastavení nic nestane; hláška „The profile Práce cannot be deleted, it is attached…“ se objeví v detailu projektu za modálním oknem, kde ji uživatel nevidí.
Návrh: Hlášku ukázat v Nastavení u profilu (stejně jako chybu názvu).

## U-102 „Začít znovu“ předá okno staré verzi, která ještě běží na pozadí
Stav: ověřeno (0.3.0-rc.2)
Kde: první start 0.3.0 nad daty starší verze, která běží na pozadí z automatického startu; Ubuntu 26.04 i Windows 11 (nainstalovaná starší verze v Programs\boxmybot); 0.3.0-rc.1
Problém: Na pozadí běželo jádro 0.2.0. Po „Start over“ 0.3.0 přesune data stranou, sama skončí a otevře se okno staré 0.2.0 (úvodní obrazovka nad prázdnými daty). Uživatel pak používá starou verzi, aniž by to věděl.
Návrh: Před „Začít znovu“ (a vůbec při startu nové verze) běžící starší jádro ukončit, nebo uživateli říct, že běží starší verze, a nabídnout její ukončení.

## U-103 Okno Nastavení se při procházení Tabem neposune k zaměřenému prvku
Stav: ověřeno (0.3.0-rc.4)
Kde: Nastavení (modální okno), Ubuntu 26.04, okno appky 900×675; 0.3.0-rc.1
Problém: Při ovládání klávesnicí dostane fokus prvek pod viditelnou částí okna Nastavení (např. „New profile“), ale obsah se neposune, takže uživatel nevidí, kde je. V menším okně appky se k profilům prohlížeče bez myši nedostane. Kolečko myši okno posouvá.
Návrh: Při přesunu fokusu posunout obsah tak, aby zaměřený prvek byl vidět (běžné chování posuvných oblastí).

## U-104 Vybraný, ale nepřipojený profil omezuje agenta na „pouze prohlížení“
Stav: ověřeno (0.3.0-rc.2)
Kde: Detail projektu → Prohlížeč projektu, profily S5; Ubuntu 26.04; 0.3.0-rc.1
Problém: Po výběru profilu Ucty v rozbalovacím seznamu (a kliknutí na Attach, které se v okně neprojevilo) agent dostával u `browser_fill`, `browser_click` a `browser_download` chybu `browser/view_only` s názvem profilu Ucty. Přitom Nastavení ukazovalo Ucty jako „not attached“, detail projektu nabízel znovu Attach a ruční okno hlásilo „no profile, data are not saved“. Podle `browser/R11` má projekt bez připojeného profilu plné ovládání. Stav připojení v jádře a v okně se rozchází.
Návrh: Režim profilu uplatňovat jen u skutečně připojeného profilu. Po kliknutí na Attach okno hned ukáže výsledek („Attached to this project“), nebo chybu.

## U-105 Prázdná záložka v ručním okně prohlížeče spadne („Aw, Snap! Error code 9“)
Stav: ověřeno (0.3.0-rc.2)
Kde: profily S4, ruční okno prohlížeče; Ubuntu 26.04, Firefox; 0.3.0-rc.1
Problém: Po otevření ručního okna (s profilem i bez něj, opakovaně) je první záložka Chromia „New Tab“ spadlá s „Aw, Snap! Something went wrong… Error code 9“. Po zadání adresy stránka funguje, ale první dojem je, že prohlížeč nefunguje.
Návrh: Ruční okno otevírat na prázdné stránce (`about:blank`) nebo na adrese serveru projektu, případně opravit pád stránky nové záložky.

## U-106 Agent nevidí přihlášení, které uživatel udělal v ručním okně s profilem
Stav: ověřeno (0.3.0-rc.2)
Kde: profily S4 (kritérium splnění `browser/R8`); Ubuntu 26.04; 0.3.0-rc.1
Problém: S připojeným profilem Ucty jsem se v ručním okně přihlásil na stránce serveru projektu (server dostal `user=profil1` a nastavil cookie na 1 den), záložku zavřel a agent pak `browser_open` na tutéž stránku (i po `browser_close`) viděl „Nepřihlášen“. Přihlášení se do relace agenta nepřeneslo, takže hlavní případ použití profilu nefunguje.
Návrh: Relace agenta má používat tentýž profil (cookies) jako ruční okno. Do testu přidat kritérium `browser/R8`: ruční přihlášení, zavřít, agentův snímek ukáže přihlášenou stránku.

## U-107 Ruční okno se po relaci agenta neotevře (502 Bad Gateway, pak černá plocha)
Stav: ověřeno (0.3.0-rc.2)
Kde: profily S4, ruční okno; Ubuntu 26.04; 0.3.0-rc.1
Problém: Po relaci agenta s profilem (`browser_close`, `browser_open`) jsem klikl na Open browser. Záložka ukázala „502 Bad Gateway“, po Try Again „Unable to connect“, a po zavření a novém otevření jen černou plochu. V Linuxu běží Xvfb, x11vnc a websockify pod uživatelem profilu, ale Chromium ne. Pruh nahoře přitom tvrdí „The agent is not using the browser“. Uživatel nemá jak pokračovat.
Návrh: Před ručním oknem ukončit relaci agenta (uživatel má přednost) a Chromium spolehlivě spustit. Když nenaběhne, ukázat v záložce chybu s radou, ne černou plochu.

## U-108 Tlačítko Připojit profil je šedé bez vysvětlení, dokud projekt nepoužívá Linux
Stav: ověřeno (0.3.0-rc.4)
Kde: Detail projektu → Prohlížeč projektu, profily S3; Linux (kontejner); 0.3.0-rc.2
Problém: U projektu beta (agent ho ještě nepoužil, Linux vypnutý) šlo v rozbalovacím seznamu vybrat profil Prace, ale tlačítko Attach zůstalo šedé a okno neřeklo proč. Po povolení projektu agentovi a startu Linuxu stejný postup fungoval. Uživatel, který chce profil připravit předem, neví, co má udělat.
Návrh: Připojení profilu povolit i bez běžícího Linuxu (jde jen o záznam), nebo u šedého tlačítka napsat, co je potřeba (např. „Připojit jde, až agent projekt použije“).


## U-109 Při výchozí paměti Linuxu 512 MB nefunguje ruční okno prohlížeče a Chromium agenta padá
Stav: ověřeno (0.3.0-rc.3)
Kde: Detail projektu → Prohlížeč projektu (Open browser), agent `browser_open`; Ubuntu 26.04, KVM, čistá instalace (paměť Linuxu 512 MB je výchozí); 0.3.0-rc.2 (Linux dist z 26. 12. 05:49)
Problém: Při 512 MB ukázalo ruční okno jen černou plochu, a to hned napoprvé bez profilu i opakovaně. V Linuxu běžely Xvfb, x11vnc a websockify, ale Chromium ne. Pruh nahoře přitom hlásil „The agent is not using the browser“. Každé další kliknutí na Open browser spustilo další sadu Xvfb, x11vnc a websockify a staré zůstaly běžet. Agentův `browser_open` pak skončil `browser/exited_early`, kód 137 (Chromium zabit). Diagnostika řekla jen „built-in browser didn't start“ a o paměti nic. Po přepnutí na 2048 MB a restartu appky vše fungovalo (U-105, U-107 opraveny). Naměřeno při 2048 MB s ručním oknem na about:blank: v Linuxu obsazeno 464 MB z 1974 MB. Specifikace (`runtime.md` §Co ověřit 11, `platform/R8`) počítá s během prohlížeče při výchozích 512 MB.
Návrh: Prohlížeč zprovoznit při 512 MB, nebo při instalaci doplňku Prohlížeč výchozí paměť zvýšit či k tomu vyzvat. Při nedostatku paměti ukázat srozumitelnou chybu s radou „zvyšte paměť Linuxu v Nastavení“, ne černou plochu. Neúspěšné nebo opakované relace ručního okna ukončovat. Číslo měření patří také editorovi specifikace.

## U-110 Ruční okno prohlížeče ukazuje varování „unsupported command-line flag … Stability and security will suffer“
Stav: ověřeno (0.3.0-rc.3)
Kde: Detail projektu → Prohlížeč projektu → Open browser, s profilem i bez; Ubuntu 26.04; 0.3.0-rc.2
Problém: Pod adresním řádkem Chromia je při každém otevření žlutá lišta „You are using an unsupported command-line flag: --gaia-url=http://127.0.0.1:9. Stability and security will suffer.“ Uživatel, který se má v tomto okně přihlašovat ke svým účtům, čte, že bezpečnost utrpí.
Návrh: Přihlašování do Googlu v prohlížeči vypnout způsobem, který varování nevyvolá (zásady prohlížeče místo přepínače), případně lištu potlačit.

## U-111 Snímek stránky za běžící relace agenta hlásí, že prohlížeč používá „jiný projekt“
Stav: ověřeno (0.3.0-rc.3)
Kde: `take_screenshot` po `browser_open` ve stejném projektu web1; Ubuntu 26.04; 0.3.0-rc.2
Problém: Agent otevřel stránku `browser_open` a pak zavolal `take_screenshot` (port 8000) ve stejném projektu. Po 30 s dostal „browser/busy: the browser in Linux is used by another project right now; only one browser runs at a time. Try again in a while“. Žádný jiný projekt neexistoval; prohlížeč držela vlastní relace agenta. Po `browser_close` snímek prošel za 1,4 s. Agent tak čeká a zkouší znovu, místo aby relaci zavřel.
Návrh: Když prohlížeč drží relace téhož projektu, snímek v ní udělat, nebo vrátit chybu s radou „zavři relaci browser_close“. Neříkat „jiný projekt“.

## U-112 Po pádu Chromia z nedostatku paměti okno radí „zkusit znovu“ a o paměti mlčí
Stav: nejde vyvolat (0.3.0-rc.4)
Kde: Hlavní okno (chybový pruh a upozornění), agent `take_screenshot`; Ubuntu 26.04, KVM, čistá instalace s výchozí pamětí 512 MB; 0.3.0-rc.3
Problém: Po instalaci doplňku na žádost agenta prošlo při 512 MB několik snímků, pak Chromium zabil nedostatek paměti. Agent dostal správně `browser/out_of_memory` s radou nezkoušet znovu a zvýšit paměť na 1024 MB. Okno ale ukázalo jen „The built-in browser unexpectedly stopped, so the agent didn't get a screenshot of the page. It can try again. If it keeps happening, run diagnostics.“ s tlačítkem Run diagnostics; o paměti ani o nabídce zvýšit ji na 1024 MB nic. Uživatel a agent tak dostanou protichůdné rady. Volání těsně před pádem navíc vrátilo jen `navigation_error: net::ERR_ABORTED` bez příznaku chyby.
Návrh: Při pádu Chromia kvůli paměti ukázat v okně tutéž nabídku jako v detailu projektu („Prohlížeč potřebuje aspoň 1024 MB… Zvýšit paměť Linuxu na 1024 MB“), ne obecnou chybu s radou zkusit znovu.

0.3.0-rc.4: při 512 MB Chromium nespadl (agentovy snímky na Ubuntu i Windows prošly), okno místo toho předem nabízí zvýšení paměti. Situaci z nálezu jsem nevyvolal; neověřeno.

## U-113 Instalace doplňku přerušená restartem Linuxu hlásí chybu repozitáře Debianu
Stav: ověřeno (0.3.0-rc.5)
Kde: Detail projektu → Prohlížeč projektu; Ubuntu 26.04; 0.3.0-rc.3
Problém: Po aktualizaci na rc.3 se doplněk Prohlížeč začal sám doinstalovávat. Během toho jsem v nabídce paměti klikl „Raise and restart“; Linux se restartoval a instalace skončila hláškou „The installation failed: the Debian repository did not provide the packages. Try again later.“ (záznam `addons/apt_failed`, `repository_error`, 12,7 s). Internet i repozitář fungovaly; Try again hned nato instalaci dokončil za 137 s. Hláška posílá uživatele hledat chybu jinde a radí čekat.
Návrh: Instalaci přerušenou restartem Linuxu po startu sama dokončit, nebo hlásit „instalace byla přerušena restartem Linuxu“ s Zkusit znovu; dialog zvýšení paměti může upozornit, že probíhající instalace doplňku se přeruší.

0.3.0-rc.4 (Ubuntu, naživo): falešná chyba repozitáře zmizela, ale instalace sama nepokračuje, jak slibuje changelog („continues by itself“).
- Zvýšit a restartovat během instalace z detailu projektu: po restartu Linuxu je doplněk tiše „not installed“, v detailu zase tlačítko „Install the Browser add-on“, žádná hláška, v záznamech po přerušení nic.
- Vypnout Linux během instalace na žádost agenta: žádost se vrátí na Install/Decline, Linux zůstane vypnutý, agent dostává dál `addon_preparing` (6× za 3 min) a Linux se jeho požadavky nespustí, dokud uživatel znovu neklikne Install. Dialog Vypnout Linux neříká, že se přeruší instalace doplňku.

Ověřeno 0.3.0-rc.5 (Ubuntu, naživo): Vypnout Linux během instalace upozorní („Turning off interrupts it…“), po vypnutí okno řekne „The installation was interrupted by turning off Linux.“ s Install again; po Raise and restart během instalace instalace sama pokračovala a dokončila se (286 s).

## U-114 Ve Windows v softwarovém režimu zamrzne Linux při instalaci doplňku Prohlížeč
Stav: ověřeno (0.3.0-rc.4)
Kde: Žádost agenta o doplněk → Nainstalovat; Windows 11 bez rychlé virtualizace (TCG, „Virtualizace je vypnutá v nastavení BIOS/UEFI“); 0.3.0-rc.3; opakovaně při 512 MB i 1024 MB
Problém: Asi 30 s až 2 min po kliknutí Nainstalovat přestane QEMU úplně pracovat (spotřeba procesoru se několik minut nemění, vlákna čekají, poslední zápis do `system.qcow2` v okamžiku zamrznutí). Appka po dvou minutách ukáže „Linux už dvě minuty neodpovídá…“, žádost se dál točí „Pracuji na tom…“ a agent dostává donekonečna `addon_preparing`. Po Vypnout Linux zůstane chybový pruh i točící se žádost; Nastavení pak ukáže „selhalo – Instalace se nepovedla: repozitář Debianu balíčky nevydal. Zkuste to později znovu.“ (nepravdivý důvod, viz U-113). Obyčejný `install_package jq` ve stejném Linuxu projde za 18 s, problém je jen u Prohlížeče. Prohlížeč ani ruční okno se tak ve Windows bez rychlé virtualizace nedají použít a scénáře prohlížeče ve Windows nešly projít.
Návrh: Najít příčinu zamrznutí QEMU (instalace velkého balíčku v TCG na Windows); do té doby aspoň zamrznutí poznat, instalaci ukončit a říct pravdivý důvod s radou (zapnout rychlou virtualizaci). Po Vypnout Linux zrušit točící se stav žádosti a chybový pruh.

Ověřeno 0.3.0-rc.4 (Windows, TCG, 512 MB): instalace doplňku Prohlížeč doběhla za 9 min, Linux nezamrzl, agent dostal snímek.

## U-115 Kontrola po neúspěšné instalaci doplňku říká „není nainstalovaný“ a radí spustit znovu
Stav: ověřeno (0.3.0-rc.5)
Kde: Zkontrolovat, že vše funguje; Windows 11; 0.3.0-rc.3; doplněk Prohlížeč ve stavu „selhalo“
Problém: Krok Webový server ukázal „přeskočeno – doplněk Prohlížeč není nainstalovaný; nainstalujte ho v Nastavení, jen když ho potřebujete“ a souhrn „1 krok se nepodařilo ověřit. Důvod je u kroku; spusťte kontrolu znovu.“ Doplněk ale nainstalovat zkoušel a selhal; specifikace (doplňky S5, `addons/R4`) chce u stavu selhalo chybu s radou nainstalovat znovu. Spustit kontrolu znovu nic nezmění.
Návrh: U stavu selhalo hlásit chybu „Instalace Prohlížeče selhala“ s Zkusit znovu; souhrn ať neradí opakovat kontrolu, když důvod opakováním nezmizí.

0.3.0-rc.4: stav „selhalo“ se nepodařilo vyvolat (přerušená instalace teď končí jako „nenainstalovaný“, viz U-113); neověřeno.

Ověřeno 0.3.0-rc.5 (Windows): po selhání instalace Nastavení ukazuje „selhalo“ s důvodem a Zkusit znovu.

## U-116 Ve Windows zůstane ruční okno prohlížeče prázdné
Stav: ověřeno (0.3.0-rc.7, Windows 11 virtuál, WHPX)
Kde: Detail projektu → Prohlížeč projektu → Otevřít prohlížeč; Windows 11 (TCG), Edge, 1024 MB; 0.3.0-rc.4; s profilem i bez
Problém: Záložka se otevře s horním pruhem (projekt, profil, „Agent prohlížeč nepoužívá“), s profilem ukáže „Linux se spouští…“, pak zůstane šedá prázdná plocha i po 3 minutách. Agent během toho dostal `browser/in_use_by_user` jen jednou na pár sekund, pak zase normálně snímky – ruční relace tedy skončí hned po otevření, záložka to neřekne. Po F5 Edge hlásí ERR_CONNECTION_REFUSED. Na Ubuntu ruční okno funguje (rc.3). Přihlášení do profilu ve Windows tím nejde (profily S4, S6).
Návrh: Zjistit, proč ruční relace ve Windows končí; když skončí, ukázat v záložce důvod a možnost otevřít znovu.

## U-117 Agent dostane token projektu ze šablony dřív, než existuje první uložený stav
Stav: ověřeno (0.3.0-rc.7, Linux)
Kde: request_project s create a template; Windows 11; 0.3.0-rc.4
Problém: Hned po povolení agent spustil `git log` a dostal „fatal: your current branch 'main' does not have any commits yet“; o 15 s později commit „Projekt ze šablony valid-web-v-pythonu“ existoval. Agent může začít pracovat nad projektem bez prvního stavu (templates/R1 bod 2) a jeho první commit pak obsahuje i soubory šablony.
Návrh: Token vrátit až po uložení prvního stavu.

## U-118 Ve Windows „Začít znovu“ shodí appku
Stav: ověřeno (0.3.0-rc.5)
Kde: první start 0.3.0-rc.4 nad daty starší verze (Programs\boxmybot); Windows 11, 1920×1200
Problém: Po kliknutí Začít znovu okno zamrzne („Neodpovídá“) a appka skončí; v záznamu `app/panic` v `src/backend/wgpu_core.rs:3561`. Data se nepřesunula (žádná složka backup-*), takže při dalším spuštění se okno ukáže znovu a pád se opakuje (2×). Uživatel se z toho stavu bez ručního mazání dat nedostane. Na Ubuntu Začít znovu funguje. V rc.2 ve Windows fungovalo (U-102).
Návrh: Opravit pád (pravděpodobně souvisí se změnou vzhledu okna z U-99) a přidat test spuštění Začít znovu ve Windows.

Ověřeno 0.3.0-rc.5 (Windows): Začít znovu nespadne, data přesunuta do backup-<čas> v Local i Roaming. Viz U-119.

## U-119 Ve Windows se po „Začít znovu“ neukáže okno appky
Stav: ověřeno (0.3.0, Windows dist 27. 12. 02:59, bez WHPX) – okno 0.1.0 otevřené → spuštění 0.3.0: 0.1.0 skončilo a okno 0.3.0 (úvodní obrazovka) se ukázalo napoprvé; Začít znovu nad starými daty nevyvoláno
Kde: první start 0.3.0-rc.5 nad daty 0.1.0; Windows 11, 1920×1200
Problém: Po kliknutí Začít znovu okno zmizí a appka běží dál (jádro i okno v procesech, ikona v oznamovací oblasti), ale žádné okno se neukáže. Ani nové spuštění boxmybot.exe okno nevyvolá; ukázalo se až po kliknutí na ikonu v oznamovací oblasti. Uživatel si pomyslí, že appka spadla. Na Ubuntu se po Začít znovu rovnou ukáže úvodní obrazovka.
Návrh: Po Začít znovu ukázat úvodní obrazovku stejně jako na Ubuntu; nové spuštění exe má okno vždy přivést dopředu.

## U-120 Ve Windows v softwarovém režimu selže instalace Prohlížeče kontrolou („nainstaloval se, ale nefungoval“)
Stav: ověřeno (0.3.0, Windows dist 27. 12. 02:34, bez WHPX/TCG, 512 MB) – instalace z Nastavení doběhla do 10 min, stav „nainstalovaný, zabírá 896 MB“
Kde: žádost agenta o snímek → Nainstalovat; Windows 11 (TCG), paměť 512 MB (výchozí po Začít znovu); 0.3.0-rc.5
Problém: Instalace běžela 13 min (`addon_install` 794 s) a skončila `addons/check_failed`: okno „Doplněk se nainstaloval, ale nefungoval, a proto byl zase odebrán. Zkuste znovu.“, agent `addon_install_failed (check_failed)`. V rc.4 se za stejných podmínek (512 MB, TCG) doplněk nainstaloval za 9 min. Uživatel ve Windows bez rychlé virtualizace se k prohlížeči nedostane a hláška neříká proč (pravděpodobně pomalá kontrola nebo málo paměti). Zkusit znovu po zvýšení na 1024 MB: viz doplnění.
Návrh: Zjistit příčinu selhání kontroly v TCG; pokud jde o paměť nebo časový limit kontroly, říct to a nabídnout zvýšení paměti místo „Zkuste znovu“.

## U-121 GitHub při připojení ukazuje staré jméno „MCP Buddy“
Stav: ověřeno (0.3.0, dist 27. 12. 01:24) – stránka ukazuje „Authorize BoxMyBot“, „BoxMyBot by NašeApka“ s logem
Kde: Záloha na GitHub → Připojit GitHub → stránka GitHubu „Authorize …“; Linux (Ubuntu 26.04), 0.3.0 (dist 26. 12. 20:55)
Problém: Na schvalovací stránce GitHubu stojí „Authorize MCP Buddy“, „MCP Buddy by NašeApka“, přestože uživatel připojuje BoxMyBot. Uživatel neví, komu dává plný přístup k soukromým repozitářům, a může přihlášení odmítnout jako podezřelé. Porušuje constraints/R7 (jméno MCP Buddy se nikde nepoužívá).
Návrh: Přejmenovat OAuth aplikaci na GitHubu na BoxMyBot (popř. i logo a adresu na boxmybot.com). Jde o nastavení aplikace na GitHubu, ne o kód; když ho implementátor nemá v rukou, předat člověku.

## U-122 Bez výchozí klíčenky v Linuxu připojení GitHubu selže zavádějící hláškou a „Zkusit znovu“ začne celé přihlášení od začátku
Stav: ověřeno (0.3.0, Linux dist 27. 12. 02:06, Ubuntu) – varianta se zamčenou klíčenkou: srozumitelná hláška bez technického dovětku, Try again jen znovu uložil přihlášení; varianta bez výchozí klíčenky neověřena
Kde: Záloha na GitHub → po schválení v prohlížeči; Linux (Ubuntu 26.04, automatické přihlášení, bez klíčenky „Login“), 0.3.0
Problém: Po úspěšném schválení na GitHubu appka hlásí „The system keyring isn't running or is locked … (Couldn't access platform storage: SS error: result not returned from SS API)“. Klíčenka přitom běží, jen v ní chybí výchozí sbírka; rada „odemkněte ji v Hesla a klíče“ nesedí a technický dovětek uživateli nic neřekne. Po založení klíčenky „Try again“ nezkusí jen uložit získaný token, ale vygeneruje nový kód a uživatel musí celé schválení na GitHubu projít znovu.
Návrh: Když výchozí sbírka chybí, požádat systém o její založení (systém sám ukáže okno „Zvolte heslo pro novou klíčenku“) nebo to srozumitelně popsat; technický detail dát jen do záznamů. Získaný token držet v paměti a „Zkusit znovu“ jen zopakovat uložení.

## U-123 V dialogu Záloha na GitHub se po kliknutí tlačítka posunou a pod kurzor se dostane „Odpojit GitHub“
Stav: ověřeno (0.3.0, Linux dist 27. 12. 02:06, Ubuntu) – horní okraj dialogu drží, Odpojit oddělené čarou
Kde: Záloha na GitHub → nabídka zálohy nastavení → Zapnout zálohu; Linux (Ubuntu), 1680×1050 plocha, 0.3.0
Problém: Dialog po každé změně stavu (Pracuji s GitHubem…, nabídka zálohy, hotovo) mění výšku a znovu se centruje, takže tlačítka skáčou. Po kliknutí na „Turn on backup“ se na téměř stejné místo přesune červené „Disconnect GitHub“; při prvním pokusu jsem tak místo zapnutí zálohy otevřel potvrzení odpojení. Hrozí omylem spuštěná nebezpečná akce (byť s potvrzením).
Návrh: Ukotvit dialog nahoře (měnit výšku jen směrem dolů) nebo držet stálou výšku; nebezpečné „Odpojit“ dát na stálé místo dál od akčních tlačítek.

## U-124 Úspěšné potvrzení obnovovacího kódu se ukazuje jako varování a mluví o „starém kódu“
Stav: ověřeno (0.3.0, Linux dist 27. 12. 02:06, Ubuntu) – výměna kódu: neutrální text se zmínkou o starém kódu; „Turn off settings backup“ odděleně; text u prvního kódu neověřen (kód už existoval)
Kde: Nastavení → Záloha hesel → Vytvořit obnovovací kód → Potvrdit; Linux (Ubuntu), 0.3.0
Problém: Po správně opsaném kódu se zobrazí oranžový (varovný) text „The code matches. Password backup is on with the new code; the old code won't open new backups.“ – u prvního kódu žádný starý není a barva vyvolává dojem chyby. Zároveň tlačítko „Turn off backup“ stojí v oddílu Záloha hesel, ač vypíná celou zálohu nastavení – není jasné, co vypne.
Návrh: Úspěch ukázat neutrálně/zeleně, větu o starém kódu jen při výměně kódu. „Vypnout zálohu“ přesunout do oddílu Záloha nastavení, případně ho přejmenovat na „Vypnout zálohu nastavení“.

## U-125 Detail projektu po odeslání zálohy agentem dál hlásí „poslední změny ještě nejsou zálohované“
Stav: ověřeno (0.3.0-rc.6, 30. 12.)
Kde: detail projektu → GitHub záloha; Linux (Ubuntu 26.04), okno ~900×680, 0.3.0 (dist 27. 12. 01:24)
Problém: Agent uložil a přijal změnu a vydal verzi v2, pak `git push --follow-tags` úspěšně odeslal main i značku (git hlásí `unpushed_states: 0`). Detail projektu ale ještě nejméně 90 s ukazoval „The latest changes aren't backed up yet. Ask the agent to save and send them.“ s tlačítkem Copy message for the agent a „Last backup: just now“ se nezměnil. Upozornění zmizelo až po dalším volání agenta. Uživatel tak vidí výzvu k akci, která je už hotová, a může agenta zbytečně úkolovat.
Návrh: Po odeslání z Linuxu (appka ho sama kontroluje mimo Linux, github/R7) hned obnovit stav zálohy v detailu včetně času poslední zálohy.

## U-126 Ve Windows se zapnutou Windows Hypervisor Platform appka rychlou virtualizaci nepoužije, i když ve stejném počítači funguje
Stav: ověřeno (0.3.0-rc.6, Windows 11 virtuál, WHPX: acceleration whpx, okno „Linux běží s rychlou virtualizací“)
Kde: hlavní okno / diagnostika (instalace-a-start S3a, varianta s WHPX); Windows 11 (virtuál, HypervisorPlatform Enabled, HypervisorPresent True, VBS běží), okno 1366×768; 0.3.0 (Windows dist 27. 12. 00:50)
Problém: Appka hlásí „Linux běží v pomalém softwarovém režimu. Windows Hypervisor Platform je zapnutá, ale Linux ji nemohl použít, protože se s ní nespustil.“ Záznam: `acceleration_fallback`, `linux/whpx_start_failed`, pak `acceleration: tcg`. Přitom ruční start přibaleného QEMU s `-accel whpx -M q35,usb=off,hpet=off -cpu max,tsc=off -smp 2 -m 512` a stejným jádrem a initramfs nabootuje Linux za 2,8 s; QEMU jen vypíše na stderr varování „WHPX: Failed to set register 00002095, hr=c0350005“ (2×) a „host doesn't support requested feature: CPUID[eax=80000001h].ECX.svm“. Uživatel s funkční WHPX tak zůstane v pomalém režimu (instalace Prohlížeče 9–13 min místo desítek sekund). Hláška je pravdivá, ale neměla by nastat.
Návrh: Zjistit, proč start s WHPX appka vyhodnotí jako selhání (pravděpodobně považuje varování na stderr nebo pomalejší první start za chybu); do záznamu ukládat poslední řádky stderr QEMU, ať jde příčinu dohledat.

## U-127 Potvrdit a Odmítnout u žádosti o novou verzi šablony nic neudělají
Stav: ověřeno (0.3.0-rc.6, 30. 12.)
Kde: hlavní okno → žádost „New version of template … for project …“ (šablona ze souboru, 1.0 → 1.2); Linux, 1366×768, 0.3.0 (dist 30. 12. 03:24)
Problém: Po kliknutí na Deny i na Confirm (myší i mezerníkem, opakovaně, s minutovým čekáním) se nic nestane: žádost zůstane, projekt nedostane uložený stav „Před zapracováním…“, zapracovaná verze zůstane 1.0. Uživatel nemůže novou verzi šablony ani přijmout, ani odmítnout; zapracování (templates/R11, R12) nejde vůbec spustit.
Návrh: Odmítnout žádost zavře beze změny projektu; Potvrdit uloží stav projektu a založí rozpracované zapracování podle spec/features/templates §Kontrola a nabídka verze a §Zapracování.

## U-128 Detail projektu hlásí „The template is up to date“, i když čeká novější verze
Stav: ověřeno (0.3.0-rc.6, 30. 12.)
Kde: detail projektu → oddíl Template; Linux, 1366×768, 0.3.0 (dist 30. 12. 03:24)
Problém: Šablona má přijatou verzi 1.2, projekt má zapracovanou 1.0. Po restartu appky žádost o verzi z hlavního okna zmizela a detail projektu ukazuje „Test aktualizace, applied version 1.0 – The template is up to date.“ Uživatel se mylně dozví, že je vše aktuální, a nemá jak novou verzi vyvolat (u šablony ze souboru detail tlačítko kontroly nemá).
Návrh: U šablony ze souboru je nová verze přijatá verze vyšší než zapracovaná (spec §Kontrola a nabídka verze); detail má ukázat „verze čeká na potvrzení“ se Zobrazit změny a Potvrdit a žádost má být v hlavním okně i po restartu.

## U-129 Nahrání nové verze šablony běží v okně „Add template…“ s textem „can't be added“
Stav: ověřeno (0.3.0-rc.6, 30. 12.)
Kde: Project templates → Upload a new version…; Linux, 1366×768, 0.3.0 (dist 30. 12. 03:24)
Problém: Okno nové verze má titulek „Add template…“ a odmítnutí zní „The template can't be added. The file is a different template.“ / „Version 1.0 is not newer than 1.0.“ Uživatel nepřidává šablonu, ale nahrává novou verzi; text mate. U odmítnutí stejné/nižší verze se navíc pod chybou ukazuje celý náhled obsahu s políčkem pro chráněné soubory, které nejde použít.
Návrh: Titulek „Upload a new version…“ a text „The new version can't be uploaded: …“; při odmítnutí ukázat jen důvod a Zrušit.

## U-130 Text v detailu projektu „The state of the project before it is saved and you can return to it.“ nedává smysl
Stav: ověřeno (0.3.0-rc.7, Linux)
Kde: detail projektu → Template, rozpracované zapracování; Linux, 1366×768, 0.3.0-rc.6
Problém: Věta je gramaticky rozbitá („before it is saved“), uživatel nepozná, co se uložilo.
Návrh: „The project's state before the update is saved and you can return to it.“ (a odpovídající překlady).

## U-131 Detail projektu po odebrání šablony ukazuje místo názvu šablony UUID
Stav: ověřeno (0.3.0-rc.7, Linux)
Kde: detail projektu → Template po odebrání šablony ze seznamu; Linux, 1366×768, 0.3.0-rc.6
Problém: Řádek zní „5b7c1e2a-9f3d-4c8b-a1e6-0d2f7b3c9e41, applied version 1.2“. Uživatel neví, o jakou šablonu šlo.
Návrh: Pamatovat si u projektu i název šablony a ukázat „Test aktualizace, applied version 1.2 – the template was removed…“.

## U-132 Otevřený detail projektu neobnoví stav šablony
Stav: ověřeno (0.3.0-rc.7, Linux kontejner + Ubuntu)
Kde: detail projektu → Template, šablona z odkazu; Linux (Ubuntu 26.04), 0.3.0-rc.6
Problém: Po Deny u žádosti a pak po kontrole, kdy zdroj vrátil 404, ukazoval otevřený detail dál „The template is up to date.“; seznam šablon přitom už hlásil neplatný odkaz a appka měla v datech `invalid_link`. Správný stav se ukázal až po zavření a novém otevření detailu. Uživatel tak dostane po kliknutí na Check for a new version mylnou odpověď.
Návrh: Po skončení kontroly (i spuštěné z detailu) a po Deny obnovit oddíl Template v otevřeném detailu.

## U-133 Po zvýšení paměti Linuxu se v detailu ukáže „The operation failed: Channel send error“
Stav: ověřeno (0.3.0-rc.7, Ubuntu)
Kde: detail projektu → Changes and versions, po „Raise and restart“ z oddílu Browser of the project; Linux (Ubuntu 26.04), 0.3.0-rc.6
Problém: Při restartu Linuxu se v oddílu Změny a verze objeví červená technická hláška „The operation failed: Channel send error“. Uživatel nic nedělal se změnami, hláška je anglický interní text a straší.
Návrh: Obnovu stavu git během restartu Linuxu nehlásit jako chybu (zkusit znovu po startu); jinak srozumitelná hláška v jazyce appky.

## U-134 Při obnově ze zálohy appka hlásí „Project folder not found“ u projektu, který se právě stahuje
Stav: ověřeno (0.3.0-rc.6, Linux dist 30. 12. 05:38, čisté Ubuntu)
Kde: GitHub backup → Restore from backup na čistém počítači; Linux (Ubuntu 26.04), 0.3.0-rc.6
Problém: Hned po Restore from backup, zatímco se gh-test1 stahoval („Downloading projects“), vyskočilo okno „Project folder not found – The folder of project gh-test1 has disappeared…“ s červeným tlačítkem „I deleted the folder – delete data“ a seznam ukazoval „gh-test1 – folder not found“. Uživatel může na čistém počítači omylem smazat data právě obnovovaného projektu.
Návrh: Projekt, který se stahuje ze zálohy, nehlídat jako zmizelou složku; v seznamu ukázat „stahuje se“.

## U-135 Projekt stažený ze zálohy je přepnutý na starou větev změny místo hlavní větve
Stav: ověřeno (0.3.0-rc.6, Linux dist 30. 12. 05:38, čisté Ubuntu)
Kde: obnova ze zálohy / Download projects from GitHub, projekt gh-test1; Linux (Ubuntu 26.04), 0.3.0-rc.6
Problém: Na původním počítači byla poslední verze v3 na `main` (žádná rozpracovaná změna). Po stažení na čistém počítači je pracovní složka na větvi `change/2026-12-27-uvod` (stav „První“ z 27. 12.), takže chybí soubory z verzí v1–v3 (např. u125.txt). Uživatel vidí starý projekt a myslí si, že se změny ztratily.
Návrh: Po stažení přepnout na hlavní větev (github/R6, R9), případně na rozpracovanou změnu jen podle zálohovaného stavu projektu; zbylé vzdálené větve přijatých změn nepoužít.

## U-136 Odmítnutý dotaz UAC při zapínání zrychlení okno neoznámí
Stav: ověřeno (0.3.0-rc.7, Windows)
Kde: první spuštění → Zrychlení Linuxu → Zapnout → UAC „Ne“; Windows 11 (virtuál), okno ~900×670, 0.3.0-rc.6
Problém: Po odmítnutí UAC se okno vrátí na stejný krok bez jakékoli zprávy; záznam má `vm_acceleration_enable` `uac_denied`. Uživatel neví, že se nic nezapnulo (instalace-a-start S3a čeká srozumitelnou hlášku).
Návrh: Pod tlačítky ukázat „Windows nedostal souhlas správce, zrychlení se nezapnulo. Linux poběží v pomalém režimu; zapnout to jde i později v Nastavení.“


## U-138 Žádost o verzi šablony po připojení projektu k přejmenované složce ukazuje starý název
Stav: ověřeno (0.3.0-rc.8; nahlášeno 0.3.0-rc.7, Linux)
Kde: projekt ze šablony s čekající žádostí o novou verzi; složku `proj1` přejmenuji na `proj1x` → varování → Připojit k „proj1x“; Linux, okno 900×640
Problém: Seznam projektů už ukazuje `proj1x`, ale žádost nahoře dál píše „Nová verze šablony … pro projekt proj1“ (i po 30 s). Uživatel neví, kterého projektu se týká, a projekt `proj1` už neexistuje.
Návrh: Po připojení k jiné složce obnovit text čekajících žádostí podle nového názvu projektu.

## U-139 První kontrola po startu Linuxu hlásí, že se vestavěný prohlížeč nespustil
Stav: ověřeno (0.3.0-rc.8; nahlášeno 0.3.0-rc.7, Windows)
Kde: Windows 11 (virtuál, WHPX), doplněk Prohlížeč nainstalovaný; appka čerstvě spuštěná, Linux vypnutý → Zkontrolovat, že vše funguje
Problém: Krok Webový server skončí červeně „Webový server funguje, ale vestavěný prohlížeč BoxMyBot se nespustil…“, Podrobnosti `built-in browser: Page.enable: no answer`. Spustit znovu hned potom krok projde. Uživatel dostane falešnou chybu a návod volat AI, ač je vše v pořádku; stejně tak asi agent při prvním snímku po startu.
Návrh: Při prvním spuštění prohlížeče po startu Linuxu počkat déle nebo jednou zopakovat, než se krok označí za chybu.

## U-140 Při více čekajících žádostech zmizí obsah okna a nejde se k němu dostat
Stav: ověřeno (0.3.0-rc.8; nahlášeno 0.3.0-rc.7, Linux)
Kde: hlavní okno 800×600 (minimální velikost), dvě nabídky nové verze šablony + tři žádosti agenta o projekt (jedna o založení); němčina, tmavý režim
Problém: Pruh s žádostmi a chybami nahoře roste bez omezení a neposouvá se. Při pěti žádostech zabere celé okno: zmizí detail/seznam projektů i chyba „wiederholt sich derselbe Fehler“ s tlačítkem Diagnose starten, kolečko myši nic neposune. Už při třech žádostech zbývá na obsah asi třetina okna. ui/R15 chce, aby při 800×600 byl vidět seznam projektů a zbytek se posouval.
Pozn.: spec `ui.md` §Dialogy a vzhled výslovně dává čekající žádosti do pevné horní části nad posouvaným obsahem, bez omezení výšky – oprava patří nejdřív do specifikace (posláno editoru specifikace).
Návrh: Omezit výšku pruhu (např. nejvýš polovina okna) a dát mu vlastní posuvník, nebo ho posouvat spolu s obsahem; případně ukázat jen první žádosti a „a další 3 žádosti“.

## U-141 V Linuxu nejde spustit `uv`, takže agent nemůže podle pravidel založit Python prostředí
Stav: ověřeno (0.3.0-rc.8; nahlášeno 0.3.0-rc.7, Linux i Windows)
Kde: libovolný projekt (nový `novy-projekt` i starší `agproj`), příkaz agenta `uv venv ~/venv` nebo `uv --version`; Linux v kontejneru, dist 30. 12. 04:48
Problém: `bash: /usr/local/bin/uv: Permission denied` (exit 126). `ls -l /usr/local/bin` ukazuje `-rw-r--r-- root root uv` i `uvx`, chybí právo spuštění. Pravidla prostředí agentovi říkají „Put a Python environment in ~/venv (uv venv ~/venv)“ a spec `features/sandbox/linux.md` spoléhá na `uv` pro verze a prostředí. Náhradní `python3 -m venv` selže na chybějícím `ensurepip`. Agent tedy nemá jak nainstalovat Python balíček (uzavreni-projektu S4, projects/R20).
Návrh: V obrazu Linuxu nastavit `uv` a `uvx` jako spustitelné (0755) a přidat test, který v čerstvém projektu spustí `uv venv ~/venv`.

## U-142 Okno nepřebírá tmavý režim Windows za běhu
Stav: uzavřeno – známý limit podle šablony v60 (pokyn vedoucího vydání 64e92bdb4287)
Kde: Windows 11 (virtuál), Nastavení → Vzhled „Podle systému“; Windows přepnuto na tmavý režim (hlavní panel ztmavl)
Problém: Otevřené okno BoxMyBot zůstane světlé. Tmavé je až po zavření a novém otevření z ikony. Uživatel, který přepne režim večer, vidí appku jinak než zbytek systému (hlavni-okno S7: „okno přebírá režim“).
Návrh: Reagovat na změnu motivu systému (WM_SETTINGCHANGE „ImmersiveColorSet“) a přepnout vzhled hned; jde-li o chování šablony, předat do šablony.

## U-143 Přerušené automatické doinstalování Prohlížeče se už nedokončí a okno ukazuje „nainstalovaný“
Stav: ověřeno (opraveno v 0.3.0-rc.9, ověřeno v aktualizace/S2; nahlášeno 0.3.0-rc.8, Windows)
Kde: Windows 11 (virtuál, WHPX), Prohlížeč nainstalovaný; nová verze s jiným obrazem Linuxu → první start (log `system_replaced` 09:53 UTC) → doinstalování Prohlížeče začne samo → appku během něj ukončím (log `addon_install` `interrupted`, `app_ended`) → další start s rc.8 (`system_replaced` 10:05)
Problém: Doinstalování se už samo nespustí. Nastavení dál ukazuje „Prohlížeč – nainstalovaný, zabírá 896 MB“, ale disk Linuxu má 466 MB a kontrola i agent hlásí, že vestavěný prohlížeč nečekaně skončil (`exit code 3`, `the browser add-on is not installed`). Uživatel nemá jak poznat, že má Prohlížeč přeinstalovat; aktualizace S2 čeká, že se doinstaluje sám. (Ukončení appky během aktualizace je běžné – vypnutí počítače, odhlášení.)
Návrh: Po přerušeném doinstalování ho při dalším startu Linuxu spustit znovu; dokud neproběhne, ukazovat stav „instaluje se“ / „nedokončeno“, ne „nainstalovaný“. Drobnost: automatické doinstalování je v logu `actor: user`.

## U-144 Ve Windows se okno po spuštění appky ukáže až po 2–3 minutách
Stav: ověřeno (0.3.0-rc.9, 30. 12. 18:16 – po výměně obrazu obrazovka „BoxMyBot se spouští…“ do 8 s od spuštění)
Kde: Windows 11 (virtuál, WHPX); spuštění `boxmybot.exe` po výměně obrazu Linuxu (rc.7b v 09:49, rc.8 v 11:02 místního času)
Problém: Proces okna běží hned (`window_started` za 2 s) a Windows hlásí okno jako viditelné, ale na obrazovce není nic a kliknutí na ikonu nic neudělá; okno se vykreslí až za 2–3 minuty. U rc.7 (před výměnou obrazu) se okno po kliknutí na ikonu otevřelo hned. Uživatel si myslí, že se appka nespustila, a spouští ji znovu. Pravděpodobně souvisí s výměnou systémové části při startu.
Návrh: Okno ukázat hned a výměnu systémové části ukázat jako průběh („Připravuji novou verzi Linuxu…“).

## U-145 Ve Windows se instalace Prohlížeče nezrychlila
Stav: ověřeno (rc.11 uzavřeno jako splněné na skutečném Windows, WHPX 39 s; ve vnořeném windows11 známý limit)
Kde: Windows 11 (virtuál, WHPX zapnutá, 4 jádra, 4 GB), Nastavení → Doplňky → Prohlížeč → instalace, obraz c3c65a43
Problém: Instalace trvala 1023 s (17 min; log `addon_install` `ok`), dříve 13,7 min. Na Ubuntu (KVM) se stejným obrazem 177 s (dříve asi 10 min), takže zrychlení ze spec-26dbc550 / changelogu („asi třetina času“) ve Windows neplatí. Scénář doplnky S3a čeká méně než 10 minut.
Návrh: Prověřit zápis na disk ve Windows (qcow2 přes WHPX) – rozbalení balíčků; případně v changelogu zrychlení neslibovat pro Windows.

## U-146 Odinstalace Prohlížeče ve Windows selže a okno o tom mlčí
Stav: ověřeno (0.3.0-rc.9, 30. 12. 18:32 – odinstalace ok, stav „nenainstalovaný“)
Kde: Windows 11 (virtuál), Prohlížeč právě nainstalovaný (17 min), Linux běží → Nastavení → Odinstalovat
Problém: Po 36 s log `addon_uninstall` `uninstall_failed` a `addon_not_removed`, ale okno neukáže žádnou chybu, tlačítko se vrátí na Odinstalovat a stav zůstane „nainstalovaný, zabírá 896 MB“. Uživatel neví, že se nic neodebralo. Na Ubuntu stejný obraz odinstaluje za 31 s (disk 1,1 GB → 54 MB).
Návrh: Zjistit příčinu selhání ve Windows; při selhání ukázat srozumitelný důvod a Zkusit znovu (jako u nepovedené instalace).

## U-147 Němčina v kontrole: „da Schritt Internet fehlschlug“
Stav: ověřeno (0.3.0-rc.10, Linux dist 19:21, de: „übersprungen, weil der Schritt „Internet“ fehlgeschlagen ist“)
Závažnost: drobné
Kde: Prüfen, ob alles funktioniert – krok Erlaubte Domain, jazyky S1, Linux, 1366×768
Problém: Při přeskočení kroku kvůli selhání internetu stojí „übersprungen, da Schritt Internet fehlschlug“ – chybí člen a název kroku není odlišený, zní to strojově.
Návrh: „übersprungen, weil der Schritt „Internet“ fehlgeschlagen ist“ (obdobně zkontrolovat ostatní jazyky stejné hlášky).

## U-148 Hláška uzavření tvrdí věci, které neplatí
Stav: ověřeno (0.3.0-rc.10, Linux dist 19:21, de: bez zálohy „Die Sicherung auf GitHub ist nicht eingeschaltet.“; bez povolení „Kein Agent hat gerade eine Berechtigung dafür.“; s povolením věta o přístupu agenta zůstává)
Závažnost: drobné
Kde: detail projektu → Uzavřít projekt, uzavreni-projektu S1/S3, Linux, 1366×768
Problém: (1) U projektu bez zálohy na GitHub hláška píše „stavy neodeslané na GitHub: 0“ – uživatel nabude dojmu, že je vše odesláno, přitom záloha vůbec neběží. (2) U projektu, ke kterému žádný agent povolení nemá, hláška říká „Agent k němu má přístup dál a dalším požadavkem ho znovu použije.“
Návrh: Bez zálohy větu o GitHubu vynechat nebo napsat „záloha na GitHub není zapnutá“; větu o přístupu agenta ukazovat jen tehdy, když nějaký agent povolení má.

## U-149 „Linux běží v pomalém softwarovém režimu“, i když je vypnutý
Stav: ověřeno (0.3.0-rc.10, Linux dist 19:21 bez /dev/kvm: při vypnutém Linuxu jen „Linux ist aus, startet mit der nächsten Anfrage des Agenten“, věta o softwarovém režimu až po startu)
Závažnost: drobné
Kde: hlavní okno, oddíl Projekty, Linux (bez /dev/kvm), 1366×768
Problém: Pod seznamem projektů stojí současně „Linux běží v pomalém softwarovém režimu.“ a „Linux je vypnutý“ – protichůdné.
Návrh: Při vypnutém Linuxu psát „Linux poběží v pomalém softwarovém režimu“ (nebo větu skrýt).

## U-150 CHANGELOG.yaml přišel o celou historii
Stav: ověřeno (dist 30. 12. 14:20 – 152 položek; samoopravu napsal implementátor znovu, původní znění vráceno)
Závažnost: blokující
Kde: CHANGELOG.yaml (vstup user_changelog) i balíček boxmybot-0.3.0-x86_64-linux z 30. 12. 15:17, Linux
Problém: Soubor má jen 2 376 B a jedinou položku „Okno se ukáže hned, i když se appka ještě spouští“; všechny dřívější položky (0.0.1–0.3.0, včetně samoopravy, verzí šablon, rychlejších doplňků) zmizely. Uživatel v appce i v poznámkách k vydání neuvidí, co se změnilo, a vydání 0.3.0 z toho nejde udělat.
Návrh: Novou položku přidat na začátek stávajícího souboru a dřívější obsah obnovit (stav před 15:17).

## U-151 Obrazovka „BoxMyBot se spouští…“ je tmavá, hlavní okno potom světlé
Stav: ověřeno (0.3.0-rc.10, Ubuntu dist 19:21, start zpomalený pozastavením jádra: obrazovka spouštění světlá jako hlavní okno)
Závažnost: drobné
Kde: start appky (ui/R17), Linux, 1366×768, vzhled „podle systému“ (systém bez tmavého režimu)
Problém: Během startu je okno tmavé, po startu se přepne na světlé – blikne a působí jako dvě různé appky. Vzhled se má řídit stejným nastavením jako hlavní okno.
Návrh: Obrazovka spouštění bere motiv ze stejného nastavení (Podle systému / Světlý / Tmavý) jako hlavní okno.

## U-152 Na Linuxu věta o antiviru při pomalém startu
Stav: ověřeno (Linux rc.10: po 30 s jen „The start takes longer than usual…“; Windows rc.11: po 30 s „První spuštění po aktualizaci může trvat několik minut, protože antivirus kontroluje nové soubory. Nemusíte nic dělat.“)
Závažnost: drobné
Kde: start appky (ui/R17) po 30 s, Linux, 1366×768
Problém: Na Linuxu se po 30 s ukáže „První spuštění po aktualizaci může trvat několik minut, protože antivirus kontroluje nové soubory.“ – na Linuxu antivirus obvykle není, uživatele to mate (a start nebyl po aktualizaci).
Návrh: Větu o antiviru ukazovat jen ve Windows; na Linuxu a Macu obecně „Start trvá déle než obvykle. Nemusíte nic dělat.“

## U-153 V detailu projektu chybí řádek „Vzdálené servery (N)“
Stav: neplatný (30. 12. – řádek „Vzdálené servery (0)“ v detailu je, mezi Povolenými adresami a Změnami a verzemi; tester ho při posouvání přeskočil)
Závažnost: střední
Kde: detail projektu (ui/R3, ui/R12, remote/R2), Linux, dist 30. 12. 14:24, projekt uzavreni1
Problém: Detail ukazuje Text do pokynů, Zpřístupněné adresy, Povolené adresy, Změny a verze, Tajemství, Záloha, Povolení agentů, Prohlížeč, ale řádek „Vzdálené servery (0) ▸“ podle ui.md §Detail projektu a vis/projects/detail 01 v něm není. Uživatel se ke vzdáleným serverům projektu z okna nedostane.
Návrh: Doplnit řádek „Vzdálené servery (N)“, kliknutím otevřít oddíl (vis/projects/detail 04).

## U-154 Rozběhnutý příkaz agenta doběhne a vrátí výstup i po Odebrat
Stav: ověřeno (0.3.0-rc.10, Linux dist 19:21: sleep 40 odebraného agenta skončil project_access_required do 0,2 s po Entfernen, příkaz druhého agenta doběhl)
Závažnost: střední
Kde: Povolené projekty → Odebrat (mcp/R22, features/mcp/project-access.md §Odebrání a vypršení, test 44), Linux, dist 30. 12. 14:24
Problém: Claude (2 povolení) spustil v projektu `sleep 40; echo hotovo`, ChatGPT/Codex měl k témuž projektu vlastní povolení. Po 20 s jsem u Claude klikl Odebrat. Nové volání s tokeny Claude správně vrací project_access_required, ale rozběhnutý příkaz doběhl a agent dostal výsledek („hotovo“, exit 0) ještě 19 s po odebrání. Spec: „Rozpracovaná volání s tímto tokenem skončí chybou project_access_required“, test 44 „po odebrání v okně přestane platit do 1 s a příkazy projektu skončí“. (Možná to spec myslí jen pro projekt bez dalšího povolení – pak jde o nejasnost spec, ne o chybu.)
Návrh: Po Odebrat ukončit rozpracovaná volání s odebranými tokeny chybou project_access_required, i když projekt má povolení jiného agenta; nebo upřesnit spec.

## U-155 První instalace Prohlížeče po přerušené instalaci selže
Stav: ověřeno (0.3.0-rc.10, Ubuntu dist 19:21: instalace přerušená kill -9 po 30 s → položka „Installing an add-on was interrupted…“, repair_done addon_install, „Install again“ prošlo za 33 s, kontrola OK)
Závažnost: střední
Kde: samooprava S1 (repair/R1, addons/R2), Ubuntu virtuál (KVM), 0.3.0-rc.9 (Linux dist 30. 12. 17:26)
Problém: Instalaci Prohlížeče z Nastavení jsem po 35 s přerušil `kill -9` jádra i emulátoru. Po novém startu proběhla oprava (`repair_done` addon_install packages_cleaned), Nastavení správně ukázalo „not installed – The installation was interrupted by quitting the app.“ s Install again. Install again ale za 19 s skončil `addon_install` `check_failed` a okno: „The add-on was installed but did not work, so it was removed again. Try again.“ Teprve druhý pokus (Try again) prošel (55 s). Scénář čeká, že nová instalace po opravě projde.
Návrh: Po úklidu přerušené instalace uvést balíčkovací stav do pořádku tak, aby první nová instalace prošla (např. dokončit/očistit dpkg a mezipaměť stažených balíčků před dalším pokusem).

## U-156 Po přerušené odinstalaci Prohlížeče selže první kontrola a okno hlásí pád vestavěného prohlížeče
Stav: nejde vyvolat (rc.15 Ubuntu 08:24: odinstalace Prohlížeče skončí za 1,8–8 s jako ok, kill -9 do 2 s ji nepřeruší; po kill během ní stav „not installed“, kontrola bez hlášky o pádu, další instalace 5,6 s ok)
Závažnost: vážné
Kde: samooprava S1 krok 3 (odinstalace přerušená kill -9), hlavní okno + Check that everything works, Linux (Ubuntu), 1366×768 / okno 900×676
Problém: Po restartu appky a startu Linuxu se ukáže správně „Uninstalling an add-on was interrupted. I undid the unfinished changes; the add-on stays installed.“ a Nastavení ukazuje „installed“. Appka ale na pozadí Prohlížeč znovu instaluje (log: repair_done addon_uninstall 19:12:43, pak addon_install actor app 35 s). Kontrola puštěná v té době skončí červeně u Web serveru („the BoxMyBot built-in browser didn't start…“, nabídne Repair) a v hlavním okně se navíc objeví červená položka „The built-in browser unexpectedly stopped, so the agent didn't get a screenshot of the page…“. Uživatel, kterému appka právě napsala, že je vše v pořádku, tak vidí chybu a radu spustit diagnostiku. Za minutu už kontrola projde celá.
Návrh: Dokud po samoopravě běží doinstalace doplňku, ukazovat stav doplňku jako „dokončuje se instalace…“ (ne „installed“) a kontrolu Web serveru buď počkat na dokončení, nebo označit „přeskočeno – doplněk se právě dokončuje“; při doinstalaci nehlásit pád vestavěného prohlížeče.

## U-157 Poškozená systémová část Linuxu se sama neobnoví, Linux nejde spustit a okno mlčí
Stav: ověřeno (rc.15 Linux dist 31. 12. 08:39, Ubuntu 07:43: první 64 MB system.qcow2 přepsané, bez ručního Repair → system_replaced, Linux naběhl za 4 s, repair_done system_made_again, hláška „…made it again…“ jednou, kontrola OK, Prohlížeč se doinstalovává; za běhu appky (Turn off Linux, poškození, kontrola) 07:48 také OK; Windows 11 rc.15 09:13 OK – bez WHPX (tcg), obnova 19 s, start 47 s, hláška česky)
Závažnost: blokující
Kde: samooprava S4, hlavní okno + agent, Linux (Ubuntu, dist 30. 12. 19:21), okno 900×676
Problém: Appku jsem řádně ukončil (--quit) a v data/linux/system.qcow2 přepsal 64 MB od 1 MB náhodnými bajty. Po spuštění appky a prvním příkazu agenta se systémová část nevytvoří znovu: agent dostane „Linux cannot run: Linux did not start: BOXMYBOT-FAIL system disk“ (log linux start_failed, linux/control_connection_failed), hlavní okno dál ukazuje „Linux is off, it will start with the agent's next request“ a žádnou chybu ani informaci. Agent nemůže pracovat, dokud uživatel sám nespustí kontrolu a neklikne Repair u kroku Linux; teprve pak repair_done system_disk (system_made_again). Spec (repair/R2) čeká automatickou obnovu bez dotazu se zprávou „Systémová část Linuxu byla poškozená, proto jsem ji vytvořil znovu. Vaše projekty a domovy zůstaly beze změny. Doplňky se instalují znovu; balíčky, které si vyžádal agent, si agent vyžádá znovu.“ Ta se neukázala ani po ručním Repair.
Návrh: Při selhání startu s BOXMYBOT-FAIL system disk systémovou část hned automaticky vytvořit znovu podle spec, ukázat uvedenou zprávu a zapsat repair_done system_disk; stejnou zprávu ukázat i po Repair z kontroly.

## U-158 Agent dostane při druhém pokusu o start surový výstup qemu
Stav: ověřeno (rc.15 Linux, Ubuntu 08:17: Linux nejde spustit (poškozený obraz) → agent při 1. i 2. run_command dostane „Linux cannot run: the start of Linux failed at the step \"image\"; the user sees the problem in the BoxMyBot window…“, bez výpisu qemu; Windows 11 rc.15: QEMU zabito 60 s po Nainstalovat → „Instalaci přerušilo neočekávané ukončení Linuxu.“, Nainstalovat znovu prošlo napoprvé (902 s, tcg bez WHPX))
Závažnost: drobné
Kde: samooprava S4, odpověď run_command agentovi, Linux (Ubuntu)
Problém: Při druhém příkazu po poškození systémové části agent dostal „Linux cannot run: Linux ended while starting: qemu-system-x86_64: -chardev socket,id=port29,server=on,wait=on,path=/home/test/.cache/boxmybot/ports-…/29: info: QEMU waiting for connection on: …“ – technický výpis s cestou do domova uživatele, ze kterého agent nic nevyčte (první pokus vrátil srozumitelnější „BOXMYBOT-FAIL system disk“).
Návrh: Vracet agentovi stejnou srozumitelnou chybu s radou (co se stalo, co může udělat uživatel), surový výstup qemu jen do záznamů.

## U-159 Instalace doplňku po pádu Linuxu skončí jako „hotovo“, doplněk ale chybí
Stav: ověřeno (rc.13 Linux dist 31. 12. 06:56, Ubuntu: QEMU zabito 30 s po Install → „not installed“, „The installation was interrupted by Linux ending unexpectedly.“, Install again; Windows 11 rc.15 09:11: úvodní obrazovka bez lišty, jen core_started, --test „Finish setup…“ kód 1, po Pokračovat lišta, kontrola sama nespuštěna)
Závažnost: vážné
Kde: doplnky S9, Nastavení → Doplňky, take_screenshot, Linux (Ubuntu), 0.3.0-rc.11
Problém: Během instalace Prohlížeče (Install again) jsem v 21:18:45 násilně ukončil QEMU. Linux se znovu spustil, záznam v 21:18:58 hlásí `addon_install result ok`. Nastavení ukazuje „Browser installed, takes up 896 MB“ s tlačítkem Uninstall, hlavní okno přitom současně ukazuje proužek „Installing an add-on was interrupted. I undid the unfinished changes; you can install the add-on again.“ a disk Linuxu má 215 MB. Agent při `take_screenshot` dostane `browser/exited_early … last lines of Chromium stderr: the browser add-on is not installed`. Hláška ze scénáře („instalaci přerušilo neočekávané ukončení Linuxu“, nabídka Nainstalovat znovu) se neobjevila. Uživatel i agent tak dostanou protichůdné informace a z Nastavení nevyplývá, že má doplněk nainstalovat znovu.
Návrh: Pád Linuxu během instalace brát jako přerušení (ne úspěch); v Nastavení ukázat „instalaci přerušilo neočekávané ukončení Linuxu“ a Nainstalovat znovu; stav „installed“ odvozovat od skutečného obsahu Linuxu.

## U-160 Před souhlasem s licencí je dostupná celá lišta a kontrola spustí Linux
Stav: ověřeno (rc.13 Linux kontejner, čistý profil 1366×768: úvodní obrazovka bez lišty, v logu jen core_started; po Continue lišta je, kontrola se nespustila sama; --test před souhlasem: „Finish setup in the BoxMyBot window first.“, kód 1; Windows 11 rc.15 09:11: úvodní obrazovka bez lišty, jen core_started, --test „Finish setup…“ kód 1, po Pokračovat lišta, kontrola sama nespuštěna)
Závažnost: vážné
Kde: instalace-a-start S2, úvodní obrazovka, Linux (Ubuntu), 0.3.0-rc.11, čistý profil
Problém: Úvodní obrazovka („Welcome to BoxMyBot“, Continue) má nad sebou celou horní lištu: Stop work, Settings, About, GitHub backup, Check that everything works, Quit. Před kliknutím Continue jsem spustil Check that everything works: kontrola proběhla, spustila Linux (qemu běží, kroky Linux/Files/Command/Internet OK) a v datech appky vznikly `linux`, `diagnostics-project` a další. Scénář i ui/R11 čekají, že úvodní obrazovka obsahuje jen přivítání, popis a Pokračovat, a že před Pokračovat nevznikne Linux. Uživatel tak může appku používat (a spustit Linux, zálohu na GitHub, nastavení) dřív, než souhlasí s licencí.
Návrh: Na úvodní obrazovce lištu skrýt (nanejvýš ponechat Quit), akce před souhlasem nepouštět.
## U-161 Po neúspěšné obnově systémové části okno hlásí zároveň úspěch i selhání
Stav: ověřeno (rc.14 Linux, Ubuntu 31. 12. 07:30: poškozený obraz v balíčku → jen „The system part of Linux is damaged and making it again did not help…“ s Run diagnostics, repair_done result=failed linux/system_remake_failed; funkční balíček → Repair, hláška „…made it again…“ jednou, result=system_made_again; automatická cesta závisí na U-157); Windows 11 rc.15: selhání (poškozený vm\linux.img v kopii) → jen „Systémová část Linuxu je poškozená a nepomohlo…“ se Spustit diagnostiku, úspěch 09:13 → hláška jednou
Závažnost: vážné
Kde: samooprava S4 krok 4, hlavní okno a kontrola, Linux (Ubuntu), okno 900×675 (velikosti 1366×768 a 1920×1080 neověřeny)
Problém: Poškodil jsem systémový disk i obraz Linuxu v kopii appky a v kontrole klikl na Repair. Nahoře v okně se ukázaly dvě hlášky pod sebou: „The system part of Linux was damaged, so I made it again. Your projects and homes stayed unchanged…“ a pod ní červeně „The system part of Linux is damaged and making…“ (selhání) s tlačítkem Run diagnostics. Log zapsal `repair_done system_disk result=system_made_again`, i když Linux potom nenastartoval. Uživatel tak čte, že je opraveno, a zároveň že není.
Návrh: Když nová systémová část nenastartuje, ukázat jen hlášku o selhání s Run diagnostics a do logu zapsat neúspěšný výsledek, ne `system_made_again`.
## U-162 První „Install again“ po pádu Linuxu během instalace selže kontrolou
Stav: ověřeno (rc.14 Linux, Ubuntu 31. 12. 07:28: QEMU zabito 30 s po Install, Install again prošel napoprvé za 60 s; Windows 11 rc.15: QEMU zabito 60 s po Nainstalovat → „Instalaci přerušilo neočekávané ukončení Linuxu.“, Nainstalovat znovu prošlo napoprvé (902 s, tcg bez WHPX))
Závažnost: vážné
Kde: doplnky S9, Nastavení → Doplňky, Linux (Ubuntu, rc.13 dist 31. 12. 06:56), okno 900×675
Problém: Po přerušení instalace Prohlížeče zabitím QEMU (06:06:03) okno správně nabídne Install again. První pokus ale po 58 s skončí „failed – The add-on was installed but did not work, so it was removed again. Try again.“ (log addon_check_failed addons/check_failed). Teprve další Try again prošel (74 s). Uživatel tak čeká dvakrát a vidí chybu, i když nic špatně neudělal. Scénář čeká, že druhá instalace doběhne. Podobné jako dřívější U-155 (přerušení kill -9 appky), tady po pádu samotného Linuxu.
Návrh: Před opakovanou instalací po pádu Linuxu dokončit úklid přerušené instalace (dpkg/apt stav), aby první Install again prošel.
## U-163 Na Linuxu zpráva „Nahlásit problém“ uvádí „antivirus“ bez hodnoty
Stav: odložený (B-34)
Závažnost: drobné
Kde: samooprava S8, okno Nahlásit problém, Linux (Ubuntu, rc.15), okno 900×675
Problém: V textu zprávy pro podporu je řádek „App 0.3.0; system linux x86_64; memory of Linux 1024 MB; 4 CPU cores; antivirus“ – za slovem antivirus nic není. Ve Windows je tam „antivirus Windows Defender“. Podpora z toho nepozná, jestli antivirus není, nebo se ho nepodařilo zjistit.
Návrh: Na Linuxu položku vynechat, nebo napsat hodnotu (např. „antivirus none“ / „unknown“).
## U-164 Prohlížeč po rychlé odinstalaci a nové instalaci „zabírá 0 MB“
Stav: ověřeno opravené (rc.16, Linux, 31. 12. 12:33) – 1. odinstalace na starém záznamu proběhla, nová instalace 896 MB, 2. odinstalace 48 s, disk Linuxu 1,1 GB → 352 MB. Neověřeno: balíček vyžádaný agentem zůstane (addons/R3).
Závažnost: drobné
Kde: Nastavení → Doplňky, Linux (Ubuntu, rc.15), okno 900×675
Problém: Po odinstalaci Prohlížeče (skončila za ~2 s) a nové instalaci (Try again, hotovo za 2 s) ukazuje Nastavení „Browser installed, takes up 0 MB“. Prohlížeč přitom funguje (krok Web server v kontrole prošel) a dřív se ukazovalo 896 MB. Uživatel nepozná, kolik místa doplněk skutečně zabírá.
Návrh: Velikost počítat ze skutečně nainstalovaných souborů doplňku, ne z rozdílu před a po instalaci.
Předcházelo (Ubuntu 31. 12. ráno): 07:43–07:48 samooprava systémové části (přepsaný začátek system.qcow2 → system_made_again a automatická doinstalace Prohlížeče); 08:24 opakované pokusy o přerušení odinstalace Prohlížeče kill -9 (U-156), odinstalace končily za 1,8–8 s, další instalace 5,6 s. „0 MB“ se ukázalo po této sérii, ne na čistém stroji. Zopakováno 31. 12. 10:18 (Ubuntu, rc.15): appka sama doinstalovala Prohlížeč při otevření ručního okna profilu (addon_install actor=app, 22 s, ok), poté Nastavení „installed, takes up 0 MB“ i po restartu appky.

## U-165 Záloha nastavení ukazuje surovou chybu „Other("GitHub cannot be reached: io: …")“, která zůstane i po úspěšné záloze
Stav: ověřeno opravené (rc.16, Linux) – bez sítě „The settings backup couldn't be updated. The app will try again by itself.“ + Try again, po obnovení sítě zmizí.
Závažnost: drobné
Kde: Nastavení → Záloha nastavení, Linux (Ubuntu, rc.15), okno 900×675
Problém: Bez sítě se nad textem „The settings backup couldn't be updated. The app will try again by itself.“ ukáže červeně `Other("GitHub cannot be reached: io: failed to lookup address information: Temporary failure in name resolution")` – vnitřní tvar chyby s technickým dovětkem. Po návratu sítě sekce hlásí „Backed up just now“, ale červená chyba zůstává nad tím, takže si odporuje.
Návrh: Ukázat jen srozumitelnou větu (např. „GitHub není dostupný – zkontrolujte připojení k internetu.“) bez obalu Other(...) a technického dovětku; po úspěšné záloze ji skrýt.

## U-166 Ruční okno prohlížeče se samo zavře, když appka zároveň doinstalovává Prohlížeč
Stav: ověřeno opravené (rc.16, Linux) – po samoopravě systémové části karta „Preparing the browser…“, okno po instalaci 12:37:13, dál otevřené. Windows nezkoušeno.
Závažnost: vážné
Kde: Detail projektu → Prohlížeč projektu → Open browser, Linux (Ubuntu, rc.15)
Problém: Po kliknutí na Open browser (profil uxprofil připojený) se otevřela karta, za 10 s ukázala „The browser is closed. Open it again in the project detail.“ (log: browser window_ready 10:18:24, window_left 10:18:34; souběžně addon_install actor=app 10:18:16–10:18:38). Uživatel nic nezavřel a neví proč; druhý pokus po doběhnutí instalace fungoval.
Návrh: Okno otevřít až po dokončení doinstalace (s viditelným stavem „připravuji prohlížeč…“), nebo ho při ní nezavírat; když se zavřít musí, říct proč.

## U-167 Okno Nastavení po otevření poskočí do strany
Stav: ověřeno opravené (rc.16, Linux) – Nastavení drží levý okraj po otevření i posunu.
Závažnost: drobné
Kde: Nastavení, Linux (Ubuntu, rc.15), okno 900×675
Problém: Dialog se otevře na jednom místě a po chvíli (a znovu po posunutí obsahu) se posune vodorovně o ~25–30 px (levý okraj 687 → 660 → 657). Klik mířený na posuvník nebo tlačítko tak trefí místo mimo dialog a Nastavení se zavře.
Návrh: Šířku a polohu dialogu určit hned při otevření a neměnit ji podle obsahu.

## U-168 Windows 0.3.4 z GitHub Release padá hned po spuštění
Stav: ověřeno
Závažnost: blokující
Kde: aktualizace S1 (0.1.1 → 0.3.4 přes Aktualizovat), start appky; Windows (windows11, 4 GB RAM, QXL), velikost neuplatní – okno se neotevře
Problém: Po aktualizaci z 0.1.1 se appka nespustí znovu a žádné ruční spuštění neotevře okno. Proces hned skončí pádem APPCRASH 0xc0000005, posun 0x1540e66 (crash dumpy v %LOCALAPPDATA%\CrashDumps, 16:24–16:27). Padá i s prázdnými daty (LOCALAPPDATA přesměrované do prázdné složky) a i po zkopírování do jiné složky. Binárka z Release má SHA-256 F4284AD4…D86A. Lokální dist 0.3.4 (294334d6…0bfe) ve stejném virtuálu běží normálně. Uživatel po aktualizaci z Release appku nespustí vůbec.
Návrh: Zjistit rozdíl mezi sestavením v CI a lokálním (cíl, příznaky, podepisování, úpravy po sestavení), opravit a vydat novou verzi. Start vydané binárky na Windows přidat do kontroly v CI.

## U-169 Linux: aktualizace přes install.sh nad běžící appkou selže a zabije příkaz bez dotazu
Stav: ověřeno
Závažnost: blokující
Kde: aktualizace S1, Linux (ubuntu, Ubuntu 26.04), 0.3.4 → 0.3.5-rc.3 i 0.3.5-rc.3 → 0.3.5-rc.3, install.sh z rc.3; velikost se neuplatní
Problém: Appka běží, agent má příkaz na pozadí (sleep 900), připojení jsou dva agenti. Spustím install.sh. Appka se bez dotazu do 0,4 s ukončí a příkaz zabije (log background_command_ended). Skript pak vypíše „Installing boxmybot failed: the running boxmybot didn't quit; quit it and try again (step stop-app, code app-running)“ a skončí exit=1. Uživatel zůstane s ukončenou appkou a bez aktualizace, projde to až druhé spuštění skriptu. `boxmybot --quit` vrací kód 10 i při normálním ukončení (ověřeno i bez běžícího příkazu), skript to bere jako selhání. Agenti dostanou jen „The background app stopped running.“ a EOF, žádné app_updating. Po úspěšném druhém běhu je 0.3.5 v pořádku, data i propojení zůstala.
Návrh: Před ukončením se zeptat na běžící práci (jako v appce, se Zrušit), `--quit` při úspěšném ukončení vracet 0 (nebo ho skript tak brát) a agentům poslat app_updating. Doplnit automatický test aktualizace install.sh nad běžící appkou.

## U-170 Windows: aktualizaci z 0.3.4 instalátorem 0.3.5 nejde dokončit (replace, app-running)
Stav: ověřeno
Závažnost: blokující
Kde: aktualizace S1, Windows (windows11, 4 GB RAM), 0.3.4 z GitHub Release → 0.3.5-rc.3 setup.exe; velikost se neuplatní
Problém: Po instalaci 0.3.4 okno spadne (U-168), jádro `boxmybot.exe --background` ale běží dál. Instalátor 0.3.5 skončí v kroku replace dialogem „Soubory BoxMyBot používá jiný program, třeba antivirus… kód app-running“. Opakovat nepomůže, a to ani po ručním ukončení jádra, kdy už neběží žádný proces appky a žádný soubor programu není zamčený. Po Zrušit skončí na stránce „Instalace nebyla dokončena, zůstala vám dosavadní verze“ (Podrobnosti prázdné, aktivní jen Storno). Zůstane 0.3.4, která se nespustí, a uživatel nemá jak přejít na opravenou verzi. V cache zůstalo core.endpoint (20:14) a core.lock (18. 12.). Text o antiviru uživatele posílá špatným směrem. Pravděpodobně jde o totéž co U-169 (nenulový kód `--quit` staré verze, tady navíc pád 0.3.4 při každém spuštění), nebo o neplatný zámek jádra.
Návrh: Když stará verze nejde ukončit přes `--quit` (pád, nenulový kód), ověřit, jestli proces skutečně běží, a nahradit soubory. Osiřelý core.lock/core.endpoint nebrat jako běžící appku. Text chyby má odpovídat příčině. Uživatelé s 0.3.4 z Release musí jít aktualizovat instalátorem opravené verze, přidat na to automatický test.

## U-171 Název appky malými písmeny v dotazu při ukončení a v nabídce Linuxu
Stav: odložený (B-42)
Závažnost: drobné
Kde: aktualizace S1 (dotaz „Ukončit boxmybot?“ při instalátoru nad běžící appkou), Windows 1366×768; nabídka aplikací Ubuntu (Name=boxmybot), Linux
Problém: Všude jinde (titulek okna, instalátor, O aplikaci) se appka jmenuje „BoxMyBot“. V nadpisu dotazu před ukončením a v nabídce aplikací na Linuxu je „boxmybot“ malými písmeny, i když text dotazu pod ním píše „BoxMyBot“. Vedle toho má stránka instalátoru „Instalace nebyla dokončena“ aktivní jen tlačítko Storno, Zavřít je zašedlé, takže se okno zavírá tlačítkem s významem zrušení.
Návrh: Všude použít zobrazovaný název „BoxMyBot“. Na závěrečné stránce nepovedené instalace zpřístupnit Zavřít.

## U-172 Windows: odinstalátor nenabízí volbu „Smazat i moje data a nastavení“
Stav: odeslaný
Závažnost: vážné
Kde: odinstalace S1, Windows (windows11), 0.3.5-rc.4 setup.exe, odinstalace z Nastavení → Aplikace → BoxMyBot → Odinstalovat; 1920×1080
Problém: Odinstalátor má jen dvě stránky: „Odinstalovat z: …\Programs\boxmybot\“ (Další) a tutéž stránku s tlačítkem Odinstalovat. Volba „Smazat i moje data a nastavení“ s velikostí dat (spec `features/app/distribution.md` §Odinstalace, platform/R13) na žádné z nich není. Uživatel tak nemá jak smazat nastavení, disky Linuxu a domovy. Data v %LOCALAPPDATA%\naseapka\boxmybot zůstala. Poslední stránka s připomenutím odebrat propojení v Claude a Codexu je v pořádku.
Návrh: Vrátit do odinstalátoru nezaškrtnutou volbu „Smazat i moje data a nastavení (N MB)“ podle specifikace a doplnit na ni automatický test.

## U-173 Windows: při odinstalaci spadne QEMU s chybovým oknem Windows
Stav: odeslaný
Závažnost: vážné
Kde: odinstalace S1, Windows (windows11), 0.3.5-rc.4; Linux appky běžel (předtím Zkontrolovat, že vše funguje); 1920×1080
Problém: Po kliknutí na Odinstalovat se nad stránkou „BoxMyBot je odinstalovaný“ objeví systémové okno „qemu-system-x86_64.exe – Chyba aplikace: Nastala výjimka unknown software exception (0xc0000008) v aplikaci na místě 0x00007FF89C17A50A“. Uživatel to vidí jako pád programu při odinstalaci. Po OK odinstalace doběhla a žádný proces appky ani QEMU neběží.
Poznámka: Implementátor to na rc.4 ve 4 pokusech nezopakoval. V rc.5 bez změny: přetestovat odinstalaci s běžícím Claude Desktop s připojeným rozšířením. Při pádu přiložit snímek a Prohlížeč událostí → Application, Event ID 1000/1005 pro qemu-system-x86_64.exe (název modulu s chybou).
Návrh: Před mazáním souborů ukončit QEMU čistě a počkat na jeho konec (runtime.md §Ukončení), aby nepadal na zavřeném nebo smazaném handle a Windows neukazovalo chybové okno. Doplnit test odinstalace s běžícím Linuxem.

## U-174 Kontrola, že vše funguje: při chybějícím doplňku radí „spusťte kontrolu znovu“
Stav: odeslaný
Závažnost: drobné
Kde: instalace-a-start S8, Windows (windows11), 0.3.5-rc.4, bez doplňku Prohlížeč; 1920×1080
Lokální rc.5 (dist/boxmybot-0.3.5-x86_64-linux, ubuntu, en, 2. 1. 00:14): opraveno. Webový server je „skipped – the Browser add-on is not installed…“ a souhrn „2 steps couldn't be verified“ počítá jen Regular browser a Agent, přeskočený krok ne. Windows (dist/boxmybot-0.3.5-x86_64-windows, windows11, cs, 2. 1. 00:26): opraveno. Webový server je „přeskočeno – doplněk Prohlížeč není nainstalovaný…“, Běžný prohlížeč v pořádku, souhrn „Vše podstatné funguje, 1 krok se nepodařilo ověřit“ = jen Agent (nepropojený). Na rc.5 z GitHubu jen zběžně.
Problém: Krok Webový server skončí „přeskočeno – doplněk Prohlížeč není nainstalovaný; nainstalujte ho v Nastavení, jen když ho potřebujete“. Souhrn pak říká „Vše podstatné funguje, 1 krok se nepodařilo ověřit. Důvod je u kroku; spusťte kontrolu znovu.“ Opakování kontroly nic nezmění, rada uživatele posílá zbytečně dokola a přeskočení vydává za neúspěch.
Návrh: Vědomě přeskočený krok nepočítat mezi neověřené. Souhrn napsat jako „Vše funguje; webový server se nekontroloval, protože není nainstalovaný Prohlížeč“ a „spusťte znovu“ radit jen u skutečně neověřených kroků.
