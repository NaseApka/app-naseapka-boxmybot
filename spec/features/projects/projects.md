# Projekty a tajemství

- Seznam projektů odpovídá složkám na disku a mění se s nimi za běhu (`projects/R1`).
- Uživatel v Linuxu, domov `/home/<linux_user>`, `~/project` a `~/tmp` vzniknou při prvním použití projektu v Linuxu (`projects/R2`, `projects/R5`). Domov má práva 700. Skutečná cesta domova je v `get_environment`.
- Domovy leží na datovém disku Linuxu, ne ve složce projektu; přežijí restart, aktualizaci i výměnu obrazu (`projects/R6`).

## Obnova prostředí (`projects/R7`)

Po potvrzení, které vyjmenuje, co se smaže (domov, prostředí Pythonu, dočasné soubory) a že se ukončí běžící příkazy. Složka projektu se před mazáním domova odpojí; nejde-li odpojit, obnova skončí chybou a nic nesmaže. Vyžaduje běžící Linux, okno ho spustí a ukáže průběh.

## Smazání projektu (`projects/R8`)

Potvrzení uvede název a vyjmenuje:

- do koše jde složka projektu;
- natrvalo se smaže domov v Linuxu, tajemství, povolené adresy a zablokovaná spojení, vzdálené servery s hesly a klíči (`remote/R2`), nastavení a porty; ze zálohy nastavení projekt zmizí při její další aktualizaci, starší stav zůstává v historii servisního repozitáře (`projects/R8`, `backup/R1`);
- repozitář na GitHubu zůstane;
- má-li zálohovaný projekt neodeslané změny, upozorní na ně (`features/github/backup.md` §Stav).

Pořadí: ukončit příkazy, odpojit složku, přesunout ji do koše, smazat data projektu v appce, smazat domov, uživatele a kopii repozitáře v Linuxu. Nejde-li složka do koše, nic dalšího se neprovede a nikdy se nemaže natrvalo. Neběží-li Linux nebo úklid v něm selže, uživatel se zapíše do `pending_home_removals` a uklidí se při příštím startu Linuxu. Složka obnovená z koše je nový projekt.

## Soulad složek, dat a domovů (`projects/R17`)

Jádro porovná složky v kořenovém adresáři, záznamy v `state.yaml` a domovy v Linuxu při spuštění, pak jednou za minutu a vždy před požadavkem agenta na konkrétní projekt. Domovy se porovnávají jen při běžícím Linuxu (seznam uživatelů řídicím spojením); jinak při jeho příštím startu.

- **Chybí domov** u projektu, jehož složka i data existují: vytvoří se prázdný při první práci agenta (stejně jako `projects/R2`). Odpověď prvního volání a `get_environment` nesou `home_recreated: true` a pravidla prostředí v `instructions` (`mcp/R16`) agentovi říkají, ať si v tom případě prostředí nainstaluje znovu. Příznak se smaže prvním úspěšným `run_command` v projektu.
- **Domov nebo uživatel v Linuxu bez projektu v appce** (žádný záznam v `state.yaml`): jádro ho smaže samo, bez ptaní, a zapíše to do protokolu. Domovy projektů z jiného kořenového adresáře záznam mají, a proto se nemažou.
- **Zmizí složka projektu s daty:** viz níže.

## Chybějící složka (`projects/R17`)

Když složka projektu s daty zmizí, appka nic nesmaže. Ukončí jeho příkazy a servery, projekt je `missing` a v seznamu červeně „složka nenalezena“. Agent ho v `list_projects` nevidí; volání s jeho tokenem vrátí chybu „project folder not found“.

Hned při zjištění appka otevře hlavní okno (i když bylo zavřené) s dialogem varování (`ui.md` §Dialogy a vzhled), který ukáže původní cestu a nabídne:

- **Připojit k nové složce:** předvybraná, pokud v kořenovém adresáři od posledního porovnání přibyla složka bez vlastních dat (typicky přejmenovaná); je-li jich víc, nabídne nejnovější. Data přejdou k ní, linuxový uživatel, domov i povolení agentů se nezmění.
- **Vybrat jinou složku…:** nabídne jen složky z kořenového adresáře bez vlastních dat.
- **Složku jsem smazal(a):** po druhém potvrzení se stejným výčtem jako smazání projektu (kromě složky) smaže natrvalo data projektu v appce i domov a uživatele v Linuxu; repozitář na GitHubu zůstane.

Tlačítka: Pokračovat (provede volbu), Vrátím složku na místo a Rozhodnout později (obě okno zavřou beze změny). Nerozhodnutý projekt zůstane `missing` a varování se ukáže znovu při každém spuštění appky. Pokud se složka mezitím vrátí na místo, okno zmizí a projekt funguje dál. Řádek projektu v hlavním okně nabízí tytéž akce.

## Tajemství (`projects/R9`, `projects/R10`)

Hodnotu zadá uživatel v detailu projektu. Jádro ji při spuštění předá příkazu jako proměnnou prostředí spojením tohoto projektu; nikdy ne v příkazové řádce, kterou vidí jiní uživatelé Linuxu. Změna platí pro nově spuštěné příkazy.

## Akceptační kritéria

1. Přejmenovaná složka nevidí tajemství ani výjimky původního projektu; po připojení je má i s domovem (`projects/R17`).
2. Hodnota o 2 560 bajtech, i s diakritikou, se uloží a příkaz ji dostane celou; o bajt delší je odmítnuta a dosavadní hodnota zůstane (`projects/R9`).
3. Soubor v domově přežije restart appky i výměnu obrazu Linuxu (`projects/R6`).
4. Po obnově je domov prázdný a složka projektu bajtově stejná (`projects/R7`).
5. Smazaný projekt jde obnovit z koše systému a nemá pak žádná tajemství, výjimky, porty ani původní domov; repozitář na GitHubu existuje (`projects/R8`).
6. Změna kořenového adresáře a návrat zpět zachová data projektů (`projects/R17`).
7. Příkaz projektu A vidí své tajemství, příkaz projektu B ne, ani přes výpis procesů (`projects/R10`).
8. Hodnota tajemství není v žádném souboru appky, protokolu ani složce projektu (`projects/R9`, `mcp/R18`).
9. Po přejmenování složky se do minuty ukáže varování s předvybraným připojením k nové složce; po Pokračovat má projekt tajemství, výjimky, domov i povolení agentů (`projects/R17`).
10. Rozhodnout později nechá projekt `missing` a po restartu appky se varování ukáže znovu (`projects/R17`).
11. Uživatel v Linuxu bez záznamu v `state.yaml` po nejbližším porovnání zmizí i s domovem; domov projektu z jiného kořenového adresáře zůstane (`projects/R17`).
12. Projekt se smazaným domovem v Linuxu při dalším volání agenta dostane prázdný domov a `home_recreated: true` (`projects/R17`).
