# Instalace, aktualizace a vydání

Společné pro všechny systémy (`platform/R1`). Rozdíly jsou v `macos.md` a `ubuntu.md`, Windows je popsané tady.

Appka zapíná volitelné schopnosti šablony: instalátor pro Windows, ikonu s během na pozadí (`ui/R6`), MCP server a automatickou aktualizaci (`platform/R4`), viz §Veřejná adresa. Pro Windows staví `WINDOWS_ARCHS := x86_64 aarch64` (`platform/R1`). Kde šablona schopnost pro systém nemá, čeká se na ni; vlastní náhrada nevzniká.

## Jméno (`constraints/R7`)

V textech pro uživatele je `BoxMyBot`, id appky a všechny názvy souborů, balíčků, příkazů a identifikátorů používají `boxmybot`. Dřívější jméno se nepoužívá nikde, ani v názvu repozitáře na GitHubu a v adresách z něj. Oficiální doména appky je `boxmybot.com`; je na ní web (`website.md`), instalace a aktualizace ji nepoužívají (§Veřejná adresa).

Vydaná verze pod dřívějším jménem neexistuje, proto se data, propojení ani zálohy zkušebních instalací nepřevádějí a appka je nehledá. Zkoušející starou appku odinstaluje a propojení v agentovi odebere sám.

## Veřejná adresa (`platform/R14`)

Instalační příkazy, balíčky, popis vydání a archiv zdrojových kódů (§Zdrojové kódy GPL) se stahují bez přihlášení z GitHub Releases veřejného repozitáře appky (`constraints/R1`, `platform/R14`). Appka volí cestu vydání šablony `channel = "github"` (šablona §Cesty vydání) a `UPDATE_URL` je `https://github.com/<vlastník>/<repo>/releases/latest/download` jejího repozitáře; `<adresa>` v příkazech níže je tato adresa. Vydání zveřejňuje člověk z připraveného konceptu, `publish = "manual"` (šablona §Cesty vydání), kvůli kontrole u Microsoftu (§Otisky a kontrola u Microsoftu). Featura `auto-update` je zapnutá. Ochranu instalačních skriptů před podvržením dává cesta `github` šablony.

Před prvním vydáním musí člověk z NašíApky repozitář zveřejnit a zapnout v něm neměnná vydání (šablona §Cesty vydání); do té doby se vydání nezveřejňuje. Vydání se nemažou, archiv zdrojových kódů tak zůstává dostupný nejméně 3 roky (`platform/R6`).

## Instalace příkazem (`platform/R2`, `platform/R11`, `platform/R14`)

Pro každý systém je jeden příkaz ke zkopírování z návodu: Windows PowerShell (`irm <adresa>/install.ps1 | iex`), Mac a Ubuntu `curl -fsSL <adresa>/install.sh | sh`. Skript je ze šablony, appka určuje jen požadavky a cílové umístění. Skript:

1. ověří systém, procesor, paměť a počet logických procesorů podle tabulky níže; nesplněné vyjmenuje v jazyce instalace (§Jazyk instalace) a zeptá se, zda pokračovat. Nepodporovaný systém nebo procesor pokračovat nedovolí;
2. stáhne `release.json` a jeho podpis, ověří podpis veřejným klíčem NašíApky, stáhne balíček pro svůj systém a procesor a ověří velikost a SHA-256. Při nesouladu nic nespustí;
3. nainstaluje appku jen pro přihlášeného uživatele, bez práv správce a bez jiného instalačního nástroje;
4. appku spustí; ta začne úvodní obrazovkou (`ui.md` §Úvodní obrazovka).

### Jazyk instalace (`platform/R18`)

Instalační skript, instalátor i odinstalátor pro Windows mluví v osmi jazycích okna (`ui.md` §Jazyky): `cs`, `en`, `de`, `fr`, `es`, `pl`, `it`, `pt`. Jazyk se bere z jazyka systému (porovnává se kód před pomlčkou nebo podtržítkem), jinak anglicky. Platí to pro kontrolu počítače, dotaz na pokračování, průběh, hlášky při selhání se záznamem (`logging/R6`) i závěrečné „Hotovo“. Mechanismus je ze šablony (v52 §Jazyk instalace): texty jsou v `locales/<jazyk>/install.ftl` pro každý z osmi jazyků se stejnými klíči, `install-yes-answers` jsou odpovědi „ano“ v daném jazyce malými písmeny. Náhradní jazyk je první v `i18n::SOURCES`, tedy `en` (`ui.md` §Jazyky). Čeština je zdroj, ostatní jazyky se překládají ve stejné změně. Technické hodnoty (kód chyby, krok, adresy, otisky) se nepřekládají. `pt` je evropská portugalština.

