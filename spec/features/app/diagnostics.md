# Diagnostika

Tlačítko v okně i `<app-id>.exe --test` (na Macu a Ubuntu binárka bez `.exe`) (`ui/R5`). `--test` předá práci běžícímu jádru, jinak ho po dobu testu spustí, vypíše kroky do konzole, ze které byl spuštěn (release binárka vlastní konzoli nemá, musí se k ní připojit), nebo do přesměrovaného výstupu, a skončí kódem 0, nebo 1. Dokud není uložený souhlas z úvodní obrazovky (`ui/R11`), test se nespustí: vypíše „Finish setup in the BoxMyBot window first.“ a skončí kódem 1; v okně tlačítko testu před souhlasem není.

Pracuje v dočasném testovacím projektu mimo kořenový adresář, který agenti nevidí; po testu, případně při dalším startu, se uklidí i s domovem.

| Krok | Úspěch |
|---|---|
| Linux | naběhne v izolaci |
| soubory | soubor z počítače jde přečíst v Linuxu a naopak; zápis mimo projekt selže |
| příkaz | vrátí výstup a návratový kód |
| režim Linuxu | rychlá virtualizace, nebo pomalý softwarový režim (není chyba; ve Windows s tlačítkem Zrychlit a radou, `sandbox/R15`) |
| webový server a vestavěný prohlížeč | snímek vznikne; bez nainstalovaného doplňku Prohlížeč přeskočeno s radou; během jeho instalace přeskočeno bez čekání (`features/app/addons.md` §Diagnostika) (`addons/R4`) |
| ostatní nainstalované doplňky | `check` každého podle `features/app/addons.md` §Diagnostika; nenainstalované přeskočeno – není nainstalovaný |
| internet | jádro samo, mimo Linux a proxy, otevře HTTPS spojení na `pypi.org`. Neúspěch znamená, že počítač internet nemá nebo ho blokuje jiný program; krok povolené domény se pak přeskočí |
| povolená doména | `pypi.org` odpoví přes proxy z Linuxu. Projde-li krok internet a tento ne, zablokovala spojení appka a výsledek to řekne |
| nepovolená doména | jádro spojení odmítne, aniž se připojí |
| běžný prohlížeč | uživatel klikne na Otevřít zkušební stránku (`network/R14`); stránka se do 30 s od kliknutí ozve zpět jednorázovou adresou (`ui/R10`). `--test` adresu vypíše a čeká 60 s, pak krok označí jako přeskočený |
| agent | aspoň jeden propojený agent se už připojil; jinak „zatím nepropojeno“ s odkazem na návod (`mcp/R4`) |

U každého neúspěšného kroku je v jazyce okna (`ui/R16`), co má uživatel udělat, např. „Počítač není připojený k internetu. Zkontrolujte Wi-Fi nebo kabel a spusťte kontrolu znovu.“ Technický detail je pod ním po rozbalení „Podrobnosti“ (`ui/R12`). Kroky se ukazují průběžně: v pořádku, chyba, přeskočeno kvůli předchozí chybě. Nezávislé kroky se dokončí i po chybě jiného. Chyba nabídne Zkopírovat text pro AI: krok, popis chyby, verze appky a systému, paměť a jádra, antivirus. Nikdy tajemství, tokeny, názvy projektů, jméno uživatele ani obsah souborů; cesty v profilu se zkrátí na `%USERPROFILE%` (`ui/R10`).

## Zastavená práce

Dokud je práce zastavená (`ui/R14`, `ui.md` §Zastavit práci), diagnostika nic nespustí, protože appka do stisku Pokračovat Linux znovu nespustí. Tlačítko v okně je neaktivní s vysvětlením „Práce je zastavená, kontrolu spustíte po stisku Pokračovat.“ `--test` vypíše tutéž větu a skončí kódem 1 bez provedení jediného kroku.

## Akceptační kritéria

1. Na zdravém počítači projdou všechny kroky i bez jediného projektu; bez nainstalovaného doplňku je krok prohlížeče přeskočený, ne chybný (`ui/R5`, `addons/R4`).
2. Bez internetu selže krok internet s radou zkontrolovat připojení a krok povolené domény se přeskočí; když s funkčním internetem proxy spojení odmítne (test s podvrženou odpovědí proxy), výsledek řekne, že spojení zablokovala appka (`ui/R5`).
3. Po testu nezůstane projekt, domov, zpřístupněný server ani záznam zablokovaného spojení.
4. Text pro AI neobsahuje testovací tajemství ani jméno uživatele (`ui/R10`).
5. Při zastavené práci je tlačítko kontroly neaktivní s vysvětlením a `--test` skončí kódem 1 s hláškou o zastavené práci; Linux se nespustí a nevznikne testovací projekt (`ui/R14`, `ui/R5`).
6. Výsledek ukazuje režim Linuxu shodný s tím, jak Linux běží (`sandbox/R15`).
