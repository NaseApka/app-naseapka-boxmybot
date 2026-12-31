# Samooprava

Appka po přerušené operaci nebo zjištěném poškození sama obnoví použitelný stav a uživateli řekne, co udělala (`repair/R1`, `repair/R2`). Co nespraví sama, nabídne opravit tlačítkem v diagnostice (`repair/R3`) a jako poslední krok nahlásit podpoře (`repair/R4`).

## Rozpracované operace (`repair/R1`)

Jádro před každou z níže uvedených operací zapíše do `state.yaml` záznam `pending_operations` (§`PendingOperation` v `entities.md`: druh, cíl, čas začátku) a po jejím dokončení nebo vrácení ho smaže. Zápis `state.yaml` je atomický (dočasný soubor, `fsync`, přejmenování). Při startu jádra, před startem Linuxu a před přijetím spojení agentů, projde zbylé záznamy:

| Operace | Co jádro při dalším spuštění udělá |
|---|---|
| instalace appky (`platform/R2`) | záznam o selhání instalace převezme podle `features/app/logging.md` §Události ze šablony; soubory programu ověřuje a obnovuje šablona (§Program appky) |
| aktualizace appky (`platform/R4`) | soubory programu obnoví šablona (§Program appky); převod dat se nedělá (`features/app/distribution.md` §Aktualizace), takže zbývá jen přerušená výměna systémové části, ta se provede znovu (`features/sandbox/linux.md` §Výměna systémové části) |
| výměna systémové části (`sandbox/R16`) | smaže neúplný `system.qcow2`, založí ho znovu nad aktuálním obrazem a doplňky doinstaluje (`features/app/addons.md` §Výměna systémové části) |
| instalace nebo odinstalace doplňku (`addons/R2`, `addons/R3`) | po startu Linuxu `dpkg --configure -a` a `apt-get -f install`; doplněk zůstane v původním stavu a okno ukáže důvod přerušení (`features/app/addons.md` §Instalace); při zápisu bez vyprazdňování nejdřív kontrola disku (§Poškozená systémová část) |
| `install_package` (`sandbox/R5`) | po startu Linuxu `dpkg --configure -a` a `apt-get -f install`; balíček se do `installed_packages` nezapíše, agent ho dostane při dalším volání jako nenainstalovaný |

Linux se kvůli úklidu nespouští zvlášť; úklid v Linuxu proběhne při jeho nejbližším startu, před první operací agenta. Výsledek každého úklidu okno ukáže jako jednu informační položku nahoře v hlavním okně, např. „Instalace doplňku Prohlížeč byla přerušena vypnutím počítače. Rozpracované změny jsem vrátil, doplněk můžete nainstalovat znovu.“ (s Zavřít), a zapíše událost `repair_done` (druh operace, výsledek) do záznamů (`features/app/logging.md`). Selže-li úklid `dpkg`, považuje se balíčkovací systém za poškozený (§Poškozená systémová část).

## Poškozená systémová část (`repair/R2`)

Poškozením je: `qemu-img check` na `system.qcow2` hlásí chybu, kterou `qemu-img check -r all` neopraví; kontrola souborového systému systémové části při startu Linuxu selže; nebo `dpkg --audit` či `dpkg --configure -a` po úklidu (§Rozpracované operace) skončí chybou. `qemu-img check` jádro spouští vždy, když v `state.yaml` zbyl záznam rozpracované operace nebo `system_disk_unsafe_since` (`features/app/addons.md` §Instalace). Skončí-li start Linuxu chybou dřív, než Linux odpoví (emulátor se ukončí nebo se nenaváže řídicí spojení), spustí jádro `qemu-img check` na `system.qcow2` i bez takového záznamu; hlásí-li chybu, kterou `-r all` neopraví, nebo obraz nejde otevřít jako qcow2, jde o poškození. Jinak se `qemu-img check` nespouští.

