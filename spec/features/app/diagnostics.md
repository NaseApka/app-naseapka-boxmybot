# Diagnostika

Tlačítko v okně i `<app-id>.exe --test` (`ui/R5`). `--test` předá práci běžícímu jádru, jinak ho po dobu testu spustí, vypíše kroky do konzole, ze které byl spuštěn (release binárka vlastní konzoli nemá, musí se k ní připojit), nebo do přesměrovaného výstupu, a skončí kódem 0, nebo 1.

Pracuje v dočasném testovacím projektu mimo kořenový adresář, který agenti nevidí; po testu, případně při dalším startu, se uklidí i s domovem.

| Krok | Úspěch |
|---|---|
| Linux | naběhne v izolaci |
| soubory | soubor z Windows jde přečíst v Linuxu a naopak; zápis mimo projekt selže |
| příkaz | vrátí výstup a návratový kód |
| webový server a vestavěný prohlížeč | snímek vznikne |
| povolená doména | `pypi.org` odpoví |
| nepovolená doména | proxy ji odmítne, aniž se připojí |
| běžný prohlížeč | uživatel klikne na Otevřít zkušební stránku (`network/R14`); stránka se do 30 s od kliknutí ozve zpět jednorázovou adresou (`ui/R10`). `--test` adresu vypíše a čeká 60 s, pak krok označí jako přeskočený |
| agent | aspoň jeden propojený agent se už připojil; jinak „zatím nepropojeno“ s odkazem na návod (`mcp/R4`) |

Kroky se ukazují průběžně: v pořádku, chyba, přeskočeno kvůli předchozí chybě. Nezávislé kroky se dokončí i po chybě jiného. Chyba nabídne Zkopírovat text pro AI: krok, popis chyby, verze appky a Windows, paměť a jádra, antivirus. Nikdy tajemství, tokeny, názvy projektů, jméno uživatele ani obsah souborů; cesty v profilu se zkrátí na `%USERPROFILE%` (`ui/R10`).

## Akceptační kritéria

1. Na zdravém počítači projdou všechny kroky i bez jediného projektu (`ui/R5`).
2. Bez internetu selže jen krok povolené domény s radou zkontrolovat připojení.
3. Po testu nezůstane projekt, domov, zpřístupněný server ani záznam zamítnuté domény.
4. Text pro AI neobsahuje testovací tajemství ani jméno uživatele (`ui/R10`).
