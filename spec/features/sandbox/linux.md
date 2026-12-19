# Izolovaný Linux

Emulátor, disky a izolace níže jsou pro Windows; Mac má vlastní v `macos.md` §Virtuální počítač, Ubuntu v `ubuntu.md` §Emulátor. Ostatní platí pro všechny systémy.

## Obraz

Alpine pro `x86_64` (Windows na x86-64, Ubuntu) a `aarch64` (Windows na ARM, Mac), sestavený automaticky při buildu ze zamčených verzí balíčků a uložený jen pro čtení. Obsahuje Python, `uv`, `git`, `bash`, `sed`, `awk`, `grep`, `ripgrep`, `curl`, `jq`, `xmlstarlet`, ImageMagick s podporou HEIC, JPEG, PNG a WebP (`magick`) a `exiftool` na zmenšení, převod a otočení obrázků, `sshd`, `sshfs`, nástroje pro síťové prostory a šifrovaný swap (`sandbox/R4`). Konkrétní verze určuje build. Obsah nabídky je na všech systémech stejný (`sandbox/R1`). Pro síť obsahuje bránu `netgate`, `nftables` a rozhraní `dummy` `gate0` (`features/network/domains.md`).

**Seznam nástrojů pro agenta** (`mcp/R16`): build obrazu z téhož seznamu balíčků vyrobí `tools.yaml` s nástroji, které agent používá (příkaz, k čemu slouží, verze). Jádro z něj skládá část `instructions` serveru o předinstalovaných nástrojích, včetně zmínky, že o další balíček jde požádat `install_package`, a vrací ho v `get_environment`. Ručně se seznam nepíše, takže vždy odpovídá obrazu dané verze appky. Test ověří, že každý příkaz ze seznamu v obrazu je.

Disky: obraz (jen čtení); `data.qcow2` s domovy a doinstalovanými balíčky, roste podle potřeby, nejvýš 32 GB; `swap.qcow2` (níže). `~/tmp` je `tmpfs` v paměti Linuxu s limitem 1 GB na projekt, ne na trvalém disku; po vypnutí zmizí (`sandbox/R13`, `projects/R5`).

## Místo na disku (`sandbox/R13`)

`data.qcow2` je připojený s `discard=unmap` a souborový systém v Linuxu s `discard`, takže smazané bloky se hostiteli vracejí průběžně. Před každým řádným vypnutím Linuxu jádro ještě spustí `fstrim` na datovém disku a po vypnutí soubor zkompaktuje (`qemu-img convert` do nového souboru a výměna), pokud by to uvolnilo víc než 1 GB; dojde-li při tom místo nebo se proces přeruší, platí původní soubor. Uvolnění po smazání domova (`projects/R8`), obnově prostředí (`projects/R7`) i smazání souborů tak nastane nejpozději při dalším vypnutí.

Velikost domova každého projektu (`du` řídicím spojením) a celkovou velikost `data.qcow2` na disku počítače jádro zjišťuje při běžícím Linuxu nejvýš jednou za 5 minut, a jen když od posledního zjištění proběhlo volání nebo běžel příkaz (`platform/R16`); po vypnutí si poslední hodnoty pamatuje; detail projektu ukazuje velikost domova, hlavní okno celkovou velikost disku Linuxu s časem zjištění (`ui/R3`).

## Emulátor

QEMU (`qemu-system-x86_64`, na Windows na ARM `qemu-system-aarch64`) jen se softwarovou emulací (`sandbox/R2`), bez sítě, sdílení složek, USB, zvuku a obrazovky. Paměť podle nastavení, procesorů polovina logických jader hostitele, 1 až 4. Běží v AppContaineru bez schopností (`sandbox/R7`); přístup dostane jen ke svým souborům. Aktualizace instalační adresář vymění, proto jádro oprávnění ověří a doplní před každým spuštěním. Jádro před předáním prvního požadavku ověří, že proces v AppContaineru opravdu je; jinak ho ukončí. Spuštění bez izolace neexistuje ani jako volba.

Linux má spojení a soubory jen u projektů s platným povolením (`features/mcp/project-access.md`). Mezi nimi jsou projekty oddělené jen uživateli a síťovými prostory Linuxu; root v Linuxu by viděl povolené projekty a domovy všech projektů v Linuxu, i nepovolených, ale nic dalšího na počítači. Je to přijatý známý limit (`sandbox/R8`) a patří do `doc/operations.md`.

