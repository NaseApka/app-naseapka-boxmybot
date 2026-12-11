# Ubuntu

Na Ubuntu 24.04 LTS a novějších LTS s procesorem x86-64 má appka stejné funkce i bezpečnostní pravidla jako ve Windows (`platform/R1`). Ostatní soubory specifikace platí i tady; kde popisují prostředek Windows, platí náhrada odsud. Jiné distribuce se neověřují.

Ikonu s během na pozadí, spuštění po přihlášení (`~/.config/autostart`), MCP server se spojkou (soket jen pro uživatele), instalaci do `~/.local/lib/<app-id>/` se zápisem do seznamu aplikací, aktualizaci i odinstalaci tlačítkem v Nastavení dává šablona (v24, §Běh na pozadí s ikonou, §Instalace na Linuxu a macOS). Spojka je v `EXTRA_BINS_LINUX`. Vlastní náhrada schopností šablony nevzniká.

## Náhrady

| Windows | Ubuntu |
|---|---|
| QEMU v AppContaineru | QEMU z balíčku appky v izolaci podle §Emulátor |
| objekt Job | emulátor a Chromium jsou potomci jádra s `PR_SET_PDEATHSIG`, skončí i po jeho pádu |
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
- Je-li `/dev/kvm` pro uživatele přístupné, QEMU běží s KVM (`sandbox/R2`). Jinak běží v softwarovém režimu a okno to jednou oznámí s vysvětlením, že je pomalejší a proč; právo k `/dev/kvm` appka nežádá ani nenastavuje.
- Izolace: QEMU běží bez sítě (žádná síťová karta), bez sdílení složek a s přístupem jen ke svým souborům (disky, obraz, roury spojení). Hlídá to Landlock (souborový systém a TCP) a filtr seccomp (zákaz vytváření síťových soketů kromě místních) nastavené jádrem před spuštěním QEMU a zapnutý `-sandbox on` QEMU. Jádro před předáním prvního požadavku ověří, že izolace platí; jinak QEMU ukončí. Nejde-li izolaci vytvořit (starší jádro bez Landlocku), Linux se nespustí a uživatel i agent dostanou důvod (`sandbox/R7`).
- Spojení s Linuxem je stejné jako ve Windows (`runtime.md` §Spojení jádra s Linuxem), jen místo rour Windows jsou místní sokety v adresáři cache přístupném jen uživateli.

## Instalace a odinstalace (`platform/R2`, `platform/R13`)

- Instalační příkaz (`features/app/distribution.md` §Instalace příkazem) rozbalí balíček `.tar.gz` do `~/.local/lib/mcp-buddy/`, založí `~/.local/share/applications/mcp-buddy.desktop` s ikonou a appku spustí. Práva správce ani balíčkovací systém nepotřebuje.
- Ověří Ubuntu podle `/etc/os-release` (24.04 a novější LTS) a procesor `x86_64`; jinou distribuci nebo verzi oznámí jako neověřenou a zeptá se, zda pokračovat. Dostupnost KVM jen oznámí (`platform/R11`).
- Odinstalace je tlačítko Odinstalovat MCP Buddy v Nastavení, se stejným dialogem a krokem jako na Macu (`macos.md` §Odinstalace); smaže `.desktop`, spouštění po přihlášení (`~/.config/autostart/`) a adresář programu.

## Ikona (`ui/R6`)

Ikona se ukazuje v horní liště přes StatusNotifierItem, který Ubuntu ve výchozím nastavení zobrazuje. Neumí-li plocha ikonu ukázat, appka běží dál bez ní: otevírá se ze seznamu aplikací (`.desktop`) a čekající žádosti i chyby hlásí upozorněním systému. Na rozdíl od šablony ve Windows jádro kvůli chybějící ikoně neskončí, protože Ukončit je i v okně.

## Propojení s agentem

Platí `features/mcp/connection.md`; návod pokrývá Claude Desktop a ChatGPT/Codex v jejich verzích pro Linux (`mcp/R3`). Cesty k jejich nastavení na Linuxu ověří prototyp. Kopie spojky pro Codex leží v adresáři dat appky.

## Co ověřit prototypem

Na čisté instalaci Ubuntu 24.04 a nejnovější LTS; dělá to člověk.

1. QEMU s KVM i bez něj, izolace Landlockem a seccompem: proces nemá síť a nečte soubor v domově uživatele ani v kořenové složce (`sandbox/R7`).
2. Přibalené Chromium se svým sandboxem pod výchozím omezením jmenných prostorů v AppArmor na Ubuntu 24.04. Nespustí-li se sandbox, nahlásit editorovi specifikace; sandbox se nevypíná.
3. Ikona v horní liště a chování bez ní; spouštění po přihlášení na Waylandu i X11.
4. Klíčenka GNOME po přihlášení i zamčená.
5. Paměť (`platform/R8`).

## Akceptační kritéria

Platí kritéria ostatních souborů i na Ubuntu (kromě těch o AppContaineru a SmartScreenu) a navíc:

1. Automatický test: QEMU spuštěný v izolaci neotevře soubor mimo své soubory a nevytvoří síťový soket (`sandbox/R7`, `sandbox/R3`).
2. Bez přístupu k `/dev/kvm` Linux naběhne v softwarovém režimu a okno to oznámí (`sandbox/R2`).
3. Po odinstalaci z nastavení nezůstane v klíčence žádná položka appky, `.desktop` ani spouštění po přihlášení; bez zaškrtnuté volby data zůstanou, složky projektů vždy (`platform/R13`).
