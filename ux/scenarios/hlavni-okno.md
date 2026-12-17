# Hlavní okno

## S1 Rozvržení hlavního okna
Pokrývá: ui/R1, ui/R2, ui/R15, ui/R13
1. Otevřu okno z ikony.
2. Porovnám s vizualizací `vis/ui/hlavni-okno`.

Očekávám: shora Zastavit práci (červené), žádosti, chyby, agenti + odkaz na návod, povolené projekty, kořenový adresář s Otevřít složku a Změnit, seznam projektů s počtem, velikost disku Linuxu; Nový projekt ze šablony, šablony, Nastavení, Zkontrolovat, že vše funguje, Záloha na GitHub. Okno se otevírá 900×640.

## S2 Prázdný seznam projektů
Pokrývá: ui/R2
1. S prázdnou kořenovou složkou se podívám na seznam projektů.

Očekávám: vysvětlení, že projekt je podsložka a že ho umí založit i agent.

## S3 Projekty z podsložek
Pokrývá: projects/R1, ui/R2, ui/R13
1. V Průzkumníku vytvořím v kořenové složce podsložky `web` a `Dlouhý název projektu s diakritikou ěščřžýáíé`.
2. Podívám se do okna.

Očekávám: oba projekty se objeví bez restartu, řádek ukazuje název, „Agent nepracuje“, stav Linuxu „vypnutý, spustí se s dalším požadavkem agenta“; dlouhý název se nerozbije.

## S4 Chybějící složka projektu
Pokrývá: projects/R17, ui/R2
1. Projekt `web` přejmenuji v Průzkumníku na `web2`.
2. Počkám do minuty.

Očekávám: otevře se varování v okně, nabídne přejmenovanou složku; řádek je červeně „složka nenalezena“ s Připojit k jiné složce a Smazat data.

## S5 Minimální velikost okna
Pokrývá: ui/R15
1. Zmenším okno co nejvíc.

Očekávám: nejde pod 800×600; Zastavit práci a seznam projektů jsou vidět, zbytek se posouvá.

## S6 Ovládání klávesnicí
Pokrývá: UX kontrakt
1. Projdu okno Tabem, aktivuji tlačítka Enterem/mezerou, dialog zavřu Esc.

Očekávám: fokus je vidět, pořadí dává smysl, dialogy jdou zavřít Esc.

## S7 Světlý a tmavý režim
Pokrývá: UX kontrakt
1. Přepnu Windows na tmavý režim a zpět.

Očekávám: okno přebírá režim, text i červené tlačítko jsou čitelné v obou.
