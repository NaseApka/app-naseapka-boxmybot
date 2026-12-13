# Instalace, aktualizace a vydání

Společné pro všechny systémy (`platform/R1`). Rozdíly jsou v `macos.md` a `ubuntu.md`, Windows je popsané tady.

Appka zapíná volitelné schopnosti šablony: instalátor pro Windows, ikonu s během na pozadí (`ui/R6`), MCP server a automatickou aktualizaci (`platform/R4`), viz §Veřejná adresa. Pro Windows staví `WINDOWS_ARCHS := x86_64 aarch64` (`platform/R1`). Kde šablona schopnost pro systém nemá, čeká se na ni (`TODO.md`); vlastní náhrada nevzniká.

## Veřejná adresa (`platform/R14`)

Instalační příkazy, balíčky, popis vydání a archiv zdrojových kódů (§Zdrojové kódy GPL) se stahují bez přihlášení z GitHub Releases veřejného repozitáře appky (`constraints/R1`, `platform/R14`). Appka volí cestu vydání šablony `channel = "github"` (šablona §Cesty vydání) a `UPDATE_URL` je `https://github.com/<vlastník>/<repo>/releases/latest/download` jejího repozitáře; `<adresa>` v příkazech níže je tato adresa. Featura `auto-update` je zapnutá. Ochranu instalačních skriptů před podvržením dává cesta `github` šablony.

Před prvním vydáním musí člověk z NašíApky repozitář zveřejnit a zapnout v něm neměnná vydání (šablona §Cesty vydání); do té doby se vydání nezveřejňuje. Vydání se nemažou, archiv zdrojových kódů tak zůstává dostupný nejméně 3 roky (`platform/R6`).

## Instalace příkazem (`platform/R2`, `platform/R11`, `platform/R14`)

Pro každý systém je jeden příkaz ke zkopírování z návodu: Windows PowerShell (`irm <adresa>/install.ps1 | iex`), Mac a Ubuntu `curl -fsSL <adresa>/install.sh | sh`. Skript je ze šablony (její plán, `TODO.md`), appka určuje jen požadavky a cílové umístění. Skript:

1. ověří systém, procesor, paměť a počet logických procesorů podle tabulky níže; nesplněné vyjmenuje česky a zeptá se, zda pokračovat. Nepodporovaný systém nebo procesor pokračovat nedovolí;
2. stáhne `release.json` a jeho podpis, ověří podpis veřejným klíčem NašíApky, stáhne balíček pro svůj systém a procesor a ověří velikost a SHA-256. Při nesouladu nic nespustí;
3. nainstaluje appku jen pro přihlášeného uživatele, bez práv správce a bez jiného instalačního nástroje;
4. appku spustí; ta začne úvodní obrazovkou (`ui.md` §Úvodní obrazovka).

Přepínač `--separate-account` (v PowerShellu `-SeparateAccount`) skript předá prvnímu spuštění appky (`ui/R11`).

Hodnoty jsou v `[package.metadata.install]` v `Cargo.toml`, odkud je šablona doplní do skriptů i instalátoru. `first_run_switches` je `separate-account`.

| Systém | Požadavek | Kde |
|---|---|---|
| Windows | 10 sestavení 17763 a novější nebo 11 na x86-64; 11 na ARM | skript i instalátor (`windows_min_build` 17763) |
| Mac | procesor Apple, macOS 15 a novější | skript, `macos.md` |
| Ubuntu | 24.04 LTS a novější LTS na x86-64 | skript (`linux_min_os` `ubuntu 24.04`), `ubuntu.md` |
| všude | 8 GB paměti (`min_memory_mb` 7000, část počítačů s 8 GB hlásí méně), 4 logické procesory (`min_cpus` 4) | skript i instalátor |

Ve Windows skript stáhne instalátor pro svůj procesor a spustí ho v tichém režimu; instalátor ověří požadavky znovu. Instalátor jde spustit i ručně. Počítají se logické procesory, takže dvoujádrový procesor se čtyřmi vlákny se neohlásí (známý limit, `doc/operations.md`).

