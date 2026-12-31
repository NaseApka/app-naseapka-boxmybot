# Ubuntu

Na Linuxu s procesorem x86-64 má appka stejné funkce i bezpečnostní pravidla jako ve Windows (`platform/R1`). Ověřuje a testuje se jen na Ubuntu 26.04 LTS; tento soubor popisuje to. Na jiných distribucích a verzích Linuxu může fungovat, ale neručí se za to. Ostatní soubory specifikace platí i tady; kde popisují prostředek Windows, platí náhrada odsud.

Ikonu s během na pozadí, spuštění po přihlášení (`~/.config/autostart`), MCP server se spojkou (soket jen pro uživatele), instalaci do `~/.local/lib/<app-id>/` se zápisem do seznamu aplikací, aktualizaci i odinstalaci tlačítkem v Nastavení dává šablona (v24, §Běh na pozadí s ikonou, §Instalace na Linuxu a macOS). Spojka je v `EXTRA_BINS_LINUX`. Vlastní náhrada schopností šablony nevzniká.

## Náhrady

| Windows | Ubuntu |
|---|---|
| QEMU v AppContaineru | QEMU z balíčku appky v izolaci podle §Emulátor |
| objekt Job | emulátor je potomek jádra s `PR_SET_PDEATHSIG`, skončí i po jeho pádu |
| pojmenovaná roura s právy uživatele | místní spojení ze šablony přístupné jen přihlášenému uživateli, ne síťový port (`mcp/R5`) |
| Správce pověření | klíčenka GNOME přes Secret Service (`mcp/R18`, `projects/R9`); stejná předpona názvů. Je-li klíčenka zamčená nebo chybí, appka nic neuloží do souboru a řekne, co udělat |
| koš Windows | koš podle freedesktop (`projects/R8`) |
| oznamovací oblast | ikona v horní liště přes StatusNotifierItem (§Ikona) |
| `src/win32/` | bezpečné knihovny; vyžádá-li si Linux volání bez bezpečné náhrady, nahlásí to implementátor editorovi specifikace |
| `%USERPROFILE%` | `~`; nastavení agentů `~/.codex/config.toml` |
| kontrola Defenderem | výchozí nastavení Ubuntu včetně AppArmor (`platform/R9`) |

Adresáře nastavení, dat a cache jsou podle šablony (§Uživatelská data a nastavení).

## Emulátor (`sandbox/R1`, `sandbox/R2`, `sandbox/R7`)

- QEMU pro `x86_64` je součástí balíčku appky, jako ve Windows; ze systému se nic neinstaluje. Obraz Linuxu je tentýž jako pro Windows.
- Je-li `/dev/kvm` pro uživatele přístupné, QEMU běží s KVM (`sandbox/R2`). Jinak běží v softwarovém režimu a okno to jednou oznámí s vysvětlením, že je pomalejší a proč; právo k `/dev/kvm` appka nežádá ani nenastavuje. Režim (KVM nebo softwarový) ukazuje hlavní okno i diagnostika (`sandbox/R15`, `features/sandbox/linux.md` §Rychlá virtualizace ve Windows, Ukazatel); nabídka zapnutí na Ubuntu není.
- Izolace: QEMU běží bez sítě (žádná síťová karta), bez sdílení složek a s přístupem jen ke svým souborům. Zajišťuje ji §Spuštění v izolaci. Nejde-li izolaci vytvořit (např. starší jádro bez Landlocku), Linux se nespustí a uživatel i agent dostanou důvod (`sandbox/R7`).
- Spojení s Linuxem je stejné jako ve Windows (`runtime.md` §Spojení jádra s Linuxem), jen místo rour Windows jsou místní sokety v adresáři cache přístupném jen uživateli.

### Původ QEMU (`platform/R6`, `constraints/R5`)

QEMU se bere z balíčků Alpine `qemu-system-x86_64` a `qemu-img` pro `x86_64` z pevně zvoleného vydání Alpine (obraz Linuxu je z Debianu, `features/sandbox/linux.md` §Obraz; Alpine slouží jen jako zdroj samostatného QEMU s knihovnou musl). Vlastní překlad QEMU ani QEMU ze systému se nepoužívá.

