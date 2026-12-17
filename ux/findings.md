# Nálezy UX testů

Naposledy testované sestavení: BoxMyBot 0.1.0 ze 17. 12. 2026, Linux 15:41 UTC (SHA-256 4d060875…) a Windows setup.exe 15:55 UTC (SHA-256 aa1bd412…), jen nepovedená instalace (U-58, U-59). U-38 až U-57 pocházejí z Linuxu 12:27 UTC (7aaf3ff7…) a Windows 12:41 UTC (9bef9f46…). Další volné id: U-60.

## U-38 Karta projektu opakuje „Pracuje Claude“
Stav: ověřeno
Kde: hlavní okno, karta projektu, a záhlaví detailu projektu; Linux 1366×768 a 1920×1080, Windows 900×670 a 1920×1080
Problém: Když Claude pracuje ve dvou konverzacích, karta ukáže „Pracuje Claude · Pracuje ChatGPT/Codex · Pracuje Claude“. Uživatel nepozná, proč je tam Claude dvakrát, a s další konverzací řádek roste. Povolené projekty už stejného agenta slučují, karta ne.
Návrh: Každého agenta vypsat jednou, podle stejného jména jako v Povolených projektech: „Pracuje Claude · Pracuje ChatGPT/Codex“.

## U-39 „Pracuje Claude“ zůstává i po odpojení agenta a odebrání povolení
Stav: ověřeno
Kde: hlavní okno, karta projektu, Windows 1920×1080; po samotném Odebrat i záhlaví detailu projektu, Linux 1366×768
Problém: Uživatel klikne u Claude na Odebrat a agenti se odpojí. Ikona už připojené agenty neukazuje a počet připojených zmizel, karta projektu ale ještě po víc než minutě tvrdí „Pracuje Claude · Pracuje ChatGPT/Codex · Pracuje Claude“. Vypadá to, že odebrání nezabralo. Spec (`ui.md` §Stav práce na projektu) říká, že agent pracuje, jen dokud je jeho spojení otevřené, a že se okno změní do 2 sekund.
Návrh: Po odpojení agenta hned přejít na „Claude naposledy před …“. Totéž po Odebrat, protože agent bez povolení na projektu nepracuje (tento případ spec neuvádí).

## U-40 Po zavřené kontrole appka tvrdí, že běží příkazy agenta
Stav: ověřeno
Kde: Kontrola, že vše funguje, a Ukončit v nabídce ikony; Windows, okno 900×670
Problém: Spustím kontrolu a u kroku Běžný prohlížeč ji zavřu, aniž kliknu na Otevřít zkušební stránku. Když pak po 80 sekundách dám Ukončit, appka varuje „Na pozadí běží příkazy agenta (například webový server)“, i když žádný agent nic nespustil. Uživatel se lekne a neví, co běží. Nejspíš zůstal běžet zkušební webový server kontroly; pak by se nevypínal ani nečinný Linux.
Návrh: Zavřením kontroly ukončit všechno, co spustila. Ukončit se pak ptá jen kvůli skutečným příkazům agenta.

## U-41 Upozornění neřekne, že agent chce založit nový projekt
Stav: ověřeno
Kde: systémové upozornění, Windows 1920×1080
Problém: Agent žádá o založení projektu. Okno píše „Agent Claude žádá o založení projektu uxweb“, upozornění ale „Agent Claude žádá o přístup k projektu uxweb“. Uživatel z upozornění čeká existující projekt, který nezná.
Návrh: V upozornění použít stejnou větu jako v okně.

## U-42 Odinstalace připomene odebrání propojení dvakrát
Stav: ověřeno
Kde: odinstalátor, Windows 1920×1080, dialog na konci odinstalace a hned po něm závěrečná stránka „BoxMyBot je odinstalovaný“
Problém: Uživatel potvrdí dialog „Propojení v agentech si odeberte sami“ a na další stránce čte totéž jinými slovy. Dialog má přesnou cestu (Settings, Desktop app, Extensions; celá cesta ke `config.toml`), stránka jen obecný popis. Neví, jestli jde o další krok, a přesný postup už po potvrzení dialogu nevidí.
Návrh: Dialog vypustit a přesný postup z něj dát na závěrečnou stránku.

