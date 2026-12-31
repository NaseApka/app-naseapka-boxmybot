# Projekty a přístup k souborům

## R1 · funkční · zákazník
V konfiguraci appky je nastavený jeden kořenový adresář; každá jeho podsložka je samostatný projekt.

## R2 · funkční · zákazník
Každému projektu ([[R1]]) odpovídá v Linuxu ([[sandbox/R1]]) vlastní uživatel, který není root; neexistuje-li, appka ho při prvním použití projektu vytvoří.

## R3 · funkční · zákazník
Uživatel projektu ([[R2]]) vidí složku svého projektu namapovanou z hostitele a smí v ní číst i zapisovat; přístup jde přes appku, která ho reguluje.

## R4 · kvalitativní · zákazník
Číst ani zapisovat mimo nastavený adresář ([[R1]]) nejde. Splněno, když každý pokus o přístup mimo něj selže.

## R5 · funkční · zákazník
Uživatel projektu ([[R2]]) má domov `/home/<projekt>`; složka projektu z hostitele ([[R3]]) je v něm jako `~/project` a dočasné soubory (např. snímky [[browser/R2]]) v `~/tmp`. Příkazy agenta se spouštějí ve složce `~/project`.

## R6 · funkční · zákazník
Domovy uživatelů projektů ([[R5]]) včetně Python prostředí jsou trvalé: přežijí restart appky i její aktualizaci ([[platform/R4]]), včetně výměny Linuxu za novější. Leží v datech appky mimo složku projektu.

## R7 · funkční · zákazník
Uživatel v detailu projektu ([[ui/R3]]) obnoví prostředí projektu od začátku (smaže domov a jeho prostředí); soubory ve složce projektu zůstanou beze změny.

## R8 · funkční · zákazník
Uživatel v detailu projektu ([[ui/R3]]) projekt po potvrzení smaže: složka projektu na počítači uživatele ([[R1]]) se přesune do koše systému, odkud ji lze obnovit; natrvalo se smažou domov a uživatel projektu v Linuxu ([[R2]], [[R6]]), tajemství projektu ([[R9]]), jeho výjimky a zamítnuté domény ([[network/R5]], [[network/R10]]), nastavení a přidělené porty ([[network/R1]]). Repozitář na GitHubu ([[github/R3]]) appka nikdy nemaže. Potvrzení uživateli vyjmenuje, co se smaže natrvalo a co zůstane, a upozorní na změny neodeslané na GitHub ([[github/R5]]). Složka obnovená z koše se chová jako nový projekt. Natrvalo se smažou i vzdálené servery projektu včetně hesel a klíčů ([[remote/R2]]); ze zálohy nastavení ([[backup/R1]]) projekt zmizí při její další aktualizaci, starší stav zůstává v historii servisního repozitáře. Je-li k projektu připojený profil prohlížeče ([[browser/R10]]), potvrzení řekne, že profil zůstane v nastavení a odpojí se, a zaškrtnutím nabídne smazat i jeho (výchozí je nemazat); smazaný profil zmizí ze zálohy nastavení stejně jako projekt.

## R9 · funkční · konzultant
V detailu projektu si uživatel spravuje pojmenovaná tajemství projektu. Hodnoty drží úložiště hesel systému (Správce pověření ve Windows, Klíčenka na Macu, klíčenka GNOME na Ubuntu) ([[mcp/R18]]); agent je přes MCP nikdy nezíská a nikdy se nezapíšou do složky projektu ([[R5]]).

## R10 · funkční · konzultant
Tajemství projektu ([[R9]]) se předávají příkazům spouštěným v tomto projektu jako proměnné prostředí; příkazy jiného projektu je nevidí.

## R11 · omezení · konzultant
Tajemství projektu ([[R9]]) může agent záměrně získat, protože je dostávají jeho příkazy ([[R10]]). Detail projektu to uživateli sděluje a doporučuje ukládat jen údaje s omezeným oprávněním, které jde snadno zneplatnit.

## R12 · kvalitativní · zákazník
Změnu obsahu existujícího souboru ve složce projektu provedenou na počítači uživatele (agentem nebo uživatelem) zaznamenají programy v Linuxu sledující změny souborů (např. vývojový server pro [[mcp/R15]]) nejpozději do 1 sekundy. Vytvořený, smazaný nebo přejmenovaný soubor je do 1 sekundy vidět při výpisu složky a zaznamená ho i vývojový server Vite. Jiné sledující programy ho samy zaznamenat nemusí; je to známý limit a pravidla prostředí ([[mcp/R16]]) proto agentovi říkají, aby je po takové změně restartoval. Když se soubory nemění, sledování počítač znatelně nezatěžuje. Při hromadné změně mnoha souborů najednou smí zaznamenání trvat déle, žádná změna se ale neztratí: nejpozději po restartu programu je vidět skutečný stav.

## R13 · funkční · konzultant
Vytvoření souboru nebo složky ve složce projektu, jejichž název se od existujícího liší jen velikostí písmen, appka odmítne s chybou, která uvádí existující název; existující soubor zůstane beze změny.
@schváleno: zákazník

## R14 · kvalitativní · konzultant
Odkaz ve složce projektu (symlink, junction) appka následuje jen tehdy, když jeho skutečný cíl leží ve složce téhož projektu; jinak přístup odmítne s chybou ([[R4]]). Nové odkazy ve složce projektu programy v Linuxu vytvářet nemohou: pokus skončí srozumitelnou chybou a pravidla prostředí ([[mcp/R16]]) agentovi řeknou, ať použije kopii, nebo odkaz vytvoří v domově projektu ([[R5]]), kde odkazy fungují. Splněno, když v automatických testech selže každý pokus dostat se přes odkaz ven, včetně řetězu odkazů a odkazu změněného během přístupu, a když pokus o vytvoření odkazu ve složce projektu vrátí chybu.
@schváleno: zákazník

