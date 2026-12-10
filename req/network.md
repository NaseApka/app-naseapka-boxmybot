# Síť

## R1 · funkční · zákazník
Agent přes MCP ([[mcp/R1]]) požádá o zpřístupnění serveru, který ve zvoleném projektu běží v Linuxu ([[mcp/R15]]); appka ho bez dotazu na uživatele zpřístupní na tomto počítači ([[R13]]) a vrátí adresu pro běžný prohlížeč. Každý projekt má vlastní stálé číslo portu, přidělené od 6020 výš, které se nemění ani po restartu nebo aktualizaci appky; pro další souběžný server téhož projektu appka přidělí a zapamatuje další. Je-li port ve Windows zrovna obsazený, appka dočasně použije jiný a agentovi to řekne. V detailu projektu ukáže, že je stálý port obsazený, a pokud to jde zjistit, i kterým programem; po jeho uvolnění se při dalším zpřístupnění vrátí ke stálému portu. Detail projektu ([[ui/R3]]) zpřístupněné adresy ukazuje, uživatel je z něj otevře nebo vypne.

## R2 · funkční · zákazník
Linux smí do internetu jen na výslovně povolené domény; všechno ostatní je zablokované.

## R3 · funkční · zákazník
Povolené domény ([[R2]]) jdou zadat i se zástupným znakem hvězdička, např. `*.microsoft.com`.

## R4 · funkční · zákazník
Appka má malý výchozí seznam domén povolených všem projektům; na ně se uživatele nikdy neptá. Obsahuje jen zdroje balíčků Alpine ([[sandbox/R5]]), balíčků Pythonu (PyPI) a verzí Pythonu ([[sandbox/R6]]). Služby, kam může kdokoli nahrávat libovolný obsah (např. GitHub, npm), v něm kromě PyPI nejsou; projekt si je přidá výjimkou ([[R5]]).

## R5 · funkční · zákazník
Nad výchozí seznam ([[R4]]) může mít každý projekt ([[projects/R1]]) vlastní výjimky – další povolené domény ([[R2]], [[R3]]).

## R6 · omezení · zákazník
Výjimky projektů ([[R5]]) jsou uložené v čitelném konfiguračním souboru appky, který uživatel najde a může upravit.

## R7 · funkční · konzultant
Zablokovaný přístup je pro program v Linuxu, který používá proxy appky, rozlišitelný od nedostupného serveru: odpověď jasně říká, že doménu zablokoval MCP Buddy, a kterou. Program bez podpory proxy skončí okamžitě chybou nedostupné sítě.

## R8 · funkční · konzultant
Agent si přes MCP ([[mcp/R1]]) zjistí seznam domén, které byly ve zvoleném projektu nedávno zablokovány.

## R9 · funkční · zákazník
Každý projekt má nastavení, zda agent smí sám řídit jeho výjimky ([[R5]]); nastavuje ho uživatel v okně appky ([[ui/R3]]).

## R10 · funkční · zákazník
Appka si u každého projektu vede seznam zamítnutých domén ([[R7]]), aby je uživatel mohl v okně jednoduše povolit ([[ui/R3]]).

## R11 · kvalitativní · zákazník
Samotný zablokovaný přístup z Linuxu nikdy nevyvolá dotaz na uživatele; dotaz vzniká jen na výslovnou žádost agenta.

## R12 · funkční · zákazník
Agent požádá přes MCP ([[mcp/R1]]) o povolení domény pro zvolený projekt. Smí-li projekt řídit výjimky sám ([[R9]]), doména se povolí hned; jinak appka zobrazí uživateli dotaz s Povolit / Zamítnout ([[ui/R1]]). Agent dostane výsledek: povoleno, nebo zamítnuto.

## R13 · kvalitativní · konzultant
Appka a servery zpřístupněné z Linuxu ([[R1]]) jsou dostupné jen z tohoto počítače, ne z okolní sítě. Používání appky proto nevyvolá dotaz Windows Firewallu.
@schváleno: zákazník

## R14 · omezení · konzultant
Vestavěný prohlížeč ([[browser/R1]]) smí jen na server zvoleného projektu v Linuxu a na domény povolené tomuto projektu ([[R4]], [[R5]]); ostatní přístupy zablokuje a zapíše mezi zamítnuté domény ([[R10]]). Stránku v běžném prohlížeči ([[R1]]) otevírá jen uživatel kliknutím, nikdy appka sama ani na žádost agenta; povolené domény se na ni nevztahují a platí pro ni [[constraints/R4]].
@schváleno: zákazník