Hodnoty jsou v `[package.metadata.install]` v `Cargo.toml`, odkud je šablona doplní do skriptů i instalátoru. `first_run_switches` je prázdné.

| Systém | Požadavek | Kde |
|---|---|---|
| Windows | 10 sestavení 17763 a novější nebo 11 na x86-64; 11 na ARM | skript i instalátor (`windows_min_build` 17763) |
| Mac | procesor Apple, macOS 15 a novější | skript, `macos.md` |
| Linux | x86-64; ověřeně jen Ubuntu 26.04 LTS, jinde jen upozornění, instalace pokračuje (`platform/R1`, `platform/R11`) | skript (`linux_verified_os = "ubuntu 26.04"`, `linux_min_os` prázdné), `ubuntu.md` |
| všude | 8 GB paměti (`min_memory_mb` 7000, část počítačů s 8 GB hlásí méně), 4 logické procesory (`min_cpus` 4) | skript i instalátor |

Ve Windows skript stáhne instalátor pro svůj procesor, spustí ho v tichém režimu a počká jen na něj, ne na ukončení appky; instalátor ověří požadavky znovu. Instalátor jde spustit i ručně; okno se po úspěchu samo zavře a appka se spustí (šablona §Instalátor pro Windows). Při selhání instalátor vyzve, ať uživatel krok a kód pošle NašíApce: `support_contact = "podpora@naseapka.cz"` v `[package.metadata.install]` (šablona v45 §Záznam o selhání instalace). Počítají se logické procesory, takže dvoujádrový procesor se čtyřmi vlákny se neohlásí (známý limit, `doc/operations.md`).

## Balíček

K balíčku ze šablony přibývá spojka, emulátor (Windows: QEMU pro svůj procesor; Ubuntu: QEMU z balíčků Alpine, `ubuntu.md` §Původ QEMU), obraz Linuxu, texty licencí všech cizích součástí včetně knihoven v Rustu (`constraints/R5`) a `THIRD_PARTY.md`. Cizí části stahuje `package/prepare.sh` v pevné verzi s ověřením SHA-256. QEMU pro Windows se nepřebírá jako hotový instalátor, ale skládá se z balíčků MSYS2 (§QEMU pro Windows). Prohlížeč v balíčku není, instaluje se do Linuxu jako doplněk (`features/app/addons.md`, `addons/R1`). Obrazy Linuxu (`x86_64` a `aarch64`) vyrobí z balíčků Debianu `package/prebuild.sh` (šablona §Soubory sestavené na Linuxu), `prepare.sh` přibalí ten pro procesor balíčku: Windows na ARM a Mac `aarch64`, ostatní `x86_64`. Na Windows na ARM běží QEMU pro `aarch64` v softwarovém režimu jako na x86-64. Kde a kdy se balíčky staví, určuje šablona (§CI); na GitHubu ve veřejném repozitáři appky (`constraints/R1`).

`LICENSE` obsahuje úplné znění GPL-3.0 a appka je pod GPL-3.0-or-later (`constraints/R2`); výchozí licence NašíApky ze šablony se nahradí. Totéž uvádí `license = "GPL-3.0-or-later"` v `Cargo.toml` a `LICENSE` je i v instalačním balíčku (`platform/R2`).

Knihovny přeložené do programů appky musí mít licenci slučitelnou s GPL-3.0-or-later (např. MIT, Apache-2.0, BSD, ISC, MPL-2.0, LGPL, GPL-3.0); nesmí být pod licencí, která s GPL-3.0 slučitelná není (např. GPL-2.0-only, proprietární). Hlídá to automatická kontrola licencí v CI (např. `cargo deny`) podle výslovného seznamu povolených licencí. Samostatné programy (QEMU, programy v obrazu Linuxu) smí být v balíčku vedle (`constraints/R5`).

## Velikost balíčků (`platform/R17`, `platform/R20`)

