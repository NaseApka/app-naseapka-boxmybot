# Izolovaný Linux

## R1 · omezení · zákazník
Příkazy agenta běží v miniaturním Linuxu postaveném na minimální verzi Debianu, aby v něm fungovaly běžné balíčky a postupy, který appka sama spouští: ve Windows v emulátoru QEMU, který je součástí instalačního balíčku ([[platform/R2]]), na Macu ve virtuálním počítači pomocí virtualizace vestavěné v macOS, bez QEMU, a na Ubuntu v QEMU, které je součástí balíčku appky, s virtualizací vestavěnou v systému (KVM). Nabídka nástrojů v Linuxu a pravidla jsou na všech systémech stejné. Kde ostatní požadavky mluví o emulátoru, platí na Macu pro tento virtuální počítač.

## R2 · omezení · zákazník
Appka použije nejrychlejší virtualizaci, která na daném systému funguje bez instalace, zapínání a práv správce. Ve Windows běží emulátor v softwarovém režimu, dokud si uživatel nezapne rychlou virtualizaci ([[R14]]); stejně na Ubuntu, když virtualizace není dostupná, a appka to uživateli řekne. Nižší rychlost softwarového režimu je přijatelná.

## R3 · kvalitativní · zákazník
Linux nemá vlastní síť ani přímý přístup na disk hostitele; přístup k souborům jde jen přes appku ([[projects/R3]]) a k síti jen přes povolená pravidla ([[network/R1]], [[network/R3]]).

## R4 · funkční · zákazník
V Linuxu je Python, git ([[github/R4]]) a běžné nástroje (sed, awk, nástroje pro XML apod.). Předinstalované jsou i nástroje na zmenšení a převod obrázků běžných formátů včetně HEIC.

## R5 · funkční · zákazník
Agent si o systémový balíček řekne přes MCP ([[mcp/R1]]); appka ho nainstaluje sama jen z povolených zdrojů ([[network/R4]]), agent root nedostane.

## R6 · funkční · zákazník
Každý projekt si bez roota vytvoří vlastní Python prostředí ve svém domově ([[projects/R5]]), včetně vlastní verze Pythonu; různé projekty mohou používat různé verze.

## R7 · omezení · konzultant
Linux běží bez práv správce a odděleně od počítače uživatele: ve Windows je emulátor v izolovaném prostředí AppContainer (v rychlém režimu [[R14]] má navíc jen přístup k funkci Windows Hypervisor Platform; jiný přístup k počítači uživatele ani k síti tím nezíská), na Macu oddělení zajišťuje virtualizace systému a virtuální počítač nemá síťovou kartu, na Ubuntu běží emulátor bez sítě a s přístupem jen ke svým souborům, omezený prostředky systému. Nemá žádný přímý přístup k síti ani k souborům uživatele; smí jen ke svým vlastním souborům a soubory projektů dostává výhradně přes appku ([[R3]]). Síť i veškerá komunikace s appkou jdou výhradně přes appku, která hlídá povolené domény ([[network/R5]]). Appka Linux bez této izolace nikdy nespustí; když izolaci nejde vytvořit, Linux se nespustí a appka to uživateli srozumitelně oznámí. Rychlost ve Windows tím zůstává podle [[R2]].

## R8 · omezení · konzultant
Linux vidí jen projekty, které má agent právě povolené ([[mcp/R22]]); ostatní projekty appka do Linuxu nezpřístupní. Mezi povolenými projekty jsou projekty od sebe oddělené jen uživateli Linuxu ([[projects/R2]]); agent, který by přes chybu v Linuxu získal roota, by viděl povolené projekty, ale nic dalšího na počítači uživatele ([[R7]]). Domovy projektů v Linuxu ([[projects/R2]]) zůstávají na disku Linuxu i u projektů, které právě povolené nejsou; root v Linuxu by je viděl. Obojí je přijatelný známý limit.
@schváleno: zákazník

## R9 · funkční · zákazník
Emulátor ([[R1]]) se nespouští se startem appky, aby na slabém počítači zbytečně nezabíral paměť; spustí ho až první operace agenta ([[mcp/R1]]) nebo uživatele, která Linux potřebuje: příkaz, práce v domově nebo `~/tmp`, vývojový server, snímek stránky nebo otevření prohlížeče ([[browser/R8]]). Výpis projektů, žádost o přístup, čtení, úprava a hledání v souborech projektu, nastavení domén, výpis šablon, nahrání souboru projektu na vzdálený server, zamítnuté volání ani samotné připojení agenta a zjištění dostupných nástrojů ho nespustí.

## R10 · funkční · zákazník
Požadavek agenta, který potřebuje Linux, počká na jeho start ([[R9]]) nejvýš 30 sekund, a když Linux naběhne, rovnou se provede; čeká appka, agent sám čekat nemusí umět. Nestihne-li naběhnout, dostane agent odpověď, že se Linux ještě spouští, s pokynem volání hned zopakovat a zkoušet to aspoň 2 minuty. Zopakované volání čeká stejně. Odpověď je srozumitelně odlišená od chyby, aby agent práci nevzdal. Nepodaří-li se Linux spustit, dostane agent místo toho hned chybu s důvodem. Pevný limit doby startu není, závisí na počítači.

