# Záznamy o činnosti

Z nich jde zpětně zjistit, co se stalo, kde a proč to selhalo (`logging/R1`). Nejsou totéž co seznam zablokovaných spojení projektu (`entities.md` §BlockedConnection), který agent i uživatel používají k povolování; ten zůstává beze změny.

## Uložení (`logging/R3`, `logging/R4`)

Složka `logs/` v místních datech šablony (ne v cache, tu smí kdokoli smazat), s právy jen pro vlastníka. Dva druhy souborů, jeden záznam = jeden řádek JSON v UTF-8:

| Druh | Soubory | Doba | Celkem nejvýš |
|---|---|---|---|
| provozní (`operational`) | `operational-<YYYY-MM-DD>-<proces>-<n>.jsonl` | 14 dní | 50 MB |
| bezpečnostní (`security`) | `security-<YYYY-MM-DD>-<n>.jsonl` | 90 dní | 5 MB |

- Každý den (UTC) začíná nový soubor; další vznikne i po dosažení 5 MB u provozních a 500 kB u bezpečnostních. Limit se počítá včetně právě psaných souborů.
- Zapisuje jádro (`<proces>` = `core`) a okno (`window`) do vlastního souboru. Bezpečnostní záznamy píše jen jádro. Spojka nezapisuje nic, její připojení, odmítnutí a odpojení zaznamená jádro.
- Jádro při startu, při založení souboru a jednou denně smaže soubory starší než doba a pak nejstarší soubory téhož druhu, dokud se zbytek nevejde do limitu.
- Řádek přerušený pádem čtení nezastaví, přeskočí se.
- **Zápis nikdy nezdržuje ani nezastaví práci:** záznamy jdou přes frontu omezené délky do samostatného vlákna. Při plné frontě, plném disku nebo chybě zápisu se záznam zahodí, zápis se zkouší dál a po obnovení vznikne záznam `records_dropped` s počtem.
- Agent se ke složce nedostane: kořenový adresář nesmí obsahovat data appky (`ui.md` §První spuštění), Linux ji nevidí a žádný nástroj MCP záznamy nečte, nemění ani nemaže (`logging/R4`).

## Záznam

| Pole | Význam |
|---|---|
| `time` | UTC s milisekundami, RFC 3339 |
| `level` | `debug`, `info`, `warn`, `error`; vydaná verze zapisuje od `info` |
| `component` | `app`, `window`, `install`, `update`, `linux`, `mcp`, `command`, `files`, `network`, `browser`, `addons`, `github`, `settings_backup`, `remote`, `templates`, `diagnostics` |
| `event` | stálý název události v `snake_case` |
| `version` | verze appky |
| `process_run` | náhodné číslo jednoho spuštění procesu |
| `project_id` | projekt, kterého se týká (`entities.md`); název ani cesta projektu se nezapisují |
| `request_id` | společné číslo jednoho požadavku agenta |
| `error_code` | stálý kód chyby; u chyby systému i její číslo |
| `duration_ms`, `result` | u dokončených operací; `result` je `ok`, nebo kód chyby |
| `actor` | jen bezpečnostní: `user`, `agent`, `app` |
| `repeat_count`, `first_time` | u souhrnu opakované chyby |

Další pole jsou jen ta, která událost výslovně určuje.

**`request_id`** přidělí jádro každému volání nástroje. Nese ho všechno, co volání vyvolá: start Linuxu, příkaz, zablokovaná spojení, přenos, odeslání na GitHub, žádost uživateli i její výsledek. Příkaz na pozadí ho má po celý běh. Zablokované spojení, které nejde přiřadit jedinému běžícímu příkazu projektu, nese seznam `request_ids` všech, které v tu chvíli běžely.

## Provozní události (`logging/R1`)

| Část | Nejméně |
|---|---|
| appka | start (verze, systém, procesor, paměť) a konec jádra a okna s důvodem, nečekaný konec (§Pád a nefunkční části) |
| instalace a aktualizace | první start po instalaci a po změně verze (stará a nová verze), nalezení, stažení, ověření a výměna verze, převod dat, selhání každého kroku |
| Linux | začátek startu, naběhnutí s dobou, vypnutí s důvodem, selhání s návratovým kódem emulátoru, nedostatek paměti, úklid domova bez projektu |
| agenti | připojení, odmítnuté připojení s důvodem, odpojení; název a verze klienta |
| nástroje | každé volání: název nástroje, doba, výsledek. Jména a hodnoty parametrů ne |
| příkazy | název programu, návratový kód, doba běhu, velikost `stdout` a `stderr` v bajtech, vypršení limitu |
| síť | zablokované spojení: doména (nebo adresa), protokol, port, důvod (`network/R7`) |
| GitHub a záloha nastavení | každé odeslání, stažení a vytvoření repozitáře s dobou a výsledkem |
| vzdálené servery | přenos s počtem souborů, bajty, dobou a výsledkem |
| ostatní | každá chyba ukázaná uživateli nebo vrácená agentovi |

