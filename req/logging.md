# Záznamy o činnosti

## R1 · funkční · zákazník
Appka si na počítači uživatele vede záznamy, ze kterých jde zpětně zjistit, co se stalo, kde a proč to selhalo. Zaznamenává start a konec appky i Linuxu ([[sandbox/R1]]), instalaci a aktualizaci ([[platform/R4]]), připojení agentů ([[mcp/R4]]), každé volání nástroje s dobou trvání a výsledkem, zablokovaná spojení ([[network/R7]]), zálohy ([[github/R3]]) a všechny chyby. Každý záznam má přesný čas, závažnost, část appky, verzi appky a označení projektu. Vše, co patří k jednomu požadavku agenta, spojuje společné číslo. Splněno, když jde u chyby uměle vyvolané v každé z těchto částí jen ze záznamů určit, kde vznikla.

## R2 · omezení · zákazník
Záznamy neobsahují hesla, klíče, tokeny ani jiná tajemství ([[mcp/R18]], [[projects/R9]]), obsah, názvy ani cesty souborů, výstup příkazů ani obsah přenášených dat. U příkazu se zapíše jen název programu, návratový kód, doba běhu a velikost výstupu, u spojení jen doména, protokol a port. Známé hodnoty tajemství appka navíc před zápisem nahradí `***`. Splněno, když se v automatickém testu zkušební tajemství, obsah ani název souboru ani argumenty příkazu v záznamech neobjeví, ani při chybě nebo pádu appky.

## R3 · kvalitativní · zákazník
Staré záznamy se mažou samy: provozní po 14 dnech, nejvýš 50 MB, bezpečnostní ([[R4]]) po 90 dnech, nejvýš 5 MB. Při dosažení limitu se mažou nejstarší. Opakovaná stejná chyba se zapíše jednou s počtem opakování. Plný disk ani chyba zápisu záznamů appku nezastaví.

## R4 · funkční · konzultant
Odděleně appka zaznamenává bezpečnostní rozhodnutí: povolení a zamítnutí domén ([[network/R12]]), změny vzdálených serverů ([[remote/R2]]), připojení a odpojení agentů a GitHubu, zapnutí a vypnutí zálohy a odmítnuté pokusy o překročení hranic ([[success-criteria/R2]]). U každého je, zda ho udělal uživatel, agent, nebo appka. Agent záznamy nemůže číst, měnit ani smazat.
@schváleno: zákazník

## R5 · funkční · konzultant
Appka sama pozná nečekaný pád své části, opakované selhání a Linux, který neodpovídá. Uživateli to srozumitelně řekne ([[ui/R4]]) a nabídne diagnostiku ([[ui/R5]]).
@schváleno: zákazník

## R6 · funkční · konzultant
Uživatel v nastavení jedním tlačítkem uloží záznamy do souboru pro podporu nebo svou AI. Předem si může prohlédnout, co obsahuje. Appka záznamy nikdy sama neodesílá.
@schváleno: zákazník