## Balíček

K balíčku ze šablony přibývá spojka, emulátor (Windows: QEMU pro svůj procesor; Ubuntu `ubuntu.md`), obraz Linuxu, Chromium pro svůj systém a procesor, texty licencí všech cizích součástí včetně knihoven v Rustu (`constraints/R5`) a `THIRD_PARTY.md`. Cizí části stahuje `package/prepare.sh` v pevné verzi s ověřením SHA-256. Obrazy Linuxu (`x86_64` a `aarch64`) vyrobí z balíčků Alpine `package/prebuild.sh` (šablona §Soubory sestavené na Linuxu), `prepare.sh` přibalí ten pro procesor balíčku: Windows na ARM a Mac `aarch64`, ostatní `x86_64`. Na Windows na ARM běží QEMU pro `aarch64` v softwarovém režimu jako na x86-64. Kde a kdy se balíčky staví, určuje šablona (§CI); na GitHubu ve veřejném repozitáři appky (`constraints/R1`).

`LICENSE` obsahuje úplné znění GPL-3.0 a appka je pod GPL-3.0-or-later (`constraints/R2`); výchozí licence NašíApky ze šablony se nahradí. Totéž uvádí `license = "GPL-3.0-or-later"` v `Cargo.toml` a `LICENSE` je i v instalačním balíčku (`platform/R2`).

Knihovny přeložené do programů appky musí mít licenci slučitelnou s GPL-3.0-or-later (např. MIT, Apache-2.0, BSD, ISC, MPL-2.0, LGPL, GPL-3.0); nesmí být pod licencí, která s GPL-3.0 slučitelná není (např. GPL-2.0-only, proprietární). Hlídá to automatická kontrola licencí v CI (např. `cargo deny`) podle výslovného seznamu povolených licencí. Samostatné programy (QEMU, programy v obrazu Linuxu) smí být v balíčku vedle (`constraints/R5`).

## Zdrojové kódy GPL (`platform/R6`)

`THIRD_PARTY.md` v balíčku vyjmenuje všechny přibalené programy pod GPL, LGPL a podobnými licencemi s povinností poskytnout zdrojový kód: QEMU pro každý procesor a každý balíček v obrazu Linuxu s takovou licencí. U každého verzi, licenci, původ (adresu převzatého sestavení nebo repozitář Alpine) a adresu archivu se zdroji. Seznam vzniká z téhož seznamu balíčků a verzí, ze kterého `prebuild.sh` staví obraz, a z verzí v `prepare.sh`, ručně se nepíše.

Archiv `sources-<verze>.tar` obsahuje pro každou položku úplný zdrojový kód přesně té verze, úpravy (u Alpine `APKBUILD` a záplaty, u převzatého sestavení QEMU jeho záplaty a recept) a postup sestavení. Vyrábí ho `package/release-files.sh` jako další soubor vydání (šablona §Další soubory vydání) a zveřejní se na veřejné adrese vedle balíčků. V `[package.metadata.release]` je uvedený v `required_files` jako `sources-{version}.tar`. Vydání se nevytvoří, chybí-li v archivu kterákoli položka seznamu nebo se nepodaří stáhnout zdroj; kontrola porovná archiv se seznamem. Archiv každé vydané verze zůstává na adrese nejméně 3 roky od posledního vydání této verze appky; vydání ho nemaže.

## Aktualizace (`platform/R4`, `platform/R5`)

Aktualizace čte podepsaný popis vydání z `UPDATE_URL` (šablona). Na Windows a Ubuntu ji provede šablona; na Macu se čeká na šablonu (`macos.md`).

Nad rámec šablony: potvrzení upozorní na běžící příkazy na pozadí; Linux a Chromium se ukončí podle `runtime.md` §Ukončení. Po spuštění nové verze se propojení agentů obnoví. Formát `settings.yaml`, `projects.yaml`, `state.yaml` a datového disku nová verze převede; před převodem souborů uloží jejich kopii. Při neúspěchu převodu se appka nespustí nad poškozenými daty a chybu vysvětlí. Volba z úvodní obrazovky (`ui/R11`) a režim okna (`ui/R12`) aktualizaci přežijí.

