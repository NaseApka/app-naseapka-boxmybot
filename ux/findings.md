# Nálezy UX testů

Naposledy testované sestavení: BoxMyBot 0.1.0 ze 17. 12. 2026, Linux 15:41 UTC (SHA-256 4d060875…) a Windows setup.exe 15:55 UTC (SHA-256 aa1bd412…), jen nepovedená instalace (U-58, U-59). U-47 až U-57 pocházejí z Linuxu 12:27 UTC (7aaf3ff7…) a Windows 12:41 UTC (9bef9f46…). Další volné id: U-82. U-71 až U-78: kandidát 0.1.0-rc.1 (Linux tar.xz 20. 12. 00:22). Šablony (U-66 až U-68): Windows setup.exe 18. 12. 21:52 UTC. Mac dmg 19. 12. 07:18 UTC: U-65 až U-69 ověřené.

## U-47 Obrazovka „Chci samostatný účet“ ve Windows zamrzá
Stav: ověřeno
Kde: úvodní obrazovka, Chci samostatný účet, Pokračovat; Windows 900×670 a 1366×768
Ověřeno 18. 12. (Windows setup.exe z 18. 12. 15:54 UTC, 1920×1080, okno 900×670): po čisté instalaci text načte hned, Zpět zabralo na první kliknutí a `cmd /C ver` už neběží opakovaně.
Problém: Při prvním spuštění po čisté instalaci okno na téhle obrazovce zamrzlo („Neodpovídá“) a ani po dvou minutách se nevzpamatovalo, musel jsem ho násilně ukončit. Stalo se to jednou a podruhé se mi to vyvolat nepodařilo. Pokaždé se tu ale ztrácejí krátká kliknutí: Zpět zabralo až napopáté, jinde v okně se to nestalo. Dokud je obrazovka otevřená, okno opakovaně spouští `cmd /C ver`; nejspíš na něj při každém překreslení čeká.
Návrh: Verzi systému zjistit jednou a mimo vykreslování okna. Obrazovka pak reaguje stejně rychle jako ostatní.

## U-48 Appka neohlásí, že Linux neodpovídá
Stav: ověřeno
Ověřeno 18. 12. (Linux 18:56 UTC, 1366×768): po pozastavení emulátoru okno po 2 min ukáže „Linux už dvě minuty neodpovídá…“ s tlačítky Spustit diagnostiku a Vypnout Linux. Windows a Mac (21:52/21:40 UTC) 18. 12.: totéž, hláška po 2 min.
Kde: hlavní okno; Linux 1366×768, Windows 1920×1080
Problém: Emulátor jsem za běhu Linuxu pozastavil. Na Linuxu ani po 5 minutách, ve Windows ani po 3 minutách okno nic neřeklo, dál psalo „Linux běží“ a v záznamech o tom nic není. Příkaz agenta mezitím skončil vypršením limitu. Uživatel neví, proč agent nic neudělá. Spec (`logging.md` §Pád a nefunkční části) slibuje chybu po 120 s bez odpovědi, changelog taky.
Návrh: Podle spec ukázat chybu s tlačítky Spustit diagnostiku a Vypnout Linux a poslat jedno upozornění.

## U-49 Pád okna appka neohlásí ani nezaznamená
Stav: ověřeno
Ověřeno 18. 12. (Linux 18:56 UTC): po násilném ukončení okna je v záznamech `window/process_ended` a nové okno ukáže „Okno BoxMyBot nečekaně skončilo…“ s tlačítkem diagnostiky. Windows a Mac (21:52/21:40 UTC) 18. 12.: po násilném ukončení okna hláška „Okno BoxMyBot nečekaně skončilo…“.
Kde: okno appky; Linux 1366×768, Windows 900×670
Problém: Proces okna jsem násilně ukončil. Po novém otevření okno nic neříká, upozornění nepřišlo a v záznamech pád chybí, takže podpora z nich nic nezjistí. Pád Linuxu i jádra appka hlásí správně. Spec (`logging.md` §Pád a nefunkční části, kritérium 8) a changelog slibují hlášení i u okna.
Návrh: Pád okna zapsat do záznamů a po otevření okna ukázat jednu chybu: „Okno BoxMyBot minule nečekaně skončilo. Když se to opakuje, spusťte diagnostiku.“