- **Zámek** `package/qemu-alpine.lock` vyjmenuje vydání Alpine, balíček QEMU a všechny balíčky, ze kterých pochází přibalený soubor (knihovny, zavaděč musl, firmware): jméno, přesnou verzi včetně revize `-r<N>` a SHA-256 souboru `.apk`. Vzniká z uzávěru závislostí a mění se jen vědomě (`features/app/distribution.md` §Obnova zámků balíčků).
- **Sestavení:** `prepare.sh` balíčky stáhne v zamčených verzích a ověří SHA-256 stejnou cestou jako balíčky obrazu. Do samostatného adresáře v balíčku appky přibalí oba programy, zavaděč `ld-musl-x86_64.so.1`, jen ty knihovny, které programy skutečně načítají (zjištěno z hlaviček ELF, ne ručně), a jen firmware a moduly QEMU, které potřebuje spouštěná konfigurace. Soubor, který nepochází ze zamčeného balíčku, nebo chybějící knihovna sestavení zastaví. Programy se neupravují.
- **Spouštění:** vždy přes přibalený zavaděč s cestou ke knihovnám jen v tomto adresáři (`--library-path`) a s cestou k přibalenému firmwaru (`-L`); knihovny systému se nenačítají a proměnné `LD_*` se nepředávají. Platí i pro `qemu-img`.
- **Zdrojové kódy:** `features/app/distribution.md` §Zdrojové kódy GPL.

### Spuštění v izolaci (`sandbox/R7`)

Jádro appky spustí vlastní binárku (`/proc/self/exe`) se skrytým přepínačem. Tento proces se omezí a pak se nahradí programem QEMU (`exec`). Vystačí s bezpečnými knihovnami (např. `landlock`, `seccompiler`, `rustix`), `unsafe` nevzniká. Přepínač se vyřídí jako první věc v `main`, dřív než vznikne další vlákno; spouští jen přibalené QEMU, jiný program přijmout neumí a v nápovědě není. Postup:

1. Nastaví `PR_SET_PDEATHSIG` a ověří, že rodičem je pořád jádro appky; jinak skončí. Signál se váže na vlákno, které proces spustilo, proto ho jádro spouští z vlákna, které žije po celou dobu běhu emulátoru.
2. Zavře zděděné popisovače kromě standardních a zapne `no_new_privs`.
3. Landlock, povinně, ne podle možností systému: čtení adresáře s QEMU a obrazu Linuxu; čtení a zápis datového a systémového disku (`data.qcow2`, `system.qcow2`, swapu) a adresáře soketů; zařízení, která QEMU potřebuje (`/dev/kvm`, je-li přístupné, `/dev/urandom`). Spustit smí jen přibalený zavaděč. TCP je zakázané celé. Umí-li to jádro systému, zakáže i signály a abstraktní sokety mimo izolaci. Potřebuje-li QEMU další cestu, přidá se jen konkrétní soubor pro čtení, nikdy domov, kořenová složka ani celé `/proc`.
4. Filtr seccomp: `socket` jen pro místní proudové sokety, `connect` zakázaný úplně (QEMU na soketech jen naslouchá; jinak by se dostalo k místním službám uživatele, např. D-Bus, protože připojení k soketu Landlock spolehlivě neomezuje) a `io_uring_setup` zakázaný, protože by filtr obešel.
5. Ověří, že omezení platí: otevření existujícího souboru mimo povolené cesty, vytvoření síťového soketu i připojení k místnímu soketu musí selhat. Jinak skončí chybou.
6. Nahradí se QEMU s `-sandbox on,elevateprivileges=deny,spawn=deny`.

Jádro appky před předáním prvního požadavku ověří v `/proc/<pid>/status` zapnutý filtr (`Seccomp: 2`) a `NoNewPrivs: 1`; jinak QEMU ukončí. Selže-li kterýkoli krok, Linux se nespustí; spuštění bez izolace neexistuje ani jako volba.

## Instalace a odinstalace (`platform/R2`, `platform/R13`)

