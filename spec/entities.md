# Entity a slovník

Appka nemá databázi ani plněný obsah. Drží konfiguraci, stav a tajemství v těchto úložištích:

| Úložiště | Kde | Co |
|---|---|---|
| `settings.yaml` | adresář nastavení šablony | nastavení appky; rozšiřuje `Settings` ze šablony |
| `projects.yaml` | adresář nastavení šablony | uživatelem upravitelná nastavení projektů (`network/R6`) |
| `state.yaml` | místní data (`Kind::LocalData`) | stav, který uživatel ručně nemění; patří k diskům Linuxu na tomto počítači |
| disky Linuxu | místní data | `data.qcow2` s domovy (až 32 GB), `system.qcow2` se systémovou částí (až 16 GB), dočasný `swap.qcow2` (až 2 GB); na Macu s příponou `.img` (`features/sandbox/linux.md` §Disky) |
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
| nastavení počítače | `machine_settings` | vrstva zálohy patřící jen jednomu počítači, id `machine_id` (`backup/R7`) |
| sdílené nastavení appky | `shared_app_settings` | vrstva zálohy společná všem počítačům (`backup/R7`) |
| sdílené nastavení projektů | `shared_project_settings` | vrstva zálohy s nastavením projektů společná všem počítačům (`backup/R7`) |
| synchronizace | `sync` | sloučení sdílených vrstev po položkách, platí novější (`backup/R7`) |
| vzdálený server | `RemoteServer` | server SFTP/FTPS nastavený u projektu (`remote/R2`) |
| oprávnění serveru | `permission` | `read`, `read_write` (`remote/R5`) |
| šablona projektu | `ProjectTemplate` | přidaná šablona s identifikátorem, názvem a verzemi, ze které vznikají projekty (`templates/R2`, `templates/R9`) |
| verze šablony | `TemplateVersion` | jeden zip šablony s číslem verze a migračními pokyny (`templates/R9`) |
| popis šablony | `boxmybot-template.yaml` | soubor v zipu s `id`, `name`, `version` (`templates/R9`) |
| podpis verze | `boxmybot-signature.sig` | podpis SSH otisku obsahu verze klíčem autora (`templates/R15`) |
| klíč autora | `public_key` | veřejný klíč Ed25519, proti kterému appka ověřuje další verze (`templates/R15`) |
| migrační pokyny | `boxmybot-migration.md` | pokyny pro agenta k převodu z předchozí verze (`templates/R9`) |
| zdroj šablony | `TemplateSource` (`file`, `url`) | soubor, nebo tajný odkaz (`templates/R10`) |
| vazba projektu na šablonu | `ProjectTemplateLink` | šablona a zapracovaná verze projektu (`templates/R1`, `templates/R13`) |
| žádost o verzi šablony | `TemplateUpdateRequest` | nová verze čekající na potvrzení uživatelem, jen v paměti jádra (`templates/R11`) |
| zapracování šablony | `template_migration` | rozpracované převedení projektu na novější verze (`templates/R12`) |
| úvodní obrazovka | `onboarding` | souhlas s licencí před prvním použitím (`ui/R11`) |
| záznam o činnosti | `LogRecord` | provozní nebo bezpečnostní záznam (`logging/R1`, `logging/R4`) |
| číslo požadavku | `request_id` | spojuje záznamy jednoho volání agenta (`logging/R1`) |
| doplněk | `Addon` (`addons::CATALOG`) | sada balíčků Debianu instalovaná do Linuxu na žádost, např. prohlížeč `browser` (`addons/R1`, `features/app/addons.md`) |
| nainstalovaný doplněk | `InstalledAddon` | záznam v `installed_addons` (`addons/R3`) |
| žádost o doplněk | `AddonRequest` | instalace doplňku čekající na uživatele, jen v paměti jádra (`addons/R2`) |
| systémová část Linuxu | `system_disk` | obraz a `system.qcow2`, vše kromě domovů (`sandbox/R16`) |
| režim virtualizace | `VmAcceleration` | `whpx`, `kvm`, `apple` (rychlá), nebo `tcg` (softwarová), jen v paměti jádra (`sandbox/R15`) |
| uživatel prohlížeče | `bmb-browser` | uživatel Linuxu, pod kterým běží prohlížeč bez profilu (`features/browser/page.md`) |
| profil prohlížeče | `BrowserProfile` | pojmenovaná data prohlížeče s přihlášeními, položka nastavení připojovaná k projektu (`browser/R10`) |
| režim pro agenta | `agent_mode` (`view_only`, `full_control`) | co smí agent v prohlížeči s profilem (`browser/R11`) |
| ruční okno | `BrowserWindow` | prohlížeč projektu ovládaný uživatelem v záložce jeho prohlížeče (`browser/R8`) |
| relace agenta v prohlížeči | `BrowserSession` | prohlížeč projektu řízený nástroji `browser_*`, jen v paměti jádra (`browser/R9`) |
| odkaz na prvek | `ref` (`e<N>`) | označení prvku stránky z `browser_snapshot` (`browser/R9`) |
| uzavření projektu | `close_project` | ukončení práce na projektu bez ztráty přístupu agenta (`projects/R19`) |
| datový port | `DataPort` | port virtio-serial vyhrazený přímému SFTP složky jednoho projektu, jen v paměti jádra (`sandbox/R17`) |