## U-50 Dva příkazy naráz při startu Linuxu: jeden selže
Stav: ověřeno
Ověřeno 18. 12. (Windows setup.exe 19:11 UTC; Linux 18:56 UTC): tři první příkazy naráz na nový projekt při vypnutém Linuxu doběhly všechny bez chyby. Mac (dmg 21:40) 18. 12.: tři příkazy naráz prošly.
Kde: práce agenta v novém projektu, Windows (jednou; na Linuxu prošly tři příkazy naráz)
Problém: Claude pracoval ve dvou konverzacích na novém projektu a obě poslaly první příkaz, když byl Linux vypnutý. Jeden prošel, druhý skončil chybou „Linux refused `/usr/lib/boxmybot/project-git uxnovy …`: mv: can't rename '/etc/boxmybot/users/uxnovy.gitconfig.new': No such file or directory“. Po zopakování prošel. Agent dostane nesrozumitelnou chybu a může začít opravovat něco, co není rozbité.
Návrh: Projekt v Linuxu připravit jen jednou a ostatní příkazy nechat počkat.

## U-51 Po Zastavit práci okno tvrdí, že Claude pracuje
Stav: ověřeno
Ověřeno 18. 12. (Linux 18:56 UTC): po Zastavit práci karta píše „claude-code naposledy právě teď · Linux je vypnutý, práce je zastavená“ a u přerušeného příkazu „běželo 7 s“. Windows a Mac 18. 12.: karta „Linux je vypnutý, práce je zastavená“, přerušené příkazy s dobou běhu („běželo 36 s“).
Kde: hlavní okno po Zastavit práci, Linux 1366×768
Problém: Nahoře stojí „Agenti nemohou nic dělat a Linux je vypnutý, dokud nestisknete Pokračovat“. Karta projektu ale píše „Pracuje ChatGPT/Codex · Pracuje Claude · Linux je vypnutý, spustí se s dalším požadavkem agenta“. To si odporuje zrovna ve chvíli, kdy si uživatel potřebuje být jistý. U přerušených příkazů je „běželo 0 min“, i když běžely několik sekund.
Návrh: Po zastavení ukazovat „Claude naposledy před …“ a u Linuxu „vypnutý, práce je zastavená“. Kratší běh psát v sekundách.

## U-52 Náhled záznamů se nedá číst
Stav: ověřeno
Kde: Nastavení, Záznamy, Prohlédnout obsah; Linux 1366×768 a 1920×1080
Ověřeno 18. 12. (Linux 15:41 UTC, 1366×768): dialog je přes celou šířku okna a řádky se zalamují. Zarovnání na střed je samostatný nález U-61.
Problém: Náhled ukazuje surové řádky `{"time":"2026-12-17T12:42:06.187Z","level":"info",…`, z každého je vidět asi třetina a zbytek je potřeba posouvat do strany. Okno náhledu se nezvětší ani na velké obrazovce. Uživatel má podle náhledu rozhodnout, jestli soubor někomu pošle, a nepozná z něj, co obsahuje.
Návrh: Dialog roztáhnout podle okna a řádky zalamovat, aby šly přečíst celé bez posouvání do strany. Obsah zůstane shodný se souborem.

## U-53 Licenci a náhled záznamů nejde posouvat klávesnicí
Stav: ověřeno
Kde: úvodní obrazovka, Zobrazit licenci, a Nastavení, Prohlédnout obsah; Linux 1366×768
Ověřeno 18. 12. (Linux 15:41 UTC, 1366×768): licenci posouvá Page Down, End i Home. Náhled záznamů měl jen 6 řádků, posouvání v něm nešlo vyzkoušet.
Problém: Page Down na text nepůsobí, u licence ani šipka dolů a End; funguje jen kolečko myši. Kdo ovládá appku klávesnicí, přečte z licence, se kterou souhlasí, jen první stránku.
Návrh: Po otevření dialogu posouvat text šipkami, Page Up, Page Down, Home a End.

## U-54 Text pro AI neuvádí na Ubuntu název a verzi systému
Stav: ověřeno
Kde: úvodní obrazovka, Chci samostatný účet; Linux 1366×768 (Ubuntu 26.04)
Ověřeno 18. 12. (Linux 15:41 UTC): text začíná „… v systému Ubuntu 26.04.1 LTS“.
Problém: Text začíná „Pomoz mi prosím krok za krokem v systému linux x86_64“. AI z toho nepozná Ubuntu a může poradit postup pro jiný systém. Ve Windows text verzi uvádí. Spec (`ui.md` §Úvodní obrazovka) chce název systému a jeho verzi.
Návrh: „… v systému Ubuntu 26.04 LTS“.

## U-55 Uložené záznamy přijdou o příponu
Stav: ověřeno
Kde: Nastavení, Uložit do souboru, systémové okno Uložit jako; Windows 1920×1080
Ověřeno 18. 12. (Windows setup.exe z 18. 12. 15:54 UTC, 1920×1080): typ je „Záznamy BoxMyBot (*.jsonl)“, název „uxtest“ se uložil jako `uxtest.jsonl`.
Problém: Když uživatel přepíše navržený název, soubor se uloží bez přípony a dvojklikem nejde otevřít. Typ souboru je navíc anglicky „All Files“.
Návrh: Příponu `.jsonl` doplnit vždy a typ pojmenovat česky, např. „Záznamy BoxMyBot (*.jsonl)“.

