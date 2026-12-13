# Rozhraní MCP

Úplný popis toho, co appka nabízí agentovi přes MCP. Nástroje používá agent
sám, vy mu jen řeknete, co chcete udělat. Popis se hodí lektorovi a tomu, kdo
chce rozumět, co agent dělá.

Appka nabízí jen **nástroje** (tools). Další dva druhy nabídky, které MCP zná,
nemá: žádné **resources** (zdroje) ani **prompts** (připravené pokyny). Při
připojení navíc agentovi pošle pravidla práce, která shrnují tento dokument.

## Společná pravidla

**Žádost o projekt a token.** Agent pracuje jen v projektech, které mu
uživatel povolil v okně appky. Na začátku chatu o projekt požádá nástrojem
`request_project` a po povolení dostane **token** (text začínající `mbp_`).
Každé volání kromě `list_projects` a `request_project` má povinný parametr
`token`; token platí jen pro svůj projekt. Agent si token pamatuje pro každý
projekt zvlášť, appka si mezi voláními žádný vybraný projekt nepamatuje.
Token přestane platit, když povolení uživatel v okně odebere nebo když se
s ním 7 dní nic nedělá. Pak volání vrátí `project_access_required` a agent
požádá znovu.

**Zastavení práce.** Odpověď `user_stopped` znamená, že uživatel v appce
zastavil veškerou práci. Agent volání neopakuje a počká na uživatele.

**Cesty.** Nástroje pro soubory pracují jen ve složce projektu. Cesta se píše
od ní, například `obrazky/logo.png`. Stejné místo znamená i
`~/project/obrazky/logo.png`. `read_file` navíc přečte dočasné soubory
z `~/tmp/`. Cokoli jiného skončí chybou.

**Místa v Linuxu.** Příkazy vidí víc míst než nástroje pro soubory:

| Místo | K čemu je | Trvalé |
|---|---|---|
| `~/project` | složka projektu, stejné soubory jako ve Windows | ano, patří vám |
| `~` (domov projektu) | nástroje a prostředí Pythonu, domluvené místo je `~/venv` | přečká restart, ale počítejte s tím, že může zmizet |
| `~/tmp` | dočasné soubory, celé výstupy příkazů v `~/tmp/output/`; je v paměti Linuxu, nejvýš 1 GB na projekt | ne, zmizí s vypnutím Linuxu |

Když appka domov projektu vytvořila znovu prázdný (například po jeho smazání),
odpověď nese `home_recreated: true` s nápovědou. Agent si má prostředí
(`~/venv`, balíčky) nainstalovat znovu. Příznak zmizí po prvním úspěšném
`run_command`.

**Soubory jen ke čtení.** Některé soubory v projektu agent přečte, ale
nezmění, protože podle nich programy v počítači samy spouštějí příkazy:
`.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer` a v gitu `hooks`, `config`, `config.worktree` a `commondir`.
Totéž platí pro příkazy v Linuxu. Změnit je můžete jen vy, mimo appku.

**Délka odpovědi.** Textová odpověď má nejvýš 20 000 znaků. Delší appka zkrátí,
přidá `"truncated": true` a v `how_to_continue` řekne, jak získat zbytek.

**Čas.** Příkaz smí trvat nejvýš 200 sekund, bez určení 120. Delší práce patří
na pozadí.

**Start Linuxu.** Linux se spouští až s prvním příkazem. Volání na start počká
nejvýš 30 sekund a pak se rovnou provede. Trvá-li start déle (typicky poprvé po
instalaci, kdy soubory kontroluje antivirus), agent dostane odpověď, která
**není chyba**, a volání hned zopakuje:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

Volání se přitom neprovedlo; zopakované čeká znovu až 30 sekund. Takhle odpovídají nástroje pro příkazy a čtení
z `~/tmp`. Nástroje pro soubory projektu Linux nepotřebují a odpoví hned.

**Potvrzení uživatelem.** Appka se vás v této verzi na nic neptá. Ptát se může
sám agent, zda smí nástroj použít.

**Souběh.** Více agentů může pracovat zároveň. Dvě změny téhož souboru appka
provede po sobě.

**Tvar odpovědi.** Odpověď je jeden nebo víc textů. Příklady níže je ukazují
pod sebou. Chyba je odpověď s příznakem `isError` a anglickým vysvětlením.

## Společné chyby