- Instalační příkaz (`features/app/distribution.md` §Instalace příkazem) rozbalí balíček `.tar.xz` do `~/.local/lib/boxmybot/`, založí `~/.local/share/applications/cz.naseapka.boxmybot.desktop` s ikonou a appku spustí. Práva správce ani balíčkovací systém nepotřebuje.
- Ověří procesor `x86_64`. Systém podle `/etc/os-release`: na jiném než Ubuntu 26.04 LTS instalaci neodmítne ani se neptá, jen vypíše upozornění, že tam appka není ověřená, a pokračuje (`platform/R1`, `platform/R11`). Dělá to skript šablony (v37): `linux_verified_os = "ubuntu 26.04"`, `linux_min_os` prázdné. Dostupnost KVM jen oznámí (`platform/R11`).
- Odinstalace je tlačítko Odinstalovat BoxMyBot v Nastavení, se stejným dialogem a krokem jako na Macu (`macos.md` §Odinstalace); smaže `.desktop`, spouštění po přihlášení (`~/.config/autostart/`) a adresář programu.

## Ikona (`ui/R6`)

Ikona se ukazuje v horní liště přes StatusNotifierItem, který Ubuntu ve výchozím nastavení zobrazuje. Neumí-li plocha ikonu ukázat, appka běží dál bez ní: otevírá se ze seznamu aplikací (`.desktop`) a čekající žádosti i chyby hlásí upozorněním systému. Na rozdíl od šablony ve Windows jádro kvůli chybějící ikoně neskončí, protože Ukončit je i v okně.

## Propojení s agentem

Platí `features/mcp/connection.md`; návod pokrývá Claude Desktop a ChatGPT/Codex v jejich verzích pro Linux (`mcp/R3`). Cesty k jejich nastavení na Linuxu ověří prototyp. Kopie spojky pro Codex leží v adresáři dat appky.

## Co ověřit prototypem

Na čisté instalaci Ubuntu 26.04 LTS; dělá to člověk.

1. QEMU z Alpine přes přibalený zavaděč s KVM i bez něj, v izolaci podle §Spuštění v izolaci: proces nemá síť, nepřipojí se k místnímu soketu uživatele a nečte soubor v jeho domově ani v kořenové složce (`sandbox/R7`). Bez KVM ověřeno automatickým testem v kontejneru na jádru 7.0 (15. 12. 2026), se všemi zákazy; zbývá běh s KVM a na čistém Ubuntu. Nerozběhne-li se tam QEMU se zákazem `connect`, `io_uring_setup` nebo `spawn`, nahlásit editorovi specifikace; zákaz se sám neuvolňuje.
2. Ikona v horní liště a chování bez ní; spouštění po přihlášení na Waylandu i X11.
3. Klíčenka GNOME po přihlášení i zamčená.
4. Paměť (`platform/R8`) a zátěž v klidu s KVM i bez něj (`platform/R16`, `runtime.md` §Zátěž v klidu).

## Akceptační kritéria

Platí kritéria ostatních souborů i na Ubuntu (kromě těch o AppContaineru a SmartScreenu) a navíc:

1. Automatický test: QEMU spuštěný v izolaci neotevře soubor mimo své soubory, nevytvoří síťový soket a nepřipojí se k místnímu soketu jiného procesu (`sandbox/R7`, `sandbox/R3`). Selže-li nastavení kteréhokoli omezení, QEMU se nespustí.
2. Bez přístupu k `/dev/kvm` Linux naběhne v softwarovém režimu a okno to oznámí (`sandbox/R2`).
3. Po odinstalaci z nastavení nezůstane v klíčence žádná položka appky, `.desktop` ani spouštění po přihlášení; bez zaškrtnuté volby data zůstanou, složky projektů vždy (`platform/R13`).
4. Po násilném ukončení jádra appky neběží QEMU (`sandbox/R7`).
5. QEMU z balíčku se spustí v systému bez knihovny musl a načte jen přibalené knihovny; sestavení selže při nesouhlasu SHA-256, chybějící knihovně nebo souboru mimo zámek (`platform/R6`).