## U-56 Po Zastavit práci se tlačítka posunou pod myší
Stav: ověřeno
Kde: horní lišta hlavního okna, Linux 1366×768
Ověřeno 18. 12. (Linux 15:41 UTC, 1366×768): Pokračovat se ukáže na místě tlačítka Zastavit práci, ostatní tlačítka zůstanou na svém místě.
Problém: Po kliknutí na Zastavit práci tlačítko zmizí a ostatní se posunou doleva, takže pod kurzorem je Nastavení. Kdo ve spěchu klikne dvakrát, otevře Nastavení. Pokračovat je jinde a nevýrazné.
Návrh: Pokračovat ukázat na místě tlačítka Zastavit práci a ostatní tlačítka nechat, kde jsou.

## U-57 Odinstalátor končí obrázkem z 90. let
Stav: ověřeno
Kde: odinstalátor, závěrečná stránka „BoxMyBot je odinstalovaný“, Windows 1920×1080
Ověřeno 18. 12. (Windows setup.exe z 18. 12. 15:54 UTC, 1920×1080): poslední stránka je bez obrázku, jen nadpis a postup k odebrání propojení.
Problém: Třetinu stránky zabírá výchozí modročerný obrázek starého počítače. K appce nepatří a působí nedůvěryhodně.
Návrh: Nahradit ho grafikou s ikonou BoxMyBot, nebo stránku udělat bez obrázku jako ostatní kroky.

## U-58 Hláška o nepovedené instalaci neporadí a kód zmizí
Stav: ověřeno
Ověřeno 18. 12. (setup.exe 21:52 UTC, Windows): se zamčeným souborem a Zrušit závěrečná stránka „Instalace nebyla dokončena – Zůstala vám dosavadní verze BoxMyBot. Pošlete na podpora@naseapka.cz: krok replace, kód app-running.“
Kde: instalátor přes nainstalovanou appku, jeden soubor appky zamčený jiným programem; Windows 1920×1080
Vráceno 18. 12. (Windows setup.exe z 18. 12. 15:54 UTC, 1920×1080): hláška při selhání už zní podle návrhu, včetně adresy podpory, kroku a kódu, a krok s kódem jsou i v záznamech appky. Na závěrečné stránce „Instalace nebyla dokončena“ ani v Podrobnostech krok a kód pořád nejsou.
Problém: Hláška zní „BoxMyBot nebo jeho součást ještě běží. Zavřete ho i programy, které ho používají, a zkuste to znovu. (krok replace, kód app-running)“. BoxMyBot přitom neběžel, soubor držel jiný program, takže uživatel nemá co zavřít. Že má krok a kód někam poslat, se nedozví; changelog přitom říká, že stačí poslat je podpoře. Po Zrušit zůstane jen „Instalace nebyla úspěšně dokončena“ a krok ani kód už nejsou vidět, ani v Podrobnostech.
Návrh: „Soubory BoxMyBot používá jiný program, třeba antivirus. Zavřete ostatní programy a zkuste to znovu. Nepomůže-li to, pošlete na podpora@naseapka.cz: krok replace, kód app-running.“ Stejný krok a kód nechat i na závěrečné stránce a v Podrobnostech.

## U-59 Po zrušené aktualizaci zůstane appka vypnutá
Stav: ověřeno
Ověřeno 18. 12. (setup.exe 21:52 UTC, Windows): po Zrušit v hlášce o zamčeném souboru se dosavadní BoxMyBot sám znovu spustil.
Kde: instalátor přes běžící appku, hláška o selhání, Zrušit, Storno; Windows 1920×1080
Vráceno 18. 12. (Windows setup.exe z 18. 12. 15:54 UTC, 1920×1080): po Zrušit a Storno se dosavadní verze znovu spustí, to je opravené. Závěrečná stránka ale pořád neříká, že dosavadní verze zůstala; je na ní jen „Instalace nebyla dokončena“.
Problém: Instalátor běžící BoxMyBot na začátku ukončí. Když instalace selže a uživatel ji zruší, stará verze zůstane v pořádku nainstalovaná, ale nespustí se (ověřeno minutu po zavření). Instalátor neřekne ani to, že dosavadní verze zůstala. Agent se k appce nepřipojí a uživatel neví proč.
Návrh: Po zrušení znovu spustit dosavadní verzi, pokud předtím běžela, a na závěrečné stránce napsat „Zůstala vám dosavadní verze BoxMyBot“.