| Chyba | Příčina a další krok |
|---|---|
| `project_access_required: …` | token chybí, je cizí, odebraný nebo prošlý; požádat znovu nástrojem `request_project` |
| `the folder of project … was not found …` | složka povoleného projektu zmizela; uživatel ji v okně připojí k jiné složce |
| `the folder for projects is not chosen yet …` | v okně appky ještě není vybraná složka; vybere ji uživatel |
| `the projects folder is not available: …` | složka pro projekty zmizela nebo není přístupná; opraví to uživatel v okně |
| `the project folder cannot be opened: …` | složka projektu není přístupná; zkontrolovat oprávnění |
| `project folder not found: …` | složka projektu zmizela; vrátit ji na místo |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | cesta vede mimo projekt; použít cestu od složky projektu |
| `invalid name "…": …` | název, který Windows nedovolí, například s dvojtečkou; zvolit jiný |
| `"…" already exists and differs only in letter case …` | existuje stejný název s jinou velikostí písmen; použít ten |
| `"…" is protected: …` | soubor jen ke čtení (viz výš); změnit ho může jen uživatel |
| `too many links in the path` | odkazy ve složce vedou v kruhu; použít skutečnou cestu |
| `the file is used by another program` | soubor drží otevřený jiný program; zavřít ho a opakovat |
| `failed to deserialize parameters: …` | chybí povinný parametr nebo je navíc neznámý; opravit volání |
| `Linux cannot run: …` | Linux se nespustil, zpráva říká proč; další volání to zkusí znovu |
| `Linux ended unexpectedly …` | Linux spadl; opakovat volání, spustí ho znovu |
| `too many projects run commands at once …` | příkazy běží v příliš mnoha projektech (nejvýš 30); některé zastavit |
| `MCP Buddy neběží …` | spustit appku |
| `Spojení s MCP Buddy se přerušilo …` | volání mohlo proběhnout; nejdřív ověřit výsledek |
| `Nástroj selhal kvůli chybě v appce.` | chyba appky; nahlásit ji NašíApce |

Když soubor neexistuje nebo k němu není přístup, agent dostane zprávu systému,
například `No such file or directory (os error 2)`. Ve Windows má jiné znění.

## list_projects

Vypíše názvy všech projektů a u každého, jestli k němu má agent povolení.

Parametry: žádné.

**Vrací:** `{"projects": [{"access": true, "name": "web"}, …]}`. Není-li žádný
projekt, větu s radou požádat o nový.

**Chyby:** společné chyby o složce pro projekty.

**Omezení:** projekt je jen složka přímo ve složce pro projekty. Soubory
a odkazy na jiné složky se nevypíšou. Bez povolení agent o projektech nezjistí
nic víc než názvy.

## request_project

Požádá uživatele o přístup k projektu, s `create: true` o založení nového.
Uživatel žádost uvidí v okně appky s důvodem od agenta a rozhodne Povolit,
nebo Zamítnout. Volání čeká na rozhodnutí nejvýš 60 s.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `name` | text | ano | název projektu |
| `create` | ano/ne | ne | `true` založí nový projekt; výchozí `false` |
| `template` | text | ne | šablona nového projektu; v této verzi šablony nejsou |
| `reason` | text | ne | proč agent projekt potřebuje, pro uživatele; nejvýš 500 znaků |

**Vrací:** `{"status": "granted", "project": "web", "token": "mbp_…", …}` po
povolení; `{"status": "denied", …}` po zamítnutí; `{"status": "pending",
"request_id": 1, …}`, když uživatel zatím nerozhodl. Pak agent řekne
uživateli, ať se podívá do okna, a zavolá nástroj znovu se stejnými
parametry; naváže tím na tutéž žádost.

**Chyby:** `unknown project "…"; …see list_projects` — projekt neexistuje.
`project "…" already exists; …` — s `create: true` pro existující název.
`invalid name "…": …` — název Windows nedovolí. `project templates are not
available …` — šablony v této verzi nejsou.

**Omezení:** složka nového projektu vznikne až po povolení. Po zamítnutí
appka další žádost o tentýž projekt od téhož agenta 10 minut odmítá bez
dotazu. Na velikosti písmen v názvu nezáleží.

## list_directory

Vypíše obsah jedné složky.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `path` | text | ne | složka; bez uvedení složka projektu |

**Vrací:** řádky s druhem (`file` soubor, `dir` složka, `link` odkaz),
velikostí v bajtech, časem poslední změny (UTC) a názvem, oddělené tabulátorem.
Za nimi počet položek `{"total": …}`.

**Chyby:** společné; neexistující složka vrátí zprávu systému.

**Omezení:** nevypisuje obsah podsložek. Od 20 000 znaků se výpis zkrátí
a agent má použít `find_files`.

## read_file