## Settings (`settings.yaml`)

Navíc proti šabloně:

| Pole | Hodnota | Výchozí |
|---|---|---|
| `root_dir` | absolutní cesta, nebo nevyplněno před prvním nastavením | nevyplněno |
| `vm_memory_mb` | 512, 1024, 2048, 4096; nejvýš polovina paměti počítače (`platform/R8`) | 512 |

## Project

Projekty se zjišťují z disku: projekt je každá přímá podsložka `root_dir`. Soubory přímo v kořenu a podsložky, které jsou odkazem (symlink, junction), projekt nejsou (`projects/R14`).

- Agent projekt určuje **přesným názvem složky** v aktuálním kořenovém adresáři (porovnává se bez ohledu na velikost písmen).
- **Data projektu patří k úplné cestě složky** (bez ohledu na velikost písmen), ne k názvu (`projects/R17`). Projekt má data, když má záznam v `state.yaml`; ten vznikne až prvním použitím v Linuxu nebo prvním uložením nastavení, výjimky, tajemství, portu, zálohy, vzdáleného serveru, zablokovaného spojení či připojení profilu prohlížeče (Připojit jde proto i u projektu, který agent ještě nepoužil). Pouhé zobrazení v seznamu ho nezaloží. Záznam dostane náhodné `project_id`, pod kterým jsou i tajemství v úložišti pověření.
- Záznam v aktuálním kořenovém adresáři bez existující složky je projekt ve stavu `missing`. Není-li dostupný sám kořenový adresář, jde o chybu kořene (`ui.md` §Chyby), ne o chybějící projekty. Záznamy z jiného kořene se neukazují ani nemění.
- `linux_user` vznikne při prvním použití (`projects/R2`) a už se nemění: název malými písmeny bez diakritiky, znaky mimo `[a-z0-9-]` se nahradí `-`, nezačíná-li písmenem, předřadí se `p-`, nejvýš 28 znaků; kolize a rezervovaná jména (`root`, …) řeší přípona `-2`, `-3`. Je v `state.yaml`.

`projects.yaml` (klíč = úplná cesta složky):

| Pole | Typ | Výchozí |
|---|---|---|
| `allowed_domains` | seznam `{pattern, protocol, port}` | prázdný |
| `allowed_sets` | seznam `{id, version}` | prázdný |
| `remote_servers` | seznam `RemoteServer` bez hesel | prázdný |

Soubor smí upravit i uživatel. Appka jeho změnu načte za běhu. Neplatný soubor nepřepíše, dál používá poslední platnou verzi a v okně ukáže chybu s řádkem; při startu bez platné verze platí jen výchozí domény a žádné výjimky.