## U-60 Balíček pro Linux nejde celý rozbalit
Stav: ověřeno
Kde: `boxmybot-0.1.0-x86_64-linux.tar.gz` ze 17. 12. 22:06 UTC (SHA-256 8a8b210a…), Linux, před spuštěním
Ověřeno 18. 12.: balíček z 18. 12. 08:11 UTC se rozbalí celý, `boxmybot-connect`, `qemu-system-x86_64` i `qemu-img` v něm jsou.
Problém: Rozbalení skončí chybou „tar: Unexpected EOF in archive“. Komprese je v pořádku, ale archiv uvnitř končí uprostřed `vm/qemu/lib/libglib-2.0.so.0`. Chybí `boxmybot-connect`, `qemu-system-x86_64`, `qemu-img` a další knihovny, takže by se nepřipojil agent ani nespustil Linux. Adresář `boxmybot-0.1.0-x86_64-linux` vedle archivu tyto soubory má. Balení bylo nejspíš přerušené, příčinu neznám.
Návrh: Balíček sestavit znovu. Archiv psát pod dočasným jménem a přejmenovat až po úspěšné kontrole, že jde celý přečíst a obsahuje všechny soubory.

## U-61 Řádky v náhledu záznamů jsou zarovnané na střed
Stav: ověřeno
Kde: Nastavení, Záznamy, Prohlédnout obsah; Linux 1366×768
Ověřeno 18. 12. (macOS 27.2.1 (Mac mini), dmg z 18. 12. 17:10 UTC, okno 900×670 a celá obrazovka 1920×1080): řádky začínají u levého okraje a zalamují se za čárkou.
Problém: Zalomené řádky jsou zarovnané na střed a slova se dělí uprostřed (`"0.1.` / `0"`, `"u` / `pdate/check_failed"`). Začátky záznamů tak nejsou pod sebou a čas ani typ události se nedají přečíst jedním pohledem dolů.
Návrh: Řádky zarovnat doleva a zalamovat nejlépe za čárkou mezi položkami, ne uprostřed hodnoty.

## U-62 Na Macu se appka jmenuje „boxmybot“ a nabídka je anglicky
Stav: ověřeno
Kde: panel nabídek, hláška při spuštění z dmg, oznámení o činnosti na pozadí; macOS 27.2.1 (Mac mini), dmg z 18. 12. 17:10 UTC, okno 900×670 a celá obrazovka 1920×1080
Ověřeno 18. 12. (macOS 27.2.1, dmg z 18. 12. 19:14 UTC (SHA-256 cb8fe575…)): nabídka „O aplikaci BoxMyBot“, „Skrýt BoxMyBot“, „Zavřít okno ⌘Q“; hláška při spuštění z dmg má nadpis BoxMyBot a ikonu krabice.
Problém: Nabídka appky v panelu nabídek ukazuje „About boxmybot“, „Hide boxmybot“ a „Quit boxmybot“, anglicky a malými písmeny. Hláška při spuštění z dmg má nadpis „boxmybot“ a místo ikony appky obecnou složku a oznámení macOS píše „boxmybot“ can run in the background. Uživatel jinde vidí BoxMyBot s ikonou krabice, tady něco, co vypadá jako jiný nebo cizí program. Navíc „Quit boxmybot“ jen zavře okno, appka běží dál.
Návrh: Zobrazovaný název appky na Macu „BoxMyBot“ (balíček `BoxMyBot.app` nebo `CFBundleDisplayName`/`CFBundleName`), v hlášce ikona appky. Nabídka česky: „O aplikaci BoxMyBot“, „Skrýt BoxMyBot“ a místo „Quit“ položka „Zavřít okno“, protože appku ukončuje až Ukončit v ikoně na horní liště.

## U-63 Ikona v horní liště na Macu nejde poznat
Stav: ověřeno
Kde: horní lišta macOS; macOS 27.2.1 (Mac mini), dmg z 18. 12. 17:10 UTC, okno 900×670 a celá obrazovka 1920×1080
Ověřeno 18. 12. (macOS 27.2.1, dmg z 18. 12. 19:14 UTC (SHA-256 cb8fe575…)): ikona v liště je jednobarevná jako ostatní a dobře čitelná. Tmavá lišta neověřena (přepnutí vzhledu systému chce System Events).
Problém: Ikona BoxMyBot je malá barevná kresba a mezi ikonami ostatních programů jsem ji poznal až napodruhé. Napoprvé jsem kliknul na ikonu jiného programu (RustDesk), jehož nabídka „Stop service“ chtěla heslo správce. Ostatní ikony na liště jsou jednobarevné. Přitom jen přes tuto ikonu jde appku na Macu ukončit.
Návrh: Jednobarevná šablonová ikona (template image), kterou macOS sám obarví podle světlé i tmavé lišty, se stejnou siluetou krabice jako ikona appky. Stav (připojený agent, chyba) jako malá značka v rohu ikony.