Chyba nese kód tak podrobný, aby šlo určit část i krok, kde vznikla, např. `linux/boot_kernel_failed`, ne jen `linux/failed`. Chyba se zapisuje jednou, v místě, které ji zpracuje, s kódem původní příčiny v `cause`.

### Události ze šablony

Moduly šablony hlásí události přes `src/events.rs` (šablona v42 §Hlášení událostí). Vlastní kód appky zapisuje svými typy událostí (§Co se nezapisuje), ne přes `eprintln!` ani volným textem.

- **Napojení:** `events::connect` je první volání v `main()` při spuštění, které má skončit jádrem nebo oknem. Spojka a krátká volání (`--quit`, `--register`, `--version`, úklid při odinstalaci) se nenapojují: výsledek vracejí tomu, kdo je spustil, a úklid by jinak složku `logs/` znovu založil. Soubor vznikne až s prvním záznamem a vždy jako nový s dalším volným `<n>`, takže dva procesy nikdy nepíšou do téhož. Díky tomu se zapíše i start, který skončil chybou dřív, než se proces stal jádrem.
- **Převod:** `level` `warning` na `warn`; pomlčky v kódu události a příčiny na podtržítka; `cause` do `cause`, `os_error` jako číslo chyby systému. `detail` se nikdy neuloží, ani v ladicí verzi. Z `fields` projdou jen pole vyjmenovaná pro danou událost.
- **Část podle modulu:** `core`, `main`, `ipc`, `tray` a `notifications` → `app`; `window` → `window`; `installation` → `install`; `update` → `update`; `mcp` → `mcp`. Neznámý modul se zapíše jako `app`; automatický test hlídá, že každý modul použitý v kostře v převodu je.
- Pád šablona nezachytává, platí §Pád a nefunkční části.

**Selhání instalace.** Instalační skript i instalátor ho zapíšou do `install-failure.txt` v cache. Jádro záznam po startu převezme, smaže a zapíše jako `install_failed` (`component` `install`) s poli `failed_at`, `failed_version` (chybí, když selhání nastalo před načtením popisu vydání), `source` a `step` a s kódem v `cause`; `time` a `version` zůstávají časem zápisu a verzí běžící appky. Nečitelný záznam je `record_unreadable`. Uživateli se už neukazuje, krok a kód viděl při instalaci. Nepodařená tichá aktualizace ve Windows se pozná stejně. Dokud se appka ani jednou nespustí, záznam zůstává jen v cache a kód vidí uživatel v hlášce instalace (známý limit).

## Co se nezapisuje (`logging/R2`)

Základem je výčet povoleného, ne hledání zakázaného: každá událost má v kódu typ s přesně danými poli. Volný text z cizího zdroje (hláška knihovny, systému, Linuxu, gitu, serveru, stránky, agenta) se nezapisuje ani u chyby, jen její kód a číslo.

- Nikdy: hesla, klíče, tokeny, obnovovací kód, obsah souborů, text a argumenty příkazů, jejich výstup, obsah přenášených dat, důvody a popisy psané agentem, hodnoty parametrů nástrojů, názvy a cesty souborů a složek, jméno uživatele.
- **Název programu** je poslední část cesty prvního slova příkazu. Příkaz se rozdělí podle pravidel shellu a úvodní přiřazení `JMENO=hodnota` se přeskočí. Nejde-li rozdělit nebo slovo neodpovídá `[A-Za-z0-9._+-]{1,64}`, zapíše se `unknown`.
- U spojení jen doména, protokol a port, nikdy cesta ani parametry adresy.
- Název a verze klienta se zkrátí na 64 znaků a znaky mimo písmena, číslice, mezeru a `._+-()` se vynechají.
- **Maskování navíc:** v každém textovém poli se před zařazením do fronty nahradí `***` každá známá hodnota tajemství, tedy tajemství projektů včetně řádků podle `features/sandbox/commands.md` §Maskování, hesla vzdálených serverů, token GitHubu, tokeny projektů a obnovovací kód.
- **Pád:** zapíše se místo v kódu (soubor a řádek zdrojového kódu appky) a název vlákna, ne text paniky. Výpis paměti appka nevytváří.