`state.yaml` u projektu: `project_id`, `path`, `linux_user`, `ports` (seřazený seznam čísel portů, `network/R1`), `blocked_connections`, `agent_originated_domains` (§DomainException), `backup` (zapnuto, repozitář, název vzdáleného repozitáře, čas posledního odeslání), `withheld_files`, `home_size` a `home_size_measured_at` (`sandbox/R13`). Dále globálně `pending_home_removals` (linuxoví uživatelé čekající na úklid), `agent_clients`, `installed_packages` (vymaže se při výměně systémové části), `installed_addons` (§InstalledAddon), `denied_addons` (id doplňků, jejichž instalaci uživatel odmítl, `addons/R2`), `system_image_id` (id obrazu, nad kterým vznikl `system.qcow2`), `github_account` (login, číselné id; bez tokenu), `autostart_initialized` (`ui.md` §Nastavení), `app_license_accepted_at` (čas souhlasu na úvodní obrazovce, `ui/R11`), `tray_promoted` (ikona ve Windows už byla jednou zviditelněna, `ui/R6`), `settings_backup` (§SettingsBackup), `project_grants` (§ProjectGrant), `work_stopped` (`true`, čas a seznam přerušeného, `ui/R14`), `browser_profiles` (§BrowserProfile), `pending_operations` (seznam rozpracovaných operací: druh `app_install`/`app_update`/`system_swap`/`addon_install`/`addon_uninstall`/`install_package`, cíl, čas začátku; `features/app/repair.md` §Rozpracované operace), `system_disk_unsafe_since` (čas zapnutí zápisu bez vyprazdňování systémové části při instalaci doplňku, `features/app/addons.md` §Instalace); u projektu i `template` (§ProjectTemplateLink).

## DomainException

Vzor je doménové jméno, nebo `*.` následované doménou o nejméně dvou částech (`*.microsoft.com`; `*` ani `*.com` neplatí). `*.x.y` platí pro všechny subdomény libovolné hloubky, ne pro `x.y` samotnou. Ukládá se malými písmeny v punycode, zobrazuje v původním znění. `protocol` je `https`, `http`, `ssh`, `ftps` nebo `tcp` (`features/network/domains.md` §Protokoly), `port` 1–65535. Vzor s `*.` jen u `https` a `http` (`network/R3`). IP adresa, schéma ani cesta neplatí; vloží-li uživatel celou adresu, appka nabídne její doménu. Duplicita je stejná trojice, nezakládá se.

Původ výjimky: `agent_originated_domains` v `state.yaml` obsahuje vzory, jejichž jméno navrhl agent, tedy přidané přes `request_domain` (samočinně i tlačítkem Povolit) a zaškrtnutím v seznamu zablokovaných spojení. Klíčem je trojice, ne jen vzor. Vše ostatní v `allowed_domains`, zapsané v detailu projektu i ručně v souboru, platí za zadané uživatelem. Zadá-li uživatel v detailu projektu vzor, který už ve výjimkách je, jen se z `agent_originated_domains` odebere. Vzor, který zmizí z `allowed_domains`, zmizí i odsud. Původ rozhoduje jen o přístupu do místní sítě (`features/network/domains.md`).

## BlockedConnection

`domain` (nebo adresa), `port`, `protocol` (rozpoznaný, nebo `unknown`), `reason` (`features/network/domains.md` §Zablokovaná spojení), `last_at`, `count`. V projektu je trojice jednou; drží se 200 posledních. Po jejím povolení záznam zmizí.

## AllowedSet

`id` a přijatá `version`; obsah verze je v kódu (`features/network/domains.md` §Sady).

## RemoteServer

Pole a uložení v `features/remote/files.md` §Vzdálený server. V `projects.yaml` u projektu, heslo a klíč v úložišti pověření pod `project_id`/`server_id`.

## ProjectTemplate

`templates.yaml` v datech appky: `template_id` (UUID z `boxmybot-template.yaml`, `features/templates/templates.md` §Formát zipu), `name` a `version` poslední přijaté verze, `public_key` (zapamatovaný klíč autora, `templates/R15`, synchronizuje se se šablonou), `source` (`file`, `url`; odkaz sám je v úložišti pověření pod `template_id`, `templates/R10`), `size`, `added_at`, `protected_paths_confirmed`, `source_state` (`ok`, `invalid_link`, `unavailable`) a `checked_at` poslední kontroly odkazu, se zálohou `updated_at` a `updated_by` (`backup/R7`); zipy verzí v `templates/<template_id>/<version>.zip` (§Uložené verze).

## ProjectTemplateLink

`state.yaml` u projektu `template`: `template_id`, `applied_version` (zapracovaná verze), `pending_versions` (verze potvrzené k zapracování, vzestupně; prázdné = žádné rozpracované zapracování), `protected_confirmed` (potvrzení chráněných souborů pro čekající verze), `saved_state` (commit uloženého stavu před zapracováním), `notes` (chráněné soubory nepřepsané kvůli změně uživatele). `template_id` a `applied_version` jsou položkou sdíleného nastavení projektu (`backup/R7`, `templates/R13`, `features/backup/settings.md`); ostatní pole patří jen tomuto počítači. Vznikne při založení projektu ze šablony (`templates/R1`) nebo obnovou či synchronizací ze sdíleného nastavení a smaže se se záznamem projektu. Odebrání šablony záznam ponechá (`templates/R8`). Žádost o verzi (`TemplateUpdateRequest`) je jen v paměti jádra a vzniká znovu při každé kontrole.

