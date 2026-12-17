# Rozhraní MCP

## Pravidla

- Server je bezstavový: každý nástroj kromě `list_projects`, `request_project` a `list_templates` má povinný `token` povoleného projektu a provede se v jeho projektu; zvolený projekt se nepamatuje (`mcp/R1`, `mcp/R22`). Povolení a tokeny popisuje `features/mcp/project-access.md`.
- Nástroje jsou v `tools.rs` podle šablony §Místní MCP server. Jejich názvy, popisy a chyby jsou anglicky, chyba říká příčinu a další krok. Obecné hlášky spojky a pádu nástroje jsou texty šablony.
- Cesty: relativní k `~/project`, `~/project/…`, `~/tmp/…` nebo jejich absolutní tvar `/home/<linux_user>/…`. Jiná cesta vrátí chybu (`mcp/R7`, `projects/R4`).
- Text je UTF-8. Obrázek PNG nebo JPEG vrátí `read_file` jako obrázek (`features/browser/page.md`); u jiného binárního souboru ohlásí jen typ a velikost.
- Textová odpověď má nejvýš 20 000 znaků (`mcp/R13`). Oříznutá obsahuje `truncated: true`, celkovou velikost a přesný způsob, jak získat zbytek.
- Volání běží souběžně; pomalé volání neblokuje jiná (`mcp/R9`). Dva souběžné zápisy jednoho souboru se provedou za sebou.
- Spojka ani jádro žádné volání samy neopakují.
- Anotace: čtecí nástroje `readOnlyHint`, nástroje měnící soubory a spouštějící příkazy pravdivě `destructiveHint`.

## Spuštění Linuxu na požadavek

První volání nástroje spustí Linux (`sandbox/R9`); `initialize`, `server/discover` a `tools/list` ne. Nástroj, který Linux nepotřebuje (`list_projects`, `request_project`, práce se soubory v `~/project`, domény, `init_git`, `get_environment`, `remote_*` kromě `remote_sync` s `version`, `list_templates`, `get_template_prompt`), odpoví hned. Ostatní na start čekají nejvýš 30 s a po naběhnutí Linuxu se rovnou provedou. Nenaběhne-li do té doby, vrátí **běžný výsledek, ne chybu**: `status: "linux_starting"` a text „Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes.“ (`sandbox/R10`). Volání se přitom neprovede; zopakované čeká znovu až 30 s. Při selhání startu vrátí hned chybu s důvodem.

## Nástroje