## Opakované chyby (`logging/R3`)

Stejná chyba má stejné `component`, `event`, `error_code`, `cause` a `project_id`. První výskyt se zapíše hned. Další do 10 minut od posledního výskytu se jen počítají; po skončení řady, nejpozději po hodině a při řádném konci jádra vznikne jediný souhrn s `repeat_count` a `first_time`. Náhled a uložený soubor první výskyt a souhrn spojí do jednoho záznamu s počtem. Záznamy o volání nástrojů se neslučují. Zablokovaná spojení se slučují podle projektu, domény, protokolu a portu stejně.

## Bezpečnostní záznamy (`logging/R4`)

| Událost | `actor` |
|---|---|
| povolení, zamítnutí a odebrání domény nebo sady (`network/R12`); doména, protokol, port | kdo rozhodl; navíc `requested_by` |
| návrh, potvrzení, změna a smazání vzdáleného serveru (`remote/R2`), potvrzení otisku; jen `server_id`, adresa, port a `permission` | `agent` u návrhu, jinak `user` |
| připojení a odpojení agenta | `agent` |
| připojení a odpojení GitHubu | `user`; neplatný token `app` |
| zapnutí a vypnutí zálohy projektu a zálohy nastavení | `user`, nebo `agent`, zapnul-li ji nástrojem bez potvrzení |
| odmítnutý pokus o překročení hranic (`boundary_rejected`) s druhem: cesta mimo projekt, chráněný soubor, nepovolená doména, neplatný token projektu, server nebo soubory jiného projektu, cesta mimo složku serveru, spojení na jádro od jiného uživatele | `agent`; u spojení od jiného uživatele `app` |

Ruční úprava `projects.yaml`, která mění výjimky nebo servery, se zapíše jako `user` s `source: file`.

Odmítnuté pokusy se slučují jako opakované chyby. Aby je agent nemohl použít k vytlačení starších záznamů, zapíše se jich nejvýš 100 různých za hodinu na projekt a nad to jen souhrn s počtem.

**Doplňky a virtualizace.** Komponenta `addons` zapisuje `addon_install` a `addon_uninstall` (pole `addon_id`, `actor`, `duration_ms`, `result` s kódem z `features/app/addons.md`, žádný výstup `apt`), `addon_request` a její výsledek (`actor` `user`). Komponenta `linux` u každého startu zapisuje `acceleration` (`whpx`, `kvm`, `apple`, `tcg`) a při návratu z WHPX na TCG `acceleration_fallback` s kódem příčiny; zapnutí zrychlení (`vm_acceleration_enable`) má `result` s kódem `dism` nebo `uac_denied`.

## Pád a nefunkční části (`logging/R5`)

| Co | Jak se pozná |
|---|---|
| nečekaný konec jádra | jádro při startu založí v `logs/` soubor `running` a při řádném konci i při odhlášení ho smaže. Najde-li ho při startu, předchozí běh skončil nečekaně: zapíše `core_crashed` s časem posledního záznamu. Vypnutí počítače bez řádného konce se pozná podle času startu systému a jako pád se neukazuje |
| nečekaný konec okna, emulátoru, prohlížeče v Linuxu (konec kanálu `browser-run`) nebo spojení s Linuxem | jádro sleduje konec procesu nebo spojení, o který samo nežádalo |
| opakované selhání | táž chyba appky potřetí během 10 minut. Nepočítají se nenulový kód příkazu, zablokovaná spojení, zamítnutí uživatelem ani chybné parametry od agenta |
| Linux neodpovídá | ve stavu `running` se jádro každých 30 s zeptá řídicím spojením; bez odpovědi 120 s. Po probuzení počítače se čas počítá znovu. Dlouhý start není porucha (`sandbox/R10`) |

Uživateli se to ukáže jako chyba podle `ui.md` §Chyby s tlačítkem Spustit diagnostiku (`features/app/diagnostics.md`); ikona je ve stavu `error` a upozornění přijde jednou. Pád jádra ohlásí okno, je-li otevřené, jinak jádro po dalším startu. U neodpovídajícího Linuxu je navíc tlačítko Vypnout Linux; appka ho sama neukončí, aby nepřerušila rozpracovaný příkaz. Chyba zmizí, když část zase funguje, nebo ji uživatel zavře. Dotaz na Linux se nepočítá jako činnost, automatickému vypnutí nebrání.

