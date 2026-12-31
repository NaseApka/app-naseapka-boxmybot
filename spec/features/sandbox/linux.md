# Izolovaný Linux

Emulátor, disky a izolace níže jsou pro Windows; Mac má vlastní v `macos.md` §Virtuální počítač, Ubuntu v `ubuntu.md` §Emulátor. Ostatní platí pro všechny systémy.

## Obraz

Minimální Debian (`sandbox/R1`), aktuální stabilní vydání, pro `x86_64` (Windows na x86-64, Ubuntu) a `aarch64` (Windows na ARM, Mac), sestavený automaticky při buildu ze zamčených verzí balíčků (`mmdebstrap` s variantou `minbase` ze snímku `snapshot.debian.org`, `features/app/distribution.md` §Obnova zámků balíčků) a uložený jen pro čtení. Jádro Linuxu je z balíčku Debianu pro virtuální počítače (`linux-image-cloud-amd64`, pro `aarch64` `linux-image-arm64`); povolené neprivilegované jmenné prostory uživatele, které potřebuje sandbox prohlížeče (`features/browser/page.md`). Init je vlastní skript v `sh`, ne systemd, a spouští jen to, co appka potřebuje (`runtime.md` §Zátěž v klidu). Prohlížeč ani jiný doplněk v obrazu není (`addons/R1`). Obsahuje Python, `uv`, `git`, `bash`, `sed`, `awk`, `grep`, `ripgrep`, `curl`, `jq`, `xmlstarlet`, ImageMagick s podporou HEIC, JPEG, PNG a WebP (`magick`) a `exiftool` na zmenšení, převod a otočení obrázků, `sshd`, `sshfs`, nástroje pro síťové prostory a šifrovaný swap (`sandbox/R4`). `uv` v Debianu není, proto se do obrazu přidává oficiální staticky slinkovaná binárka z vydání `astral-sh/uv` na GitHubu (`uv-x86_64-unknown-linux-musl.tar.gz`, `uv-aarch64-unknown-linux-musl.tar.gz`) ve verzi a s SHA-256 ze zámku `package/uv.lock` (`features/app/distribution.md` §Obnova zámků balíčků) do `/usr/local/bin`. GitHub se tím používá jen při buildu, Linux uživatele na něj nesmí (`features/network/domains.md`). Konkrétní verze určuje build. Obsah nabídky je na všech systémech stejný (`sandbox/R1`). Pro síť obsahuje bránu `netgate`, `nftables` a rozhraní `dummy` `gate0` (`features/network/domains.md`). Pro doplňky obsahuje pevně dané skripty instalace a ověření (`features/app/addons.md`) a `browser-run` s uživatelem `bmb-browser` (`features/browser/page.md`). Databáze `dpkg` a seznamy repozitáře `apt` vydání obrazu jsou úplné, aby fungovalo `install_package` a instalace doplňků.

**Seznam nástrojů pro agenta** (`mcp/R16`): build obrazu z téhož seznamu balíčků vyrobí `tools.yaml` s nástroji, které agent používá (příkaz, k čemu slouží, verze). Jádro z něj skládá část `instructions` serveru o předinstalovaných nástrojích, včetně zmínky, že o další balíček jde požádat `install_package`, a vrací ho v `get_environment`. Ručně se seznam nepíše, takže vždy odpovídá obrazu dané verze appky. Test ověří, že každý příkaz ze seznamu v obrazu je.

## Disky

- **obraz** jen pro čtení, z balíčku appky;
- **`system.qcow2`**: zapisovatelná vrstva systémové části (`overlayfs` v Linuxu nad obrazem), do ní jdou balíčky z `install_package` a doplňky; roste podle potřeby, nejvýš 16 GB;
- **`data.qcow2`**: jen domovy projektů (`/home`), roste podle potřeby, nejvýš 32 GB;
- **`swap.qcow2`** (§Nedostatek paměti).

Systémová část je obraz se `system.qcow2`, tedy vše kromě domovů (`sandbox/R16`). `~/tmp` je `tmpfs` v paměti Linuxu s limitem 1 GB na projekt, ne na trvalém disku; po vypnutí zmizí (`sandbox/R13`, `projects/R5`).

## Místo na disku (`sandbox/R13`)