Přečte soubor, část jeho řádků, nebo jen jeho konec.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `path` | text | ano | soubor v projektu, nebo `~/tmp/…` |
| `start_line` | číslo | ne | první řádek, počítá se od 1 |
| `end_line` | číslo | ne | poslední řádek včetně |
| `tail_lines` | číslo | ne | jen tolik posledních řádků; nejde spojit s `start_line` ani `end_line` |

**Vrací:** text a za ním číslo prvního vráceného řádku a počet řádků souboru,
například `{"first_line": 1, "total_lines": 5}`. Obrázek PNG a JPEG do 5 MB vrátí
jako obrázek. U ostatních souborů jen druh a velikost, například
`binary file, 1024 bytes`.

**Chyby:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — opravit čísla řádků. Dále společné.

**Omezení:** text musí být v kódování UTF-8, jiný soubor se hlásí jako binární.
Delší text se zkrátí po celých řádcích. Z `~/tmp` se čte nejvýš prvních 20 MB
souboru.

## write_file

Vytvoří soubor, nebo nahradí celý jeho obsah. Chybějící složky založí.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `path` | text | ano | soubor v projektu |
| `content` | text | ano | celý nový obsah |

**Vrací:** `Written … bytes.`

**Chyby:** společné, hlavně chráněný soubor, neplatný název a soubor otevřený
jiným programem.

**Omezení:** dosavadní obsah se přepíše a appka ho nezálohuje. Zapisuje jen text
a jen do projektu, ne do `~/tmp`. Soubor se vymění najednou, takže nezůstane
napůl zapsaný.

## edit_file

Nahradí v souboru jeden úsek textu jiným.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `path` | text | ano | soubor v projektu |
| `old_text` | text | ano | přesný text, který je v souboru právě jednou |
| `new_text` | text | ano | text, který ho nahradí |

**Vrací:** `Edited.`

**Chyby:** `old_text was not found …` — úsek v souboru není, soubor znovu
přečíst. `old_text occurs … times …` — úsek je v souboru víckrát, přidat okolní
text. `old_text must not be empty` a `the file is not UTF-8 text`. Při každé
chybě zůstane soubor beze změny.

**Omezení:** jen textové soubory v UTF-8. Konce řádků z Windows zůstanou
zachované.

## search_text

Najde text v souborech projektu.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `pattern` | text | ano | hledaný text |
| `regex` | ano/ne | ne | `true`: `pattern` je regulární výraz; výchozí `false` |
| `path` | text | ne | hledat jen v tomto souboru nebo složce |
| `glob` | text | ne | hledat jen v souborech podle masky, například `*.html` |

**Vrací:** řádky ve tvaru `soubor:řádek:text` a počet nálezů `{"total": …}`.

**Chyby:** `invalid regular expression: …`, `invalid file pattern: …` — opravit
zadání. Dále společné.

**Omezení:** rozlišuje velikost písmen. Vynechá složku `.git`, binární soubory,
soubory, které nejdou přečíst, a odkazy. Z dlouhého řádku vrátí prvních
500 znaků.

## find_files

Najde soubory podle masky cesty.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `pattern` | text | ano | maska; `*.html` hledá jen přímo ve složce, `**/*.html` i v podsložkách |
| `path` | text | ne | hledat jen v této složce |

**Vrací:** cesty od složky projektu, každou na svém řádku, a počet nálezů
`{"total": …}`.

**Chyby:** `invalid file pattern: …` — opravit masku. Dále společné.

**Omezení:** hledá soubory, ne složky. Odkazy neprochází.

## run_command

Spustí příkaz v Linuxu ve složce `~/project` a počká na jeho konec.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `command` | text | ano | příkaz pro bash |
| `timeout_seconds` | číslo | ne | nejdelší doba běhu v sekundách, 1 až 200; výchozí 120 |

**Vrací:** návratový kód a dobu běhu, například
`{"duration_seconds": 0.9, "exit_code": 0}`, a zvlášť běžný výstup (`stdout`)
a chybový výstup (`stderr`), pokud nejsou prázdné. Návratový kód jiný než 0
znamená, že si stěžuje spuštěný program, ne appka. Když čas vyprší, odpověď má
`"timed_out": true` a dosavadní výstup. Zablokovala-li appka během příkazu
nějaké spojení, odpověď má `blocked_connections` se stejnými údaji jako
`list_blocked_connections` a radu, jak o adresu požádat.

**Chyby:** `timeout_seconds must be 1 to 200 …`; dále společné chyby o projektu
a o Linuxu.

**Omezení:**

