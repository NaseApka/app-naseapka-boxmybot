# Síť

## R1 · funkční · zákazník
Agent přes MCP ([[mcp/R1]]) požádá o zpřístupnění serveru, který ve zvoleném projektu běží v Linuxu ([[mcp/R15]]); appka ho bez dotazu na uživatele zpřístupní na tomto počítači ([[R13]]) a vrátí adresu pro běžný prohlížeč. Každý projekt má vlastní stálé číslo portu, přidělené od 6020 výš, které se nemění ani po restartu nebo aktualizaci appky; pro další souběžný server téhož projektu appka přidělí a zapamatuje další. Je-li port na počítači zrovna obsazený, appka dočasně použije jiný a agentovi to řekne. V detailu projektu ukáže, že je stálý port obsazený, a pokud to jde zjistit, i kterým programem; po jeho uvolnění se při dalším zpřístupnění vrátí ke stálému portu. Detail projektu ([[ui/R3]]) zpřístupněné adresy ukazuje, uživatel je z něj otevře nebo vypne. Funguje to i pro server, který v Linuxu poslouchá jen na `127.0.0.1`, a appka sama neukončuje dlouho otevřená spojení, např. WebSocket. Adresa jde otevřít v běžném prohlížeči i ve vestavěném prohlížeči agentní aplikace (Claude, ChatGPT), pokud to ta aplikace dovolí.

## R2 · funkční · zákazník
Linux smí do internetu jen na výslovně povolené adresy; všechno ostatní je zablokované. Povolení je vždy trojice doména, protokol a port ([[R15]]); jiný protokol ani port na téže doméně neprojde.

## R3 · funkční · zákazník
U protokolů HTTPS a HTTP jde povolená doména ([[R2]]) zadat i se zástupným znakem hvězdička, např. `*.microsoft.com`. U ostatních protokolů ([[R15]]) se zadává vždy přesný server.

## R4 · funkční · zákazník
Appka má malý výchozí seznam domén povolených všem projektům; na ně se uživatele nikdy neptá. Obsahuje jen zdroje balíčků Alpine ([[sandbox/R5]]), balíčků Pythonu (PyPI) a verzí Pythonu ([[sandbox/R6]]). Služby, kam může kdokoli nahrávat libovolný obsah (např. GitHub, npm), v něm kromě PyPI nejsou; projekt si je přidá výjimkou ([[R5]]).

## R5 · funkční · zákazník
Nad výchozí seznam ([[R4]]) může mít každý projekt ([[projects/R1]]) vlastní výjimky – další povolené adresy ([[R2]], [[R3]]) a sady ([[R18]]).

## R6 · omezení · zákazník
Výjimky projektů ([[R5]]) jsou uložené v čitelném konfiguračním souboru appky, který uživatel najde a může upravit.

## R7 · funkční · konzultant
Zablokované spojení je odlišitelné od nedostupného serveru a skončí hned, bez čekání. Pokud během příkazu agenta ([[mcp/R8]]) appka v projektu nějaké spojení zablokovala, odpověď agentovi uvede doménu, port, rozpoznaný protokol a důvod, např. že doména není povolená, nebo že je povolená jen pro jiný protokol, a že o povolení může požádat ([[R12]]).

## R8 · funkční · konzultant
Agent si přes MCP ([[mcp/R1]]) zjistí seznam spojení, která byla ve zvoleném projektu nedávno zablokována, se stejnými údaji jako v [[R7]].

## R10 · funkční · zákazník
Appka si u každého projektu vede seznam zablokovaných spojení ([[R7]]) s doménou, protokolem a portem, aby je uživatel mohl v okně jednoduše povolit ([[ui/R3]]).

## R11 · kvalitativní · zákazník
Samotný zablokovaný přístup z Linuxu nikdy nevyvolá dotaz na uživatele; dotaz vzniká jen na výslovnou žádost agenta.

## R12 · funkční · zákazník
Agent požádá přes MCP ([[mcp/R1]]) o povolení domény, protokolu a portu ([[R15]]) pro zvolený projekt a napíše důvod. Appka zobrazí uživateli dotaz s těmito údaji, důvodem a volbami Povolit / Zamítnout ([[ui/R1]]). Povolit může jen uživatel v okně appky, agent sám nikdy, a nejde to ani nastavit. Povolení platí pro daný projekt trvale, dokud ho uživatel neodebere ([[ui/R3]]). Agent dostane výsledek: povoleno, nebo zamítnuto.

## R13 · kvalitativní · konzultant
Appka a servery zpřístupněné z Linuxu ([[R1]]) jsou dostupné jen z tohoto počítače, ne z okolní sítě. Používání appky proto nevyvolá dotaz firewallu systému.
@schváleno: zákazník

## R14 · omezení · konzultant
Vestavěný prohlížeč ([[browser/R1]]) smí jen na server zvoleného projektu v Linuxu a na domény povolené tomuto projektu ([[R4]], [[R5]]); ostatní přístupy zablokuje a zapíše mezi zamítnuté domény ([[R10]]). Stránku v běžném prohlížeči ([[R1]]) otevírá jen uživatel kliknutím, nikdy appka sama ani na žádost agenta; povolené domény se na ni nevztahují a platí pro ni [[constraints/R4]].
@schváleno: zákazník

## R15 · funkční · zákazník
Povolit jde protokoly HTTPS, HTTP, SSH/SFTP, FTPS a „jiné TCP“. Protokol předvyplní obvyklý port (443, 80, 22, 21), uživatel ho smí změnit; u „jiného TCP“ ho zadá ručně. Trvalé spojení WebSocket patří pod HTTPS nebo HTTP a appka ho sama časem neukončí. U SSH/SFTP okno upozorní, že povolení přenosu souborů znamená i spouštění příkazů na tom serveru, pokud je server dovolí. U „jiného TCP“ upozorní, že appka obsah spojení nepozná.

## R16 · omezení · zákazník
Appka kontroluje i začátek spojení a jiný než povolený protokol odmítne, i když jde na povolený port. U FTPS odmítne přihlášení bez šifrování a povolení zahrnuje i porty, které server určí pro přenos dat v pasivním režimu. U „jiného TCP“ odmítne spojení, ve kterém pozná některý z ostatních protokolů. Místní síť a počítač uživatele zůstávají nedostupné, i když na ně povolená doména odkazuje. Splněno, když v automatických testech každý takový pokus selže.

## R17 · funkční · zákazník
Běžné nástroje (`ssh`, `sftp`, `lftp`, `git`, `curl`, `pip`) v Linuxu fungují na povolené adresy ([[R2]]) bez zvláštního nastavování.

## R18 · funkční · zákazník
Appka nabízí připravené sady adres běžných služeb, které uživatel povolí projektu jedním kliknutím a stejně je i odebere, např. GitHub včetně adres, kam přesměrovává stahování, a npm. Sada obsahuje jen HTTPS a před povolením ukáže, které adresy zahrnuje, a u služeb, kam může kdokoli nahrávat obsah, upozorní na riziko. Když agent žádá ([[R12]]) o adresu, která do některé sady patří, dotaz nabídne povolit celou sadu, nebo jen tuto adresu. Změna sady v nové verzi appky se u projektu projeví až po potvrzení uživatelem. Zatím jsou to sady GitHub a npm. Adresa povolená samostatně zůstane povolená, i když ji nová verze sady přidá nebo odebere.