## SettingsBackup

`state.yaml` globálně `settings_backup`: zapnuto, repozitář, `machine_id` (`backup/R7`), `secrets_enabled`, commit poslední synchronizace (poslední společná verze pro slučování), stav (`backed_up`, `pending_upload`, `error`), čas posledního úspěchu, poslední chyba, nepotvrzená upozornění na přepsané položky. Identita age v úložišti pověření. Vrstvy a slučování v `features/backup/settings.md` §Vrstvy a slučování.

## Change, Version

Neukládají se v datech appky, odvozují se z gitu projektu (`features/github/changes.md` §Pojmy). Smazáním projektu ani obnovou prostředí se nemění, žijí ve složce projektu a na GitHubu.

## ProjectSecret

Jméno `[A-Z_][A-Z0-9_]*`, jedinečné v projektu; jména, kterými appka řídí prostředí (`PATH`, `HOME`, `USER`, `SHELL`, `LD_*`, `GIT_*`, `*_PROXY`, `UV_*`), odmítne. Hodnota má nejméně 4 znaky (kratší nejde bezpečně maskovat) a nejvýš 2 560 bajtů v UTF-8, což je limit jedné položky úložiště pověření Windows; ukládá se jako bajty UTF-8, ne jako text UTF-16, který by limit zmenšil na polovinu. Delší hodnotu okno odmítne s vysvětlením, že je příliš dlouhá, a nic neuloží; na více položek se nedělí. Jména i hodnoty jsou v úložišti pověření; po uložení se hodnota už nezobrazí, jde jen nahradit nebo smazat.

## BrowserProfile

`state.yaml` globálně `browser_profiles`: `profile_id` (náhodné), `name` (1–60 znaků, jedinečný bez ohledu na velikost písmen), `agent_mode` (`view_only` výchozí, `full_control`), `attached_project_id` (nebo nevyplněno; nejvýš jeden profil na projekt), `linux_user` (`bmbp-<n>`, `n` od 1, nemění se) a `linux_uid` (61000 + `n` − 1, mimo rozsah uživatelů projektů), `created_at`, `backup_sha256` a `backed_up_at` (poslední uložení do zálohy), `backup_state` (`backed_up`, `pending_upload`, `local_only`, `too_large`), `restored_pending` (data čekají na rozbalení po obnově), `restored_notice` (upozornění „přihlaste se znovu“ u obnoveného profilu, dokud ho uživatel nezavře). Data profilu jsou v Linuxu v `/home/.bmb-profiles/<profile_id>/` (`features/browser/control.md` §Profil prohlížeče). Smazání profilu smaže záznam, data v Linuxu a uživatele; neběží-li Linux, data se smažou při jeho příštím startu (`pending_profile_removals`).

## BrowserSession, BrowserWindow

Jen v paměti jádra: `project_id`, `profile_id` (nebo žádný), kind (`window`, `agent`), `started_at`, `last_call_at`, u okna klíč adresy a port na loopbacku. V Linuxu je nejvýš jeden prohlížeč (`features/browser/control.md` §Jeden prohlížeč v Linuxu).

## AgentClient

`name` (klíč) a `version` z MCP `initialize`, nebo u protokolu bez něj z údajů o klientovi v požadavku (`features/mcp/connection.md` §Přehled agentů), `last_seen_at`. Drží se 10 naposledy připojených.

## ProjectGrant

`state.yaml` globálně `project_grants`: `grant_id`, `project_id`, `token_sha256`, `client_name` (při povolení), `granted_at`, `last_used_at`. Platné, dokud `last_used_at` není starší než 7 dní. Odebrání a vypršení záznam smaže. Smazáním projektu se smažou jeho povolení (`features/mcp/project-access.md`).

## InstalledAddon

