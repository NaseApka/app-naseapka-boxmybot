# Záloha nastavení a hesel

## R1 · funkční · zákazník
Po připojení GitHubu ([[github/R2]]) appka nabídne zálohu svého nastavení a po souhlasu uživatele založí v jeho účtu soukromý servisní repozitář. Ukládá do něj seznam projektů a jejich repozitářů, výjimky sítě ([[network/R5]]), vzdálené servery bez hesel ([[remote/R2]]), zašifrovaná hesla ([[R2]]) a zašifrované profily prohlížeče ([[browser/R12]]). Po každé změně ho aktualizuje sama. Data jsou ve třech vrstvách ([[R7]]): nastavení počítače, sdílené nastavení appky a sdílené nastavení projektů. Agent k němu nemá přístup a appka ho nenabízí mezi projekty ke stažení ([[github/R6]]).

## R2 · omezení · zákazník
Záloha obsahuje hesla a klíče vzdálených serverů a tajemství projektů ([[projects/R9]]) a profily prohlížeče ([[browser/R10]]), zašifrované na počítači uživatele ověřeným veřejně známým formátem, ne vlastním šifrováním. Odemkne je jen obnovovací kód ([[R3]]). Přihlášení ke GitHubu se nezálohuje.

## R3 · funkční · zákazník
Appka vytvoří obnovovací kód a nabídne dva způsoby, jak si ho uschovat; uživatel může použít oba. Vytiskne stránku s kódem jako textem i jako QR, nebo si kód pošle sám sobě na e-mail. Appka sama e-maily neodesílá: otevře připravenou zprávu v poštovním programu, nebo nabídne tlačítkem zkopírovat její text a uložit stránku s kódem jako soubor k přiložení. Zpráva i stránka mají název, podle kterého je uživatel najde i po letech, a vysvětlují, k čemu kód je a jak s ním hesla obnovit. Záloha hesel se zapne, až když uživatel kód z e-mailu nebo z papíru zadá zpět do appky. Kód nedostane NašeApka ani agent a hlavní heslo není potřeba. Obnovovací kód je jeden pro celý servisní repozitář; má-li ho už jiný počítač, uživatel zadá stávající kód a appka nový nevytváří.

## R4 · funkční · zákazník
Ztracený kód ([[R3]]) jde na funkčním počítači nahradit novým. Když kód unikl, appka vytvoří nový a vyjmenuje hesla, která má uživatel změnit, a profily prohlížeče ([[browser/R10]]), v nichž se má ze služeb odhlásit, protože starší záloha zůstává v historii repozitáře. Okno uživatele předem upozorní, že kdo získá kód i přístup k jeho GitHubu, přečte i zálohovaná hesla, a doporučí dvoufázové ověření na GitHubu i u e-mailu.

## R5 · funkční · zákazník
Na novém počítači uživatel připojí GitHub, zadá obnovovací kód ([[R3]]): vloží ho z e-mailu, opíše z papíru, nebo načte obrázek s QR. Kód jde snadno opsat a appka pozná překlep. Appka převezme sdílené nastavení ([[R7]]) a nabídne seznam projektů; uživatel vybere, které na tento počítač stáhne. Povolené adresy a vzdálené servery platí, až když je uživatel potvrdí, najednou nebo po jednom. Bez kódu se obnoví všechno kromě hesel a profilů prohlížeče a appka ukáže, která hesla je potřeba zadat znovu. Projekt bez zálohy na GitHubu, jehož složka na novém počítači není, se neobnoví; appka ho vyjmenuje.

## R6 · funkční · zákazník
Zálohu nastavení jde kdykoli vypnout. Repozitář appka nemaže a uživateli řekne, jak ho na GitHubu smazat sám. Nepodaří-li se zálohu aktualizovat, appka to ukáže v okně a zkusí to znovu.

## R7 · funkční · zákazník
Záloha má tři vrstvy. Nastavení počítače (kořenový adresář, které projekty jsou na něm stažené a v jaké složce, připojení profilů k projektům) patří jen tomuto počítači a ostatní ho nepřepisují. Sdílené nastavení appky (obecné nastavení, šablony [[templates/R4]], profily prohlížeče včetně jejich dat [[browser/R10]]) a sdílené nastavení projektů (repozitář, výjimky sítě [[network/R5]], vzdálené servery s hesly [[remote/R2]], tajemství [[projects/R9]], šablona projektu a zapracovaná verze [[templates/R13]]) je stejné na všech počítačích uživatele; změna se synchronizuje na ostatní počítače, jakmile jsou spuštěné. Změny se slučují po položkách: různé změny se zachovají všechny, u téže položky změněné na dvou počítačích platí novější a okno upozorní, kterou položku přepsala a jakou měla hodnotu. Splněno, když doména přidaná v projektu na jednom počítači platí po synchronizaci i na druhém, aniž by se tam změnily stažené projekty.
