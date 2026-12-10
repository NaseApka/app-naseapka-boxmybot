# Platforma a distribuce

## R1 · omezení · zákazník
Appka běží na Windows 10 a Windows 11 na architektuře x86-64.

## R2 · funkční · zákazník
Appka se distribuuje jako instalační balíček; instalace nepotřebuje práva správce a uživatel ji zvládne bez technických znalostí. Splněno, když jde nainstalovat a spustit na čistém Windows 10 i 11 ([[R1]]) pod běžným uživatelem.

## R3 · omezení · zákazník
Appka se zatím vydává nepodepsaná a varování Windows jsou přijatelná ([[R7]]).

## R4 · funkční · zákazník
Appka sama zjistí, že je k dispozici nová verze, upozorní uživatele ([[ui/R6]]) a na jeho potvrzení se aktualizuje bez ruční instalace. Splněno, když po vydání nové verze stačí uživateli jedno potvrzení.

## R5 · kvalitativní · konzultant
Aktualizace ([[R4]]) nesmaže ani nepoškodí nastavení appky, výjimky domén ([[network/R6]]) ani data projektů ([[projects/R3]]).

## R6 · omezení · zákazník
Balíček appky u přibaleného emulátoru QEMU ([[sandbox/R1]]) uvádí jeho verzi a odkud pochází (adresu, ze které je sestavení převzaté) a odkaz na oficiální zdrojový kód QEMU (jeho zrcadlo na GitHubu). Vlastní kopii zdrojového kódu QEMU appka nezpřístupňuje.

## R7 · omezení · konzultant
Instalátor a appka nejsou podepsané ([[R3]]), Windows SmartScreen proto při prvním spuštění instalátoru varuje. Je to známý limit: v návodu ke stažení je krátký postup s obrázkem („Další informace“ → „Přesto spustit“), podle kterého to zvládne uživatel bez technických znalostí.
@schváleno: zákazník

## R8 · kvalitativní · konzultant
Appka je použitelná na počítači s 8 GB RAM a 4 jádry procesoru, na kterém zároveň běží agentní appka (např. Claude). V klidu zabírá nejvýš 50 MB, s běžícím Linuxem ([[sandbox/R9]]) nejvýš 700 MB a během snímku stránky ([[browser/R5]]) nejvýš 1 GB. Nestačí-li příkazu ani paměť odložená na disk ([[sandbox/R12]]), agent dostane srozumitelnou chybu. Uživatel může paměť pro Linux v nastavení zvýšit.
@schváleno: zákazník

## R9 · kvalitativní · konzultant
Appka se nainstaluje a funguje na Windows se zapnutým Microsoft Defenderem ve výchozím nastavení, bez přidávání výjimek. Ověřuje se před každým vydáním. Jiné antiviry se neověřují, uživateli s nimi pomůže [[R10]].

## R10 · funkční · zákazník
Když se některá část appky nespustí a příčinou je pravděpodobně antivirus, appka to uživateli srozumitelně řekne ([[ui/R4]]) a nabídne tlačítkem zkopírovat text pro jeho AI. Text popisuje, co se nespustilo, jaký antivirus je v počítači a kde appka leží, a žádá AI o postup, jak v něm povolit jen MCP Buddy; vypnutí celého antiviru výslovně nechce. Obecná verze textu je i v návodu ke stažení ([[R7]]) pro případ, že antivirus zablokuje už instalaci.

## R11 · funkční · konzultant
Minimální požadavky na počítač ([[R1]], [[R8]]) jsou uvedené v návodu ke stažení. Instalátor je ověří a srozumitelně řekne, co počítač nesplňuje.
@schváleno: zákazník
