# Doplňky

## R1 · funkční · zákazník
Některé funkce MCP ([[mcp/R1]]) potřebují nástroje, které nejsou součástí instalace appky (doplňky); prvním je prohlížeč ([[browser/R7]]). Instalace ([[platform/R2]]) obsahuje jen Linux se základními nástroji ([[sandbox/R4]]); doplňky se instalují do Linuxu z povolených zdrojů ([[sandbox/R5]]) až na žádost a běží jen v něm. Splněno, když čerstvá instalace neobsahuje žádný doplněk.

## R2 · funkční · zákazník
Když agent zavolá funkci, jejíž doplněk chybí, appka se uživatele zeptá, zda ho nainstalovat, stejně jako u ostatních žádostí agenta ([[ui/R6]], [[network/R12]]). Po souhlasu v okně ([[ui/R1]]) srozumitelně ukazuje, že na instalaci pracuje a že je potřeba chvilku počkat. Agent na instalaci čeká stejně jako na start Linuxu ([[sandbox/R10]]); když uživatel instalaci odmítne, dostane chybu, že doplněk není nainstalovaný a uživatel ho nepovolil. Po odmítnutí se appka na tento doplněk už neptá v žádném projektu, dokud ho uživatel sám nenainstaluje v nastavení ([[R3]]); každé další volání, které ho potřebuje, vrátí agentovi hned stejnou chybu s pokynem, že uživatel si doplněk může zapnout v nastavení appky.

## R3 · funkční · zákazník
V nastavení appky jde každý doplněk ([[R1]]) kdykoli nainstalovat i odinstalovat; u každého je vidět, zda je nainstalovaný a kolik místa zabírá. Odinstalace místo uvolní ([[sandbox/R13]]).

## R4 · kvalitativní · zákazník
Automatické testy před každým vydáním nainstalují všechny doplňky ([[R1]]) a ověří jejich funkce, včetně samotné instalace podle [[R2]] a [[R3]]. Diagnostika ([[ui/R5]]) ověří každý nainstalovaný doplněk; nenainstalovaný přeskočí a řekne to.