## U-43 Volba smazat data neřekne, co se stane s projekty
Stav: ověřeno
Kde: odinstalátor, stránka Uživatelská data, Windows 1920×1080
Problém: U volby „Smazat i moje data a nastavení (15,3 MB)“ není napsané, co všechno se smaže. Uživatel si pod „moje data“ představí i své projekty, a volby se zbytečně bojí. Že složky projektů zůstaly, se dozví až po odinstalaci.
Návrh: Pod volbu dopsat: „Smaže nastavení a Linux včetně všeho, co si v něm projekty uložily. Složky projektů s vašimi soubory zůstanou.“

## U-44 Texty pro Windows mluví o Macu a Ubuntu
Stav: ověřeno
Kde: úvodní obrazovka, text pro samostatný účet (Windows 900×670); Propojení: ChatGPT/Codex, krok 2 (Windows 1366×768)
Problém: Uživatel ve Windows čte „v PowerShellu (na Macu a Ubuntu v terminálu)“ a „Ctrl + A, na Macu Cmd + A“. Appka přitom ví, na jakém systému běží, a poznámka navíc netechnika jen zdržuje.
Návrh: Zobrazit jen pokyn pro systém, na kterém appka běží.

## U-45 Nedokončená odinstalace na Ubuntu se uživateli neohlásí
Stav: ověřeno
Kde: Nastavení, Odinstalovat BoxMyBot; Linux 1366×768 a 1920×1080, klíčenka systému neběží (stejnou chybu appka hlásí i pro zamčenou, tu jsem nezkoušel)
Problém: Uživatel potvrdí Odinstalovat, okno hned zmizí a vypadá to, že je hotovo. Úklid ale skončil na chybě klíčenky, kterou appka vypsala jen do terminálu („Odinstalace se nepovedla: Klíčenka systému neběží nebo je zamčená…“). Uživatel se nedozví, že uložené přihlašovací údaje mohly v počítači zůstat, přestože dialog slíbil, že se smažou vždy. Bez volby smazat data zbyla i kopie spojky (`~/.local/share/boxmybot/connector/`) a v `state.yaml` `autostart_initialized: true`, takže po nové instalaci je „Spouštět po přihlášení“ vypnuté. Spec (`macos.md` §Odinstalace, platí i pro Ubuntu) říká: „Selže-li krok, zbytek se dokončí a okno řekne, co zbylo a kde.“
Návrh: Po chybě klíčenky dokončit ostatní kroky úklidu a před zavřením ukázat v okně, co zbylo a co s tím: „BoxMyBot je odinstalovaný, ale uložená hesla se nepodařilo smazat, protože je klíčenka zamčená. Smažete je v aplikaci Hesla a klíče.“

## U-46 „Domovy projektů“ v dialogu odinstalace
Stav: ověřeno
Kde: Nastavení, Odinstalovat BoxMyBot, Linux 1366×768 a 1920×1080
Problém: Volba zní „Smazat nastavení, Linux a domovy projektů (zabírá 15 MB)“. Netechnik neví, co je domov projektu, a snadno si ho splete se složkou projektu, která se nemaže.
Návrh: „Smazat i nastavení a Linux včetně všeho, co si v něm projekty uložily (15 MB)“. Stejná slova jako ve Windows podle U-43.

## U-47 Obrazovka „Chci samostatný účet“ ve Windows zamrzá
Stav: nový
Kde: úvodní obrazovka, Chci samostatný účet, Pokračovat; Windows 900×670 a 1366×768
Problém: Při prvním spuštění po čisté instalaci okno na téhle obrazovce zamrzlo („Neodpovídá“) a ani po dvou minutách se nevzpamatovalo, musel jsem ho násilně ukončit. Stalo se to jednou a podruhé se mi to vyvolat nepodařilo. Pokaždé se tu ale ztrácejí krátká kliknutí: Zpět zabralo až napopáté, jinde v okně se to nestalo. Dokud je obrazovka otevřená, okno opakovaně spouští `cmd /C ver`; nejspíš na něj při každém překreslení čeká.
Návrh: Verzi systému zjistit jednou a mimo vykreslování okna. Obrazovka pak reaguje stejně rychle jako ostatní.

