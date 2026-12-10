# Okno appky

## R1 · funkční · zákazník
Appka má malé okno, ve kterém uživatel vybere pracovní (kořenový) adresář ([[projects/R1]]) a propojí appku s agentem ([[mcp/R3]]).

## R2 · funkční · zákazník
Okno ([[R1]]) zobrazuje seznam projektů ([[projects/R1]]); z něj se uživatel přepne do detailu projektu ([[R3]]).

## R3 · funkční · zákazník
Detail projektu ukazuje výjimky povolených domén nad výchozí seznam ([[network/R5]]); uživatel v něm doménu přidá i odebere, zapne či vypne, zda agent smí výjimky řídit sám ([[network/R9]]), a v seznamu zamítnutých domén ([[network/R10]]) je zaškrtnutím povolí.

## R4 · funkční · konzultant
Při startu appka ověří, že je dostupný kořenový adresář ([[projects/R1]]); Linux kvůli ověření nespouští, jeho případnou chybu zjistí až při spuštění na požadavek agenta ([[sandbox/R9]]). Každou chybu, i později za běhu, ukáže v okně srozumitelně pro netechnika a poradí, co dělat.

## R5 · funkční · konzultant
Na vyžádání (tlačítko v okně i parametr příkazové řádky, např. `--test`) appka spustí diagnostiku celého řetězce v dočasném testovacím projektu: Linux, čtení a zápis souborů ([[projects/R3]]), příkaz ([[mcp/R8]]), webový server a vestavěný prohlížeč ([[browser/R1]]), proxy pustí povolenou a odmítne nepovolenou doménu ([[network/R2]]), připojení agenta ([[mcp/R4]]). Výsledek ukáže po krocích. Žádný běžný projekt webový server mít nemusí.

## R6 · funkční · zákazník
Appka se spouští do oznamovací oblasti Windows a běží na pozadí s ikonou v ní; ikona zobrazuje upozornění, změní se, když čeká žádost na uživatele (např. [[network/R12]]), a otevírá okno appky ([[R1]]) s přehledem projektů ([[R2]]) a nastavením.

## R7 · funkční · konzultant
Při prvním spuštění appka nabídne jako kořenový adresář ([[projects/R1]]) novou složku `MCP Buddy` v domovské složce uživatele; uživatel ji jedním kliknutím potvrdí, nebo vybere jinou. Vybere-li složku, která už obsahuje podsložky, appka před potvrzením ukáže, které z nich se stanou projekty přístupnými agentovi.
@schváleno: zákazník

## R8 · funkční · zákazník
Appka se po přihlášení uživatele do Windows sama spustí do oznamovací oblasti ([[R6]]), bez otevření okna. Uživatel to může v nastavení appky vypnout.

## R9 · kvalitativní · zákazník
Po spuštění běží jen minimum: ikona a příjem spojení od agenta ([[mcp/R1]]). Všechno náročné na paměť, hlavně Linux ([[sandbox/R9]]), vestavěný prohlížeč ([[browser/R1]]) a obsah okna ([[R1]]), se spustí až ve chvíli, kdy je skutečně potřeba. Splněno, když po přihlášení do Windows neběží žádný proces emulátoru ani prohlížeče, dokud o ně někdo nepožádá.

## R10 · funkční · konzultant
Diagnostika ([[R5]]) ověří i to, že se stránka ze serveru v Linuxu otevře v běžném prohlížeči uživatele ([[network/R1]]). Když některý krok selže, nabídne tlačítkem zkopírovat text pro AI s popisem problému a prostředí, bez tajemství a obsahu souborů.
@schváleno: zákazník
