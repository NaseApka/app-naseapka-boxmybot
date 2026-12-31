# Samooprava

Testuje se od 0.3.0-rc.9 (pokyn vedoucího vydání 3613582bb5af). Platforma: Linux (kontejner `ui-shot`, Ubuntu virtuál pro aktualizaci a e-mail), Windows sekundárně. Velikosti 1366×768 a 1920×1080, světlý i tmavý režim.
Changelog: „BoxMyBot se po přerušení sám opraví“ (0.3.0) – odpovídá S1–S8.
Přerušení se dělá „tvrdě“: `kill -9` jádra appky (`boxmybot`) i emulátoru (`qemu-system-*`) najednou, ve Windows `taskkill /F` nebo vypnutí virtuálu. Poškození se dělá zvenku, jen v datech appky ve scratchpadu nebo virtuálu, nikdy mimo ně.

## S1 Přerušená instalace doplňku
Spustit při: src/repair.rs, src/addons.rs, src/addon_service.rs, src/browser.rs, src/linux.rs, src/vm_process.rs, src/store.rs, package/vm/, package/image-debian.lock, src/main.rs, src/health.rs, src/background.rs
Pokrývá: repair/R1, addons/R2
1. V Nastavení spustím instalaci Prohlížeče a v jejím průběhu (asi v polovině) appku i emulátor ukončím `kill -9`.
2. Appku spustím znovu a nechám nastartovat Linux (třeba spuštěním příkazu agentem).

Očekávám: appka nastartuje bez zásahu; nahoře v hlavním okně je jedna informační položka typu „Instalace doplňku Prohlížeč byla přerušena vypnutím počítače. Rozpracované změny jsem vrátil, doplněk můžete nainstalovat znovu.“ se Zavřít; doplněk je v původním stavu (ne „nainstalovaný“) a nová instalace projde; diagnostika projde; v záznamech je `repair_done`.

## S2 Přerušená instalace balíčku agentem
Spustit při: src/repair.rs, src/tools.rs, src/linux.rs, src/vm_process.rs, src/store.rs, package/vm/, package/image-debian.lock, src/main.rs, src/health.rs, src/addon_service.rs
Pokrývá: repair/R1, sandbox/R5
1. Agent zavolá `install_package` s větším balíčkem; během instalace appku i emulátor ukončím `kill -9`.
2. Appku spustím znovu, agent zavolá libovolný příkaz a pak `install_package` se stejným balíčkem.

Očekávám: informační položka o vráceném úklidu; balíček se hlásí jako nenainstalovaný a druhá instalace projde; diagnostika projde; `repair_done` v záznamech.

## S3 Přerušená aktualizace appky
Spustit při: src/update.rs, src/installation.rs, src/resume.rs, src/main.rs, src/antivirus.rs, src/repair.rs, src/linux.rs, src/vm_process.rs, src/store.rs, installer/, package/vm/, package/image-debian.lock, src/health.rs
Pokrývá: repair/R1, platform/R4, sandbox/R16
Platforma: virtuál `ubuntu` a `windows11` (potřebuje instalátor předchozí a nové verze).
1. Nainstaluji předchozí verzi s projektem a Prohlížečem; spustím aktualizaci a appku tvrdě ukončím hned po jejím spuštění (ve Windows i vypnutím virtuálu); přesná fáze přerušení se netrefuje.
2. Appku spustím znovu.

Očekávám: na místě instalace je úplná stará, nebo úplná nová verze, nikdy směs; appka nastartuje; přerušená výměna systémové části se provede znovu a Prohlížeč se doinstaluje sám; projekt a jeho domov jsou beze změny; okno řekne, co appka udělala; diagnostika projde.

## S4 Poškozená systémová část Linuxu
Spustit při: src/repair.rs, src/project_health.rs, src/linux.rs, src/vm_process.rs, src/store.rs, src/browser_profiles.rs, package/vm/, package/image-debian.lock, src/main.rs, src/health.rs, src/tools.rs, src/activity.rs, src/project_detail.rs, src/report_problem.rs, src/app.rs
Pokrývá: repair/R2, addons/R1, projects/R6
1. Mám projekt se souborem v domově, přihlášený profil prohlížeče a nainstalovaný Prohlížeč. Appku ukončím a v datech appky přepíšu kus `system.qcow2` náhodnými bajty; zbylý záznam rozpracované operace vyvolám přerušenou instalací doplňku (S1).
2. Appku spustím a nechám nastartovat Linux.
3. Druhá varianta: místo disku poškodím balíčkovací systém (přerušená instalace balíčku, po níž `dpkg` nejde dokončit).