## U-48 Appka neohlásí, že Linux neodpovídá
Stav: nový
Kde: hlavní okno; Linux 1366×768, Windows 1920×1080
Problém: Emulátor jsem za běhu Linuxu pozastavil. Na Linuxu ani po 5 minutách, ve Windows ani po 3 minutách okno nic neřeklo, dál psalo „Linux běží“ a v záznamech o tom nic není. Příkaz agenta mezitím skončil vypršením limitu. Uživatel neví, proč agent nic neudělá. Spec (`logging.md` §Pád a nefunkční části) slibuje chybu po 120 s bez odpovědi, changelog taky.
Návrh: Podle spec ukázat chybu s tlačítky Spustit diagnostiku a Vypnout Linux a poslat jedno upozornění.

## U-49 Pád okna appka neohlásí ani nezaznamená
Stav: nový
Kde: okno appky; Linux 1366×768, Windows 900×670
Problém: Proces okna jsem násilně ukončil. Po novém otevření okno nic neříká, upozornění nepřišlo a v záznamech pád chybí, takže podpora z nich nic nezjistí. Pád Linuxu i jádra appka hlásí správně. Spec (`logging.md` §Pád a nefunkční části, kritérium 8) a changelog slibují hlášení i u okna.
Návrh: Pád okna zapsat do záznamů a po otevření okna ukázat jednu chybu: „Okno BoxMyBot minule nečekaně skončilo. Když se to opakuje, spusťte diagnostiku.“

## U-50 Dva příkazy naráz při startu Linuxu: jeden selže
Stav: nový
Kde: práce agenta v novém projektu, Windows (jednou; na Linuxu prošly tři příkazy naráz)
Problém: Claude pracoval ve dvou konverzacích na novém projektu a obě poslaly první příkaz, když byl Linux vypnutý. Jeden prošel, druhý skončil chybou „Linux refused `/usr/lib/boxmybot/project-git uxnovy …`: mv: can't rename '/etc/boxmybot/users/uxnovy.gitconfig.new': No such file or directory“. Po zopakování prošel. Agent dostane nesrozumitelnou chybu a může začít opravovat něco, co není rozbité.
Návrh: Projekt v Linuxu připravit jen jednou a ostatní příkazy nechat počkat.

## U-51 Po Zastavit práci okno tvrdí, že Claude pracuje
Stav: nový
Kde: hlavní okno po Zastavit práci, Linux 1366×768
Problém: Nahoře stojí „Agenti nemohou nic dělat a Linux je vypnutý, dokud nestisknete Pokračovat“. Karta projektu ale píše „Pracuje ChatGPT/Codex · Pracuje Claude · Linux je vypnutý, spustí se s dalším požadavkem agenta“. To si odporuje zrovna ve chvíli, kdy si uživatel potřebuje být jistý. U přerušených příkazů je „běželo 0 min“, i když běžely několik sekund.
Návrh: Po zastavení ukazovat „Claude naposledy před …“ a u Linuxu „vypnutý, práce je zastavená“. Kratší běh psát v sekundách.

## U-52 Náhled záznamů se nedá číst
Stav: nový
Kde: Nastavení, Záznamy, Prohlédnout obsah; Linux 1366×768 a 1920×1080
Problém: Náhled ukazuje surové řádky `{"time":"2026-12-17T12:42:06.187Z","level":"info",…`, z každého je vidět asi třetina a zbytek je potřeba posouvat do strany. Okno náhledu se nezvětší ani na velké obrazovce. Uživatel má podle náhledu rozhodnout, jestli soubor někomu pošle, a nepozná z něj, co obsahuje.
Návrh: Dialog roztáhnout podle okna a řádky zalamovat, aby šly přečíst celé bez posouvání do strany. Obsah zůstane shodný se souborem.

## U-53 Licenci a náhled záznamů nejde posouvat klávesnicí
Stav: nový
Kde: úvodní obrazovka, Zobrazit licenci, a Nastavení, Prohlédnout obsah; Linux 1366×768
Problém: Page Down na text nepůsobí, u licence ani šipka dolů a End; funguje jen kolečko myši. Kdo ovládá appku klávesnicí, přečte z licence, se kterou souhlasí, jen první stránku.
Návrh: Po otevření dialogu posouvat text šipkami, Page Up, Page Down, Home a End.