`data.qcow2` i `system.qcow2` jsou připojené s `discard=unmap` a souborové systémy v Linuxu s `discard`, takže smazané bloky se hostiteli vracejí průběžně. Před každým řádným vypnutím Linuxu jádro ještě spustí `fstrim` na obou discích a po vypnutí každý soubor zkompaktuje (`qemu-img convert` do nového souboru a výměna), pokud by to uvolnilo víc než 1 GB; dojde-li při tom místo nebo se proces přeruší, platí původní soubor. Uvolnění po smazání domova (`projects/R8`), obnově prostředí (`projects/R7`) i smazání souborů tak nastane nejpozději při dalším vypnutí.

Celkovou velikost disků Linuxu (`data.qcow2` a `system.qcow2`) na disku počítače jádro čte ze souborů na počítači, bez Linuxu, a hlavní okno ji ukazuje vždy.

Velikost domova projektu (`du` řídicím spojením) jádro změří jen při otevření detailu projektu (`ui/R3`), když běží Linux a údaj chybí nebo je zastaralý: od posledního měření v projektu proběhla operace v domově nebo běžel příkaz. Měření běží na pozadí, detail mezitím ukazuje poslední hodnotu. Kvůli měření se Linux nespouští ani se neprodlužuje jeho běh; neběží-li, detail ukáže poslední hodnotu s časem měření, nebo „zatím nezměřeno“. Hodnota a čas se ukládají v `state.yaml` u projektu (`home_size`, `home_size_measured_at`, `platform/R16`, `sandbox/R13`).

## Emulátor

QEMU (`qemu-system-x86_64`, na Windows na ARM `qemu-system-aarch64`) se softwarovou emulací TCG, nebo s rychlou virtualizací Windows Hypervisor Platform (`-accel whpx`), když ji má uživatel zapnutou (`sandbox/R2`, §Rychlá virtualizace ve Windows); bez sítě, sdílení složek, USB, zvuku a obrazovky. Paměť podle nastavení, procesorů polovina logických jader hostitele, 1 až 4. Běží v AppContaineru bez schopností, kromě `hypervisorPlatform` v rychlém režimu (`sandbox/R7`); přístup dostane jen ke svým souborům, v rychlém režimu navíc jen schopnost `hypervisorPlatform` (§Rychlá virtualizace ve Windows). Aktualizace instalační adresář vymění, proto jádro oprávnění ověří a doplní před každým spuštěním. Jádro před předáním prvního požadavku ověří, že proces v AppContaineru opravdu je; jinak ho ukončí. Spuštění bez izolace neexistuje ani jako volba.

Linux má spojení a soubory jen u projektů s platným povolením (`features/mcp/project-access.md`). Mezi nimi jsou projekty oddělené jen uživateli a síťovými prostory Linuxu; root v Linuxu by viděl povolené projekty a domovy všech projektů v Linuxu, i nepovolených, ale nic dalšího na počítači. Je to přijatý známý limit (`sandbox/R8`) a patří do `doc/operations.md`.

## Rychlá virtualizace ve Windows (`sandbox/R14`, `sandbox/R15`)

**Zjištění.** Před každým startem Linuxu jádro zjistí, zda je funkce Windows Hypervisor Platform zapnutá a použitelná, a to ve dvou krocích (`src/win32/`): nejdřív stav funkce Windows `HypervisorPlatform` (WMI `Win32_OptionalFeature`, `InstallState = 1`), teprve u zapnuté funkce načte `WinHvPlatform.dll` a dotazem `WHvGetCapability(WHvCapabilityCodeHypervisorPresent)` ověří hypervisor. Samotná odpověď hypervisoru nestačí: běží-li hypervisor kvůli VBS nebo Hyper-V, odpoví kladně i při vypnuté funkci, WHPX pak nefunguje a okno by neukázalo nabídku Zrychlit. Vypnutá funkce znamená start rovnou s TCG a nabídku zapnutí. Je-li použitelná, QEMU startuje s `-accel whpx`; jinak s TCG. Selže-li start s WHPX dřív, než Linux naběhne, jádro ho jednou zopakuje s TCG a důvod zapíše (`features/app/logging.md`); uživateli to okno řekne u režimu Linuxu. Režim (`whpx`, `tcg`) jádro drží v paměti pro okno a diagnostiku (`VmAcceleration`, `entities.md`).