Zjistí-li jádro poškození, bez dotazu provede výměnu systémové části nad obrazem z instalačního balíčku stejně jako po aktualizaci (`features/sandbox/linux.md` §Výměna systémové části, `sandbox/R16`): `installed_packages` se vymaže, doplňky z `installed_addons` se nainstalují znovu (`addons/R1`). `data.qcow2` s domovy, profily prohlížeče a data projektů zůstanou beze změny (`projects/R6`). Okno ukáže: „Systémová část Linuxu byla poškozená, proto jsem ji vytvořil znovu. Vaše projekty a domovy zůstaly beze změny. Doplňky se instalují znovu; balíčky, které si vyžádal agent, si agent vyžádá znovu.“ Do záznamů jde `repair_done` s druhem `system_disk`.

Selže-li i nová systémová část, okno to ukáže jako chybu s tlačítkem Spustit diagnostiku a jádro to při dalším startu nezkouší znovu dokola: další pokus udělá až tlačítko Opravit (§Tlačítko Opravit).

## Program appky

Soubory programu po přerušené instalaci nebo aktualizaci obnovuje šablona (šablona §Automatická aktualizace, Přerušená výměna; §Instalátor pro Windows, Výměna verze): na místě instalace zůstane vždy úplná stará, nebo nová verze, ve Windows instalaci dokončí `RunOnce` nebo start appky bez značky `install-complete` (`repair/R1`). Appka do `<místo>.new` ani `<místo>.old` nic neukládá.

Přeinstalaci stejné verze zajišťuje šablona (šablona §Automatická aktualizace, Přeinstalace stejné verze; `Updater::repair`, zpráva `RepairApp`). Appka ji spouští z tlačítka „Opravit appku…“ v Nastavení (ze šablony) i z nabídky Opravit appku v diagnostice (§Tlačítko Opravit), obojí stejnou zprávou `RepairApp` (`repair/R3`). Je-li venku novější verze, šablona místo opravy nabídne aktualizaci; ta program obnoví také. Starší vydání se nedohledávají; není-li vlastní verze ke stažení, okno ukáže hlášku šablony „tuto verzi pro tento počítač už nejde stáhnout“ a nabídne Nahlásit problém (§Nahlásit problém).

## Tlačítko Opravit (`repair/R3`)

U neúspěšného kroku diagnostiky (`features/app/diagnostics.md`) okno nabídne Opravit podle kroku:

| Krok diagnostiky | Oprava |
|---|---|
| Linux, soubory, příkaz | obnova systémové části (§Poškozená systémová část), pak se diagnostika spustí znovu |
| nainstalovaný doplněk (`check`) | odinstalace a nová instalace doplňku (`features/app/addons.md`) |
| internet, běžný prohlížeč, agent | žádné Opravit; zůstává rada (příčina je mimo appku) |

**Oprava projektu.** Hlásí-li appka chybu u konkrétního projektu, ukáže ji v detailu projektu (`ui.md` §Detail projektu, `ui/R3`) s tlačítkem Opravit. Chybou projektu je: tři po sobě jdoucí příkazy projektu skončí chybou spuštění (návratový kód 126 nebo 127, chybějící interpret nebo nefunkční virtuální prostředí Pythonu, `sandbox/R6`), nebo kontrola domova projektu při startu Linuxu najde rozbité prostředí (neplatný odkaz `.venv` na interpret). Opravit otevře potvrzení: „Opravit prostředí projektu <název>? Smaže se domov projektu (nainstalované knihovny, mezipaměti, historie příkazů). Soubory ve složce projektu zůstanou.“ a po potvrzení provede obnovu prostředí (`features/projects/projects.md` §Obnova prostředí, `projects/R7`). Chyba zmizí po prvním úspěšném příkazu projektu.

