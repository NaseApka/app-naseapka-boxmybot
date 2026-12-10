# Entity a slovník

Appka nemá databázi ani plněný obsah. Drží konfiguraci, stav a tajemství v těchto úložištích:

| Úložiště | Kde | Co |
|---|---|---|
| `settings.yaml` | adresář nastavení šablony | nastavení appky; rozšiřuje `Settings` ze šablony |
| `projects.yaml` | adresář nastavení šablony | uživatelem upravitelná nastavení projektů (`network/R6`) |
| `state.yaml` | místní data (`Kind::LocalData`) | stav, který uživatel ručně nemění; patří k diskům Linuxu na tomto počítači |
| disky Linuxu | místní data | `data.qcow2` (až 32 GB), dočasný `swap.qcow2` (až 2 GB) |
| kopie spojky pro Codex | místní data | `features/mcp/connection.md` |
| úložiště pověření Windows | Credential Manager uživatele | všechna tajemství (`mcp/R18`, `projects/R9`) |

Zápis YAML je atomický (dočasný soubor a přejmenování). Žádná data appky neleží v kořenovém adresáři ani ve složce projektu (`projects/R15`).

## Slovník

| Pojem | Identifikátor | Význam |
|---|---|---|
| kořenový adresář | `root_dir` | jediný adresář ve Windows, jehož podsložky jsou projekty (`projects/R1`) |
| projekt | `Project` | přímá podsložka kořenového adresáře |
| linuxové jméno projektu | `linux_user` | uživatel a název domova projektu |
| výjimka domény | `DomainException` | doména povolená jednomu projektu nad výchozí seznam (`network/R5`) |
| výchozí seznam domén | `DEFAULT_DOMAINS` | domény povolené všem projektům (`network/R4`) |
| zamítnutá doména | `BlockedDomain` | doména, ke které byl přístup zablokován (`network/R10`) |
| žádost o doménu | `DomainRequest` | výslovná žádost agenta čekající na uživatele (`network/R12`) |
| agent řídí výjimky sám | `agent_manages_domains` | nastavení projektu (`network/R9`) |
| tajemství projektu | `ProjectSecret` | pojmenovaná hodnota předávaná příkazům (`projects/R9`) |
| propojení | `Connection` | jeden spárovaný klient s vlastním tokenem (`mcp/R5`) |
| párovací kód | `pairing_code` | jednorázový kód, za který klient dostane token |
| spojka | `connector` (binárka `<app-id>-connect`) | malý program, který agent spouští; předává MCP mezi agentem a jádrem |
| jádro | `core` | trvale běžící proces s ikonou a MCP serverem |
| okno | `window` | samostatný proces s uživatelským rozhraním |
| Linux | `vm` | emulovaný Linux (`sandbox/R1`) |
| příkaz na pozadí | `BackgroundCommand` | běžící příkaz bez čekání na výsledek (`mcp/R15`) |
| zpřístupněný server | `PublishedServer` | server z Linuxu dostupný na tomto počítači (`network/R1`) |
| záloha projektu | `Backup` | vazba projektu na repozitář na GitHubu (`github/R3`) |
| účet GitHub | `GithubAccount` | jediný připojený účet (`github/R2`) |
| žádost o zálohu | `BackupRequest` | zapnutí zálohy projektu s vlastním gitem čekající na uživatele (`github/R10`) |
| chráněná cesta | `protected_path` | soubor, který agent smí jen číst (`projects/R16`) |
| vynechaný soubor | `WithheldFile` | chráněný soubor z GitHubu, který ve Windows není, protože ho uživatel nepřidal (`github/R11`) |
| chybějící projekt | `missing` | projekt s daty v appce, jehož složka neexistuje (`projects/R17`) |

## Settings (`settings.yaml`)

Navíc proti šabloně:

| Pole | Hodnota | Výchozí |
|---|---|---|
| `root_dir` | absolutní cesta, nebo nevyplněno před prvním nastavením | nevyplněno |
| `vm_memory_mb` | 512, 1024, 2048, 4096; nejvýš polovina paměti počítače (`platform/R8`) | 512 |

## Project

Projekty se zjišťují z disku: projekt je každá přímá podsložka `root_dir`. Soubory přímo v kořenu a podsložky, které jsou odkazem (symlink, junction), projekt nejsou (`projects/R14`).

- Agent projekt určuje **přesným názvem složky** v aktuálním kořenovém adresáři (porovnává se bez ohledu na velikost písmen, jako ve Windows).
- **Data projektu patří k úplné cestě složky** (bez ohledu na velikost písmen), ne k názvu (`projects/R17`). Projekt má data, když má záznam v `state.yaml`; ten vznikne až prvním použitím v Linuxu nebo prvním uložením nastavení, výjimky, tajemství, portu, zálohy či zamítnuté domény. Pouhé zobrazení v seznamu ho nezaloží. Záznam dostane náhodné `project_id`, pod kterým jsou i tajemství v úložišti pověření.
- Záznam v aktuálním kořenovém adresáři bez existující složky je projekt ve stavu `missing`. Není-li dostupný sám kořenový adresář, jde o chybu kořene (`ui.md` §Chyby), ne o chybějící projekty. Záznamy z jiného kořene se neukazují ani nemění.
- `linux_user` vznikne při prvním použití (`projects/R2`) a už se nemění: název malými písmeny bez diakritiky, znaky mimo `[a-z0-9-]` se nahradí `-`, nezačíná-li písmenem, předřadí se `p-`, nejvýš 28 znaků; kolize a rezervovaná jména (`root`, `gitsvc`, …) řeší přípona `-2`, `-3`. Je v `state.yaml`.