Balíčky jsou co nejmenší. Hlídá se obsah, růst a pevný limit.

**Limit.** Žádný balíček ke stažení ve vydání (instalátor i zip pro Windows pro oba procesory, `.dmg`, `.tar.xz`) nesmí mít víc než 250 000 000 bajtů (`platform/R20`). `scripts/check_package_size.py` to kontroluje spolu s růstem; překročení limitu nejde schválit záznamem v `package/size-approvals.yaml`, kontrola vždy selže a vypíše velikost balíčku a limit.

**Obsah.** Do balíčku jde jen to, co appka potřebuje k funkcím z požadavků. Cizí programy se nepřebírají celé podle archivu, ale podle výslovného seznamu ponechaných nebo vynechaných souborů v `package/`:

- **QEMU:** jen programy, načítané knihovny, firmware a moduly, které potřebuje spouštěná konfigurace (§QEMU pro Windows, `ubuntu.md` §Původ QEMU); platí i pro firmware ve Windows.
- **Obraz Linuxu:** bez dokumentace, manuálových stránek, mezipaměti balíčků (`/var/cache/apt`) a balíčků, které nepotřebuje žádná položka seznamu z `features/sandbox/linux.md` §Obraz ani appka. Databáze `dpkg` a seznamy repozitáře zůstávají úplné, aby fungovalo `install_package` a doplňky.
- **Programy appky:** bez ladicích symbolů (šablona).

Nikdy se nevynechají texty licencí a `THIRD_PARTY.md` (`constraints/R5`), součásti izolace ani nic, co je potřeba k první práci agenta; to se ani nestahuje dodatečně. Samotné programové soubory cizích součástí se neupravují. Po každém zmenšení musí projít automatické testy včetně emulátoru, izolace, doplňků (`features/app/addons.md`) a `tools.yaml`.

**Komprese.** Způsob uložení obrazu Linuxu se volí podle velikosti hotového balíčku, ne samotného obrazu. Instalace ani start Linuxu se tím nesmí znatelně prodloužit (`sandbox/R9`); doba obojího se změří před změnou a po ní. Kompresi balíčků určuje šablona. Ukáže-li měření, že by jiná výrazně pomohla, implementátor to s čísly nahlásí editorovi specifikace.

**Hlídání růstu.** `scripts/check_package_size.py` změří každý balíček (instalátor i zip pro Windows pro oba procesory, `.dmg`, `.tar.xz`) a porovná ho se stejným balíčkem posledního zveřejněného vydání, které není předběžné (kandidáti `v<verze>-rc.<n>` se nepočítají), podle jeho `release.json` s ověřeným podpisem. První vydání a nový druh balíčku se neporovnávají. Nejde-li předchozí popis získat nebo ověřit, kontrola selže.

- Naroste-li balíček o více než 10 %, kontrola selže a vypíše obě velikosti a největší přírůstky souborů, jde-li je zjistit. Projde jen se záznamem v `package/size-approvals.yaml`: verze, balíček, nejvyšší schválená velikost v bajtech a důvod. Záznam přidává jen člověk z NašíApky, platí pro jedinou verzi a agent ho nevytváří.
- Kontrola běží v `release.yml` nad balíčky všech systémů před vytvořením konceptu. Jde spustit i předem nad hotovými balíčky, `make check-size`; je to krok seznamu před vydáním, aby se růst nezjistil až po vytvoření tagu.

**Zveřejnění velikosti.** Popis vydání na GitHubu má tabulku s velikostí každého balíčku v MB, vyrobenou z `release.json` (1 MB = 1 000 000 bajtů). Návod ke stažení velikosti balíčků neuvádí (`platform/R17`).

## QEMU pro Windows (`platform/R6`, `constraints/R5`)

QEMU pro Windows se bere z binárních balíčků MSYS2: pro x86-64 z prostředí `ucrt64` (`mingw-w64-ucrt-x86_64-qemu`), pro Windows na ARM z `clangarm64` (`mingw-w64-clang-aarch64-qemu`). Hotové instalátory QEMU třetích stran (např. sestavení S. Weila) se nepoužívají, protože nezaznamenávají verze přibalených knihoven a jejich zdroje nejde přesně určit.