Očekávám: bez dotazu se ukáže „Systémová část Linuxu byla poškozená, proto jsem ji vytvořil znovu. Vaše projekty a domovy zůstaly beze změny. Doplňky se instalují znovu; balíčky, které si vyžádal agent, si agent vyžádá znovu.“; Prohlížeč se doinstaluje; soubor v domově i přihlášení v profilu zůstaly; diagnostika projde; `repair_done` s druhem `system_disk`.
4. Nepovede-li se ani nová systémová část (poškodím i obraz v balíčku kopie appky): chyba s tlačítkem Spustit diagnostiku; po dalším startu se oprava sama dokola nezkouší.

## S5 Opravit v diagnostice
Pokrývá: repair/R3, ui/R5
1. Vyvolám selhání kroku Linux (poškozená systémová část po neúspěšné automatické obnově) a kroku nainstalovaného doplňku (v Linuxu poškodím soubor Prohlížeče, např. přes agenta), spustím diagnostiku.
2. U neúspěšného kroku kliknu Opravit.
3. Vypnu síť a spustím diagnostiku znovu.

Očekávám: Opravit je jen u kroků Linux/soubory/příkaz a doplněk; po opravě se diagnostika spustí znovu a projde; u internetu, běžného prohlížeče a agenta Opravit není, jen rada; ve stavu Zastavit práci jsou opravy neaktivní; ovladatelné klávesnicí (Tab, Enter) i myší.

## S6 Opravit u projektu
Pokrývá: repair/R3, projects/R7, ui/R3
1. Agent v projektu třikrát po sobě spustí neexistující příkaz (kód 127); druhá varianta: rozbiji `.venv` projektu (smažu interpret, na který odkazuje) a restartuji Linux.
2. Otevřu detail projektu, kliknu Opravit; jednou potvrzení zruším, podruhé potvrdím.
3. Agent spustí úspěšný příkaz.

Očekávám: detail projektu ukáže chybu s Opravit; potvrzení říká „Opravit prostředí projektu <název>? Smaže se domov projektu (nainstalované knihovny, mezipaměti, historie příkazů). Soubory ve složce projektu zůstanou.“; Zrušit nic nezmění; po potvrzení je domov prázdný a složka projektu beze změny; chyba zmizí po prvním úspěšném příkazu; texty jsou přeložené (čeština, němčina).

## S7 Opravit appku
Pokrývá: repair/R3, platform/R5
Platforma: virtuál `ubuntu` a `windows11` (oprava stahuje vydání z GitHubu).
1. V Nastavení kliknu „Opravit appku…“; jednou zruším, podruhé potvrdím. Agent mezitím běží s příkazem na pozadí.
2. Totéž z diagnostiky po neúspěšné opravě projektu nebo kroku.
3. Varianta: běží starší verze, venku je novější.

Očekávám: před potvrzením „Program BoxMyBot se stáhne a nainstaluje znovu. Nastavení, hesla i data projektů zůstanou.“; před přeinstalací se zeptá na běžící práci jako u aktualizace; potom zůstanou nastavení, hesla (klíčenka), propojení agenta, domovy i projekty a diagnostika projde; je-li venku novější verze, nabídne místo opravy aktualizaci; když vlastní verzi nejde stáhnout, ukáže hlášku a nabídne Nahlásit problém.

## S8 Nahlásit problém
Pokrývá: repair/R4, logging/R6, ui/R10
1. Po neúspěšné opravě (S4 krok 4 nebo S7 bez stažitelné verze) kliknu Nahlásit problém.
2. Prohlédnu text zprávy, zaškrtnu „Přiložit soubor záznamů“, kliknu Prohlédnout obsah, pak Otevřít e-mail.
3. Bez výchozího poštovního programu (kontejner) kliknu Otevřít e-mail, pak Zkopírovat text a Uložit soubor záznamů.

Očekávám: text obsahuje krok, popis chyby, verzi appky a systému, paměť, jádra a antivirus, bez tajemství a jména uživatele; e-mail na podpora@naseapka.cz s předmětem „BoxMyBot <verze>: <krok>“; se zaškrtnutou přílohou se nejdřív uloží soubor (výchozí Stažené soubory), je shodný s náhledem, složka se otevře a v e-mailu je věta s jeho názvem a složkou; bez poštovního programu dialog řekne, že e-mail nejde otevřít, a nechá Zkopírovat text a Uložit soubor; appka nic sama neodešle (žádné síťové spojení ven).