## Odinstalace (`platform/R13`)

Ve Windows odinstalátor šablony, na Macu a Ubuntu tlačítko v nastavení (`macos.md`, `ubuntu.md`). Úklid appky (`cleanup::run`) nad rámec šablony provede **vždy**, bez ohledu na volbu „Smazat i moje data a nastavení“:

- smaže všechny položky appky v úložišti pověření: připojení GitHubu, tajemství projektů a ostatní hesla. Hledá je podle společné předpony názvu, ne podle `state.yaml`, aby nezbyly ani při poškozeném stavu;
- ukončí procesy spuštěné přesně z kopie spojky pro Codex (i z přejmenované staré) a kopii smaže;
- smaže izolaci emulátoru (ve Windows profil AppContaineru);
- v `state.yaml`, pokud zůstává, vymaže `github_account` a `autostart_initialized` (nová instalace tak spouštění po přihlášení zase zapne). Poškozený nebo chybějící soubor úklidu nebrání.

Nastavení, disky Linuxu a domovy se mažou jen s volbou, u které je vidět jejich velikost. Složky projektů ani repozitáře na GitHubu se nemažou nikdy. Po nové instalaci se zachovanými daty fungují domovy, výjimky i nastavení; agenta, GitHub a tajemství uživatel zadá znovu.

Nastavení agentů appka nemění (`mcp/R2`). Odinstalace proto na konci připomene, že propojení v Claude (rozšíření MCP Buddy) a Codexu (část `mcp_servers` v `config.toml`) si uživatel odebere sám; postup je i v návodu ke stažení. Bezpečné nastavení agentů doporučí ponechat.

## Podpis (`platform/R3`, `platform/R7`, `non-goals/R2`)

Appka i instalátor pro Windows jsou nepodepsané, verze pro Mac má jen místní podpis (`macos.md`), verze pro Ubuntu žádný. Pravost a neporušenost ověřuje podpis popisu vydání (§Instalace příkazem). Soubor stažený příkazem nemá značku stažení z internetu, takže se varování systému neočekává. Návod ke stažení přesto obsahuje krátký postup pro varování (ve Windows „Další informace“ → „Přesto spustit“) a postup pro počítač, kde systém nepodepsané programy blokuje úplně (ve Windows Smart App Control). Objeví-li se u prvních uživatelů výrazné varování nebo blokace, další lidé appku nedostanou, dokud se nevyřeší podpis, přednostně bezplatnou službou pro open source projekty (`platform/R3`); to je rozhodnutí zadavatele, ne chování appky.

## Antivirus (`platform/R9`, `platform/R10`)

Pravděpodobná příčina je antivirus, když systém spuštění součásti odmítne jako škodlivé nebo zakázané, nebo nainstalovaná součást chybí či se liší. Okno pak řekne, co se nespustilo, a nabídne Zkopírovat text pro AI: součást, antivirus hlášený systémem, umístění appky, verzi appky, adresu vydání na GitHubu a SHA-256 zablokovaného souboru podle `release.json` (§Otisky). Text žádá AI o postup, jak nejdřív ověřit, že soubor na disku má tento zveřejněný otisk, teprve pak povolit v antiviru právě složku MCP Buddy, a jak výrobci antiviru nahlásit planý poplach; výslovně nechce antivirus vypnout (`platform/R10`). Obecná verze je v návodu ke stažení. Kontrola s vestavěnou ochranou systému ve výchozím nastavení (ve Windows Defender) je povinný bod seznamu před vydáním.

## Otisky a kontrola u Microsoftu (`platform/R15`)

Každé vydání uvádí SHA-256 každého souboru, který se instaluje do počítače: v podepsaném `release.json` (nad rámec balíčků šablony seznam `installed_files` po balíčcích: relativní cesta v instalaci a SHA-256, vytvořený při `make dist` z obsahu balíčku) a v popisu vydání na GitHubu jako tabulka. Appka z něj bere otisk do textu pro AI (§Antivirus).