- internet jen na povolené adresy (výchozí: balíčky pro Python a Alpine),
- bez práv správce a bez možnosti na něco se během běhu zeptat,
- po vypršení času skončí příkaz se vším, co spustil,
- z dlouhého výstupu přijde začátek a konec; celý, nejvýš 10 MB, je v souboru
  v `~/tmp/output/`, cestu uvádí odpověď,
- příkaz může soubory projektu měnit i mazat.

## start_background_command

Spustí příkaz, který běží dál, i když agent dělá něco jiného.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `command` | text | ano | příkaz pro bash |

**Vrací:** označení příkazu, například `{"command_id": "c1"}`.

**Chyby:** společné chyby o projektu a o Linuxu. Chyba samotného příkazu se
pozná až z jeho výstupu.

**Omezení:** běží, dokud neskončí, agent ho nezastaví, nebo se nevypne Linux,
například ukončením appky. Bez internetu. Web takto spuštěný uvidíte ve svém
prohlížeči až po `publish_server`.

## read_background_output

Přečte výstup příkazu na pozadí a řekne, jestli ještě běží.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `command_id` | text | ano | označení ze `start_background_command` |
| `offset` | číslo | ne | odkud číst: `next_offset` z minulé odpovědi; výchozí 0, tedy od začátku |

**Vrací:** stav (`running` běží, `ended` skončil), `next_offset` pro další čtení,
po skončení `exit_code` (`null`, když byl příkaz ukončen) a výstup. Běžný
i chybový výstup jsou dohromady.

**Chyby:** `unknown command_id "…" …` — označení nepatří k tomuto projektu nebo
už je zapomenuté. `no background command runs: Linux is turned off …` — Linux se
mezitím vypnul, příkaz spustit znovu.

**Omezení:** appka drží posledních 5 MB výstupu; chybí-li starší část, odpověď
má `"older_part_lost": true`. U projektu si pamatuje nejvýš 20 skončených
příkazů, po vypnutí Linuxu žádný.

## stop_background_command

Zastaví příkaz na pozadí a všechno, co spustil.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `command_id` | text | ano | označení ze `start_background_command` |

**Vrací:** `Stopped.`, i když příkaz už předtím skončil.

**Chyby:** stejné jako `read_background_output`.

**Omezení:** zastaví jen příkaz téhož projektu.

## request_domain

Požádá uživatele o povolení adresy pro projekt. Povolit ji může jen člověk
v okně appky.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `domain` | text | ano | doména, například `registry.npmjs.org`; `*.example.com` jen u `https` a `http` |
| `protocol` | text | ano | `https`, `http`, `ssh` (i SFTP), `ftps`, nebo `tcp` pro jiné spojení |
| `port` | číslo | ne | port; výchozí 443 pro `https`, 80 `http`, 22 `ssh`, 21 `ftps`; u `tcp` povinný |
| `reason` | text | ano | proč to projekt potřebuje, nejvýš 500 znaků; uživatel ho uvidí jako text agenta |

**Vrací:** `{"status": "allowed"}`, `{"status": "denied"}`, nebo po 45
sekundách bez rozhodnutí `{"status": "pending"}` s radou zavolat znovu se
stejnými údaji. Už povolená adresa vrátí `allowed` hned, bez dotazu.

**Chyby:** neplatná doména, hvězdička u jiného protokolu než `https` a `http`,
`tcp` bez portu, chybějící nebo příliš dlouhý důvod; dále chyby o projektu.

**Omezení:** okno ukáže projekt, adresu, protokol, port a důvod agenta.
Patří-li adresa do sady (GitHub, npm), nabídne i povolení celé sady. Povolení
platí pro projekt trvale, dokud ho neodeberete. Restart appky čekající žádost
zruší. Adresu do místní sítě takto povolit nejde.

## list_blocked_connections

Vypíše spojení projektu, která appka za posledních 24 hodin zablokovala.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** seznam `blocked_connections` s doménou (nebo adresou), portem,
rozpoznaným protokolem (`unknown`, když ho nešlo poznat), důvodem, jeho
vysvětlením, počtem a časem posledního pokusu. Důvody: `not_allowed` (doména
není povolená), `protocol_not_allowed` (povolená jen pro jiný protokol nebo
port), `local_network`, `this_computer` a `address_without_name`. U posledních
tří žádost nepomůže.

**Chyby:** společné chyby o projektu.

**Omezení:** zablokované spojení se nikdy na nic neptá; o povolení musí agent
požádat sám přes `request_domain`.

## publish_server