Soubor zámku `package/qemu-msys2.lock` vyjmenuje pro každý procesor balíček QEMU a všechny balíčky, ze kterých pocházejí přibalené knihovny DLL: jméno, přesnou verzi včetně revize balíčku a SHA-256 balíčku. Zámek vzniká z uzávěru závislostí balíčku QEMU a mění se jen vědomě (§Obnova zámků balíčků). `prepare.sh` stáhne balíčky v zamčených verzích z `https://repo.msys2.org/` s ověřením SHA-256, rozbalí je a přibalí `qemu-system-x86_64.exe` (na ARM `qemu-system-aarch64.exe`), `qemu-img.exe` a jen ty DLL, které tyto programy skutečně načítají (zjištěno z tabulek importů, ne ručně). Přibalená DLL, která nepochází z žádného zamčeného balíčku, sestavení zastaví. Překlad QEMU ze zdrojů se nedělá.

## Zdrojové kódy GPL (`platform/R6`)

`THIRD_PARTY.md` v balíčku vyjmenuje všechny přibalené programy pod GPL, LGPL a podobnými licencemi s povinností poskytnout zdrojový kód: QEMU pro každý procesor a každý balíček MSYS2 ze zámku, ze kterého je přibalená knihovna (§QEMU pro Windows), v balíčku pro Ubuntu každý balíček Alpine ze zámku `qemu-alpine.lock` s takovou licencí (`ubuntu.md` §Původ QEMU), každý balíček Debianu v obrazu Linuxu s takovou licencí. U každého verzi, licenci, původ (repozitář MSYS2, Alpine nebo Debian) a adresu archivu se zdroji. Dále uvede `uv` s verzí ze zámku `package/uv.lock`, licencí MIT OR Apache-2.0 a adresou vydání; v balíčku je znění obou licencí. Seznam vzniká z téhož seznamu balíčků a verzí, ze kterého `prebuild.sh` staví obraz, ze zámků `qemu-msys2.lock` a `qemu-alpine.lock` a z verzí v `prepare.sh`, ručně se nepíše.

Archiv zdrojů tvoří tři soubory podle původu, protože GitHub Releases přijme soubor jen menší než 2 GiB:

| Soubor | Obsah |
|---|---|
| `sources-debian-<verze>.tar` | balíčky obrazu Linuxu |
| `sources-alpine-<verze>.tar` | QEMU pro Ubuntu |
| `sources-msys2-<verze>.tar` | QEMU pro Windows |

Doplňky appka nešíří: uživatelův Linux je stahuje přímo z repozitáře Debianu, který zdroje poskytuje sám, proto v archivu nejsou.

Zdroj, který používá víc balíčků nebo procesorů, je v souboru jen jednou. Každý soubor jde použít samostatně: obsahuje i svůj seznam položek a postup sestavení. Archiv obsahuje pro každou položku úplný zdrojový kód přesně té verze, úpravy (u Debianu zdrojový balíček téže verze: `.dsc`, původní archiv a záplaty Debianu ze `snapshot.debian.org`; u Alpine, u QEMU pro Ubuntu, `APKBUILD` a záplaty; u balíčků MSYS2 zdrojový balíček téže verze a revize z `https://repo.msys2.org/mingw/sources/` s `PKGBUILD` a záplatami) a postup sestavení. Vyrábí ho `package/release-files.sh` jako další soubory vydání (šablona §Další soubory vydání) a zveřejní se na veřejné adrese vedle balíčků. V `[package.metadata.release]` jsou všechny tři v `required_files` (`sources-debian-{version}.tar`, `sources-alpine-{version}.tar`, `sources-msys2-{version}.tar`). Vydání se nevytvoří, chybí-li v archivu kterákoli položka seznamu, nepodaří-li se stáhnout zdroj nebo má-li některý soubor 2 GiB a víc; kontrola porovná všechny tři soubory dohromady se seznamem. Přeroste-li soubor tuto mez, nahlásí to implementátor editorovi specifikace. Archiv každé vydané verze zůstává na adrese nejméně 3 roky od posledního vydání této verze appky; vydání ho nemaže.

## Obnova zámků balíčků (`platform/R6`)

