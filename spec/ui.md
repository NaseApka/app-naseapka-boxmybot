# Okno a ikona

Texty jsou česky, rodově neutrální, srozumitelné netechnikovi. Překlady, vzhled, okno Nastavení, okno O aplikaci a chování ikony jsou ze šablony; jediný jazyk je čeština. Vlastní barvy jsou určené pro světlý i tmavý režim.

## Ikona v oznamovací oblasti (`ui/R6`)

| Stav | Kdy | Popisek |
|---|---|---|
| `normal` | jinak | MCP Buddy |
| `error` | trvá chyba, kterou má uživatel řešit | MCP Buddy – něco nefunguje |
| `attention` | čeká žádost na uživatele: doména (`network/R12`), zapnutí zálohy (`github/R10`) | MCP Buddy – čeká na vás žádost |

`attention` má přednost před `error`. Menu: Otevřít; Vypnout Linux (jen když běží; běžící příkazy na pozadí vyžadují potvrzení, `sandbox/R11`); Ukončit (běžící příkazy na pozadí také vyžadují potvrzení). Průběh ukončení je v `runtime.md` §Ukončení.

Systémové upozornění přijde při nové žádosti, při nové verzi (`platform/R4`) a při nové chybě. Kliknutí otevře okno, kde jsou žádosti, chyby i nová verze nahoře. Stejná událost se neupozorňuje opakovaně.

## První spuštění (`ui/R7`)

1. Kořenový adresář: předvyplněno `%USERPROFILE%\MCP Buddy`; tlačítka Použít a Vybrat jinou složku. Složka se založí až potvrzením. Má-li vybraná složka podsložky, appka je před potvrzením vyjmenuje jako budoucí projekty přístupné agentovi.
2. Propojení s agentem (`features/mcp/connection.md`); jde přeskočit.

Appka odmítne adresář, který obsahuje data nebo instalaci appky nebo v nich leží (typicky celý disk, `C:\Users`, domovská složka), protože by agent získal přístup k nastavení appky (`projects/R15`), a síťovou cestu, kde nefunguje koš ani sledování změn (`projects/R8`, `projects/R12`). Řekne proč.

## Hlavní okno (`ui/R1`, `ui/R2`)

Shora: čekající žádosti (doména, záloha); chyby s radou; pruh nové verze (šablona); agenti, kteří se připojili, s časem posledního spojení, a odkaz na návod k propojení; kořenový adresář s tlačítky Otevřít složku a Změnit; seznam projektů s počtem. Řádek projektu: název, běžící příkazy, upozornění na neodeslanou zálohu. Chybějící projekt je označený „složka nenalezena“ s tlačítky Připojit k jiné složce a Smazat data (`projects/R17`). Prázdný seznam vysvětlí, že projekt je podsložka a že ho umí založit i agent. Dále Nastavení, Zkontrolovat, že vše funguje (`features/app/diagnostics.md`) a Záloha na GitHub (`features/github/backup.md`).

## Detail projektu (`ui/R3`)

- **Povolené domény:** výjimky projektu s přidáním a odebráním; přepínač „Agent smí domény povolovat sám“; seznam zamítnutých domén, zaškrtnutím se doména povolí; rozbalitelný výchozí seznam jen pro čtení; odkaz Otevřít konfigurační soubor (`network/R6`).
- **Zpřístupněné servery:** adresy s Otevřít a Vypnout, u dočasné adresy důvod (`features/network/published-servers.md`).
- **Tajemství:** seznam jmen, přidat, nahradit, smazat. Trvale viditelný text: „Agent může tato tajemství získat, protože je dostávají jeho příkazy. Ukládejte jen údaje s omezeným oprávněním, které jde snadno zneplatnit.“ (`projects/R11`)
- **Záloha:** zapnout, vypnout, stav, zpráva pro agenta, vynechané soubory (`features/github/backup.md`).
- **Obnovit prostředí** a **Smazat projekt** (`features/projects/projects.md`).

## Nastavení

K volbám šablony přibývá paměť pro Linux s vysvětlením, že se projeví po příštím spuštění Linuxu (`platform/R8`).

Spouštění po přihlášení je proti šabloně ve výchozím stavu **zapnuté** (`ui/R8`): jádro ho zapne jednou, při prvním startu po instalaci, a poznamená si to do `autostart_initialized` (`entities.md`). Potom ho mění jen uživatel.

## Upozornění na riziko (`constraints/R4`)

Kde uživatel rozhoduje o něčem, co appka dál nehlídá, řekne mu to okno jednou krátkou větou přímo u ovládacího prvku, bez dalšího dialogu:

| Místo | Co sděluje |
|---|---|
| povolení domény | agent na ni může odeslat data projektu; u hvězdičky co všechno zahrnuje |
| Agent smí domény povolovat sám | agent si otevře cokoli na internetu bez dotazu |
| Otevřít stránku v běžném prohlížeči | stránku vytvořil agent a povolené domény se na ni nevztahují |
| přeskočení bezpečného nastavení agenta | agent umí číst soubory a spouštět příkazy i mimo appku |
| přidání vynechaného souboru | soubor může ve Windows sám spouštět příkazy |

Tajemství mají vlastní text výše. Hranici odpovědnosti uvádí i návod k propojení.

## Chyby (`ui/R4`)

Každá chyba říká, co nefunguje, co to znamená a co udělat; technický detail je rozbalitelný. Při startu jádro ověří jen kořenový adresář. Chybí-li, nabídne Zkusit znovu a Vybrat jiný; projekty agentovi do té doby vracejí chybu.

## Akceptační kritéria

1. Po přihlášení je vidět jen ikona, okno se neotevře a neběží emulátor, Chromium ani proces okna (`ui/R8`, `ui/R9`).
2. Zavření okna ukončí jeho proces, agent pracuje dál (`ui/R6`).
3. Čekající žádost změní ikonu a po rozhodnutí se ikona vrátí (`ui/R6`).
4. Vypnuté spouštění po přihlášení zůstane vypnuté i po aktualizaci (`ui/R8`, `platform/R5`).
5. Výběr složky s podsložkami je před potvrzením ukáže (`ui/R7`); výběr domovské složky je odmítnut s vysvětlením (`projects/R15`).
6. Nedostupný kořenový adresář ukáže chybu s radou a Linux se kvůli kontrole nespustí (`ui/R4`).