## R11 · funkční · konzultant
Po 30 minutách bez operace, která Linux potřebuje ([[R9]]), appka Linux řádně vypne a uvolní paměť; další taková operace ho znovu spustí. Dokud běží příkaz na pozadí ([[mcp/R15]]) nebo je otevřený ruční prohlížeč ([[browser/R8]]), Linux se nevypne. Uživatel ho může vypnout i ručně z ikony appky ([[ui/R6]]) nebo zastavit celou práci ([[ui/R14]]).
@schváleno: zákazník

## R12 · funkční · zákazník
Když Linuxu dojde přidělená paměť, odkládá ji na disk do souboru, který roste podle skutečné potřeby, nejvýš do 2 GB. Po vypnutí Linuxu ([[R11]]) se soubor smaže a místo se uvolní; zůstane-li po pádu appky, smaže se při dalším spuštění. Obsah souboru je šifrovaný klíčem, který se nikam neukládá, aby se na disk nedostala čitelná tajemství ([[projects/R9]]).

## R13 · funkční · zákazník
Disk Linuxu s domovy projektů ([[projects/R6]]) roste podle skutečného obsahu a po smazání dat se zmenší: místo uvolněné smazáním domova ([[projects/R8]]), obnovením prostředí ([[projects/R7]]) nebo smazáním souborů v domově se vrátí počítači uživatele nejpozději při dalším vypnutí Linuxu ([[R11]]). Dočasné soubory (`~/tmp`, [[projects/R5]]) neleží na trvalém disku a po vypnutí Linuxu zmizí. Okno ukazuje celkovou velikost disku Linuxu. Velikost domova projektu ukáže v detailu projektu ([[ui/R3]]) s časem posledního měření; změří ji při otevření detailu, když údaj chybí nebo je po práci v projektu zastaralý. Kvůli měření se Linux nespouští. Splněno, když v automatických testech po vytvoření a smazání 5 GB souboru v domově a vypnutí Linuxu zabírá disk na počítači uživatele nejvýš o 200 MB víc než předtím.

## R14 · funkční · zákazník
Ve Windows appka při prvním spuštění po instalaci jako jeden z kroků úvodního nastavení ([[ui/R7]]) a kdykoli později v nastavení nabídne zapnutí rychlé virtualizace (funkce Windows Hypervisor Platform), kterou uživatel potvrdí právy správce. Předem řekne, že bude potřeba restart, a jeho načasování nechá na uživateli. Když zapnout nejde nebo nepomůže (např. virtualizace vypnutá v BIOSu), srozumitelně řekne proč a appka dál funguje v softwarovém režimu. Izolace Linuxu ([[R7]]) je v obou režimech stejná. Splněno, když po zapnutí a restartu appka sama použije rychlou virtualizaci bez dalšího zásahu uživatele.

## R15 · funkční · zákazník
Na všech systémech je v okně appky ([[ui/R1]]) i v diagnostice ([[ui/R5]]) vidět, zda Linux běží s rychlou virtualizací, nebo v pomalém softwarovém režimu ([[R2]]). Ve Windows je u pomalého režimu hned nabídka zapnutí zrychlení ([[R14]]).

## R16 · funkční · zákazník
Systémová část Linuxu, tedy vše kromě domovů projektů ([[projects/R6]]), není trvalá: appka ji při aktualizaci ([[platform/R4]]) může celou smazat a vytvořit novou z instalačního balíčku. Doplňky, které uživatel nainstaloval ([[addons/R1]]), appka do nového Linuxu doinstaluje sama bez dalšího dotazu. Systémové balíčky vyžádané agentem ([[R5]]) se nepřenášejí; agent si o ně řekne znovu. Splněno, když po aktualizaci s výměnou Linuxu fungují dříve nainstalované doplňky a domovy projektů zůstanou beze změny.

## R17 · kvalitativní · zákazník
Práce se soubory projektu v Linuxu ([[R3]]) není o moc pomalejší než stejná práce přímo na disku počítače. Měří se pevně danou sadou dat a operací na stejném počítači, jednou z Linuxu nad složkou projektu a jednou přímo v systému počítače nad toutéž složkou: zápis velkého souboru a náhodné čtení malých bloků jsou nejvýš 10× pomalejší, čtení velkého souboru nejvýš 20× pomalejší a `git status` nad projektem s 5 000 soubory trvá z Linuxu nejvýš 1 s, ve Windows nejvýš 4 s. Krátký příkaz během velkého přenosu odpoví do 1 s. Platí medián aspoň pěti běhů. Splněno, když měření vyjde před vydáním na každém podporovaném systému ([[platform/R1]]) s rychlou virtualizací. V pomalém softwarovém režimu ([[R2]]) stropy neplatí.

## R18 · kvalitativní · zákazník
Zrychlení ([[R17]]) nesmí oslabit izolaci ([[R3]], [[R7]], [[R8]]). Soubory jednoho projektu se nikdy nedostanou do jiného, ani při odpojení, změně složky ([[projects/R17]]) nebo pádu Linuxu. Výjimkou je přenos obsahu, který uživatel povolil agentovi s přístupem k oběma projektům ([[mcp/R6]]). Splněno, když to prokáže automatický test opakovaného připojování a odpojování během zápisu.
