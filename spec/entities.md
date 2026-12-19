# Entity a slovník

Appka nemá databázi ani plněný obsah. Drží konfiguraci, stav a tajemství v těchto úložištích:

| Úložiště | Kde | Co |
|---|---|---|
| `settings.yaml` | adresář nastavení šablony | nastavení appky; rozšiřuje `Settings` ze šablony |
| `projects.yaml` | adresář nastavení šablony | uživatelem upravitelná nastavení projektů (`network/R6`) |
| `state.yaml` | místní data (`Kind::LocalData`) | stav, který uživatel ručně nemění; patří k diskům Linuxu na tomto počítači |
| disky Linuxu | místní data | `data.qcow2` (až 32 GB), dočasný `swap.qcow2` (až 2 GB); na Macu s příponou `.img` |
| kopie spojky pro Codex | místní data | `features/mcp/connection.md` |
| úložiště pověření | Správce pověření ve Windows, na Macu `vault.bin` v místních datech s klíčem v Klíčence (`macos.md` §Tajemství), klíčenka GNOME na Ubuntu | všechna tajemství (`mcp/R18`, `projects/R9`) |

Zápis YAML je atomický (dočasný soubor a přejmenování). Žádná data appky neleží v kořenovém adresáři ani ve složce projektu (`projects/R15`).

## Slovník

| Pojem | Identifikátor | Význam |
|---|---|---|
| kořenový adresář | `root_dir` | jediný adresář na počítači uživatele, jehož podsložky jsou projekty (`projects/R1`) |
| projekt | `Project` | přímá podsložka kořenového adresáře |
| linuxové jméno projektu | `linux_user` | uživatel a název domova projektu |
| povolení adresy | `DomainException` | doména, protokol a port povolené jednomu projektu nad výchozí seznam (`network/R5`) |
| sada adres | `AllowedSet` | připravený seznam adres služby (`network/R18`) |
| trezor tajemství (Mac) | `Vault`, soubor `vault.bin`, klíč `vault-key` | zašifrovaná mapa tajemství na Macu s jediným klíčem v Klíčence (`mcp/R18`, `platform/R5`) |
| výchozí seznam domén | `DEFAULT_DOMAINS` | domény povolené všem projektům (`network/R4`) |
| zablokované spojení | `BlockedConnection` | spojení, které appka nepustila (`network/R10`) |
| žádost o doménu | `DomainRequest` | výslovná žádost agenta čekající na uživatele (`network/R12`) |
| tajemství projektu | `ProjectSecret` | pojmenovaná hodnota předávaná příkazům (`projects/R9`) |
| připojený agent | `AgentClient` | agent, který se k appce aspoň jednou připojil (`mcp/R4`) |
| spojka | `connector` (binárka `<app-id>-connect`) | malý program, který agent spouští; předává MCP mezi agentem a jádrem |
| jádro | `core` | trvale běžící proces s ikonou a MCP serverem |
| okno | `window` | samostatný proces s uživatelským rozhraním |
| Linux | `vm` | izolovaný Linux: ve Windows emulovaný, na Macu virtuální počítač, na Ubuntu QEMU s KVM, nebo emulovaný (`sandbox/R1`) |
| povolení projektu | `ProjectGrant` | povolení agenta pracovat v projektu s tokenem (`mcp/R6`, `mcp/R22`) |
| zastavení práce | `work_stopped` | stav po tlačítku Zastavit práci (`ui/R14`) |
| stav práce na projektu | `ProjectActivity` | kdo s projektem pracuje a v jakém stavu je jeho Linux, jen v paměti (`ui/R13`) |
| příkaz na pozadí | `BackgroundCommand` | běžící příkaz bez čekání na výsledek (`mcp/R15`) |
| zpřístupněný server | `PublishedServer` | server z Linuxu dostupný na tomto počítači (`network/R1`) |
| záloha projektu | `Backup` | vazba projektu na repozitář na GitHubu (`github/R3`) |
| účet GitHub | `GithubAccount` | jediný připojený účet (`github/R2`) |
| žádost o zálohu | `BackupRequest` | zapnutí zálohy projektu s vlastním gitem čekající na uživatele (`github/R10`) |
| chráněná cesta | `protected_path` | soubor, který agent smí jen číst (`projects/R16`) |
| vynechaný soubor | `WithheldFile` | chráněný soubor z GitHubu, který na počítači není, protože ho uživatel nepřidal (`github/R11`) |
| chybějící projekt | `missing` | projekt s daty v appce, jehož složka neexistuje (`projects/R17`) |
| změna | `Change` (větev `change/…`) | pojmenovaná rozdělaná práce v projektu s gitem (`github/R15`) |
| uložený stav | `SavedState` (commit) | uložený stav změny (`github/R5`) |
| verze | `Version` (značka `v<N>`) | označený přijatý stav hlavní větve (`github/R16`) |
| hlavní větev | `main_branch` | větev, do které se změny přijímají (`github/R15`) |
| záloha nastavení | `SettingsBackup` | servisní repozitář `boxmybot-settings` se zálohou nastavení a zašifrovaných hesel (`backup/R1`) |
| obnovovací kód | `recovery_code` | kód, kterým se šifrují a obnovují zálohovaná hesla (`backup/R3`) |
| záloha v servisním repozitáři | `backup_id` | náhodné id složky jedné zálohy; výchozí „Hlavní záloha“ (`backup/R1`, `backup/R7`) |
| vzdálený server | `RemoteServer` | server SFTP/FTPS nastavený u projektu (`remote/R2`) |
| oprávnění serveru | `permission` | `read`, `read_write`, `read_write_delete` (`remote/R5`) |
| šablona projektu | `ProjectTemplate` | přidaný zip se soubory a nastavením nového projektu (`templates/R2`) |
| úvodní prompt | `template_prompt` | text šablony pro agenta (`templates/R7`) |
| úvodní obrazovka | `onboarding` | volba samostatného účtu před prvním použitím (`ui/R11`) |
| záznam o činnosti | `LogRecord` | provozní nebo bezpečnostní záznam (`logging/R1`, `logging/R4`) |
| číslo požadavku | `request_id` | spojuje záznamy jednoho volání agenta (`logging/R1`) |
| režim okna | `ui_mode` | začátečnický nebo pokročilý (`ui/R12`) |