## Uložení do souboru (`logging/R6`)

Oddíl **Záznamy** v Nastavení, v obou režimech okna, s textem: „Záznamy zůstávají v tomto počítači. Nikam se samy neodesílají a staré se mažou samy.“

- **Prohlédnout obsah** ukáže přesně to, co by se uložilo, s textem: „Záznamy neobsahují hesla, obsah souborů ani výstup příkazů. Obsahují časy, názvy spuštěných programů, adresy vzdálených serverů a domény.“ Tlačítka Uložit do souboru a Zavřít. Dlouhý obsah se vykresluje jen viditelnou částí.
- **Uložit do souboru** otevře systémový výběr místa s názvem `boxmybot-logs-<YYYY-MM-DD>.jsonl`. Z náhledu se uloží týž obsah, který uživatel viděl. Na prvním řádku je verze appky, systém, procesor a paměť, pak provozní i bezpečnostní záznamy seřazené podle času.
- Soubor se píše pod dočasným jménem a po dokončení přejmenuje. Po úspěchu: „Soubor je uložený. Můžete ho předat podpoře nebo své AI.“ Při chybě okno řekne důvod, např. „Na disku není dost místa. Uvolněte místo a zkuste to znovu.“, a nabídne Zkusit znovu; neúplný soubor nezůstane.

Appka záznamy nikam neodesílá a nejsou součástí zálohy nastavení.

## Smazání

Odinstalace smaže celou složku `logs/` vždy, i bez volby smazat data (`platform/R13`, `features/app/distribution.md` §Odinstalace). Smazání projektu záznamy nemění, nesou jen jeho `project_id` a zaniknou věkem. Se složkou `logs/` zmizí i nepřevzatý `install-failure.txt` v cache.

## Akceptační kritéria

1. Automatický test uměle vyvolá chybu v každé části z tabulky §Provozní události a jen ze záznamů určí část a krok; záznamy jednoho volání mají stejné `request_id`, i když volání spustilo Linux a zablokovalo se mu spojení (`logging/R1`).
2. Automatický test projde všechny soubory v `logs/` i uložený soubor po běhu se zkušebním tajemstvím, souborem (hledá se jeho obsah, název i cesta) a argumenty příkazu (i jako `X="a b" program`), při chybě každé části a po pádu appky; nic z toho v nich není, ani název projektu a jméno uživatele (`logging/R2`).
3. S posunutým časem zmizí provozní záznamy po 14 a bezpečnostní po 90 dnech; při zaplnění nepřekročí 50 a 5 MB a ubývají nejstarší (`logging/R3`).
4. Tisíc stejných chyb je v uloženém souboru jeden záznam s počtem 1000 (`logging/R3`).
5. Se složkou `logs/` bez práva zápisu a s plným diskem appka dál provádí volání agenta (`logging/R3`).
6. Každé rozhodnutí z tabulky §Bezpečnostní záznamy vytvoří záznam se správným `actor`; tisíc pokusů o různé nepovolené domény starší záznamy nevytlačí (`logging/R4`).
7. Žádný nástroj ani příkaz agenta soubor v `logs/` nepřečte, nezmění ani nesmaže (`logging/R4`).
8. Násilně ukončené jádro, okno, emulátor a prohlížeč v Linuxu i pozastavený Linux vedou každé k jedné srozumitelné chybě s nabídkou diagnostiky; řádné ukončení a vypnutí počítače ne (`logging/R5`).
9. Uložený soubor se shoduje s náhledem; při plném disku nezůstane neúplný soubor a okno nabídne Zkusit znovu. Bez stisku tlačítka appka se záznamy nic neodešle (`logging/R6`).
10. Po odinstalaci bez volby smazat data složka `logs/` ani `install-failure.txt` neexistují (`platform/R13`).
11. Událost šablony s cestou, adresou a jménem uživatele v `detail` se zapíše s kódem a příčinou, ale bez `detail` (`logging/R1`, `logging/R2`).
12. Po nepodařené instalaci a další úspěšné je v záznamech jediné `install_failed` se správným krokem, kódem a časem selhání; poškozený `install-failure.txt` start appky nezastaví (`logging/R1`).
