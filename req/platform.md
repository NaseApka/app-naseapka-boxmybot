# Platforma a distribuce

## R1 · omezení · zákazník
Appka běží na Windows 10 a 11 s procesorem x86-64, na Windows 11 s procesorem ARM, na počítačích Mac s procesorem Apple (M1 a novější) s macOS 15 a novějším a na Linuxu s procesorem x86-64, ověřeně na Ubuntu 26.04 LTS. Na všech systémech má stejné funkce a stejná bezpečnostní pravidla; kde se postup liší, říká to příslušný požadavek. Macy s procesorem Intel podporované nejsou. Na Linuxu se appka testuje jen na Ubuntu 26.04 LTS; na jiných distribucích a verzích může fungovat, ale neručí se za to. Návod ([[R7]]) vyzve uživatele, ať dá NašíApce vědět, když ji chce provozovat na jiném systému nebo chce pomoct s jejím ověřením. Windows 10 se podporuje, dokud pro ně Microsoft vydává bezpečnostní aktualizace (program ESU, nejdéle do 12. 10. 2027); zapnout je je na uživateli a návod ([[R7]]) na to upozorní.

## R2 · funkční · zákazník
Uživatel appku nainstaluje jedním příkazem, který zkopíruje z návodu do terminálu; pro každý podporovaný systém je v návodu jeden. Příkaz ověří počítač ([[R11]]), stáhne appku, nainstaluje ji jen pro přihlášeného uživatele a spustí ji. Nepotřebuje práva správce ani jiný instalační nástroj. Návod popíše krok za krokem i otevření terminálu. Splněno, když jde takto nainstalovat a spustit pod běžným uživatelem na čisté instalaci každého podporovaného systému, u macOS nejstarší i nejnovější podporované verze a u Linuxu na Ubuntu 26.04 LTS ([[R1]]).

## R3 · omezení · zákazník
Balíčky pro Windows, Mac i Linux se vydávají nepodepsané pro všechny uživatele; systém u nich neukáže ověřeného vydavatele. Verze pro Mac má jen místní technický podpis, bez kterého by ji Mac nespustil; účet Applu ani ověření Applem nepotřebuje. Ke každému balíčku na všech systémech zveřejní GitHub potvrzení, že vznikl z veřejného zdrojového kódu appky ([[constraints/R1]]). Vydání nečeká na žádnou podepisovací službu. Ověření staženého balíčku před instalací a aktualizací ([[R14]]) platí beze změny. Splněno, když jde vydat balíčky pro všechny tři systémy bez podpisového certifikátu a u každého jde potvrzení ověřit.

## R4 · funkční · zákazník
Appka sama zjistí, že je k dispozici nová verze, upozorní uživatele ([[ui/R6]]) a na jeho potvrzení se aktualizuje bez ruční instalace. Splněno, když po vydání nové verze stačí uživateli jedno potvrzení.

## R5 · kvalitativní · konzultant
Aktualizace ([[R4]]) nesmaže ani nepoškodí nastavení appky, výjimky domén ([[network/R6]]) ani data projektů ([[projects/R3]]). Agent propojený před aktualizací ([[mcp/R3]]) funguje po ní dál bez nového propojení; nejvýš je potřeba agentní aplikaci restartovat. Na Macu se po aktualizaci smí systém zeptat na heslo účtu kvůli uloženým tajemstvím ([[mcp/R18]]) nejvýš jednou, ne u každého tajemství zvlášť. Nejde-li starší propojení výjimečně použít, uživatel i agent dostanou srozumitelnou zprávu, jak ho obnovit.

## R6 · omezení · zákazník
Balíček appky obsahuje seznam přibalených cizích programů pod GPL a podobnými licencemi, tedy QEMU ([[sandbox/R1]]) i programů v Linuxu ([[sandbox/R4]]), s verzí, licencí a původem. Jejich úplné zdrojové kódy přesně těchto verzí, včetně úprav a postupu sestavení, jsou ke stažení na téže veřejné adrese jako appka ([[R14]]), nejméně 3 roky od posledního vydání dané verze appky. Archiv vzniká automaticky při každém vydání; bez úplného archivu se vydání nevytvoří.