## U-64 První dotaz agenta na Macu skončí „BoxMyBot neběží“
Stav: ověřeno
Kde: připojení agenta přes `boxmybot-connect`, náhradní agent; macOS 27.2.1, dmg z 18. 12. 17:10 UTC
Ověřeno 18. 12. (macOS 27.2.1, dmg z 18. 12. 19:14 UTC (SHA-256 cb8fe575…)): `tools/list` hned po `initialize` projde 3 ze 3.
Problém: Agent pošle `initialize`, `notifications/initialized` a hned `tools/list`. Na `tools/list` dostane chybu „BoxMyBot neběží. Spusťte ji a zkuste to znovu.“, přestože BoxMyBot běží (3 ze 3 pokusů). Když agent počká 2 s, stejný dotaz projde. Agent tak uživateli řekne, ať spustí appku, která už běží, a může přestat BoxMyBot používat.
Poznámka 18. 12.: podle implementátora je chyba ve spojce převzaté ze šablony; oprava jde přes šablonu a do appky přijde s její další verzí.
Návrh: Spojka má dotazy přijaté před dokončením spojení s appkou podržet a poslat je, až se spojí. „BoxMyBot neběží“ hlásit, jen když se s appkou opravdu spojit nedá.

## U-65 Odinstalace na Macu skončí bez potvrzení
Stav: ověřeno
Ověřeno 18. 12. (dmg 21:40 UTC, Mac): po odinstalaci okénko „BoxMyBot je odinstalovaný. Složky projektů zůstaly beze změny. Propojení v agentech odeberte v nich: …“ s OK; appka i data pryč, projekty zůstaly. Ověřeno znovu 19. 12. Mac (dmg 19. 12. 07:18 UTC, f9de4f44…): okénko po odinstalaci uvádí i to, že nastavení a data zůstala (bez zaškrtnutí) a jak je smazat. Linux neověřen (rozbalená appka nemá Odinstalovat, potřebuje install.sh).
Changelog ab46b8c6 (18. 12.) slibuje opravu (okénko po odinstalaci na Macu a Linuxu); v `builds` zatím dmg z 19:14 UTC, ověřit v dalším.
Poznámka 18. 12.: podle implementátora jde o odinstalaci ze šablony, předáno šabloně; ověřit s další verzí šablony.
Kde: Nastavení, Odinstalovat BoxMyBot, Odinstalovat; macOS 27.2.1, dmg z 18. 12. 17:10 UTC, okno 900×670
Problém: Po kliknutí na Odinstalovat okno bez jediného slova zmizí. Odinstalace přitom proběhla celá (appka, data, spouštění po přihlášení i položky v Klíčence jsou pryč, složky projektů zůstaly). Uživatel ale neví, jestli se to povedlo, nebo appka spadla, a nemá jak to ověřit.
Návrh: Před ukončením ukázat krátké potvrzení „BoxMyBot je odinstalovaný. Složky projektů zůstaly v /Users/…/BoxMyBot. Propojení odeberte v Claude a Codexu.“ s tlačítkem OK, jako ve Windows a na Ubuntu.

## U-66 Důvod odmítnutí šablony je anglicky
Stav: ověřeno
Ověřeno 19. 12. (Windows setup.exe 23:18): všechny čtyři neplatné zipy odmítnuty česky s radou (poškozený → stáhnout znovu; chybí popis šablony; soubor mimo složku → požádat autora; jen jména tajemství, ne hesla); starší verze: „Máte přidanou verzi 1.1.0, verze 1.0.0 není novější a přidat ji nejde.“ hned po výběru souboru.
Ověřeno 19. 12. Mac (dmg 19. 12. 07:18 UTC, f9de4f44…): všechny čtyři neplatné zipy odmítnuty stejnými českými hláškami.
Kde: Šablony projektů, Přidat šablonu…; Windows setup.exe 21:52 UTC, okno 900×670
Problém: Všechny čtyři neplatné zipy appka správně odmítne, ale důvod je v angličtině a technicky: „Šablonu nejde přidat: the file is not a valid zip“, „…boxmybot-template.yaml is missing; this zip is not a template“, „…path outside of the zip: files/../evil.txt“, u hesla v nastavení „boxmybot-template.yaml is not valid: settings: unknown field `password`, expected one of `network`, … at line 17 column 3“ (neřekne, že šablona nesmí obsahovat hesla). Starší verzi (1.0.0 po 1.1.0) okno nejdřív nabídne k přidání se všemi údaji a po kliknutí na Přidat šablonu ji odmítne jen anglickým systémovým oznámením „version 1.0.0 is not newer than the added 1.1.0“. Uživatel (účastník kurzu) nepozná, co je špatně a co má udělat.
Návrh: Česky a srozumitelně, např. „Soubor není platný zip, je nejspíš poškozený. Stáhněte šablonu znovu.“, „Tenhle zip není šablona BoxMyBot (chybí v něm popis šablony).“, „Šablona obsahuje soubor mimo svou složku, z bezpečnostních důvodů ji nejde přidat.“, „Šablona obsahuje heslo; šablona smí obsahovat jen jména tajemství. Požádejte autora o opravenou verzi.“ U starší nebo stejné verze to říct už v náhledu („Máte přidanou novější verzi 1.1.0.“) a tlačítko Přidat neukazovat.