Alpine ze svého repozitáře starší verze balíčků maže, MSYS2 to nezaručuje. Obraz Linuxu se staví ze snímku `snapshot.debian.org` k zamčenému datu, který starší verze drží; zámek obrazu `package/image-debian.lock` obsahuje vydání Debianu, čas snímku a pro každý balíček a procesor jméno, verzi a SHA-256. Zamčená verze proto po čase nemusí jít stáhnout. To se přijímá: zámek zajišťuje, že vydání obsahuje přesně známé soubory, ne že starý commit půjde kdykoli znovu sestavit. Hotová vydání se znovu nestaví, jejich balíčky i zdroje zůstávají na adrese vydání. Zamčené balíčky se k vydání ani jinam neukládají.

- Chybí-li zamčený balíček v repozitáři, sestavení skončí chybou, která ho vyjmenuje a uvede příkaz na obnovu. Samo novější verzi nikdy nevezme.
- Zámky obnoví jeden příkaz, `make update-locks`: posune snímek Debianu na aktuální čas v témže vydání, zjistí aktuální verze v témže vydání Alpine (QEMU pro Ubuntu) a v MSYS2, zapíše verze a SHA-256 a vypíše změny. Pravost ověří podpisem repozitáře (Debian, Alpine) nebo balíčku (MSYS2), ne jen součtem staženého souboru. Na jiné vydání Debianu ani Alpine nepřejde, to je samostatná vědomá změna.
- `package/uv.lock` drží verzi `uv` a pro každý procesor adresu archivu z vydání `astral-sh/uv` a jeho SHA-256 (`features/sandbox/linux.md` §Obraz). Chybí-li archiv nebo nesedí součet, sestavení skončí chybou. `make update-locks` ho posune na poslední vydání `uv` (ne předběžné) a pravost ověří atestací vydání (`gh attestation verify --repo astral-sh/uv`), ne jen součtem z téhož vydání.
- Obnovený zámek se ukládá do repozitáře jako každá změna a smí do vydání až po automatických testech včetně testů emulátoru a izolace.
- Postup je v `doc/operations.md`; obnova zámků je krok před každým vydáním, takže vydání nese i bezpečnostní opravy balíčků.

## Aktualizace (`platform/R4`, `platform/R5`)

Aktualizace čte podepsaný popis vydání z `UPDATE_URL` (šablona). Na všech systémech ji provede šablona (na Macu v36, `macos.md`).

Nad rámec šablony: před změnou souborů proběhne `runtime.md` §Ukončení, Před aktualizací a odinstalací (`platform/R19`), včetně potvrzení běžících příkazů na pozadí. Obsahuje-li nová verze jiný obraz Linuxu, při dalším startu Linuxu se vymění systémová část a doplňky se doinstalují (`features/sandbox/linux.md` §Výměna systémové části, `sandbox/R16`). Po spuštění nové verze se propojení agentů obnoví. Soubory `settings.yaml`, `projects.yaml`, `state.yaml` a datový disk nesou verzi formátu. Převody formátu mezi verzemi se nepíší, protože produkční verze zatím venku není (`release/FACTS.md`): najde-li nová verze starší nebo neznámý formát, nad těmito daty se nespustí, ukáže to v okně a nabídne „Začít znovu“, které data appky přesune do zálohy (`backup-<čas>` vedle nich, nic nemaže) a začne čistě. Složky projektů v kořenovém adresáři se nemění. Běží-li při startu nové verze jádro starší verze (např. ze spuštění po přihlášení), nová verze ho ukončí stejným postupem jako `runtime.md` §Ukončení, Před aktualizací a odinstalací, tedy s potvrzením běžících příkazů na pozadí; odmítne-li to uživatel, nová verze se nespustí. „Začít znovu“ ho ukončí stejně, teprve potom přesune data. Při shodném formátu nastavení, výjimky, propojení, domovy, tajemství a volba z úvodní obrazovky (`ui/R11`) aktualizaci přežijí (`platform/R5`).

## Odinstalace (`platform/R13`)

Ve Windows odinstalátor šablony, na Macu a Ubuntu tlačítko v nastavení (`macos.md`, `ubuntu.md`). Před mazáním souborů proběhne `runtime.md` §Ukončení, Před aktualizací a odinstalací (`platform/R19`); odinstalátor ve Windows ho vyvolá spuštěním `--quit` (šablona §Instalátor pro Windows). Úklid appky (`cleanup::run`) nad rámec šablony provede **vždy**, bez ohledu na volbu „Smazat i moje data a nastavení“:

- smaže všechny položky appky v úložišti pověření: připojení GitHubu, tajemství projektů a ostatní hesla. Hledá je podle společné předpony názvu, ne podle `state.yaml`, aby nezbyly ani při poškozeném stavu; na Macu smaže i `vault.bin` (`macos.md` §Tajemství);
- ukončí procesy spuštěné přesně z kopie spojky pro Codex (i z přejmenované staré) a kopii smaže;
- smaže záznamy o činnosti, celou složku `logs/` a nepřevzatý záznam o selhání instalace `install-failure.txt` v cache (`features/app/logging.md`, `logging/R1`), jako poslední a po konci všech procesů appky, aby nevznikly znovu;
- smaže izolaci emulátoru (ve Windows profil AppContaineru);
- v `state.yaml`, pokud zůstává, vymaže `github_account` a `autostart_initialized` (nová instalace tak spouštění po přihlášení zase zapne). Poškozený nebo chybějící soubor úklidu nebrání.

Nastavení, disky Linuxu a domovy se mažou jen s volbou, u které je vidět jejich velikost. Složky projektů ani repozitáře na GitHubu se nemažou nikdy. Po nové instalaci se zachovanými daty fungují domovy, výjimky i nastavení; agenta, GitHub a tajemství uživatel zadá znovu.

Nastavení agentů appka nemění (`mcp/R2`). Odinstalace proto na konci připomene, že propojení v Claude (rozšíření BoxMyBot) a Codexu (část `mcp_servers` v `config.toml`) si uživatel odebere sám; postup je i v návodu ke stažení.

## Podpis a potvrzení původu (`platform/R3`, `platform/R7`, `non-goals/R3`)

- **Podpis:** balíčky pro Windows, Mac i Linux se vydávají nepodepsané pro všechny uživatele, systém u nich neukáže ověřeného vydavatele. Vydání nepotřebuje podpisový certifikát a nečeká na žádnou podepisovací službu. Verze pro Mac má jen místní technický podpis, bez kterého by se nespustila (`macos.md`), bez účtu Applu a bez ověření Applem.
- **Potvrzení původu:** ke každému balíčku na všech systémech (instalátor i zip pro Windows, `.dmg`, `.tar.xz`) vznikne při vydání na GitHubu potvrzení (artifact attestation), že vznikl z veřejného zdrojového kódu v repozitáři appky. Bez něj se vydání nezveřejní. Ověří se příkazem `gh attestation verify <soubor> --repo <vlastník>/<repo>`; příkaz je v návodu ke stažení. Potvrzení vytváří `release.yml` šablony (šablona §Cesty vydání).
- **Pravost staženého balíčku** ověřuje instalační skript i aktualizace podpisem popisu vydání (§Instalace příkazem); potvrzení původu ho nenahrazuje.

Soubor stažený příkazem nemá značku stažení z internetu, takže se varování systému neočekává; protože jsou balíčky nepodepsané, může se přesto objevit. Návod ke stažení proto obsahuje krátký postup pro varování (ve Windows „Další informace“ → „Přesto spustit“) a postup pro počítač, kde systém appku zablokuje úplně (ve Windows Smart App Control).

## Antivirus (`platform/R9`, `platform/R10`)

Pravděpodobná příčina je antivirus, když systém spuštění součásti odmítne jako škodlivé nebo zakázané, nebo nainstalovaná součást chybí či se liší. Okno pak řekne, co se nespustilo, a nabídne Zkopírovat text pro AI: součást, antivirus hlášený systémem, umístění appky, verzi appky, adresu vydání na GitHubu a SHA-256 zablokovaného souboru podle `release.json` (§Otisky). Text žádá AI o postup, jak nejdřív ověřit, že soubor na disku má tento zveřejněný otisk, teprve pak povolit v antiviru právě složku BoxMyBot, a jak výrobci antiviru nahlásit planý poplach; výslovně nechce antivirus vypnout (`platform/R10`). Obecná verze je v návodu ke stažení. Kontrola s vestavěnou ochranou systému ve výchozím nastavení (ve Windows Defender) je povinný bod seznamu před vydáním.

## Otisky a kontrola u Microsoftu (`platform/R15`)