## R7 · omezení · konzultant
Při instalaci příkazem ([[R2]]) se varování systému neočekává; protože jsou ale balíčky nepodepsané ([[R3]]), může se objevit. Návod proto obsahuje krátký postup pro případ, že se varování objeví, a postup pro počítač, kde systém appku zablokuje úplně.
@schváleno: zákazník

## R8 · kvalitativní · konzultant
Appka je použitelná na počítači s 8 GB RAM a 4 jádry procesoru, na kterém zároveň běží agentní appka (např. Claude). V klidu zabírá nejvýš 50 MB, s běžícím Linuxem ([[sandbox/R9]]) při běžné práci nejvýš 700 MB, při příkazu, který vyčerpá paměť Linuxu, nejvýš 800 MB a během snímku stránky ([[browser/R5]]) nejvýš 1 GB. Při ručním okně prohlížeče nebo relaci agenta v prohlížeči ([[browser/R8]], [[browser/R10]]) zabírá nejvýš 1,5 GB; tyto funkce potřebují paměť Linuxu aspoň 1024 MB a když je nastavená menší, appka nabídne její zvýšení. Nestačí-li příkazu ani paměť odložená na disk ([[sandbox/R12]]), agent dostane srozumitelnou chybu. Uživatel může paměť pro Linux v nastavení zvýšit.
@schváleno: zákazník

## R9 · kvalitativní · konzultant
Appka se nainstaluje a funguje na každém podporovaném systému ([[R1]]) s jeho vestavěnou ochranou ve výchozím nastavení, ve Windows se zapnutým Microsoft Defenderem, bez přidávání výjimek. Ověřuje se před každým vydáním. Jiné antiviry se neověřují, uživateli s nimi pomůže [[R10]].

## R10 · funkční · zákazník
Když se některá část appky nespustí a příčinou je pravděpodobně antivirus, appka to uživateli srozumitelně řekne ([[ui/R4]]) a nabídne tlačítkem zkopírovat text pro jeho AI. Text popisuje, co se nespustilo, jaký antivirus je v počítači, kde appka leží a jaký otisk mají mít její soubory podle vydání na GitHubu ([[R14]], [[R15]]). Žádá AI o postup, jak nejdřív ověřit, že zablokovaný soubor má zveřejněný otisk, a jen pak v antiviru povolit právě složku BoxMyBot, a jak výrobci antiviru nahlásit planý poplach. Vypnutí celého antiviru výslovně nechce. Obecná verze textu je i v návodu ke stažení ([[R7]]) pro případ, že antivirus zablokuje už instalaci.

## R11 · funkční · konzultant
Minimální požadavky na počítač ([[R1]], [[R8]]) jsou uvedené v návodu ke stažení. Instalační příkaz je ověří ještě před stažením appky a srozumitelně řekne, co počítač nesplňuje. Na Linuxu jiném než Ubuntu 26.04 LTS instalaci neodmítne, jen upozorní, že tam appka není ověřená ([[R1]]).
@schváleno: zákazník

## R13 · funkční · konzultant
Odinstalace ukončí appku i její Linux ([[sandbox/R1]]) a vždy odstraní program, spouštění po přihlášení a přihlašovací údaje uložené appkou, včetně připojení GitHubu ([[github/R2]]) a tajemství projektů ([[projects/R10]]), a záznamy o činnosti ([[logging/R1]]). Nastavení, Linux a domovy projektů ([[projects/R6]]) smaže, jen když to uživatel v odinstalátoru zaškrtne; vidí u toho, kolik místa zabírají. Složky projektů s uživatelovými soubory ([[projects/R1]]) ani zálohy na GitHubu ([[github/R3]]) odinstalace nikdy nesmaže. Propojení nastavené v agentní aplikaci si uživatel odebere sám, odinstalátor mu to připomene. Na Macu a Ubuntu appka odinstalátor nemá, stejnou odinstalaci se stejnou volbou spustí uživatel tlačítkem v nastavení appky. Návod upozorní, že pouhé přesunutí appky do koše její data ani přihlašovací údaje nesmaže.
@schváleno: zákazník

