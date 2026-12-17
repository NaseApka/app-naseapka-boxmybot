# Mac

Na Macu má appka stejné funkce i bezpečnostní pravidla jako ve Windows (`platform/R1`). Ostatní soubory specifikace platí pro oba systémy; kde popisují prostředek Windows, platí na Macu náhrada odsud. „Emulátor“ v nich na Macu znamená virtuální počítač (`sandbox/R1`).

Instalační skript a odinstalaci tlačítkem v Nastavení dává šablona (v24), ikonu s během na pozadí (v34), MCP server se spojkou (v35) a aktualizaci (v36). Na Macu je šablona zatím neověřila; zkoušky dělá člověk spolu s prototypem níže. Vlastní náhrada schopností šablony nevzniká.

## Náhrady

| Windows | Mac |
|---|---|
| QEMU v AppContaineru | Virtualization.framework (§Virtuální počítač) |
| objekt Job | virtuální počítač patří procesu jádra a končí s ním; Chromium skončí po zavření své ovládací roury |
| pojmenovaná roura s právy uživatele | místní spojení ze šablony přístupné jen přihlášenému uživateli, ne síťový port (`mcp/R5`) |
| Správce pověření | Klíčenka (`mcp/R18`, `projects/R9`); stejná předpona názvů i limity hodnot |
| koš Windows | koš macOS (`projects/R8`) |
| oznamovací oblast | horní lišta (`ui/R6`); ikony stavů čitelné na světlé i tmavé liště. Kliknutí na ikonu otevře menu, okno otevírá položka Otevřít. Jádro nemá ikonu v Docku (`LSUIElement` v `installer/Info.plist`), okno ji má, dokud je otevřené; Cmd+Q zavře jen okno (šablona v34) |
| `src/win32/` | `src/macos/` podle šablony §Volání systému s `unsafe` |
| `%USERPROFILE%` | `~`; nastavení Codexu `~/.codex/config.toml` |
| kontrola Defenderem | ochrana systému ve výchozím nastavení (`platform/R9`) |

Nastavení, data i místní data leží na Macu v jednom adresáři; názvy souborů v `entities.md` se proto nesmějí opakovat.

## Virtuální počítač (`sandbox/R1`, `sandbox/R7`)

- Spouští ho jádro přes Virtualization.framework, bez práv správce a bez instalace čehokoli. Hlavní binárka k tomu má oprávnění `com.apple.security.virtualization` v `installer/entitlements/` (šablona §macOS); spojka žádné nemá.
- Konfigurace obsahuje jen: jádro Linuxu a disky, paměť a procesory podle stejných pravidel, konzolové zařízení s porty, zdroj náhodnosti. **Nikdy** síťovou kartu, `vsock`, sdílení složek, schránku, zvuk, grafiku ani Rosettu. Jádro to ověří nad hotovou konfigurací před každým startem, jinak Linux nespustí. Nejde-li virtualizace použít, uživatel i agent dostanou důvod; náhradní režim ani QEMU na Macu nejsou.
- Spojení je stejné jako ve Windows (`runtime.md` §Spojení jádra s Linuxem): jedno zařízení virtio konzole se stejným počtem a číslováním portů, jen místo rour Windows jsou roury procesu jádra. Soubory projektů jdou dál jen přes SFTP jádra, protože sdílení složek z macOS neumí hlídat chráněné cesty a odkazy.
- `fw_cfg` na Macu není. Klíče SSH pošle jádro jako první zprávu řídicím portem, dřív než init spustí `sshd`. Na příkazovou řádku Linuxu ani na disk se nepíšou.
- Disky jsou řídké soubory `data.img` a `swap.img` se stejnými limity a životem jako qcow2 ve Windows. Nevrací-li virtualizace smazané místo, je to známý limit pro `doc/operations.md`.
- Obraz má stejný obsah pro `aarch64`, ze stejného seznamu balíčků a skriptů. Vzniká na Linuxu spolu s obrazem pro Windows (`features/app/distribution.md` §Balíček).

## Soubory projektu

Platí `features/projects/files.md` s těmito rozdíly:

- **Porovnání názvů** (`projects/R13`, `projects/R16`) nerozlišuje velikost písmen, i když je svazek rozlišuje, ani různý zápis téhož znaku v Unicode (složený a rozložený). Název, který by se s chráněným shodoval až po vypuštění neviditelných znaků, se odmítne také.
- Odmítne se cesta s částí `..namedfork` (jiný přístup k témuž souboru). Pravidlo o názvech neplatných ve Windows, krátkých názvech 8.3 a junction se na Macu nepoužije.
- **Práva:** nový soubor není na Macu spustitelný a přepsání zachová jeho dosavadní práva. Linux dál ukazuje 755 a `chmod` nic nezmění, takže agent z vlastního souboru neudělá program spustitelný dvojklikem.
- **Souhlas systému:** kořenový adresář na ploše, v Dokumentech, ve Stažených, na iCloudu nebo na vnějším disku vyvolá dotaz macOS. Okno na něj předem upozorní. Odmítnutí je chyba kořenového adresáře s návodem, kde přístup povolit. Výchozí `~/BoxMyBot` dotaz nevyvolá.

## Okno a chování

- Kořenový adresář předvyplněný `~/BoxMyBot`; pravidla pro nevhodné složky jsou stejná (celý disk, `/Users`, domovská složka, `~/Library`).
- Spouštění po přihlášení zapne jádro jednou při prvním startu, stejně jako ve Windows (`ui/R8`); je to soubor v `~/Library/LaunchAgents/` ze šablony (v34) a přepínač v nastavení appky ho zakládá a maže. Zákaz v Nastavení systému appka nevidí a přepínač ho neukáže (známý limit šablony, do `limitations.md`).
- O povolení upozornění požádá appka při prvním startu jádra (šablona v34). Bez povolení zůstává změna ikony a okno.
- Otevření už běžící appky z Finderu nebo Launchpadu otevře okno nebo mu dá fokus (šablona v34).
- Program, který drží stálý port (`network/R1`), se zjišťuje jen mezi procesy téhož uživatele, jinak se název vynechá.
- Povolená adresa v místní síti (`features/network/domains.md`) vyvolá jednou dotaz macOS na přístup k místní síti. Zpřístupněné servery ho ani dotaz firewallu nevyvolají (`network/R13`).
- V textech okna je systém, na kterém appka běží: místo „ve Windows“ „na Macu“, místo názvů Windows názvy z tabulky výš.

## Balíček a instalace (`platform/R2`, `platform/R3`, `platform/R6`)

- Balíček ze šablony pro `aarch64`, v `Makefile` `MACOS := 1` a `MACOS_MIN := 15.0`. Obsahuje spojku (v `Makefile` `EXTRA_BINS_MACOS`), obraz Linuxu a licence v `Resources/` a Chromium pro `aarch64` v `Helpers/`, jen s oprávněními, bez kterých se podepsané nespustí. QEMU v něm není, takže se neuvádí ani v `THIRD_PARTY.md`.
- Podpis je jen místní (ad hoc), bez účtu Applu a bez notarizace, včetně všech přibalených programů (`platform/R3`, `non-goals/R3`); balíček má potvrzení původu od GitHubu (`features/app/distribution.md` §Podpis a potvrzení původu). Spustitelné soubory jsou kryté podpisem a nikdy se nemění na místě.
- **Instalace příkazem** (`features/app/distribution.md` §Instalace příkazem) rozbalí `boxmybot.app` do `~/Applications` (složku případně založí), bez hesla správce, a appku spustí. Soubor stažený `curl` nemá karanténní značku, takže se dotaz systému na appku z internetu neočekává (`platform/R7`).
- Appka se spouští jen ze složky Aplikace, systémové, nebo v domově uživatele. Spuštěná z `.dmg`, z dočasné cesty macOS nebo z vnějšího disku ukáže hlášku a skončí (šablona v36); text hlášky appka mění na výzvu nainstalovat ji příkazem z návodu. Spouštění po přihlášení by jinak ukazovalo na místo, které zmizí.
- **Požadavky na počítač** (`platform/R11`): skript ověří procesor Apple, macOS 15, paměť, procesory a dostupnost virtualizace dřív, než appku stáhne. Při spuštění appka ověří dostupnost virtualizace znovu; bez ní Linux nespustí a řekne proč.
- **Nová verze** (`platform/R4`, `platform/R5`): aktualizace ze šablony (v36) stáhne `.dmg`, ověří ho, zkontroluje podpis nové appky, vymění ji a spustí; když výměna nebo spuštění selže, vrátí předchozí verzi a okno ukáže chybu. Pád nové verze až po spuštění se nepozná (známý limit šablony, do `limitations.md`). Data a propojení zůstanou. Znovu spuštěný instalační příkaz appku také vymění.
- Návod ke stažení má pro Mac vlastní část: otevření Terminálu, instalační příkaz, jak zjistit procesor a verzi macOS (`platform/R11`), postup pro případ, že macOS appku přesto zablokuje (`platform/R7`), odinstalace.