Každé vydání uvádí SHA-256 každého souboru, který se instaluje do počítače: v podepsaném `release.json` (nad rámec balíčků šablony seznam `installed_files` po balíčcích: relativní cesta v instalaci a SHA-256, vytvořený při `make dist` z obsahu balíčku) a v popisu vydání na GitHubu jako tabulka. Appka z něj bere otisk do textu pro AI (§Antivirus).

Před zveřejněním vydání se balíčky pro Windows (instalátor a programy z instalace) odešlou Microsoftu ke kontrole formulářem pro vývojáře softwaru v Microsoft Security Intelligence jako software bez škodlivého kódu. Odesílají se přesně soubory vydání (shodné SHA-256): `release.yml` nechá kompletní vydání jako koncept (`publish = "manual"`, §Veřejná adresa) a člověk podle seznamu před vydáním (šablona §Cesty vydání, `doc/development.md`):

1. stáhne soubory konceptu a ověří potvrzení původu;
2. odešle balíčky pro Windows Microsoftu a číslo podání zapíše do popisu konceptu;
3. koncept zveřejní jako nejnovější vydání.

Soubory konceptu se nemění. Má-li se změnit obsah, koncept se smaže, vydá se nová verze a ke kontrole se odešlou její soubory. Zda jde odesílání zautomatizovat, ověří implementátor.

## Návod ke stažení

Obsah: instalační příkaz pro každý systém a jak otevřít terminál, k čemu appka je, požadavky na počítač a jak je zjistit, postup při varování a blokaci a příkaz na ověření původu balíčku (§Podpis a potvrzení původu), obecný text pro AI k antiviru včetně ověření otisku (§Antivirus), na Linuxu, že se appka ověřuje jen na Ubuntu 26.04 LTS a uživatel má dát NašíApce vědět, když ji chce provozovat na jiném systému nebo chce pomoct s jejím ověřením (`platform/R1`), upozornění, že Windows 10 se podporují jen se zapnutými rozšířenými bezpečnostními aktualizacemi (ESU) a nejdéle do 12. 10. 2027, s odkazem na postup Microsoftu (`platform/R1`), dávat do projektu kopie, ne jediné originály, a ukládat práci do verzí (`projects/R18`), hranice odpovědnosti (`constraints/R4`). Je v `README.md` veřejného repozitáře appky, na který odkazuje i stránka vydání (§Veřejná adresa). Kotvy a odkazy na začátku určuje `website.md`.

## Ruční kontrola před vydáním (`platform/R9`, `constraints/R6`, `success-criteria/R6`)

Na čisté instalaci každého podporovaného systému pod běžným uživatelem s vestavěnou ochranou ve výchozím nastavení: Windows 10 a 11 na x86-64, Windows 11 na ARM, Mac s macOS 15 a nejnovějším, Ubuntu 26.04 LTS (`platform/R2`). Instalace příkazem, úvodní obrazovka, propojení, první příkaz, snímek stránky, diagnostika, aktualizace z předchozí verze, odinstalace; na Windows 11 se zapnutým Smart App Control, zda nezablokuje nepodepsaný instalátor, appku nebo QEMU (`platform/R3`, `platform/R7`); měření paměti podle `platform/R8` a zátěže v klidu podle `platform/R16` (`runtime.md` §Zátěž v klidu). Appka je hotová, až když na každém systému projde diagnostika (`ui/R5`), automatické testy a přípravu podle `success-criteria/R4` zvládnou 3 lidé, kteří appku neznají (`constraints/R6`). Školení se nespustí, dokud appka neprojde na všech systémech (`success-criteria/R6`).

## Akceptační kritéria