| Nástroj | Parametry | Výsledek a chování |
|---|---|---|
| `list_projects` | – | názvy projektů a zda má volající povolení (`mcp/R6`) |
| `request_project` | `name`, volitelně `create`, `template`, `reason` | žádost o povolení existujícího nebo nového projektu, vrací `granted` s `token`, `denied`, nebo `pending` (`features/mcp/project-access.md`). Při založení ze šablony vznikne složka s jejími soubory a `settings_pending` (`features/templates/templates.md`). Název neplatný v systému počítače odmítne |
| `get_environment` | `token` | cesty projekt, domov, tmp a co je trvalé; verze Pythonu dostupné a nainstalované; povolené domény (výchozí i výjimky); jména tajemství; běžící příkazy na pozadí; zpřístupněné servery; stav zálohy, její vzdálený repozitář a vynechané soubory (`mcp/R17`); `home_recreated`, když byl domov vytvořen znovu prázdný (`projects/R17`). Co lze zjistit jen z Linuxu, je během jeho startu označené jako dosud nezjištěné |
| `read_file` | `path`, volitelně `start_line`+`end_line` nebo `tail_lines` | text, počet řádků souboru (`mcp/R7`, `mcp/R10`) |
| `write_file` | `path`, `content` | vytvoří nebo přepíše soubor včetně chybějících složek; zápis je atomický |
| `edit_file` | `path`, `old_text`, `new_text` | nahradí jediný výskyt; nula nebo víc výskytů = chyba s počtem, soubor beze změny (`mcp/R12`). Zachová konce řádků souboru |
| `list_directory` | `path` | název, typ, velikost, čas změny |
| `search_text` | `pattern`, `regex` (výchozí ne), `path`, `glob` | `soubor:řádek:text`; vynechá binární soubory a `.git` (`mcp/R11`) |
| `find_files` | `pattern` (`**/*.html`), `path` | cesty |
| `run_command` | `command`, `timeout_seconds` | `features/sandbox/commands.md` (`mcp/R8`) |
| `start_background_command` | `command` | `command_id` (`mcp/R15`) |
| `read_background_output` | `command_id`, `offset` | výstup od pozice, nová pozice, stav, návratový kód |
| `stop_background_command` | `command_id` | ukončí; opakování u skončeného nevadí |
| `install_package` | `name` | `features/sandbox/linux.md` (`sandbox/R5`) |
| `request_domain` | `domain`, `protocol`, `port`?, `reason` | `features/network/domains.md` (`network/R12`) |
| `list_blocked_connections` | – | spojení zablokovaná za posledních 24 hodin s doménou, portem, protokolem a důvodem (`network/R8`) |
| `publish_server` | `port` | `features/network/published-servers.md` (`network/R1`) |
| `take_screenshot` | `port`, `path`, `full_page`, `device`, `width`, `height` | `features/browser/page.md` (`browser/R1`) |
| `get_page_status` | `port`, `path`, `device`, `width`, `height` | tamtéž (`browser/R3`) |
| `init_git` | – | založí ve složce projektu git bez zálohy, `features/github/backup.md` §Git bez zálohy (`github/R12`); vrací `created`, nebo `already_exists` |
| `enable_backup` | – | `features/github/backup.md` (`github/R3`); u projektu s vlastním gitem čeká na potvrzení uživatele a vrací `enabled`, `denied`, nebo `pending` (`github/R10`) |
| `get_git_status` | – | stav projektu (`project_git_status`, `features/github/changes.md` §Odpověď) (`mcp/R21`) |
| `start_change` | `name` | založí změnu a přepne do ní; rozdělanou předtím odloží (`github/R15`) |
| `save_state` | `message`, volitelně `change_name` | uloží stav rozdělané změny, u zálohy ho odešle (`github/R5`) |
| `show_diff` | volitelně `against`, `include_content` | rozdíly proti hlavní větvi nebo zadanému stavu či verzi |
| `postpone_change` | – | uloží a odloží rozdělanou změnu |
| `resume_change` | `change` | přepne do odložené změny |
| `accept_change` | – | přijme rozdělanou změnu do hlavní větve; konflikt vrátí `conflict_files` (`github/R15`) |
| `discard_change` | `change` | zahodí změnu, stavy zůstanou v historii |
| `restore_state` | `target` (commit, `main` nebo `v<N>`) | vrátí soubory k dřívějšímu stavu bez přepisu historie (`github/R14`) |
| `create_version` | – | značka `v<N>` na hlavní větvi (`github/R16`) |
| `remote_list` | `server`, `path`, `recursive` | `features/remote/files.md` (`remote/R1`) |
| `remote_download` | `server`, `remote_path`, `local_path` | tamtéž |
| `remote_upload` | `server`, `local_path`, `remote_path` | tamtéž |
| `remote_sync` | `server`, `local_dir`/`version`, `remote_dir`, `delete`, `dry_run` | tamtéž |
| `remote_delete` | `server`, `remote_path` | tamtéž |
| `propose_remote_server` | `server` bez hesla | žádost k potvrzení v okně (`remote/R2`) |
| `list_templates` | – (bez `token`) | `features/templates/templates.md` |
| `get_template_prompt` | `token` nebo `template` | tamtéž (`templates/R7`) |

Nástroje git (`get_git_status` až `create_version`) vracejí `project_git_status` a `next_steps` a potřebují Linux; měnící mají `destructiveHint`, `get_git_status` a `show_diff` `readOnlyHint`.

Opakované volání je bezpečné: zápis je idempotentní, druhý `edit_file` selže beze změny, `request_project` (navazuje na čekající žádost), `init_git` a `enable_backup` hotový stav poznají. `run_command` a `start_background_command` agent opakuje vědomě; běžící příkazy vidí v `get_environment`.

## Pravidla pro agenta (`mcp/R16`)