## U-67 Nastavení ze šablony u projektu od agenta nikdo neuvidí
Stav: ověřeno
Ověřeno 19. 12. (Windows setup.exe 23:18): karta projektu „Čeká na potvrzení nastavení ze šablony“ a pruh nahoře s Zobrazit; žádost „…založení projektu agentsab2 ze šablony Jednoduchý web v Pythonu 1.1.0“.
Ověřeno 19. 12. Mac (dmg 19. 12. 07:18 UTC, f9de4f44…): žádost „…o založení projektu agmac1 ze šablony Jednoduchý web v Pythonu 1.0.0“, po Povolit nahoře „Nastavení ze šablony“ s položkami a Použít nastavení / Nepoužít.
Kde: hlavní okno po request_project s create a template; Windows setup.exe 21:52 UTC
Problém: Agent založil projekt `agentsablona` ze šablony a dostal `settings_pending: true`. V hlavním okně ale karta projektu píše jen „claude-code naposledy právě teď · Linux běží“, nic o čekajícím nastavení. Uživatel se to dozví, jen když náhodou otevře detail projektu. Agent mezitím narazí na zakázané adresy a nebude vědět proč. Navíc žádost „Agent claude-code žádá o založení projektu agentsablona“ neříká, že jde o projekt ze šablony a z jaké.
Návrh: Na kartě projektu ukázat „Čeká na potvrzení nastavení ze šablony“ s odkazem do detailu (nebo nabídku rovnou po Povolit). V žádosti uvést „…ze šablony Jednoduchý web v Pythonu 1.1.0“.

## U-68 Přidat šablonu bez souhlasu s licencí nic neudělá
Stav: ověřeno
Ověřeno 19. 12. (Windows setup.exe 23:18): bez souhlasu „Nejdřív potvrďte souhlas s licencí.“
Ověřeno 19. 12. Mac (dmg 19. 12. 07:18 UTC, f9de4f44…): stejná hláška.
Kde: náhled šablony s licencí, Přidat šablonu; Windows
Problém: Bez zaškrtnutého „Souhlasím s licencí“ vypadá tlačítko Přidat šablonu aktivní, ale kliknutí nic neudělá a nic neřekne. Uživatel neví, proč se nic neděje.
Návrh: Tlačítko do zaškrtnutí zašednout, nebo po kliknutí upozornit „Nejdřív potvrďte souhlas s licencí.“

## U-69 Povolit u projektu ze šablony od agenta založí prázdnou složku
Stav: ověřeno
Ověřeno 19. 12. (Windows setup.exe 23:43 UTC): po Povolit má agentsab4 soubory šablony, TEMPLATE-LICENSE a git; detail se otevře u Nastavení ze šablony. Ověřeno 19. 12. Mac (dmg 19. 12. 07:18 UTC, f9de4f44…): agmac1 má app.py, requirements.txt, TEMPLATE-LICENSE, .gitignore a git, agent je vidí. Linux (tar.xz 07:19) neověřen.
Kde: žádost agenta „…o založení projektu agentsab3 ze šablony Jednoduchý web v Pythonu 1.1.0“, Povolit; Windows setup.exe 23:18 UTC
Problém: Po Povolit vznikla prázdná složka `agentsab3`: bez souborů šablony, bez `TEMPLATE-LICENSE`, bez gitu i bez nastavení ze šablony. Okno otevřelo detail projektu bez nastavení ze šablony a přišlo anglické systémové oznámení „unknown template "Jednoduchý web v Pythonu 1.1.0"; list_templates lists them“. V záznamech je `app/decide_project`. Agent volal `request_project` s `template: "web-v-pythonu"`. Appka zřejmě při povolení hledá šablonu podle zobrazovaného názvu místo id. V buildu 21:52 UTC stejný postup fungoval, jde tedy o regresi z úpravy žádosti (U-67). Uživatel má rozbitý projekt a neví proč.
Návrh: Při povolení zakládat podle id šablony. Pokud šablona mezitím zmizela, říct česky „Šablona … už není přidaná, projekt nejde založit“ a prázdnou složku nezakládat.