1. Instalace příkazem a spuštění bez práv správce na čisté instalaci každého systému z §Ruční kontrola (`platform/R2`).
2. Příkaz na počítači, který nesplňuje požadavky, je vyjmenuje před stažením appky (`platform/R11`). Na Linuxu jiném než Ubuntu 26.04 jen vypíše upozornění a bez dotazu instaluje dál, i bez terminálu.
3. Skript ani aktualizace nespustí balíček s chybným podpisem popisu, jiným součtem nebo velikostí; ověřuje automatický test (`platform/R14`).
4. Po instalaci nové verze se stejným formátem dat přes starou nastavení, výjimky, propojení, domovy, tajemství a volba z úvodní obrazovky zůstanou (`platform/R5`). Po vydání nové verze stačí uživateli jedno potvrzení (`platform/R4`). Se starším formátem dat se nová verze nad nimi nespustí a „Začít znovu“ je přesune stranou a začne čistě. Běží-li při startu nové verze jádro starší verze, nová verze ho ukončí s potvrzením běžících příkazů na pozadí; odmítne-li to uživatel, nová verze se nespustí a staré jádro běží dál. „Začít znovu“ přesune data až po ukončení starého jádra (`platform/R5`, `platform/R19`).
5. Na počítači s 8 GB a 4 jádry platí limity paměti z `runtime.md` §Co ověřit prototypem jako první, bod 4: v klidu, při běžné práci, při příkazu, který vyčerpá paměť Linuxu, a při snímku stránky (`platform/R8`).
6. Aktualizace i odinstalace projdou při běžícím Linuxu, příkazu na pozadí, snímku stránky a připojeném agentovi; ve chvíli změny souborů neběží žádný proces appky, emulátoru ani prohlížeče (test sleduje procesy a první změnu souboru), agent během ní dostane `app_updating` a příkaz na pozadí se ukončí až po potvrzení (`platform/R4`, `platform/R19`).
7. Po odinstalaci, s volbou i bez ní, není v úložišti pověření žádná položka appky, neběží žádný její proces včetně spojky pro Codex a neexistuje její spouštění po přihlášení ani složka záznamů (`platform/R13`).
8. Odinstalace bez smazání dat a nová instalace zachovají nastavení a domovy; se smazáním dat nezůstane nic v adresářích appky. Složky projektů jsou v obou případech beze změny (`platform/R13`).
9. Smazaný soubor emulátoru vede k hlášce s textem pro AI, ne k obecné chybě (`platform/R10`).
10. Vydání, kde chybí některý ze tří souborů se zdroji, zdroj některé položky z `THIRD_PARTY.md` nebo má soubor 2 GiB a víc, neprojde; ověřuje automatický test nad skriptem vydání (`platform/R6`).
11. Sestavení se zamčeným balíčkem, který v repozitáři už není, skončí chybou se jménem balíčku a příkazem na obnovu zámků a nepoužije jinou verzi (`platform/R6`).
12. Balíčky pro všechny tři systémy jde vydat bez podpisového certifikátu a `gh attestation verify` projde u každého z nich (`platform/R3`).
13. V appce, instalaci, `README.md`, `doc/boxmybot/` ani v adresách repozitáře se nevyskytuje jméno MCP Buddy ani `mcp-buddy`; ověřuje automatický test nad texty a názvy souborů balíčku (`constraints/R7`).
14. `scripts/measure_idle.py` projde na každém systému z §Ruční kontrola: bez Linuxu nejvýš 1 %, s nečinným Linuxem nejvýš 3 % výkonu jednoho jádra, s otevřeným i skrytým oknem; bez výsledku ze všech systémů se verze nevydá (`platform/R16`).
15. Vydání s balíčkem větším než 250 000 000 bajtů nevznikne ani jako koncept, i se záznamem ve `size-approvals.yaml` (`platform/R20`). Vydání, jehož některý balíček je o více než 10 % větší než v předchozím vydání, bez záznamu ve `size-approvals.yaml` pro tuto verzi nevznikne ani jako koncept; se záznamem projde. Velikost všech balíčků je v popisu vydání. Ověřuje automatický test nad `check_package_size.py` (`platform/R17`).
16. Automatický test nad obsahem balíčku najde jen soubory povolené seznamy v `package/`; nejsou v něm ladicí symboly, manuálové stránky, mezipaměť balíčků ani dočasné soubory ze sestavení. Bez připojení k internetu projde po instalaci první start Linuxu, příkaz a snímek místní stránky (`platform/R17`).
17. Na systému v každém z osmi jazyků (a s jazykem `ja` anglicky) instalační skript, instalátor i odinstalátor ukážou texty jen v daném jazyce, i při nesplněném požadavku a při selhání; `install.sh` a překlad instalátoru ověří automatické testy šablony (`test_install_script.py`, `test_windows_installer.py`), `install.ps1` a instalátor na Windows v náhradním a jednom dalším jazyce ruční kontrola před vydáním (`platform/R18`).
