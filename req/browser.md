# Prohlížeč pro agenta

## R1 · funkční · zákazník
Agent může požádat o snímek aktuálního stavu stránky, kterou servíruje server běžící v Linuxu ([[sandbox/R1]]); stránka se vykreslí ve vestavěném prohlížeči (např. Chromium) včetně JavaScriptu. Prohlížeč běží uvnitř Linuxu ([[sandbox/R1]]), ne na počítači uživatele, takže veškerý jeho provoz včetně obrázků a skriptů stránky jde jen přes povolená pravidla sítě ([[sandbox/R3]], [[network/R14]]).

## R2 · funkční · zákazník
Snímek ([[R1]]) se uloží jako soubor do dočasné složky v domově uživatele zvoleného projektu ([[projects/R5]]); odpověď MCP obsahuje jen cestu k souboru, ne obrázek. Agent si ho podle potřeby přečte přes MCP ([[mcp/R1]]).

## R3 · funkční · zákazník
Agent si samostatnou operací, nezávislou na snímku ([[R1]]), vyžádá stav stránky ve vestavěném prohlížeči: chyby JavaScriptu a další chyby stránky. Dostane je přímo v odpovědi MCP jako text.
@zdůvodnění: zákazník nechal rozhodnutí na konzultantovi; oddělení šetří kontext agenta, protože chyby jsou levný text a snímek si vyžádá jen tehdy, když ho potřebuje.

## R4 · funkční · zákazník
Snímek ([[R1]]) jde pořídit z viditelné části stránky, nebo z celé stránky po celé její délce. Agent zvolí šířku stránky, připravené jsou velikosti pro počítač a mobil. Stejnou volbu má zjištění chyb stránky ([[R3]]).

## R5 · kvalitativní · zákazník
Prohlížeč se spouští pro každý snímek ([[R1]]) nebo zjištění stavu stránky ([[R3]]) znovu a hned po něm se celý ukončí; mezi použitími nezabírá žádnou paměť. Výjimkou je otevřené ruční okno ([[R8]]) a ovládání agentem ([[R9]]): prohlížeč běží, dokud uživatel okno nezavře, agent ovládání neukončí, nebo appka ovládání neukončí po 10 minutách bez volání agenta.

## R6 · omezení · zákazník
Prohlížeč ([[R1]]) běží se zapnutou vlastní ochranou (sandboxem); bez ní se nespustí a agent dostane chybu s důvodem.

## R7 · funkční · zákazník
Prohlížeč je doplněk ([[addons/R1]]): instaluje se do Linuxu až na žádost a snímek ([[R1]]) ani stav stránky ([[R3]]) bez něj nefungují.

## R8 · funkční · zákazník
Uživatel v detailu projektu ([[ui/R3]]) tlačítkem otevře prohlížeč projektu v záložce svého běžného prohlížeče, stejně jako stránky ze serveru v Linuxu ([[network/R1]]), a ovládá ho myší, klávesnicí a schránkou: zadá adresu, jde zpět, vpřed a obnoví stránku, prohlíží stránky a přihlásí se jménem a heslem. Nad stránkou vidí připojený profil ([[R10]]) a že agent prohlížeč mezitím nepoužívá. Zavřením záložky prohlížeč skončí ([[R5]]). Prohlížeč přitom dál běží v Linuxu ([[R1]]) a platí pro něj pravidla sítě projektu ([[network/R14]]). Agent prohlížeč projektu během ručního ovládání nepoužívá. Splněno, když se uživatel takto přihlásí ke službě s povolenou doménou a agent pak v témže projektu pořídí snímek přihlášené stránky.

## R9 · funkční · zákazník
Agent přes MCP ovládá prohlížeč projektu: otevře adresu, prochází stránky, klikne, vyplní a odešle formulář a stáhne soubor do dočasné složky domova projektu ([[projects/R5]]). Smí jen tam, kam pustí pravidla sítě ([[network/R14]]), a jen když to dovolí režim profilu ([[R11]]). Splněno, když agent v profilu s plným ovládáním vyplní a odešle formulář na stránce serveru projektu.

## R10 · funkční · zákazník
Uživatel v nastavení appky založí víc profilů prohlížeče s vlastním názvem, přejmenuje je a smaže. Profil drží přihlášení a další data prohlížeče; je to samostatná položka nastavení spravovaná uživatelem, ne část projektu, a smazání ani obnova projektu ho nesmaže ([[projects/R8]]). V detailu projektu ([[ui/R3]]) ho uživatel připojí a odpojí; odpojit ho jde i v nastavení u profilu, i když projekt chybí nebo leží v jiném kořenovém adresáři ([[projects/R17]]). Agent o připojení rozhodnout nemůže. Profil je připojený vždy nejvýš k jednomu projektu: připojení k dalšímu appka odmítne a řekne, ke kterému projektu patří a že ho tam musí odpojit nebo projekt uzavřít ([[projects/R19]]). Stejně odmítne smazání připojeného profilu. Projekt bez připojeného profilu používá prohlížeč bez uložených dat jako dosud ([[R5]]).

## R11 · funkční · zákazník
Každý profil ([[R10]]) má režim pro agenta: „pouze prohlížení“ (otevřít adresu, snímek [[R1]], stav stránky [[R3]]) nebo „plné ovládání“ ([[R9]]). Výchozí je pouze prohlížení. Režim omezuje jen nástroje agenta; nezaručuje, že se na navštívené službě nic nezmění, protože stránka může něco odeslat už při načtení, a nastavení to uživateli řekne. V projektu bez připojeného profilu má agent vždy plné ovládání. Ruční okno ([[R8]]) režim neomezuje. Splněno, když v režimu pouze prohlížení appka každý pokus agenta o kliknutí nebo vyplnění odmítne s vysvětlením.

## R12 · funkční · zákazník
Při zapnuté záloze ([[backup/R1]]) appka uloží profil prohlížeče ([[R10]]) do zálohy po každém zavření prohlížeče, při odpojení profilu a při uzavření projektu ([[projects/R19]]). Profil se uloží, jen když se od posledního uložení změnil, a při jednom ukončení práce nejvýš jednou; ukládá se celý profil bez cache. Nepodaří-li se zálohu odeslat, appka to zkusí znovu a okno do té doby ukazuje „čeká na odeslání“, po odeslání „zálohováno“. Data profilu se šifrují stejně jako hesla ([[backup/R2]]) a obnoví se s obnovovacím kódem ([[backup/R5]]); služba mohla přihlášení mezitím zneplatnit, appka na to po obnově upozorní a uživatel se přihlásí znovu. Bez zapnuté zálohy zůstává profil jen na tomto počítači.

## R13 · omezení · konzultant
Agent ani příkazy v Linuxu nečtou soubory profilu ([[R10]]), cookies ani uložená přihlášení přímo, jen přes prohlížeč ([[R9]]). Odpojený profil není dostupný žádnému projektu a po připojení k jinému projektu nezůstane v předchozím použitelná kopie. Profil přežije aktualizaci Linuxu ([[sandbox/R16]]) i obnovu prostředí projektu ([[projects/R7]]). Splněno, když v automatickém testu příkaz projektu nepřečte cookies připojeného ani odpojeného profilu.
@schváleno: zákazník
