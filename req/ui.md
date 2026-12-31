# Okno appky

## R1 · funkční · zákazník
Appka má malé okno, ve kterém uživatel vybere pracovní (kořenový) adresář ([[projects/R1]]) a propojí appku s agentem ([[mcp/R3]]).

## R2 · funkční · zákazník
Okno ([[R1]]) zobrazuje seznam projektů ([[projects/R1]]); z něj se uživatel přepne do detailu projektu ([[R3]]).

## R3 · funkční · zákazník
Detail projektu ukazuje výjimky nad výchozí seznam ([[network/R5]]) s doménou, protokolem a portem; uživatel v něm adresu nebo sadu ([[network/R18]]) přidá i odebere a v seznamu zablokovaných spojení ([[network/R10]]) je zaškrtnutím povolí.

## R4 · funkční · konzultant
Při startu appka ověří, že je dostupný kořenový adresář ([[projects/R1]]); Linux kvůli ověření nespouští, jeho případnou chybu zjistí až při spuštění na požadavek agenta ([[sandbox/R9]]). Každou chybu, i později za běhu, ukáže v okně srozumitelně pro netechnika a poradí, co dělat.

## R5 · funkční · konzultant
Na vyžádání (tlačítko v okně i parametr příkazové řádky, např. `--test`) appka spustí diagnostiku celého řetězce v dočasném testovacím projektu: Linux, čtení a zápis souborů ([[projects/R3]]), příkaz ([[mcp/R8]]), webový server a vestavěný prohlížeč ([[browser/R1]]) a ostatní nainstalované doplňky ([[addons/R4]]), proxy pustí povolenou a odmítne nepovolenou doménu ([[network/R2]]), připojení agenta ([[mcp/R4]]). Výsledek ukáže po krocích. Žádný běžný projekt webový server mít nemusí. Diagnostika ověří i skutečné připojení k internetu a rozliší, že počítač internet nemá, od toho, že spojení zablokovala appka. U každého neúspěšného kroku v jazyce okna ([[R16]]) napíše, co má uživatel udělat.

## R6 · funkční · zákazník
Appka běží na pozadí s ikonou v oznamovací oblasti Windows, na Macu a Ubuntu v horní liště; ikona zobrazuje upozornění, změní se, když čeká žádost na uživatele (např. [[network/R12]]), a otevírá okno appky ([[R1]]) s přehledem projektů ([[R2]]) a nastavením. Ve Windows appka po instalaci jednou nastaví, aby byla ikona vidět přímo v liště, ne mezi skrytými ikonami. Když ji uživatel později schová, appka to respektuje. Nejde-li to nastavit, ikona zůstane mezi skrytými a nic jiného se nestane. Neumí-li plocha na Ubuntu ikonu zobrazit, appka se otevírá ze seznamu aplikací a čekající žádosti hlásí upozorněním systému.

## R7 · funkční · konzultant
Při prvním spuštění appka nabídne jako kořenový adresář ([[projects/R1]]) novou složku `BoxMyBot` v domovské složce uživatele; uživatel ji jedním kliknutím potvrdí, nebo vybere jinou. Vybere-li složku, která už obsahuje podsložky, appka před potvrzením ukáže, které z nich se stanou projekty přístupnými agentovi.
@schváleno: zákazník

## R8 · funkční · zákazník
Appka se po přihlášení uživatele k počítači sama spustí na pozadí s ikonou ([[R6]]), bez otevření okna. Uživatel to může v nastavení appky vypnout.

## R9 · kvalitativní · zákazník
Po spuštění běží jen minimum: ikona a příjem spojení od agenta ([[mcp/R1]]). Všechno náročné na paměť, hlavně Linux ([[sandbox/R9]]), vestavěný prohlížeč ([[browser/R1]]) a obsah okna ([[R1]]), se spustí až ve chvíli, kdy je skutečně potřeba. Splněno, když po přihlášení k počítači neběží žádný proces emulátoru ani prohlížeče, dokud o ně někdo nepožádá.

## R10 · funkční · konzultant
Diagnostika ([[R5]]) ověří i to, že se stránka ze serveru v Linuxu otevře v běžném prohlížeči uživatele ([[network/R1]]). Když některý krok selže, nabídne tlačítkem zkopírovat text pro AI s popisem problému a prostředí, bez tajemství a obsahu souborů.
@schváleno: zákazník