## R15 · omezení · konzultant
Appka do složky projektu neukládá žádné vlastní soubory, kromě gitu a `.gitignore` ([[github/R3]], [[github/R12]]). Nastavení projektu včetně výjimek domén ([[network/R6]]) drží ve svých datech, kam agent nemá přístup.
@schváleno: zákazník

## R16 · omezení · konzultant
Agent přes appku ani příkazem v Linuxu nevytvoří, nezmění, nepřejmenuje ani nesmaže ve složce projektu ([[R3]]) soubory, podle kterých programy na počítači uživatele samy spouštějí příkazy: nastavení agentů (`.claude`, `.mcp.json`, `.codex`, `.agents`), nastavení editorů (`.vscode`, `.idea`, `.devcontainer`) a v gitu háčky a konfiguraci (`.git/hooks`, `.git/config`). Číst je smí. Appka pokus odmítne s chybou, která vysvětlí důvod. Konfiguraci gitu ([[github/R3]], [[github/R12]]) nastavuje appka sama. Uživatel může tyto soubory mimo appku měnit bez omezení. Seznam se udržuje s novými verzemi appky. Splněno, když v automatických testech selže každý pokus o zápis, včetně jiné velikosti písmen, přejmenování nadřazené složky a odkazu ([[R14]]).
@schváleno: zákazník

## R17 · funkční · konzultant
Data projektu v appce (domov [[R6]], tajemství [[R9]], výjimky [[network/R5]], nastavení a porty) patří ke složce na konkrétním místě v počítači uživatele. Když složka projektu zmizí, appka nic nesmaže a projekt ukáže v seznamu ([[ui/R2]]) jako „složka nenalezena“; agent s ním pracovat nemůže. Uživatel ho buď připojí k jiné složce v kořenovém adresáři ([[R1]]), která ještě nemá vlastní data v appce, např. k přejmenované, nebo po potvrzení jeho data smaže natrvalo. Vrátí-li se složka na původní místo, projekt funguje dál. Přejmenovaná složka se do připojení chová jako nový projekt bez tajemství a výjimek. Po změně kořenového adresáře appka ukazuje jen projekty z nového; data projektů z původního zůstanou uložená a po návratu k němu zase platí. Před každým požadavkem agenta appka ověří jen dotčený projekt: povolení, vazbu na jeho složku a, potřebuje-li požadavek Linux, jeho domov. Soulad složek v kořenovém adresáři, svých dat projektů a domovů v Linuxu kontroluje při spuštění a pak jednou za minutu. Domov je jen pracovní prostor projektu: chybí-li u projektu, jehož složka i data existují, appka ho při první práci agenta vytvoří prázdný a pravidla prostředí ([[mcp/R16]]) agentovi řeknou, ať si prostředí nainstaluje znovu. Zjistí-li appka, že složka projektu zmizela, hned na to uživatele upozorní oknem s varováním a nabídne mu: vrátit složku na místo, připojit projekt k jiné složce bez vlastních dat v appce (je-li taková nová, např. přejmenovaná, nabídne ji jako první), nebo potvrdit, že složku smazal, a smazat i data projektu v appce a jeho domov natrvalo. Dokud uživatel nerozhodne, zůstane projekt v seznamu červeně jako „složka nenalezena“ a varování se ukáže při každém spuštění appky. Domovy a uživatele v Linuxu, ke kterým v appce neexistuje žádný projekt, appka smaže sama bez ptaní.
@schváleno: zákazník

## R18 · omezení · zákazník
Soubory projektu, které nejsou uložené v historii gitu ([[github/R14]]), appka před změnou nechrání; co agent nebo jeho příkaz přepíše či smaže, nejde v appce vrátit. Návod ([[documentation/R1]]) uživatele naučí dávat do projektu kopie, ne jediné originály, a ukládat denní práci do verzí; detail projektu bez gitu ([[github/R12]]) na tento limit upozorní.

## R19 · funkční · zákazník
Agent přes MCP nebo uživatel tlačítkem v detailu projektu ([[ui/R3]]) projekt uzavře, např. na pokyn „dneska končíme“. Appka ukončí příkazy projektu včetně příkazů na pozadí ([[mcp/R15]]) a prohlížeč ([[browser/R1]]), uloží profil prohlížeče do zálohy ([[browser/R12]]) a odpojí ho ([[browser/R10]]). Agentovi řekne, co ukončila a zda zůstaly neuložené nebo neodeslané změny ([[github/R5]]); sama je neukládá ([[github/R9]]). Přístup agenta ([[mcp/R22]]) zůstává a projekt jde hned znovu použít. Splněno, když po uzavření neběží žádný proces projektu a profil jde připojit k jinému projektu.

## R20 · funkční · konzultant
Pravidla prostředí ([[mcp/R16]]) agentovi řeknou, ať stažené závislosti (např. `node_modules`, prostředí Pythonu), databáze, cache a mezivýsledky ukládá do domova projektu ([[R5]]) na disku Linuxu; do `~/project` patří zdrojové soubory a hotové výsledky. Splněno, když agent v novém projektu podle pravidel nainstaluje závislosti do domova a projekt ve složce uživatele přitom funguje.
@schváleno: zákazník