Jsou v `instructions` serveru, stručně i v popisech zapisujících a spouštějících nástrojů:

- uživatelovy a trvalé jsou jen soubory v `~/project`; domov zmizí při obnově prostředí nebo smazání projektu; `~/tmp` je na dočasné soubory;
- Python: prostředí do `~/venv` přes `uv`, ne do složky projektu;
- tajemství: známá jsou jen jména, hodnoty mají příkazy v proměnných prostředí, ve výstupu jsou `***`; nevypisovat je ani neukládat do souborů;
- internet jen na povolené adresy (doména, protokol, port); chybějící žádat `request_domain` s důvodem; povolit může jen uživatel; fungují HTTPS, HTTP, SSH/SFTP, FTPS a povolené TCP bez nastavování proxy; UDP ne;
- chráněné soubory (`projects/R16`) jsou jen ke čtení, proto `git config` a `git push -u` v projektu selžou, sledovaná větev i vzdálený repozitář zálohy jsou nastavené a jejich názvy vrací `get_environment`;
- git ve složce projektu zakládá `init_git` (bez zálohy) nebo `enable_backup`, `git init` v ní selže (`github/R12`);
- cizí repozitář stáhnout do domova mimo `~/project`, ne přes `git clone` ani submodul do projektu; potřebuje-li ho projekt u sebe, zkopírovat z něj jen potřebné soubory bez `.git` a chráněných souborů; v domově se nezálohuje a po obnově prostředí se stahuje znovu; stahovat jdou jen veřejné a z povolené domény (`github/R13`);
- v projektu s gitem po každém dokončeném kroku uložit stav se srozumitelným popisem a u zálohovaného projektu ho i odeslat (`github/R5`); změny, stavy a verze spravovat nástroji git výše (`features/github/changes.md`, `mcp/R21`);
- v projektu ze šablony si na začátku vyžádat úvodní prompt `get_template_prompt` (`templates/R7`);
- servery spouštět jako příkaz na pozadí;
- symlinky ve složce projektu vytvořit nejdou: použít kopii, nebo odkaz v domově (`projects/R14`);
- zápis mnoha malých souborů do `~/project` je pomalý (desítky ms na soubor): stažené balíčky a mezivýsledky sestavení držet v domově. Balíčky npm instalovat do `~/node_modules`: zkopírovat `package.json` a `package-lock.json` do domova, spustit `npm install` tam a změněné oba soubory zkopírovat zpět; Node je odtud najde i pro `~/project`. Musí-li být `node_modules` v projektu, volat `npm install --no-bin-links`;
- po vytvoření, smazání nebo přejmenování souboru restartovat sledující programy, které to samy nezaznamenají; Vite to zaznamená (`projects/R12`);
- stránku v běžném prohlížeči otevírá jen uživatel, agent mu dá adresu (`network/R14`);
- na začátku chatu požádat o projekt `request_project`, token si pamatovat pro každý projekt zvlášť a posílat ho s každým voláním; při `project_access_required` požádat znovu (`mcp/R6`, `mcp/R22`);
- odpověď `user_stopped` znamená, že uživatel práci zastavil: nic neopakovat a počkat na uživatele (`ui/R14`);
- odpověď `linux_starting` není chyba: volání hned zopakovat a zkoušet aspoň 2 minuty.

## Akceptační kritéria

1. Dva klienti souběžně pracují ve dvou projektech; výstupy ani soubory se nesmíchají (`mcp/R9`).
2. Volání bez tokenu nebo s cestou `../`, `C:\…`, `/etc/…` pro zápis i čtení selže (`mcp/R1`, `projects/R4`).
3. `edit_file` s nejednoznačným úsekem nechá soubor bajtově beze změny (`mcp/R12`).
4. Odpověď s milionem řádků je oříznutá a návod v ní vede ke zbytku (`mcp/R13`).
5. Připojení a `tools/list` Linux nespustí. První `run_command` počká na start a projde; trvá-li start přes 30 s, vrátí `linux_starting` bez příznaku chyby a zopakované po naběhnutí projde (`sandbox/R9`, `sandbox/R10`).
6. `get_environment` nikdy neobsahuje hodnotu tajemství (`mcp/R17`, `projects/R9`).