`state.yaml` globálně `installed_addons`: `id` (z `addons::CATALOG`), `installed_at`, `packages` (jména a verze balíčků, které instalace přidala, včetně balíčků doplňku a jejich závislostí, které už v systému byly mimo obraz a `installed_packages`), `size_bytes` (součet `Installed-Size`), `status` (`installed`, `failed` s kódem důvodu). Odinstalace záznam smaže; výměna systémové části ho ponechá a doplněk se doinstaluje (`features/app/addons.md`). Neznámé `id` (doplněk odebraný z katalogu novou verzí) appka při startu odinstaluje a záznam smaže.

## AddonRequest

Jen v paměti jádra: `addon_id`, `project_id`, `client_name`, `created_at`, stav (`pending`, `installing`, `failed`). Pro jeden doplněk je nejvýš jedna; zaniká instalací, odmítnutím, Zastavit práci a koncem jádra. Smazání projektu nebo odebrání jeho povolení ukončí čekající volání tohoto projektu chybou `project_access_required`; žádost zanikne, jen když na ni nečeká žádný jiný projekt.

## ProjectActivity

Jen v paměti jádra, neukládá se (`ui/R13`). Klíč `project_id`; `agents` (seznam: `client_name`, `connection_id`, `last_request_at`), `linux_state` (`stopped` | `starting` | `running_unused` | `running`; `running` jen s přihlášeným uživatelem projektu, `running_unused`, když Linux běží bez něj), `background_command_count`. Smazáním projektu zaniká.

## Životní cyklus vztahů projektu

| Operace | Složka na počítači | Domov a uživatel v Linuxu | Příkazy a zpřístupněné servery | Data projektu v appce (tajemství, výjimky a zablokovaná spojení, vzdálené servery s hesly a klíči, nastavení, porty, vazba zálohy) | Repozitář na GitHubu | Záloha nastavení | Připojený profil prohlížeče |
|---|---|---|---|---|---|---|---|
| Obnova prostředí (`projects/R7`) | beze změny | domov se založí znovu prázdný | ukončí se | beze změny | beze změny | beze změny | beze změny, zůstává připojený (`browser/R13`) |
| Smazání projektu (`projects/R8`) | do koše | smažou se natrvalo | ukončí se | smažou se natrvalo | beze změny | projekt zmizí z další zálohy, historie zůstane | odpojí se; smaže se jen se zaškrtnutím |
| Složka zmizela (`projects/R17`) | – | beze změny | ukončí se | beze změny, projekt je `missing` | beze změny | beze změny | beze změny, zůstává připojený; odpojit jde v Nastavení (`browser/R10`) |
| Složka se vrátila na původní místo | – | beze změny | – | zase platí | beze změny | beze změny | beze změny |
| Přejmenování složky na počítači | – | zůstanou u původní cesty | ukončí se | zůstanou u původní cesty; nový název je nový projekt bez dat | beze změny | beze změny | zůstane u původní cesty; odpojit jde v Nastavení |
| Připojení k jiné složce | beze změny | přejdou k ní | – | přejdou k ní | beze změny | beze změny | přejde k ní |
| Smazání dat chybějícího projektu | – | smažou se natrvalo | – | smažou se natrvalo | beze změny | projekt zmizí z další zálohy, historie zůstane | odpojí se; smaže se jen se zaškrtnutím |
| Změna kořenového adresáře | beze změny | beze změny | ukončí se | beze změny, neukazují se; po návratu zase platí | beze změny | beze změny | beze změny, zůstává připojený; odpojit jde v Nastavení |
| Vypnutí zálohy (`github/R9`) | beze změny | beze změny | beze změny | vazba zálohy se vypne | beze změny | beze změny | beze změny |
| Odpojení účtu GitHub (`github/R2`) | beze změny | beze změny | beze změny | beze změny, odesílání selže | beze změny | beze změny | beze změny, záloha profilu se pozastaví |

Povolení projektů (`ProjectGrant`) sledují data projektu v appce: smazání projektu i smazání dat chybějícího projektu je zruší, připojení k jiné složce je přenese, nový název po přejmenování je nový projekt bez povolení. Záznamy o činnosti (`LogRecord`) se smazáním projektu nemění (`features/app/logging.md` §Smazání). Odpojení a vypršení povolení popisuje `features/mcp/project-access.md`.

Uzavření projektu (`projects/R19`) nemění data ani soubory: ukončí příkazy a prohlížeč, profil uloží do zálohy a odpojí (`features/projects/closing.md`).

Dokud je linuxový uživatel v `pending_home_removals`, jeho jméno nový projekt nedostane.