## Životní cyklus

`stopped → starting → running → stopping`, navíc `failed` s důvodem.

- **Start:** první volání nástroje agentem nebo akce uživatele, která Linux potřebuje (`sandbox/R9`). Souběžné požadavky sdílejí jeden start. Pevný limit doby startu není (`sandbox/R10`), limit z prototypu se nepřebírá: první start může zdržet antivirus. Volání, které Linux potřebuje, na start čeká nejvýš 30 s a po naběhnutí se rovnou provede; jinak vrátí `linux_starting` (`features/mcp/interface.md`). Dokud emulátor běží a nic nehlásí chybu, stav zůstává `starting` a uživatel může start ukončit z ikony. Selháním je konec procesu, pád jádra Linuxu nebo chyba hlášená init skriptem. Další požadavek po selhání zkusí start znovu.
- **Vypnutí:** po 30 minutách bez volání nástroje, když neběží příkaz ani akce appky; příkaz na pozadí vypnutí brání (`sandbox/R11`). Dále ručně z ikony. Nejdřív řádně, po 20 s násilně. Při ukončení appky, odhlášení a aktualizaci platí kratší limit z `runtime.md` §Ukončení; souborový systém to musí přežít.
- **Neočekávaný konec:** rozpracovaná volání skončí chybou „Linux se neočekávaně ukončil“, další požadavek ho spustí.
- **Neodpovídá:** pozná a ohlásí `features/app/logging.md` §Pád a nefunkční části (`logging/R5`); stav zůstává `running` a Linux se sám neukončí.
- Čas v Linuxu se po uspání počítače srovná s hostitelem.

## Nedostatek paměti (`sandbox/R12`, `platform/R8`)

Swap je při každém startu nový soubor do 2 GB. Šifruje ho Linux (dm-crypt, náhodný klíč jen v jeho paměti). Po vypnutí se smaže; zbylý po pádu se smaže při startu jádra. Příkaz ukončený pro nedostatek paměti vrátí srozumitelnou chybu s radou zvýšit paměť v nastavení. Dojde-li místo na disku počítače, platí totéž.

## Systémové balíčky (`sandbox/R5`)

`install_package` přijme jméno balíčku Alpine (`[a-z0-9][a-z0-9+_.-]*`, žádné volby ani adresy) a nainstaluje ho řídicím spojením z oficiálního repozitáře verze obrazu. Balíček je společný všem projektům a zapíše se do `installed_packages`. Nainstalovaný se hlásí jako úspěch. Po výměně obrazu se balíčky nainstalují znovu; co nejde, zkusí se při dalším startu a agent se to dozví z `get_environment`.

## Python (`sandbox/R6`)

Verze a prostředí spravuje `uv` v domově projektu bez roota. Domluvené prostředí je `~/venv`, jeho `bin` je první v `PATH`. Verze se stahují z výchozího zdroje `uv` mimo GitHub (`features/network/domains.md`).

## Akceptační kritéria

1. Proces QEMU nemá přístup k síti ani k souboru v profilu uživatele a ke kořenové složce; ověřuje test spuštěný ve stejném AppContaineru (`sandbox/R7`).
2. Nejde-li AppContainer vytvořit, emulátor neběží a okno i agent dostanou důvod (`sandbox/R7`).
3. Po 30 minutách nečinnosti proces i swap zmizí; s běžícím serverem na pozadí ne (`sandbox/R11`, `sandbox/R12`).
4. Agent nezíská roota nástroji appky; `install_package` odmítne volby a adresy (`sandbox/R5`).
5. Dva projekty používají dvě různé verze Pythonu (`sandbox/R6`).
6. Náhodný blok swapu na hostiteli neobsahuje známé tajemství z paměti Linuxu (`sandbox/R12`).
7. Po vytvoření a smazání 5 GB souboru v domově a vypnutí Linuxu zabírá `data.qcow2` na počítači nejvýš o 200 MB víc než předtím (`sandbox/R13`).
8. Soubor v `~/tmp` po vypnutí a startu Linuxu neexistuje a do `data.qcow2` se nezapsal (`sandbox/R13`).
