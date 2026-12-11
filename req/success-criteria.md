# Kritéria úspěchu

## R1 · kvalitativní · zákazník
Appka se od ledna 2027 používá na školeních. Do 31. 1. 2027 s ní alespoň 10 absolventů ([[audience/R1]]) pracuje bez technických problémů s instalací a provozem. Technický problém je stav, kdy appka nešla nainstalovat, propojit s agentem ([[mcp/R3]]) nebo přestala fungovat a absolvent to podle návodu nebo hlášky appky ([[ui/R4]]) nevyřešil sám. Zjišťuje se dotazem u absolventů, appka sama žádné údaje o používání neodesílá.

## R2 · kvalitativní · konzultant
Agent se přes appku nedostane k souborům mimo kořenový adresář ([[projects/R4]]) ani na nepovolenou doménu ([[network/R2]]), a to ani vestavěným prohlížečem ([[network/R14]]). Splněno, když v automatických testech selžou všechny pokusy o obojí. Na vlastní rozhodnutí uživatele se vztahuje [[constraints/R4]].

## R3 · omezení · konzultant
Finanční návratnost se nepočítá: appka se samostatně neprodává, dostávají ji účastníci školení ([[constraints/R1]]). Přínosem pro NašiApku je hladší průběh školení a reference, měří se podle [[R1]].

## R4 · kvalitativní · zákazník
Uživatel bez technických znalostí ([[audience/R1]]) zvládne bez cizí pomoci, jen podle návodu appky, přípravu do 30 minut: stáhnout, nainstalovat a spustit appku ([[platform/R2]]), vybrat kořenový adresář ([[projects/R1]]), propojit ji s jedním agentem ([[mcp/R3]]) včetně doporučeného omezení ([[mcp/R20]]) a nechat agenta spustit první příkaz v Linuxu ([[mcp/R8]]). Agent je už předem nainstalovaný a přihlášený. Připojení GitHubu ([[github/R2]]) se nepočítá, řeší se s lektorem. Ověřuje se před prvním školením alespoň se 3 lidmi, kteří appku neznají; splněno, když to zvládnou všichni.

## R5 · omezení · zákazník
Dne 31. 1. 2027 se vyhodnotí [[R1]]. Není-li splněné, až do jeho splnění se jen opravují chyby a zjednodušuje instalace a propojení, nové funkce se nepřidávají. Není-li splněné ani 28. 2. 2027, vývoj appky končí: účastníci školení, kteří appku mají, dostanou oznámení, že se dál nevyvíjí, a školení použijí jiné řešení. Kritérium jde změnit jen před 31. 1. 2027.

## R6 · omezení · zákazník
Školení se nespustí, dokud appka nefunguje na všech podporovaných systémech ([[platform/R1]]).