## R11 · funkční · zákazník
Instalace ([[platform/R2]]) končí úvodní obrazovkou appky, která se ukáže dřív než cokoli jiného. U tlačítka Pokračovat uvádí, že pokračováním uživatel souhlasí s licencí appky ([[constraints/R2]]), podle které se appka poskytuje tak, jak je, bez záruky; odkaz vedle zobrazí úplné znění licence přibalené k appce. Dokud uživatel nepokračuje, appka nezpřístupní žádnou složku ani nepřijme agenta. Před souhlasem appka nespouští Linux ani kontrolu prostředí. Souhlas platí i po aktualizaci.

## R12 · funkční · zákazník
Okno appky má jediný režim. Na první pohled ukazuje jen to, co běžný uživatel potřebuje: projekty, žádosti agenta, zálohu a základní nastavení; povolené adresy bez protokolu a portu a změny jen jako „hotové / rozdělané“. Stránky serverů z Linuxu jsou hned vidět jako odkazy k otevření ([[network/R1]]). Vzdálené servery ([[remote/R2]]) má detail projektu jako řádek s jejich počtem, kliknutím se otevřou. Podrobnosti jsou o krok dál v nabídce nebo po rozbalení: protokoly a porty, seznam zablokovaných spojení, podrobnosti vzdálených serverů a změn a podrobná diagnostika. Žádosti agenta, bezpečnostní upozornění a potvrzení jsou vždy vidět hned a nic se nepovoluje samo.

## R13 · funkční · zákazník
V přehledu projektů ([[R2]]) i v detailu projektu ([[R3]]) appka u každého projektu průběžně ukazuje, zda s ním právě pracuje agent, který (podle údaje, který agent sdělí při připojení, např. Claude nebo Codex) a kdy naposledy poslal požadavek, a odděleně od toho, zda pro projekt běží Linux s přihlášeným uživatelem projektu, nebo je vypnutý a spustí se, až ho práce bude potřebovat ([[sandbox/R9]]); běží-li příkazy na pozadí ([[mcp/R15]]), ukáže i jejich počet. Ikona appky ([[R6]]) ukáže, že je připojený aspoň jeden agent. Splněno, když se po prvním požadavku agenta na projekt stav v okně změní do 2 sekund.

## R14 · funkční · zákazník
V okně appky i v nabídce ikony ([[R6]]) je vždy dostupné výrazné červené tlačítko „Zastavit práci“, podobné nouzovému vypínači u stroje. Okamžitě ukončí všechny příkazy včetně příkazů na pozadí ([[mcp/R15]]), vestavěný prohlížeč ([[browser/R1]]), přenosy na vzdálené servery ([[remote/R1]]) a odesílání na GitHub a vypne Linux. Dokud uživatel nestiskne „Pokračovat“, appka každé volání agenta odmítne se zprávou, že uživatel práci zastavil, a Linux znovu nespustí. Povolení projektů ([[mcp/R22]]) zůstanou. Okno po zastavení ukáže, co bylo přerušeno. Splněno, když do 5 sekund od stisknutí neběží žádný příkaz ani přenos.

## R15 · kvalitativní · zákazník
Okno appky jde zmenšit nejvýš na 800 × 600 bodů a při prvním spuštění se otevře aspoň v této velikosti. I v nejmenší velikosti je vidět celý seznam projektů ([[R2]]) s tlačítkem „Zastavit práci“ ([[R14]]) a žádost agenta ([[mcp/R6]]) se vejde celá včetně tlačítek Povolit a Zamítnout. Delší obsah se posouvá. Na obrazovce menší než 800 × 600 se okno přizpůsobí obrazovce. Splněno, když automatický test v okně 800 × 600 najde tlačítko „Zastavit práci“ i obě tlačítka žádosti celá viditelná.

## R16 · funkční · zákazník
Okno appky včetně hlášek a diagnostiky ([[R5]]) je ve stejných osmi jazycích jako dokumentace ([[documentation/R14]]). Appka zvolí jazyk podle jazyka systému; když ho nepodporujeme, anglicky. Uživatel může jazyk změnit v Nastavení appky; změna platí hned. Platí to i pro přehled změn „Co je nového“ v okně O aplikaci. Splněno, když na systému v kterémkoli z osmi jazyků nezůstane v okně žádný text v jiném jazyce.

## R17 · funkční · zákazník
Když uživatel otevře okno ([[R1]]) dřív, než je appka připravená, okno se ukáže hned se zprávou, že se appka spouští, a s ukazatelem průběhu; ovládání zpřístupní, až je připravená. Trvá-li to déle než 30 sekund, okno doplní vysvětlení: ve Windows, že první start po aktualizaci může kvůli kontrole antivirem trvat několik minut; v ostatních systémech jen, že start trvá déle než obvykle. Pevná cílová doba startu není. Splněno, když při zpožděném startu okno do 2 sekund od otevření ukazuje zprávu o spouštění a po 30 sekundách i vysvětlení odpovídající systému.