## Propojení s agentem

Platí `features/mcp/connection.md`. Spojka je v `boxmybot.app/Contents/MacOS/` a podepisuje se s appkou (šablona v35). `.mcpb` připravený na Macu obsahuje spojku pro Mac. Kopie spojky pro Codex leží v adresáři dat appky, mimo `.app`.

## Odinstalace (`platform/R13`)

Tlačítko Odinstalovat BoxMyBot v Nastavení, jen na Macu. Dialog vyjmenuje totéž co odinstalátor ve Windows, upozorní na běžící příkazy a má nezaškrtnutou volbu smazat i data s jejich velikostí. Po potvrzení:

1. skončí MCP, Chromium a Linux;
2. provede se tentýž úklid jako ve Windows (`features/app/distribution.md` §Odinstalace): Klíčenka, kopie spojky, spouštění po přihlášení, záznamy o činnosti, s volbou i data a cache;
3. `.app` se přesune do koše a appka skončí, předtím připomene odebrání propojení v agentech.

Selže-li krok, zbytek se dokončí a okno řekne, co zbylo a kde. Návod ke stažení a text v Nastavení upozorní, že samotné přesunutí appky do koše data ani přihlašovací údaje nesmaže.

## Antivirus a diagnostika

Antivirus v textu pro AI (`platform/R10`) se zjistí ze seznamu bezpečnostních rozšíření systému; žádné nenalezené se tak i napíše. `--test` se spouští binárkou uvnitř `.app`, konzoli má běžnou.

## Co ověřit prototypem

Na celém fyzickém Macu s procesorem Apple, ne ve virtuálním; dělá to člověk. Pořadí podle rizika, dokud bod neprojde, nestaví se na něm.

1. Start Linuxu z appky podepsané aspoň místně, 31 portů konzole, trvalá spojení a střídání SSH podle `runtime.md`. Nepovolí-li virtualizace dost portů, nahlásit editorovi specifikace, `vsock` nezavádět.
2. Soubory přes `sshfs` a SFTP jádra: stejné testy a rychlost jako ve Windows, chráněné cesty i s rozloženým Unicode.
3. Obraz pro `aarch64`: všechny balíčky, `uv` a jeho verze Pythonu.
4. Paměť (`platform/R8`) včetně systémového procesu virtualizace; vracení místa na disku; čas po uspání.
5. Přibalené Chromium se svým sandboxem v appce s místním podpisem; aktualizace z `~/Applications` proběhne bez dotazu systému a macOS se po ní znovu neptá na přístup ke Klíčence ani na oprávnění. Ptá-li se, nahlásit editorovi specifikace.
8. Ikona, menu, upozornění a spouštění po přihlášení ze šablony (v34) i s přibaleným jádrem appky; spojka ze šablony (v35) s Claude a Codexem.
6. Propojení Claude a Codexu a text do pokynů projektu (`mcp/R3`, `mcp/R23`).
7. Po pádu jádra nezůstane běžet Linux ani Chromium.

## Akceptační kritéria

Platí kritéria ostatních souborů i na Macu (kromě těch o AppContaineru a SmartScreenu) a navíc:

1. Automatický test konfigurace: přidání sítě, `vsock` nebo sdílené složky start zastaví (`sandbox/R7`, `sandbox/R3`).
2. V Linuxu není jiné síťové rozhraní než loopback a nejde otevřít soubor počítače mimo projekt (`sandbox/R3`, `success-criteria/R2`).
3. Na čistém Macu s macOS 15 i nejnovějším jde appku nainstalovat příkazem a spustit pod běžným účtem bez práv správce, se zapnutou ochranou systému bez výjimek (`platform/R2`, `platform/R9`).
4. Zápis do `.git/config` selže i s jinou velikostí písmen, rozloženým Unicode a neviditelným znakem (`projects/R16`).
5. Po odinstalaci z nastavení nezůstane v Klíčence žádná položka appky, neběží její proces a po přihlášení se nespustí; bez zaškrtnuté volby data zůstanou, složky projektů vždy (`platform/R13`).
6. Agent jiného účtu Macu ani proces z Linuxu se k appce nepřipojí (`mcp/R5`).