## Settings (`settings.yaml`)

Navíc proti šabloně:

| Pole | Hodnota | Výchozí |
|---|---|---|
| `root_dir` | absolutní cesta, nebo nevyplněno před prvním nastavením | nevyplněno |
| `vm_memory_mb` | 512, 1024, 2048, 4096; nejvýš polovina paměti počítače (`platform/R8`) | 512 |
| `ui_mode` | `beginner`, `advanced` (`ui/R12`) | `beginner` |

## Project

Projekty se zjišťují z disku: projekt je každá přímá podsložka `root_dir`. Soubory přímo v kořenu a podsložky, které jsou odkazem (symlink, junction), projekt nejsou (`projects/R14`).

- Agent projekt určuje **přesným názvem složky** v aktuálním kořenovém adresáři (porovnává se bez ohledu na velikost písmen).
- **Data projektu patří k úplné cestě složky** (bez ohledu na velikost písmen), ne k názvu (`projects/R17`). Projekt má data, když má záznam v `state.yaml`; ten vznikne až prvním použitím v Linuxu nebo prvním uložením nastavení, výjimky, tajemství, portu, zálohy, vzdáleného serveru či zablokovaného spojení. Pouhé zobrazení v seznamu ho nezaloží. Záznam dostane náhodné `project_id`, pod kterým jsou i tajemství v úložišti pověření.
- Záznam v aktuálním kořenovém adresáři bez existující složky je projekt ve stavu `missing`. Není-li dostupný sám kořenový adresář, jde o chybu kořene (`ui.md` §Chyby), ne o chybějící projekty. Záznamy z jiného kořene se neukazují ani nemění.
- `linux_user` vznikne při prvním použití (`projects/R2`) a už se nemění: název malými písmeny bez diakritiky, znaky mimo `[a-z0-9-]` se nahradí `-`, nezačíná-li písmenem, předřadí se `p-`, nejvýš 28 znaků; kolize a rezervovaná jména (`root`, …) řeší přípona `-2`, `-3`. Je v `state.yaml`.

`projects.yaml` (klíč = úplná cesta složky):

| Pole | Typ | Výchozí |
|---|---|---|
| `allowed_domains` | seznam `{pattern, protocol, port}` | prázdný |
| `allowed_sets` | seznam `{id, version}` | prázdný |
| `remote_servers` | seznam `RemoteServer` bez hesel | prázdný |

