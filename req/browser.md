# Prohlížeč pro agenta

## R1 · funkční · zákazník
Agent může požádat o snímek aktuálního stavu stránky, kterou servíruje server běžící v Linuxu ([[sandbox/R1]]); stránka se vykreslí ve vestavěném prohlížeči (např. Chromium) včetně JavaScriptu.

## R2 · funkční · zákazník
Snímek ([[R1]]) se uloží jako soubor do dočasné složky v domově uživatele zvoleného projektu ([[projects/R5]]); odpověď MCP obsahuje jen cestu k souboru, ne obrázek. Agent si ho podle potřeby přečte přes MCP ([[mcp/R1]]).

## R3 · funkční · zákazník
Agent si samostatnou operací, nezávislou na snímku ([[R1]]), vyžádá stav stránky ve vestavěném prohlížeči: chyby JavaScriptu a další chyby stránky. Dostane je přímo v odpovědi MCP jako text.
@zdůvodnění: zákazník nechal rozhodnutí na konzultantovi; oddělení šetří kontext agenta, protože chyby jsou levný text a snímek si vyžádá jen tehdy, když ho potřebuje.

## R4 · funkční · zákazník
Snímek ([[R1]]) jde pořídit z viditelné části stránky, nebo z celé stránky po celé její délce. Agent zvolí šířku stránky, připravené jsou velikosti pro počítač a mobil. Stejnou volbu má zjištění chyb stránky ([[R3]]).

## R5 · kvalitativní · zákazník
Prohlížeč se spouští pro každý snímek ([[R1]]) nebo zjištění stavu stránky ([[R3]]) znovu a hned po něm se celý ukončí; mezi použitími nezabírá žádnou paměť.