**Izolace** (`sandbox/R7`, `sandbox/R14`): v obou režimech tentýž AppContainer, tytéž disky a porty, žádná síť. Rychlý režim přidá AppContaineru jedinou schopnost `hypervisorPlatform` (přístup k Windows Hypervisor Platform), bez které `WHvCreatePartition` vrací E_ACCESSDENIED. Dostane ji jen proces QEMU při startu s WHPX; `qemu-img` ani start v TCG ji nemají. Žádná jiná schopnost (`internetClient` apod.) ani přístup k souborům či síti se nepřidává a ACL objektů systému se nemění. Nejde-li WHPX ani s touto schopností použít (např. Windows 10 19045, kde hypervisor v AppContaineru není dostupný), appka běží v TCG a izolace se jinak neuvolní.

**Nabídka zapnutí.** Nabízí se ve Windows, když funkce zapnutá není: jednou po instalaci jako krok prvního spuštění (`ui.md` §První spuštění), trvale v Nastavení (oddíl Linux) a u pomalého režimu v hlavním okně a v diagnostice tlačítkem Zrychlit (`sandbox/R15`). Text předem řekne, že Windows se zeptá na práva správce a že po zapnutí bude potřeba restart, který si uživatel naplánuje sám. Po potvrzení jádro spustí s právy správce (dotaz UAC) `dism.exe /online /enable-feature /featurename:HypervisorPlatform /all /norestart`. Výsledek:

- kód 0 nebo 3010: okno řekne, že zrychlení se zapne po restartu Windows; appka nic nerestartuje a do restartu běží v TCG. Po restartu ho další start Linuxu použije sám (`sandbox/R14`);
- odmítnutý dotaz UAC: nic se nezmění, nabídka zůstane a vedle ní okno (krok prvního spuštění, Nastavení → Linux i místo s tlačítkem Zrychlit) ukáže hlášku „Windows nedostal souhlas správce, zrychlení se nezapnulo. Linux poběží v pomalém režimu; zapnout to jde i později v Nastavení.“; hláška zmizí při dalším pokusu nebo zavření okna;
- jiná chyba: srozumitelný důvod a appka dál v TCG. Vypnutou virtualizaci ve firmwaru jádro pozná předem: `IsProcessorFeaturePresent(PF_VIRT_FIRMWARE_ENABLED)` vrací nepravdu a zároveň neběží hypervisor (instrukce CPUID, leaf 1, ECX bit 31 je nula). Místo nabídky pak řekne, že ji je potřeba zapnout v nastavení BIOS/UEFI počítače, appka bez ní běží pomaleji. Běží-li hypervisor (Hyper-V, VBS, ochrana paměti), vrací `PF_VIRT_FIRMWARE_ENABLED` nepravdu i při zapnuté virtualizaci ve firmwaru; při vypnuté funkci `HypervisorPlatform` okno tehdy nabídne Zrychlit a radu o BIOS/UEFI neukáže.

Funkce je zapnutá, ale Linux přesto běží v TCG (WHPX nejde použít, chyba startu): okno to řekne s důvodem a nabídku nezobrazí.

**Ukazatel** (`sandbox/R15`): hlavní okno u velikosti disku Linuxu a diagnostika ukazují „Linux běží s rychlou virtualizací“, nebo „Linux běží v pomalém softwarovém režimu“; když Linux neběží, poslední režim. Na Macu je režim vždy rychlý (`macos.md`), na Ubuntu KVM nebo TCG (`ubuntu.md` §Emulátor). Ve Windows je u pomalého režimu tlačítko Zrychlit (výše).

## Výměna systémové části (`sandbox/R16`)

Obraz nese své id (SHA-256 obsahu). Zjistí-li jádro před startem Linuxu, že `system.qcow2` vznikl nad jiným obrazem (id v `state.yaml` `system_image_id`), smaže ho a založí prázdný nad novým obrazem. `data.qcow2` s domovy se nemění (`projects/R6`). Pak:

- `installed_packages` se vymaže, balíčky vyžádané agentem se nepřenášejí; agent si o ně řekne znovu (`get_environment` je už neuvádí);
- doplňky z `installed_addons` se po startu nainstalují znovu bez dotazu (`features/app/addons.md` §Výměna systémové části).

## Životní cyklus

`stopped → starting → running → stopping`, navíc `failed` s důvodem.