Soubor smí upravit i uživatel. Appka jeho změnu načte za běhu. Neplatný soubor nepřepíše, dál používá poslední platnou verzi a v okně ukáže chybu s řádkem; při startu bez platné verze platí jen výchozí domény a žádné výjimky.

`state.yaml` u projektu: `project_id`, `path`, `linux_user`, `ports` (seřazený seznam čísel portů, `network/R1`), `blocked_connections`, `agent_originated_domains` (§DomainException), `backup` (zapnuto, repozitář, název vzdáleného repozitáře, čas posledního odeslání), `withheld_files`, `template_id`, `template_version`, u vzdálených serverů `uploaded_paths`. Dále globálně `pending_home_removals` (linuxoví uživatelé čekající na úklid), `agent_clients`, `installed_packages`, `github_account` (login, číselné id; bez tokenu), `autostart_initialized` (`ui.md` §Nastavení), `account_choice` (`this_account` | `separate`; chybí = ukáže se úvodní obrazovka, `ui/R11`), `tray_promoted` (ikona ve Windows už byla jednou zviditelněna, `ui/R6`), `settings_backup` (§SettingsBackup), `project_grants` (§ProjectGrant), `work_stopped` (`true`, čas a seznam přerušeného, `ui/R14`).

## DomainException

Vzor je doménové jméno, nebo `*.` následované doménou o nejméně dvou částech (`*.microsoft.com`; `*` ani `*.com` neplatí). `*.x.y` platí pro všechny subdomény libovolné hloubky, ne pro `x.y` samotnou. Ukládá se malými písmeny v punycode, zobrazuje v původním znění. `protocol` je `https`, `http`, `ssh`, `ftps` nebo `tcp` (`features/network/domains.md` §Protokoly), `port` 1–65535. Vzor s `*.` jen u `https` a `http` (`network/R3`). IP adresa, schéma ani cesta neplatí; vloží-li uživatel celou adresu, appka nabídne její doménu. Duplicita je stejná trojice, nezakládá se.

Původ výjimky: `agent_originated_domains` v `state.yaml` obsahuje vzory, jejichž jméno navrhl agent, tedy přidané přes `request_domain` (samočinně i tlačítkem Povolit) a zaškrtnutím v seznamu zablokovaných spojení. Klíčem je trojice, ne jen vzor. Vše ostatní v `allowed_domains`, zapsané v detailu projektu i ručně v souboru, platí za zadané uživatelem. Zadá-li uživatel v detailu projektu vzor, který už ve výjimkách je, jen se z `agent_originated_domains` odebere. Vzor, který zmizí z `allowed_domains`, zmizí i odsud. Původ rozhoduje jen o přístupu do místní sítě (`features/network/domains.md`).

## BlockedConnection

`domain` (nebo adresa), `port`, `protocol` (rozpoznaný, nebo `unknown`), `reason` (`features/network/domains.md` §Zablokovaná spojení), `last_at`, `count`. V projektu je trojice jednou; drží se 200 posledních. Po jejím povolení záznam zmizí.

## AllowedSet

`id` a přijatá `version`; obsah verze je v kódu (`features/network/domains.md` §Sady).

## RemoteServer

Pole a uložení v `features/remote/files.md` §Vzdálený server. V `projects.yaml` u projektu, heslo a klíč v úložišti pověření pod `project_id`/`server_id`; v `state.yaml` u serveru `uploaded_paths`.

## ProjectTemplate

`templates.yaml` v datech appky: `id`, `name`, `description`, `author`, `version`, `license_text`, `license_accepted_at`, `protected_paths_confirmed`; zip v `templates/<id>/<version>.zip`. U projektu v `state.yaml` `template_id`, `template_version`.

## SettingsBackup

`state.yaml` globálně `settings_backup`: zapnuto, repozitář, `backup_id` (kam tento počítač zálohuje), `secrets_enabled`, čas posledního úspěchu, poslední chyba. Identita age v úložišti pověření.

## Change, Version

Neukládají se v datech appky, odvozují se z gitu projektu (`features/github/changes.md` §Pojmy). Smazáním projektu ani obnovou prostředí se nemění, žijí ve složce projektu a na GitHubu.

## ProjectSecret