## U-70 Po přidání novější verze šablony okno chvíli ukazuje starou verzi
Stav: ověřeno
Ověřeno 19. 12. (Mac dmg 07:47 UTC, a352d7d2…): po Přidat šablonu 1.1.0 seznam do 3 s bez kliknutí ukazuje 1.1.0.
Kde: Šablony projektů, Přidat šablonu… s valid-web-v-pythonu-1.1.0.zip, když je přidaná 1.0.0, Přidat šablonu; macOS, dmg 19. 12. 07:18 UTC, okno na celou obrazovku
Problém: Náhled se zavře, ale v seznamu dál stojí „Jednoduchý web v Pythonu 1.0.0“, přestože `templates.yaml` už má 1.1.0. Nová verze se ukázala až po dalším kliknutí do okna, asi 20 s po přidání. Uživatel si myslí, že se aktualizace nepovedla, a zkouší ji znovu. Drobnost.
Návrh: Po přidání šablony seznam hned překreslit.

## U-71 Polsky zůstalo tlačítko „O aplikaci“ česky
Stav: ověřeno (rc.2, Linux)
Kde: hlavní okno, horní lišta (jazyky S1, S3), Linux, 1366×768 i 800×600; kandidát 0.1.0-rc.1
Problém: v polském okně jsou všechna tlačítka polsky, jen „O aplikaci“ je česky (polsky správně „O aplikacji“). Polský uživatel vidí cizí slovo hned v horní liště a požadavek ui/R16 (žádný text v jiném jazyce) není splněný.
Návrh: v polském překladu opravit na „O aplikacji“ a zkontrolovat, zda stejný klíč (titulek dialogu O aplikaci) není česky i jinde v polštině.

## U-72 Web v kandidátovi je starý a jen česky
Stav: ověřeno (rc.2, Linux: web v 8 jazycích, cs/en/de/fr světlý i tmavý, úzké okno)
Kde: sestavený web v `dist/site` (web S1–S5), kandidát 0.1.0-rc.1
Problém: sestavený web v balíčcích kandidáta je ze 17. 12.: nemá jazykové složky `/cs/`, `/en/`… , přepínač jazyka ani novou podobu obrázků a titulků. Novinku „Obrázky a názvy stránek na webu“ a web v osmi jazycích tak nejde ověřit a kandidát ji ve skutečnosti nenese.
Návrh: sestavit web z commitu kandidáta do `dist/site` (osm jazyků, banner, ikona, favicon, schémata izolace v jazykové variantě, titulky podle spec/features/app/website.md).

## U-73 „Co je nového“ v O aplikaci je v každém jazyce česky
Stav: ověřeno (build 0.1.0 z 20. 12. 11:06, Linux de: opraveno ještě před odesláním)
Kde: dialog O aplikaci (jazyky S1), Linux, 1366×768; kandidát 0.1.0-rc.1, ověřeno v němčině
Problém: v německém okně má dialog „Über die App“ nadpisy přeložené (Neuigkeiten, Verbesserung, Neu, Korrektur), ale samotné názvy a texty změn jsou česky („Obrázky a názvy stránek na webu“, „Osm jazyků“…). Německý uživatel nerozumí, co je nového, a ui/R16 (žádný text v jiném jazyce) není splněný. Text navíc mluví o tom, že appka „česky řekne proč“, což v jiném jazyce neplatí.
Návrh: ukazovat změny v jazyce okna (přeložený CHANGELOG pro každý z osmi jazyků) a u změny „Srozumitelné odmítnutí šablony“ psát „srozumitelně řekne“ místo „česky řekne“; nebo dokud překlad není, změny v jiném jazyce ukázat aspoň anglicky.

## U-74 Po Zastavit práci hlášení mluví o kontrole, kterou nikdo nespustil
Stav: ověřeno (rc.2, Windows)
Kde: hlavní okno, pruh po Zastavit práci (zastavit-praci S1), Windows 1366×768 v němčině (`/workspace/.drop/vm-screen-2026-12-20-091433.png`), Linux 1366×768 v polštině
Problém: pod zprávou „Die Arbeit ist angehalten … bis Sie Fortsetzen drücken.“ je druhý řádek „Die Arbeit ist angehalten, die Prüfung startet nach Fortsetzen.“, i když uživatel kontrolu nespustil. Uživatel si myslí, že se po Pokračovat něco samo spustí, a dvakrát po sobě čte, že je práce zastavená.
Návrh: řádek o kontrole ukázat jen tehdy, když uživatel kontrolu během zastavení opravdu spustil; jinak stačí neaktivní tlačítko kontroly (případně s vysvětlivkou).