Zpřístupní server, který v projektu běží v Linuxu, na tomto počítači. Vrátí
adresu, kterou otevřete v prohlížeči, nebo ji agent otevře ve vestavěném
prohlížeči své aplikace.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `port` | číslo | ano | port, na kterém server v Linuxu poslouchá |

**Vrací:** adresu a číslo portu na tomto počítači, například
`{"port": 6020, "url": "http://localhost:6020/"}`. Je-li stálé číslo projektu
zrovna obsazené jiným programem, adresa je dočasná a odpověď má
`"temporary": true` s vysvětlením.

**Chyby:** `nothing listens on port … in the project …` — na portu nic
neposlouchá, server je potřeba nejdřív spustit. Dále společné chyby.

**Omezení:** adresa je dostupná jen z tohoto počítače, ne z jiných zařízení
v síti. Každý projekt má stálé číslo od 6020 výš, stejné i po restartu
a aktualizaci appky; další souběžný server projektu dostane další číslo.
Zpřístupnění skončí, když server přestane poslouchat nebo se Linux vypne; pak
ho agent zpřístupní znovu a adresa bude stejná. Appka nikdy sama neotevře
prohlížeč.

## init_git

Založí v projektu git, aby šly ukládat verze souborů.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** `created`, nebo `already_exists`, když projekt git už má. Pak se nic
nezmění.

**Chyby:** společné.

**Omezení:** verzi neukládá a nic nikam neodesílá, ukládá ji agent příkazem
`git commit`. Vytvoří větev `main` a soubor `.gitignore`, pokud chybí. Ten
z verzí vynechá hesla, klíče, stažené balíčky a dočasné soubory. Příkaz
`git init` v projektu selže, proto je tu tento nástroj.

## Nástroje, které zatím nefungují

Agent je v této verzi v nabídce nemá. **Zatím nefunguje:**

| Nástroj | K čemu má být |
|---|---|
| `get_environment` | přehled prostředí: cesty, verze Pythonu, povolené domény, běžící příkazy |
| `install_package` | doinstalování programu do Linuxu |
| `take_screenshot` | snímek stránky |
| `get_page_status` | chyby na stránce |
| `enable_backup` | záloha projektu na GitHub |

## Typické úlohy

Příklady jsou ze skutečného běhu appky s projektem `web`. U volání je název
nástroje a parametry, pod ním odpověď.

### Zjištění prostředí

Samostatný nástroj na to zatím není, agent se zeptá příkazem.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"mbp_…"}
```

```text
run_command {"token": "mbp_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.14.11
uv 0.13.10 (x86_64-alpine-linux-musl)
git version 2.56.1
```

Při prvním příkazu odpověď přijde až po startu Linuxu, obvykle za 10 až 25 sekund.

### Čtení a úprava souboru

```text
read_file {"token": "mbp_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "mbp_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Když úsek v souboru není, nic se nezmění a agent dostane chybu:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

### Skript v Pythonu

V projektu je tabulka `ceny.csv`. Agent zapíše skript a spustí ho:

```text
write_file {"token": "mbp_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "mbp_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Stažení balíčku pro Python **zatím nefunguje**, protože příkazy nemají internet.
Pokus o něj po půl minutě skončí s návratovým kódem 2:

```text
run_command {"token": "mbp_…", "command": "uv pip install --python ~/venv requests"}

{"duration_seconds": 31.3, "exit_code": 2}
stderr:
Using Python 3.14.11 environment at: /home/web/venv
error: Request failed after 3 retries in 29.7s
  cause: Failed to fetch: https://pypi.org/simple/requests/
  …
```

### Žádost o přístup k internetu

Příkaz, který potřebuje nepovolenou adresu, skončí chybou a odpověď
`run_command` má `blocked_connections` s doménou, portem, protokolem a důvodem.
Agent pak zavolá `request_domain` s důvodem. V okně appky se nahoře objeví
žádost s tlačítky Povolit a Zamítnout a přijde systémové upozornění. Po
povolení agent příkaz zopakuje.

### Webový server na pozadí

```text
start_background_command {"token": "mbp_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "mbp_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "mbp_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "mbp_…", "command_id": "c1"}

Stopped.
```

Snímek stránky **zatím nefunguje**. Agent vidí jen to, co server vrátí jako text.

### Uložení verze

```text
init_git {"token": "mbp_…"}

created
```

Jméno a e-mail autora agent uvede přímo v příkazu, jinak git verzi neuloží:

```text
run_command {"token": "mbp_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Záloha na GitHub **zatím nefunguje**. Verze je uložená jen ve složce projektu.