- **Start:** první operace agenta nebo uživatele, která Linux potřebuje (výčet v `features/mcp/interface.md` §Spuštění Linuxu na požadavek), nebo Otevřít prohlížeč (`sandbox/R9`, `browser/R8`). Souběžné požadavky sdílejí jeden start. Pevný limit doby startu není (`sandbox/R10`), limit z prototypu se nepřebírá: první start může zdržet antivirus. Volání, které Linux potřebuje, na start čeká nejvýš 30 s a po naběhnutí se rovnou provede; jinak vrátí `linux_starting` (`features/mcp/interface.md`). Dokud emulátor běží a nic nehlásí chybu, stav zůstává `starting` a uživatel může start ukončit z ikony. Selháním je konec procesu, pád jádra Linuxu nebo chyba hlášená init skriptem. Další požadavek po selhání zkusí start znovu.
- **Vypnutí:** po 30 minutách bez operace, která Linux potřebuje (`sandbox/R9`), když neběží příkaz ani akce appky; příkaz na pozadí a otevřené ruční okno prohlížeče vypnutí brání (`sandbox/R11`, `browser/R8`). Dále ručně z ikony. Nejdřív řádně, po 20 s násilně. Při ukončení appky, odhlášení a aktualizaci platí kratší limit z `runtime.md` §Ukončení; souborový systém to musí přežít.
- **Neočekávaný konec:** rozpracovaná volání skončí chybou „Linux se neočekávaně ukončil“, další požadavek ho spustí.
- **Neodpovídá:** pozná a ohlásí `features/app/logging.md` §Pád a nefunkční části (`logging/R5`); stav zůstává `running` a Linux se sám neukončí.
- Čas v Linuxu se po uspání počítače srovná s hostitelem.

## Nedostatek paměti (`sandbox/R12`, `platform/R8`)

Swap je při každém startu nový soubor do 2 GB. Šifruje ho Linux (dm-crypt, náhodný klíč jen v jeho paměti). Po vypnutí se smaže; zbylý po pádu se smaže při startu jádra. Příkaz ukončený pro nedostatek paměti vrátí srozumitelnou chybu s radou zvýšit paměť v nastavení. Dojde-li místo na disku počítače, platí totéž.

## Systémové balíčky (`sandbox/R5`)

`install_package` přijme jméno balíčku Debianu (`[a-z0-9][a-z0-9+.-]*`, žádné volby, verze ani adresy) a nainstaluje ho řídicím spojením (`apt-get install --no-install-recommends`) z oficiálního repozitáře vydání Debianu obrazu do systémové části. Balíček je společný všem projektům a zapíše se do `installed_packages`. Nainstalovaný se hlásí jako úspěch. Po výměně systémové části se nepřenáší (§Výměna systémové části).

**Síť systémových instalací.** `apt-get` pro `install_package` i doplňky běží v samostatném síťovém prostoru `system` se svou bránou `netgate`, kterou jádro spouští řídicím spojením. Kontrola v jádru u něj povolí jen výchozí seznam (`features/network/domains.md` §Výchozí seznam), nikdy výjimky projektu. Projekty ani prohlížeč se do prostoru `system` nedostanou.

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
9. Ve Windows se zapnutou funkcí Windows Hypervisor Platform appka po restartu sama použije WHPX, okno i diagnostika ukazují rychlou virtualizaci a test z kritéria 1 projde stejně jako v TCG (proces má navíc jen schopnost `hypervisorPlatform`); bez ní ukazují pomalý režim s tlačítkem Zrychlit (`sandbox/R14`, `sandbox/R15`, `sandbox/R7`). Na počítači s VBS a vypnutou funkcí Linux startuje rovnou v TCG bez pokusu o WHPX a okno nabízí Zrychlit.
10. Odmítnutý dotaz UAC nic nezmění a okno na kroku prvního spuštění, v Nastavení i u tlačítka Zrychlit ukáže hlášku o nezapnutém zrychlení vedle zachované nabídky; při vypnuté virtualizaci ve firmwaru okno řekne, že ji je potřeba zapnout v BIOS/UEFI, a Linux běží v TCG (`sandbox/R14`).
12. S běžícím hypervisorem (např. zapnutá ochrana paměti v Zabezpečení Windows) a vypnutou funkcí Windows Hypervisor Platform okno nabídne Zrychlit a neukáže hlášku o BIOS/UEFI (`sandbox/R14`, `sandbox/R15`).
11. Automatický test: po změně obrazu má `system.qcow2` jen nový obsah, domovy jsou beze změny, balíček z `install_package` v systému není a nainstalovaný doplněk se po startu sám nainstaluje znovu (`sandbox/R16`).
8. Soubor v `~/tmp` po vypnutí a startu Linuxu neexistuje a do `data.qcow2` se nezapsal (`sandbox/R13`).
