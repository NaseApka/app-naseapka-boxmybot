# Záznamy o činnosti a hlášení poruch

## S1 Prohlédnutí a uložení záznamů
Pokrývá: logging/R1, logging/R2, logging/R6, vis `logging/ulozeni-zaznamu`
1. Agent založí projekt, zapíše soubor a spustí úspěšný i neúspěšný příkaz s poznatelným argumentem.
2. V Nastavení najdu oddíl Záznamy a kliknu Prohlédnout obsah. Projdu ho myší i klávesnicí.
3. Kliknu Uložit do souboru, jednou výběr zruším, podruhé soubor uložím a otevřu.

Očekávám: text, že záznamy zůstávají v počítači a nikam se samy neodesílají; náhled je čitelný a řekne, co v něm je a není; uložený soubor se s náhledem shoduje; není v něm argument příkazu, obsah souboru, název projektu ani jméno uživatele; zrušený výběr nic neohlásí; po uložení potvrzení „Soubor je uložený…“.

## S2 Uložení záznamů se nepovede
Pokrývá: logging/R6
1. Záznamy uložím tam, kde nemám právo zápisu nebo není místo.

Očekávám: srozumitelný důvod a Zkusit znovu, neúplný soubor nezůstane.

## S3 Část appky nečekaně skončí
Pokrývá: logging/R5, ui/R4, ui/R6
1. Za běhu Linuxu násilně ukončím emulátor, pak okno a nakonec jádro appky. Pokaždé se podívám do okna a na ikonu.
2. Kliknu Spustit diagnostiku.
3. Appku řádně ukončím a znovu spustím.

Očekávám: u každé poruchy jedna srozumitelná chyba s tlačítkem Spustit diagnostiku a jedno upozornění; chybu jde zavřít nebo po obnovení zmizí; po řádném ukončení se žádná neukáže.

## S4 Linux neodpovídá
Pokrývá: logging/R5
1. Proces emulátoru pozastavím na 3 minuty, pak ho nechám pokračovat.

Očekávám: do 3 minut chyba s tlačítky Spustit diagnostiku a Vypnout Linux; po obnovení chyba zmizí.