`projects.yaml` (klíč = úplná cesta složky):

| Pole | Typ | Výchozí |
|---|---|---|
| `agent_manages_domains` | ano/ne | ne |
| `allowed_domains` | seznam vzorů domén | prázdný |

Soubor smí upravit i uživatel. Appka jeho změnu načte za běhu. Neplatný soubor nepřepíše, dál používá poslední platnou verzi a v okně ukáže chybu s řádkem; při startu bez platné verze platí jen výchozí domény a žádné výjimky.

`state.yaml` u projektu: `project_id`, `path`, `linux_user`, `ports` (seřazený seznam čísel portů, `network/R1`), `blocked_domains`, `agent_originated_domains` (§DomainException), `backup` (zapnuto, repozitář, název vzdáleného repozitáře, čas posledního odeslání), `withheld_files`. Dále globálně `pending_home_removals` (linuxoví uživatelé čekající na úklid), `connections`, `installed_packages`, `github_account` (login, číselné id; bez tokenu), `autostart_initialized` (`ui.md` §Nastavení).

## DomainException

Vzor je doménové jméno, nebo `*.` následované doménou o nejméně dvou částech (`*.microsoft.com`; `*` ani `*.com` neplatí). `*.x.y` platí pro všechny subdomény libovolné hloubky, ne pro `x.y` samotnou. Ukládá se malými písmeny v punycode, zobrazuje v původním znění. IP adresa, port, schéma ani cesta neplatí; vloží-li uživatel celou adresu, appka nabídne její doménu. Duplicity se nezakládají.

Původ výjimky: `agent_originated_domains` v `state.yaml` obsahuje vzory, jejichž jméno navrhl agent, tedy přidané přes `request_domain` (samočinně i tlačítkem Povolit) a zaškrtnutím v seznamu zamítnutých domén. Vše ostatní v `allowed_domains`, zapsané v detailu projektu i ručně v souboru, platí za zadané uživatelem. Zadá-li uživatel v detailu projektu vzor, který už ve výjimkách je, jen se z `agent_originated_domains` odebere. Vzor, který zmizí z `allowed_domains`, zmizí i odsud. Původ rozhoduje jen o přístupu do místní sítě (`features/network/domains.md`).

## BlockedDomain

`domain`, `last_at`, `count`. V projektu je doména jednou; drží se 200 posledních. Po povolení domény (přímo i vzorem) záznam zmizí.

## ProjectSecret

Jméno `[A-Z_][A-Z0-9_]*`, jedinečné v projektu; jména, kterými appka řídí prostředí (`PATH`, `HOME`, `USER`, `SHELL`, `LD_*`, `GIT_*`, `*_PROXY`, `UV_*`), odmítne. Hodnota má nejméně 4 znaky (kratší nejde bezpečně maskovat) a nejvýš 2 560 bajtů v UTF-8, což je limit jedné položky úložiště pověření Windows; ukládá se jako bajty UTF-8, ne jako text UTF-16, který by limit zmenšil na polovinu. Delší hodnotu okno odmítne s vysvětlením, že je příliš dlouhá, a nic neuloží; na více položek se nedělí. Jména i hodnoty jsou v úložišti pověření; po uložení se hodnota už nezobrazí, jde jen nahradit nebo smazat.

## Connection

`id` (náhodné), `kind` (`claude_desktop`, `codex`), `created_at`, `last_seen_at`, jméno a verze klienta z MCP `initialize`. Token je jen v úložišti pověření.

## Životní cyklus vztahů projektu

| Operace | Složka ve Windows | Domov, uživatel a kopie repozitáře v Linuxu | Příkazy a zpřístupněné servery | Data projektu v appce (tajemství, výjimky a zamítnuté domény, nastavení, porty, vazba zálohy) | Repozitář na GitHubu |
|---|---|---|---|---|---|
| Obnova prostředí (`projects/R7`) | beze změny | domov se založí znovu prázdný | ukončí se | beze změny | beze změny |
| Smazání projektu (`projects/R8`) | do koše | smažou se natrvalo | ukončí se | smažou se natrvalo | beze změny |
| Složka zmizela (`projects/R17`) | – | beze změny | ukončí se | beze změny, projekt je `missing` | beze změny |
| Složka se vrátila na původní místo | – | beze změny | – | zase platí | beze změny |
| Přejmenování složky ve Windows | – | zůstanou u původní cesty | ukončí se | zůstanou u původní cesty; nový název je nový projekt bez dat | beze změny |
| Připojení k jiné složce | beze změny | přejdou k ní | – | přejdou k ní | beze změny |
| Smazání dat chybějícího projektu | – | smažou se natrvalo | – | smažou se natrvalo | beze změny |
| Změna kořenového adresáře | beze změny | beze změny | ukončí se | beze změny, neukazují se; po návratu zase platí | beze změny |
| Vypnutí zálohy (`github/R9`) | beze změny | beze změny | beze změny | vazba zálohy se vypne | beze změny |
| Odpojení účtu GitHub (`github/R2`) | beze změny | beze změny | beze změny | beze změny, odesílání selže | beze změny |

Dokud je linuxový uživatel v `pending_home_removals`, jeho jméno nový projekt nedostane.
