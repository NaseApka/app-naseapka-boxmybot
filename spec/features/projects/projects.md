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

## Chybějící složka (`projects/R17`)

Když složka projektu s daty zmizí, appka nic nesmaže. V seznamu ho ukáže jako „složka nenalezena“ a ukončí jeho příkazy a servery. Agent ho v `list_projects` nevidí; volání s jeho názvem vrátí chybu „project folder not found“. Uživatel má dvě akce:

- **Připojit k jiné složce:** nabídne jen složky z kořenového adresáře, které nemají vlastní data. Data přejdou k vybrané složce, linuxový uživatel a domov se nezmění.
- **Smazat data:** po potvrzení se stejným výčtem smaže natrvalo totéž co smazání projektu, kromě složky.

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