## U-54 Text pro AI neuvádí na Ubuntu název a verzi systému
Stav: nový
Kde: úvodní obrazovka, Chci samostatný účet; Linux 1366×768 (Ubuntu 26.04)
Problém: Text začíná „Pomoz mi prosím krok za krokem v systému linux x86_64“. AI z toho nepozná Ubuntu a může poradit postup pro jiný systém. Ve Windows text verzi uvádí. Spec (`ui.md` §Úvodní obrazovka) chce název systému a jeho verzi.
Návrh: „… v systému Ubuntu 26.04 LTS“.

## U-55 Uložené záznamy přijdou o příponu
Stav: nový
Kde: Nastavení, Uložit do souboru, systémové okno Uložit jako; Windows 1920×1080
Problém: Když uživatel přepíše navržený název, soubor se uloží bez přípony a dvojklikem nejde otevřít. Typ souboru je navíc anglicky „All Files“.
Návrh: Příponu `.jsonl` doplnit vždy a typ pojmenovat česky, např. „Záznamy BoxMyBot (*.jsonl)“.

## U-56 Po Zastavit práci se tlačítka posunou pod myší
Stav: nový
Kde: horní lišta hlavního okna, Linux 1366×768
Problém: Po kliknutí na Zastavit práci tlačítko zmizí a ostatní se posunou doleva, takže pod kurzorem je Nastavení. Kdo ve spěchu klikne dvakrát, otevře Nastavení. Pokračovat je jinde a nevýrazné.
Návrh: Pokračovat ukázat na místě tlačítka Zastavit práci a ostatní tlačítka nechat, kde jsou.

## U-57 Odinstalátor končí obrázkem z 90. let
Stav: nový
Kde: odinstalátor, závěrečná stránka „BoxMyBot je odinstalovaný“, Windows 1920×1080
Problém: Třetinu stránky zabírá výchozí modročerný obrázek starého počítače. K appce nepatří a působí nedůvěryhodně.
Návrh: Nahradit ho grafikou s ikonou BoxMyBot, nebo stránku udělat bez obrázku jako ostatní kroky.

## U-58 Hláška o nepovedené instalaci neporadí a kód zmizí
Stav: nový
Kde: instalátor přes nainstalovanou appku, jeden soubor appky zamčený jiným programem; Windows 1920×1080
Problém: Hláška zní „BoxMyBot nebo jeho součást ještě běží. Zavřete ho i programy, které ho používají, a zkuste to znovu. (krok replace, kód app-running)“. BoxMyBot přitom neběžel, soubor držel jiný program, takže uživatel nemá co zavřít. Že má krok a kód někam poslat, se nedozví; changelog přitom říká, že stačí poslat je podpoře. Po Zrušit zůstane jen „Instalace nebyla úspěšně dokončena“ a krok ani kód už nejsou vidět, ani v Podrobnostech.
Návrh: „Soubory BoxMyBot používá jiný program, třeba antivirus. Zavřete ostatní programy a zkuste to znovu. Nepomůže-li to, pošlete na podpora@naseapka.cz: krok replace, kód app-running.“ Stejný krok a kód nechat i na závěrečné stránce a v Podrobnostech.

## U-59 Po zrušené aktualizaci zůstane appka vypnutá
Stav: nový
Kde: instalátor přes běžící appku, hláška o selhání, Zrušit, Storno; Windows 1920×1080
Problém: Instalátor běžící BoxMyBot na začátku ukončí. Když instalace selže a uživatel ji zruší, stará verze zůstane v pořádku nainstalovaná, ale nespustí se (ověřeno minutu po zavření). Instalátor neřekne ani to, že dosavadní verze zůstala. Agent se k appce nepřipojí a uživatel neví proč.
Návrh: Po zrušení znovu spustit dosavadní verzi, pokud předtím běžela, a na závěrečné stránce napsat „Zůstala vám dosavadní verze BoxMyBot“.