Jméno `[A-Z_][A-Z0-9_]*`, jedinečné v projektu; jména, kterými appka řídí prostředí (`PATH`, `HOME`, `USER`, `SHELL`, `LD_*`, `GIT_*`, `*_PROXY`, `UV_*`), odmítne. Hodnota má nejméně 4 znaky (kratší nejde bezpečně maskovat) a nejvýš 2 560 bajtů v UTF-8, což je limit jedné položky úložiště pověření Windows; ukládá se jako bajty UTF-8, ne jako text UTF-16, který by limit zmenšil na polovinu. Delší hodnotu okno odmítne s vysvětlením, že je příliš dlouhá, a nic neuloží; na více položek se nedělí. Jména i hodnoty jsou v úložišti pověření; po uložení se hodnota už nezobrazí, jde jen nahradit nebo smazat.

## AgentClient

`name` (klíč) a `version` z MCP `initialize`, nebo u protokolu bez něj z údajů o klientovi v požadavku (`features/mcp/connection.md` §Přehled agentů), `last_seen_at`. Drží se 10 naposledy připojených.

## ProjectGrant

`state.yaml` globálně `project_grants`: `grant_id`, `project_id`, `token_sha256`, `client_name` (při povolení), `granted_at`, `last_used_at`. Platné, dokud `last_used_at` není starší než 7 dní. Odebrání a vypršení záznam smaže. Smazáním projektu se smažou jeho povolení (`features/mcp/project-access.md`).

## ProjectActivity

Jen v paměti jádra, neukládá se (`ui/R13`). Klíč `project_id`; `agents` (seznam: `client_name`, `connection_id`, `last_request_at`), `linux_state` (`stopped` | `starting` | `running_unused` | `running`; `running` jen s přihlášeným uživatelem projektu, `running_unused`, když Linux běží bez něj), `background_command_count`. Smazáním projektu zaniká.

## Životní cyklus vztahů projektu

| Operace | Složka na počítači | Domov a uživatel v Linuxu | Příkazy a zpřístupněné servery | Data projektu v appce (tajemství, výjimky a zablokovaná spojení, vzdálené servery s hesly a klíči, nastavení, porty, vazba zálohy) | Repozitář na GitHubu | Záloha nastavení |
|---|---|---|---|---|---|---|
| Obnova prostředí (`projects/R7`) | beze změny | domov se založí znovu prázdný | ukončí se | beze změny | beze změny | beze změny |
| Smazání projektu (`projects/R8`) | do koše | smažou se natrvalo | ukončí se | smažou se natrvalo | beze změny | projekt zmizí z další zálohy, historie zůstane |
| Složka zmizela (`projects/R17`) | – | beze změny | ukončí se | beze změny, projekt je `missing` | beze změny | beze změny |
| Složka se vrátila na původní místo | – | beze změny | – | zase platí | beze změny | beze změny |
| Přejmenování složky na počítači | – | zůstanou u původní cesty | ukončí se | zůstanou u původní cesty; nový název je nový projekt bez dat | beze změny | beze změny |
| Připojení k jiné složce | beze změny | přejdou k ní | – | přejdou k ní | beze změny | beze změny |
| Smazání dat chybějícího projektu | – | smažou se natrvalo | – | smažou se natrvalo | beze změny | projekt zmizí z další zálohy, historie zůstane |
| Změna kořenového adresáře | beze změny | beze změny | ukončí se | beze změny, neukazují se; po návratu zase platí | beze změny | beze změny |
| Vypnutí zálohy (`github/R9`) | beze změny | beze změny | beze změny | vazba zálohy se vypne | beze změny | beze změny |
| Odpojení účtu GitHub (`github/R2`) | beze změny | beze změny | beze změny | beze změny, odesílání selže | beze změny | beze změny |

Povolení projektů (`ProjectGrant`) sledují data projektu v appce: smazání projektu i smazání dat chybějícího projektu je zruší, připojení k jiné složce je přenese, nový název po přejmenování je nový projekt bez povolení. Záznamy o činnosti (`LogRecord`) se smazáním projektu nemění (`features/app/logging.md` §Smazání). Odpojení a vypršení povolení popisuje `features/mcp/project-access.md`.

Dokud je linuxový uživatel v `pending_home_removals`, jeho jméno nový projekt nedostane.