Před zveřejněním vydání se balíčky pro Windows (instalátor a programy z instalace) odešlou Microsoftu ke kontrole formulářem pro vývojáře softwaru v Microsoft Security Intelligence jako software bez škodlivého kódu. Šablona dnes vydání zveřejní hned po nahrání souborů (šablona §Cesty vydání), proto je odeslání ruční krok seznamu před vydáním (§Ruční kontrola) na sestavení z CI před pushnutím tagu, se stejnými soubory jako ve vydání (shodné SHA-256); číslo podání se zapíše do popisu vydání. Zda jde odesílání zautomatizovat, ověří implementátor; vlastní náhrada kroku šablony nevzniká.

## Návod ke stažení

Obsah: instalační příkaz pro každý systém a jak otevřít terminál, k čemu appka je, požadavky na počítač a jak je zjistit, postup při varování a blokaci (§Podpis), obecný text pro AI k antiviru včetně ověření otisku (§Antivirus), upozornění, že Windows 10 se podporují jen se zapnutými rozšířenými bezpečnostními aktualizacemi (ESU) a nejdéle do 12. 10. 2027, s odkazem na postup Microsoftu (`platform/R1`), dávat do projektu kopie, ne jediné originály, a ukládat práci do verzí (`projects/R18`), hranice odpovědnosti (`constraints/R4`). Je v `README.md` veřejného repozitáře appky, na který odkazuje i stránka vydání (§Veřejná adresa).

## Ruční kontrola před vydáním (`platform/R9`, `constraints/R6`, `success-criteria/R6`)

Na čisté instalaci každého podporovaného systému pod běžným uživatelem s vestavěnou ochranou ve výchozím nastavení: Windows 10 a 11 na x86-64, Windows 11 na ARM, Mac s macOS 15 a nejnovějším, Ubuntu 24.04 a nejnovější LTS. Instalace příkazem, úvodní obrazovka, propojení, první příkaz, snímek stránky, diagnostika, aktualizace z předchozí verze, odinstalace; měření paměti podle `platform/R8`. Appka je hotová, až když na každém systému projde diagnostika (`ui/R5`), automatické testy a přípravu podle `success-criteria/R4` zvládnou 3 lidé, kteří appku neznají (`constraints/R6`). Školení se nespustí, dokud appka neprojde na všech systémech (`success-criteria/R6`).

## Akceptační kritéria

1. Instalace příkazem a spuštění bez práv správce na čisté instalaci každého systému z §Ruční kontrola (`platform/R2`).
2. Příkaz na počítači, který nesplňuje požadavky, je vyjmenuje před stažením appky (`platform/R11`).
3. Skript ani aktualizace nespustí balíček s chybným podpisem popisu, jiným součtem nebo velikostí; ověřuje automatický test (`platform/R14`).
4. Po instalaci nové verze přes starou nastavení, výjimky, propojení, domovy, tajemství, volba z úvodní obrazovky a režim okna zůstanou (`platform/R5`). Po vydání nové verze stačí uživateli jedno potvrzení (`platform/R4`).
5. Na počítači s 8 GB a 4 jádry platí limity paměti (`platform/R8`).
6. Aktualizace i odinstalace projdou při běžícím Linuxu a připojeném agentovi (`platform/R4`).
7. Po odinstalaci, s volbou i bez ní, není v úložišti pověření žádná položka appky, neběží žádný její proces včetně spojky pro Codex a neexistuje její spouštění po přihlášení (`platform/R13`).
8. Odinstalace bez smazání dat a nová instalace zachovají nastavení a domovy; se smazáním dat nezůstane nic v adresářích appky. Složky projektů jsou v obou případech beze změny (`platform/R13`).
9. Smazaný soubor emulátoru vede k hlášce s textem pro AI, ne k obecné chybě (`platform/R10`).
10. Vydání s archivem, ve kterém chybí zdroj některé položky z `THIRD_PARTY.md`, neprojde; ověřuje automatický test nad skriptem vydání (`platform/R6`).