## U-75 Kostrbatá německá věta o záloze nastavení
Stav: ověřeno (rc.2, Windows)
Kde: Nastavení, část Sicherung der Einstellungen (jazyky S1), Windows 1366×768 v němčině; stejná věta i v detailu projektu (Linux)
Problém: „Die Sicherung der Einstellungen geht, sobald Sie GitHub … verbinden“ zní nepřirozeně („geht“ je hovorové a nejasné), německý uživatel zaváhá, co má udělat.
Návrh: „Die Sicherung der Einstellungen lässt sich einschalten, sobald Sie GitHub im Fenster „Sicherung auf GitHub“ verbinden.“

## U-76 Kontrola ve Windows hlásí nefunkční webový server a selhání nezapíše
Stav: ověřeno (rc.2, Windows)
Kde: dialog Zkontrolovat, že vše funguje, krok Webový server (diagnostika), Windows 1366×768 v němčině (`/workspace/.drop/vm-screen-2026-12-20-110159.png`); kandidát 0.1.0-rc.1
Problém: krok selhal třikrát po sobě, i na nevytíženém virtuálu („Der Webserver in Linux lässt sich auf diesem Computer nicht öffnen…“), krok běžného prohlížeče se proto přeskočí. Uživatel dostane radu hledat program blokující místní adresy, ale v záznamech, které by poslal podpoře, o selhání nic není.
Návrh: zjistit příčinu ve Windows (port, firewall, Defender) a opravit; selhání kroku kontroly zapisovat do záznamů s kódem chyby.

## U-77 Odinstalátor má na konci dvě stránky za sebou
Stav: ověřeno (rc.2, Windows)
Kde: odinstalátor Windows, konec (odinstalace, jazyky S4), němčina (`…-110415.png`, `…-110419.png`)
Problém: po stránce „Die Deinstallation ist vollständig“ s Weiter přijde ještě stránka „BoxMyBot ist deinstalliert“ s Beenden – krok navíc bez nové informace.
Návrh: sloučit do jedné závěrečné stránky s textem o zachovaných projektových složkách a tlačítkem pro dokončení.

## U-78 Nepřirozená německá slova v detailu projektu a instalátoru
Stav: ověřeno (rc.2: Linux „Home-Verzeichnis“, Windows odinstalátor „Fertig stellen“; závěrečná stránka instalátoru neviděna)
Kde: detail projektu (Platz in Linux) a průběh instalátoru, Windows v němčině (`…-105812.png`, `…-104809.png`)
Problém: „Das Home des Projekts belegt 1 MB“ – holé „Home“ je anglicismus; tlačítko „Beenden“ v instalátoru znamená ukončit a plete se s „Beenden“ v nabídce ikony.
Návrh: „Das Home-Verzeichnis des Projekts belegt …“; v instalátoru „Fertig stellen“.

## U-79 Počet připojených agentů stojí v sekci Povolené projekty
Stav: ověřeno (rc.2, Windows)
Kde: hlavní okno, Linux 800×600 (`/workspace/.drop/ui/20261220-104632-203.png`) a Windows 1920×1080 (`/workspace/.drop/vm-screen-2026-12-20-115824.png`), němčina; 0.1.0 z 20. 12.
Problém: řádek „Verbundene Agenten: 1“ je pod oddělovačem sekce Agenti, těsně nad nadpisem Povolené projekty. Vypadá jako součást povolených projektů a opakuje, co sekce Agenti už říká.
Návrh: přesunout řádek do sekce Agenti pod seznam agentů, nebo ho vypustit.

## U-80 Nepřirozená německá věta v žádosti agenta
Stav: ověřeno (rc.2, Linux; ve Windows žádost agenta nevyvolána)
Kde: pruh žádosti v hlavním okně a systémové upozornění (zadosti-agenta S1), Linux i Windows, němčina (snímky jako U-79)
Problém: „Agent Claude bittet um Anlegen von Projekt Langer Projektname…“ je gramaticky špatně a název projektu splývá s větou; uživatel u bezpečnostního rozhodnutí váhá, o co se žádá.
Návrh: „Agent Claude möchte das Projekt „…“ anlegen.“, název v uvozovkách.

## U-81 „keine einzigen Originale“ v detailu projektu
Stav: ověřeno (rc.2, Windows)
Kde: detail projektu, upozornění o nechráněných souborech, Linux, němčina (`/workspace/.drop/ui/20261220-104641-941.png`)
Problém: „Legen Sie Kopien ins Projekt, keine einzigen Originale“ zní nepřirozeně a smysl (nedávat jediné kopie) se ztrácí.
Návrh: „Legen Sie nur Kopien ins Projekt, keine Originale, die es nirgends sonst gibt.“
