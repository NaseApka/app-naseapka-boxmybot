# Uzavření projektu a závislosti v domově

Linux v kontejneru, agenta nahrazuje skript přes `boxmybot-connect`. 1366×768 a 1920×1080, světlý i tmavý režim.

## S1 Uzavření tlačítkem v detailu projektu
Pokrývá: projects/R19, browser/R10, github/R5, github/R9
1. V projektu s gitem mám neuloženou změnu, agent spustí příkaz na pozadí (`sleep 600`) a relaci prohlížeče; projekt má připojený profil.
2. V detailu kliknu Uzavřít projekt.
3. Agent hned zavolá další nástroj projektu.

Očekávám: hláška vyjmenuje, co se ukončilo (příkaz na pozadí, prohlížeč), že profil byl uložen (při záloze) a odpojen, a neuložené změny s větou, že je appka neukládá ani neodesílá; žádný proces projektu v Linuxu neběží (`pgrep` z jiného projektu nebo diagnostika); změna ve složce zůstala neuložená; profil jde hned připojit k jinému projektu; další volání agenta projde a projekt znovu použije bez nového povolení.

## S2 Uzavření agentem („dneska končíme“)
Pokrývá: projects/R19, mcp/R22
1. Agent zavolá `close_project` při běžícím příkazu a s neodeslanou verzí.

Očekávám: odpověď agentovi jasně říká, co se ukončilo, stav profilu a neuložené i neodeslané změny; okno appky stav projektu aktualizuje; volání nástrojů během uzavírání vrátí srozumitelnou chybu, že se projekt uzavírá.

## S3 Uzavření, když Linux neběží
Pokrývá: projects/R19, sandbox/R9
1. Linux vypnu z ikony, v detailu kliknu Uzavřít projekt; zopakuji u projektu, ve kterém agent ještě nepracoval.

Očekávám: Linux se nespustí; profil se odpojí; hláška ukáže „poslední známý stav z <čas>“, u nového projektu „stav gitu nezjištěn“ s vysvětlením, že se zjistí při příští práci.

## S4 Závislosti a databáze v domově projektu
Pokrývá: projects/R20, mcp/R16
1. Nový projekt; agent si přečte pravidla prostředí a podle nich nainstaluje Python balíček do virtuálního prostředí a vytvoří SQLite databázi a cache.
2. Podívám se do složky projektu na počítači a projekt spustím.

Očekávám: pravidla jasně říkají, že závislosti, databáze a cache patří do domova a do `~/project` jen zdroje a výsledky; ve složce na počítači nejsou `.venv`, `node_modules` ani databáze; projekt funguje; velikost domova v detailu projektu odpovídá.