Nepomůže-li oprava (krok po ní znovu selže), okno nabídne **Opravit appku**: přeinstalaci programu aktuální verze z vydání (§Program appky). Před ní proběhne `runtime.md` §Ukončení, Před aktualizací a odinstalací. Nastavení, hesla v úložišti pověření, disky Linuxu, domovy a složky projektů zůstanou (`platform/R5`). Okno před potvrzením řekne: „Program BoxMyBot se stáhne a nainstaluje znovu. Nastavení, hesla i data projektů zůstanou.“ Ve stavu Zastavit práci (`ui/R14`) jsou opravy neaktivní stejně jako diagnostika.

## Nahlásit problém (`repair/R4`)

Selže-li oprava nebo samotná diagnostika (nedoběhne, `--test` skončí kódem 1 bez výsledku), okno nabídne Nahlásit problém. Dialog ukáže:

- text zprávy pro podporu: krok, popis chyby, verze appky a systému, paměť, jádra a antivirus, tedy totéž co Zkopírovat text pro AI a se stejnými výlukami (`ui/R10`, `features/app/diagnostics.md`);
- zaškrtávátko „Přiložit soubor záznamů“ s tlačítkem Prohlédnout obsah (`features/app/logging.md` §Uložení do souboru, `logging/R6`);
- tlačítka Otevřít e-mail, Zkopírovat text, Uložit soubor záznamů a Zavřít.

Otevřít e-mail otevře `mailto:podpora@naseapka.cz` s předmětem „BoxMyBot <verze>: <krok>“ a textem zprávy. `mailto:` přílohu přidat neumí, proto appka při zaškrtnuté příloze nejdřív uloží soubor záznamů výběrem místa (výchozí Stažené soubory) a do textu e-mailu doplní větu „Přiložte prosím soubor <název>, který BoxMyBot uložil do <složka>.“ a složku otevře. Nepodaří-li se `mailto:` otevřít (není výchozí poštovní program), dialog to řekne a nechá Zkopírovat text a Uložit soubor záznamů. Appka nic sama neodesílá; odešle uživatel ze svého poštovního programu.

## Akceptační kritéria

1. Automatický test pro každou operaci z §Rozpracované operace (instalaci a aktualizaci programu přerušuje test šablony `tests/test_interrupted_install.py`, který appka převezme): přeruší ji v náhodném okamžiku ukončením procesu jádra i emulátoru; po dalším spuštění bez zásahu uživatele projde diagnostika, okno ukáže co appka udělala a záznamy obsahují `repair_done` (`repair/R1`).
2. Automatický test: poškozený `system.qcow2` a samostatně poškozená databáze `dpkg` vedou k obnově systémové části, doplněk se nainstaluje znovu, domovy a profily prohlížeče jsou bajtově beze změny a okno ukáže hlášku o opravě (`repair/R2`). Přepsaná hlavička `system.qcow2` (prvních 64 MB náhodnými bajty) bez záznamu rozpracované operace vede při dalším startu bez zásahu uživatele k obnově systémové části a Linux naběhne (`repair/R2`).
3. Automatický test: po třech příkazech projektu s kódem 127 detail projektu ukáže chybu s Opravit; po potvrzení je domov prázdný, složka projektu bajtově stejná a chyba po úspěšném příkazu zmizí (`repair/R3`, `projects/R7`). U každého řádku tabulky §Tlačítko Opravit se po simulované chybě kroku ukáže Opravit a po něm diagnostika projde; u kroků bez opravy tlačítko není (`repair/R3`).
4. Opravit appku z diagnostiky i z Nastavení: po přeinstalaci zůstanou nastavení, tajemství, domovy i projekty a diagnostika projde (`repair/R3`).
5. Nahlásit problém otevře poštovní program s adresou podpory, předmětem a textem bez tajemství a jména uživatele; se zaškrtnutou přílohou vznikne soubor shodný s náhledem; bez poštovního programu zůstanou Zkopírovat text a Uložit soubor záznamů. Appka nic neodešle sama (`repair/R4`, `logging/R6`).