## R14 · funkční · zákazník
Instalační příkaz i appka se stahují z vydání ve veřejném repozitáři appky na GitHubu, odkud se appka také aktualizuje ([[R4]]). Přihlášení není potřeba, právo appku používat určuje licence ([[constraints/R2]]). Zdrojový kód je ve veřejném repozitáři ([[constraints/R1]]). Instalace i aktualizace před použitím ověří, že stažený balíček vydala NašeApka a že není poškozený.

## R15 · funkční · konzultant
Každé vydání ([[R14]]) uvádí otisky (SHA-256) všech souborů, které se instalují do počítače. Každé vydání se před zveřejněním nahlásí Microsoftu ke kontrole jako program bez škodlivého kódu, aby ho Microsoft Defender zbytečně neblokoval.

## R16 · kvalitativní · zákazník
Když neběží žádný příkaz, přenos ani jiná práce zadaná agentem nebo uživatelem, appka procesor téměř nezatěžuje. Bez spuštěného Linuxu spotřebuje nejvýš 1 % a se spuštěným nečinným Linuxem ([[sandbox/R9]]) nejvýš 3 % výkonu jednoho jádra. Počítá se průměr za 60 sekund a součet všech procesů appky včetně Linuxu, při otevřeném i skrytém okně. Splněno, když to platí na každém podporovaném systému ([[R1]]) 30 sekund po dokončení diagnostiky celého řetězce ([[ui/R5]]). Ověřuje se před každým vydáním.

## R17 · kvalitativní · zákazník
Instalační balíčky ([[R14]]) jsou co nejmenší. Obsahují jen to, co appka potřebuje k funkcím slíbeným v požadavcích; nepoužívané části přibalených programů, jejich dokumentace, ladicí data a dočasné soubory ze sestavení v nich nejsou. Zmenšení nesmí odebrat slíbenou funkci, zhoršit bezpečnost ani znatelně prodloužit instalaci nebo start Linuxu ([[sandbox/R9]]). Co appka potřebuje k první práci agenta, zůstává v balíčku a nestahuje se až dodatečně. Velikost každého balíčku se uvádí u vydání ([[R7]]); návod ke stažení ji neuvádí. Před každým vydáním se porovná s předchozím; naroste-li o více než 10 %, vydání se zveřejní jen s vědomým souhlasem NašíApky.

## R18 · funkční · zákazník
Instalační příkaz ([[R2]]) i instalátor a odinstalátor pro Windows mluví ve stejných osmi jazycích jako okno appky ([[ui/R16]]), podle jazyka systému; když ho nepodporujeme, anglicky. Platí to i pro kontrolu počítače, dotaz na pokračování a hlášky při selhání ([[logging/R6]]). Splněno, když na systému v kterémkoli z osmi jazyků instalace ani odinstalace neukáže text v jiném jazyce.

## R19 · omezení · zákazník
Před aktualizací ([[R4]]) i odinstalací ([[R13]]) appka nejdřív přestane přijímat požadavky agentů přes MCP ([[mcp/R1]]), ukončí všechny příkazy, vestavěný prohlížeč a ostatní doplňky ([[addons/R1]]) a vypne Linux ([[sandbox/R1]]); teprve potom mění nebo maže soubory. Běží-li příkazy na pozadí ([[mcp/R15]]), appka to uživateli řekne a ukončí je až po jeho potvrzení. Agent, který se během aktualizace ozve, dostane odpověď, že se appka aktualizuje, a ať to zkusí znovu za chvíli. Splněno, když ve chvíli změny souborů neběží žádný proces appky, emulátoru ani prohlížeče.

## R20 · kvalitativní · konzultant
Každý balíček ke stažení (instalátor pro Windows, balíček pro Linux, obraz disku pro Mac) má nejvýš 250 MB (1 MB = 1 000 000 bajtů). Splněno, když vydání neobsahuje balíček větší než 250 MB.
@schváleno: zákazník
