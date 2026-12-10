# Izolovaný Linux

## R1 · omezení · zákazník
Příkazy agenta běží v miniaturním Linuxu (nejspíš Alpine) v emulátoru QEMU, který je součástí instalačního balíčku appky ([[platform/R2]]) a appka ho sama spouští.

## R2 · omezení · zákazník
Emulátor běží v softwarovém režimu, nic se v systému neinstaluje ani nezapíná; nižší rychlost je přijatelná.

## R3 · kvalitativní · zákazník
Linux nemá vlastní síť ani přímý přístup na disk hostitele; přístup k souborům jde jen přes appku ([[projects/R3]]) a k síti jen přes povolená pravidla ([[network/R1]], [[network/R3]]).

## R4 · funkční · zákazník
V Linuxu je Python, git ([[github/R4]]) a běžné nástroje (sed, awk, nástroje pro XML apod.).

## R5 · funkční · zákazník
Agent si o systémový balíček řekne přes MCP ([[mcp/R1]]); appka ho nainstaluje sama jen z povolených zdrojů ([[network/R4]]), agent root nedostane.

## R6 · funkční · zákazník
Každý projekt si bez roota vytvoří vlastní Python prostředí ve svém domově ([[projects/R5]]), včetně vlastní verze Pythonu; různé projekty mohou používat různé verze.

## R7 · omezení · konzultant
Emulátor běží v izolovaném prostředí Windows (AppContainer) bez práv správce: nemá žádný přímý přístup k síti a k souborům smí jen do kořenové složky projektů a ke svým vlastním souborům. Síť i veškerá komunikace s appkou jdou výhradně přes appku, která hlídá povolené domény ([[network/R5]]). Appka emulátor bez této izolace nikdy nespustí; když izolaci nejde vytvořit, emulátor se nespustí a appka to uživateli srozumitelně oznámí. Rychlost tím zůstává podle [[R2]].

## R8 · omezení · konzultant
Projekty jsou od sebe oddělené jen uživateli Linuxu ([[projects/R2]]); agent, který by přes chybu v Linuxu získal roota, by viděl všechny projekty, ale nic dalšího ve Windows ([[R7]]). Je to přijatelný známý limit, protože všechny projekty patří témuž uživateli.
@schváleno: zákazník

## R9 · funkční · zákazník
Emulátor ([[R1]]) se nespouští se startem appky, aby na slabém počítači zbytečně nezabíral paměť; spustí ho až první požadavek agenta přes MCP ([[mcp/R1]]). Samotné připojení agenta a zjištění dostupných nástrojů se za požadavek nepočítá.

## R10 · funkční · zákazník
Dokud Linux startuje ([[R9]]), dostane agent na požadavek, který ho potřebuje, hned odpověď, že se Linux teprve spouští, s pokynem zeptat se znovu za 10 sekund. Odpověď je srozumitelně odlišená od chyby, aby agent práci nevzdal. Nepodaří-li se Linux spustit, dostane agent místo pokynu chybu s důvodem. Pevný limit doby startu není, závisí na počítači.

## R11 · funkční · konzultant
Po 30 minutách bez požadavku agenta appka Linux řádně vypne a uvolní paměť; další požadavek ho znovu spustí ([[R9]]). Dokud běží příkaz na pozadí ([[mcp/R15]]), Linux se nevypne. Uživatel ho může vypnout i ručně z ikony appky ([[ui/R6]]).
@schváleno: zákazník

## R12 · funkční · zákazník
Když Linuxu dojde přidělená paměť, odkládá ji na disk do souboru, který roste podle skutečné potřeby, nejvýš do 2 GB. Po vypnutí Linuxu ([[R11]]) se soubor smaže a místo se uvolní; zůstane-li po pádu appky, smaže se při dalším spuštění. Obsah souboru je šifrovaný klíčem, který se nikam neukládá, aby se na disk nedostala čitelná tajemství ([[projects/R9]]).
