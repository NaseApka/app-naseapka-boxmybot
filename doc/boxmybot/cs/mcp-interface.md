# Rozhraní MCP

Úplný popis toho, co appka nabízí agentovi přes MCP. Nástroje používá agent
sám, vy mu jen řeknete, co chcete udělat. Popis se hodí lektorovi a tomu, kdo
chce rozumět, co agent dělá.

Appka nabízí jen **nástroje** (tools). Další dva druhy nabídky, které MCP zná,
nemá: žádné **resources** (zdroje) ani **prompts** (připravené pokyny). Při
připojení navíc agentovi pošle pravidla práce, která shrnují tento dokument.

<a id="common-rules"></a>

## Společná pravidla

**Žádost o projekt a token.** Agent pracuje jen v projektech, které mu
uživatel povolil v okně appky. Na začátku chatu o projekt požádá nástrojem
`request_project` a po povolení dostane **token** (text začínající `bmb_`).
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

<a id="common-errors"></a>

## Společné chyby

| Chyba | Příčina a další krok |
|---|---|
| `project_access_required: …` | token chybí, je cizí, odebraný nebo prošlý; požádat znovu nástrojem `request_project` |
| `project_closing: …` | projekt se právě uzavírá; počkat na uživatele a pak volání opakovat |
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
| `BoxMyBot neběží …` | spustit appku |
| `Spojení s BoxMyBot se přerušilo …` | volání mohlo proběhnout; nejdřív ověřit výsledek |
| `Nástroj selhal kvůli chybě v appce.` | chyba appky; nahlásit ji NašíApce |

Když soubor neexistuje nebo k němu není přístup, agent dostane zprávu systému,
například `No such file or directory (os error 2)`. Ve Windows má jiné znění.

<a id="list-projects"></a>

## list_projects

Vypíše názvy všech projektů a u každého, jestli k němu má agent povolení.

Parametry: žádné.

**Vrací:** `{"projects": [{"access": true, "name": "web"}, …]}`. Není-li žádný
projekt, větu s radou požádat o nový.

**Chyby:** společné chyby o složce pro projekty.

**Omezení:** projekt je jen složka přímo ve složce pro projekty. Soubory
a odkazy na jiné složky se nevypíšou. Bez povolení agent o projektech nezjistí
nic víc než názvy.

<a id="request-project"></a>

## request_project

Požádá uživatele o přístup k projektu, s `create: true` o založení nového.
Uživatel žádost uvidí v okně appky s důvodem od agenta a rozhodne Povolit,
nebo Zamítnout. Volání čeká na rozhodnutí nejvýš 60 s.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `name` | text | ano | název projektu |
| `create` | ano/ne | ne | `true` založí nový projekt; výchozí `false` |
| `template` | text | ne | `template_id` nebo název šablony z `list_templates` pro nový projekt (jen s `create: true`) |
| `reason` | text | ne | proč agent projekt potřebuje, pro uživatele; nejvýš 500 znaků |

**Vrací:** `{"status": "granted", "project": "web", "token": "bmb_…", …}` po
povolení; `{"status": "denied", …}` po zamítnutí; `{"status": "pending",
"request_id": 1, …}`, když uživatel zatím nerozhodl. Pak agent řekne
uživateli, ať se podívá do okna, a zavolá nástroj znovu se stejnými
parametry; naváže tím na tutéž žádost.

**Chyby:** `unknown project "…"; …see list_projects` — projekt neexistuje.
`project "…" already exists; …` — s `create: true` pro existující název.
`invalid name "…": …` — název Windows nedovolí. `unknown template "…"` —
šablona není přidaná; `template needs create: true`.

**Omezení:** složka nového projektu vznikne až po povolení. Projekt ze šablony
dostane obsah zipu šablony, git a první uložený stav. Po zamítnutí
appka další žádost o tentýž projekt od téhož agenta 10 minut odmítá bez
dotazu. Na velikosti písmen v názvu nezáleží.

<a id="list-directory"></a>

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

<a id="read-file"></a>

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

<a id="write-file"></a>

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

<a id="edit-file"></a>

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

<a id="search-text"></a>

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

<a id="find-files"></a>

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

<a id="run-command"></a>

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
`list_blocked_connections` a radu, jak o adresu požádat. Ukončil-li Linux
příkaz pro nedostatek paměti, odpověď má `"out_of_memory": true` a radu
přidat Linuxu paměť v Nastavení.

Tajemství projektu dostane příkaz jako proměnné prostředí (například
`$API_KEY`); každý výskyt jejich hodnoty ve výstupu je nahrazený `***`. Totéž
platí pro `start_background_command` a výstup uložený do `~/tmp/output/`.

**Chyby:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, když nejde číst Správce pověření; dále společné chyby o projektu
a o Linuxu.

**Omezení:**

- internet jen na povolené adresy (výchozí: balíčky pro Python a Debian),
- bez práv správce a bez možnosti na něco se během běhu zeptat,
- po vypršení času skončí příkaz se vším, co spustil,
- z dlouhého výstupu přijde začátek a konec; celý, nejvýš 10 MB, je v souboru
  v `~/tmp/output/`, cestu uvádí odpověď,
- příkaz může soubory projektu měnit i mazat.

<a id="start-background-command"></a>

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

<a id="read-background-output"></a>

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

<a id="stop-background-command"></a>

## stop_background_command

Zastaví příkaz na pozadí a všechno, co spustil.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `command_id` | text | ano | označení ze `start_background_command` |

**Vrací:** `Stopped.`, i když příkaz už předtím skončil.

**Chyby:** stejné jako `read_background_output`.

**Omezení:** zastaví jen příkaz téhož projektu.

<a id="request-domain"></a>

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

<a id="list-blocked-connections"></a>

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

<a id="publish-server"></a>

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

<a id="take-screenshot"></a>

## take_screenshot

Otevře stránku serveru projektu v prohlížeči bez okna a uloží snímek PNG do
`~/tmp/screenshots/`.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `port` | číslo | ano | port serveru projektu v Linuxu |
| `path` | text | ne | cesta stránky, výchozí `/` |
| `device` | text | ne | `desktop` (1280 × 800, výchozí), nebo `mobile` (390 × 844, hustota 3, dotyk, mobilní prohlížeč) |
| `width` | číslo | ne | šířka stránky v bodech CSS, 320–3840; přepíše `device` |
| `height` | číslo | ne | výška stránky v bodech CSS, 240–2160; přepíše `device` |
| `full_page` | ano/ne | ne | celá délka stránky, nejvýš 16 000 px |

**Vrací:** cestu ke snímku, šířku a výšku v pixelech. Snímek si agent prohlédne
nástrojem `read_file`. Načítala-li se stránka i po 30 s, odpověď má
`still_loading`. Delší stránku ořízne a uvede `cut_at_px`. Zablokovaná spojení
jsou v `blocked_connections`.

**Doplněk Prohlížeč.** Prohlížeč (Chromium) není součástí instalace, je to
doplněk. Chybí-li, appka ukáže v okně žádost s tlačítky Nainstalovat
a Odmítnout a volání počká nejvýš 30 s. Je-li doplněk do té doby připravený,
volání se rovnou provede. Jinak vrátí běžný výsledek, ne chybu:
`{"status": "addon_preparing", "message": …}`. Agent pak volání hned
zopakuje a zkouší to aspoň 5 minut. Prohlížeč běží jen v Linuxu, v síti
projektu a pod vlastním uživatelem, nikdy přímo v počítači.

**Chyby:** nepovolené hodnoty `device`, `width`, `height` a `path`;
`addon_denied`, když uživatel instalaci doplňku odmítl (agent to neopakuje
a řekne uživateli, že doplněk jde nainstalovat v Nastavení appky; odmítnutý
doplněk appka znovu nenabízí); `addon_install_failed` s důvodem
`no_internet` (bez internetu), `repository_error` (repozitář Debianu balíčky
nevydal), `disk_full` (málo místa na disku) nebo `check_failed` (doplněk po
instalaci nefungoval); společné chyby o projektu a o Linuxu. Neběží-li
server, odpověď má `navigation_error`.

**Omezení:** stránka dosáhne jen na servery tohoto projektu (adresa
`localhost`) a na domény povolené projektu; jiný projekt, jiný port počítače,
místní soubory ani stahování nejdou. Pro každé volání se spustí nový prohlížeč s profilem připojeným k projektu, nebo bez profilu s prázdným dočasným profilem, a po výsledku skončí. V Linuxu běží nejvýš jeden prohlížeč najednou ([nástroje prohlížeče](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Otevře stránku serveru projektu v prohlížeči bez okna a popíše, co se na ní
stalo. Snímek nepořizuje.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `port` | číslo | ano | port serveru projektu v Linuxu |
| `path` | text | ne | cesta stránky, výchozí `/` |
| `device` | text | ne | `desktop` (výchozí), nebo `mobile` |
| `width` | číslo | ne | šířka stránky; přepíše `device` |
| `height` | číslo | ne | výška stránky; přepíše `device` |

**Vrací:** stav HTTP, titulek, chyby a varování konzole, neošetřené výjimky
a odmítnuté Promise se zdrojem a řádkem, neúspěšné požadavky
(`failed_requests`) a zablokovaná spojení (`blocked_connections`).

**Doplněk Prohlížeč:** stejně jako u `take_screenshot`, včetně výsledku
`addon_preparing`.

**Chyby:** stejné jako u `take_screenshot`, včetně `addon_denied`
a `addon_install_failed`.

**Omezení:** stejná jako u `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot a další nástroje prohlížeče

Prohlížeč projektu, který zůstane otevřený mezi voláními. Používá profil
prohlížeče, který uživatel k projektu připojil v detailu projektu, a jeho
režim pro agenta. Bez profilu běží s prázdným dočasným profilem a agent má
plné ovládání. Všechny nástroje mají parametr `token` a potřebují doplněk
Prohlížeč jako `take_screenshot`.

| Nástroj | Další parametry | Režim | Co dělá |
|---|---|---|---|
| `browser_open` | `url` | prohlížení | otevře adresu `http` nebo `https` (`localhost:<port>` je server projektu) a vrátí totéž co `browser_snapshot` |
| `browser_snapshot` | – | prohlížení | adresa, titulek a text stránky; odkazy a ovládací prvky mají označení `e<N>` |
| `browser_screenshot` | `full_page` | prohlížení | snímek stránky do `~/tmp/screenshots/` |
| `browser_page_status` | – | prohlížení | adresa a titulek stránky a zablokovaná spojení |
| `browser_back` | – | prohlížení | zpět v historii |
| `browser_click` | `ref` | plné ovládání | klikne na prvek `e<N>` z posledního `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | plné ovládání | smaže pole a vloží text; `submit: true` pak stiskne Enter |
| `browser_select` | `ref`, `option` | plné ovládání | vybere položku seznamu podle hodnoty nebo textu |
| `browser_download` | `ref` | plné ovládání | stáhne soubor z odkazu do `~/tmp/downloads/`, nejvýš 1 GB a 5 minut; vrátí cestu a velikost |
| `browser_close` | – | – | ukončí prohlížeč |

**Režim:** v režimu „pouze prohlížení“ vrátí nástroje plného ovládání chybu
`browser/view_only` a stránka nedostane žádný vstup. Plné ovládání zapíná
uživatel v Nastavení u profilu. Ani samotné otevření stránky nezaručuje, že se
na službě nic nezmění.

**Chyby:** `browser/stale_ref` (stránka se od posledního `browser_snapshot`
změnila, zavolejte ho znovu), `browser/in_use_by_user` (prohlížeč projektu
právě používá uživatel v ručním okně), `browser/out_of_memory` (Linux nemá pro prohlížeč dost paměti; uživatel ji má zvýšit v Nastavení aspoň na 1024 MB), `browser/busy` (prohlížeč používá jiný
projekt; zkuste to za chvíli; běží-li relace prohlížeče tohoto projektu, `take_screenshot` a `get_page_status` vrátí `browser/busy` hned – snímek udělejte v relaci přes `browser_screenshot`, nebo ji ukončete `browser_close`), `browser/bad_url` (jiné schéma než `http`
a `https`), chyby stahování s velikostí a společné chyby.

**Omezení:** adresy omezují jen pravidla sítě projektu; nepovolená doména
skončí zablokovaným spojením. Po 10 minutách bez volání se prohlížeč ukončí.
V Linuxu běží nejvýš jeden prohlížeč najednou.

<a id="browser-open"></a>

## browser_open

Otevře adresu v prohlížeči projektu. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `url` | text | ano | adresa `http` nebo `https`; `localhost:<port>` je server projektu |

**Vrací:** adresu, titulek a text stránky s označeními prvků jako `browser_snapshot` a zablokovaná spojení.

**Chyby:** `browser/bad_url` u jiného schématu než `http` a `https`; dále jako u ostatních nástrojů prohlížeče.

**Omezení:** Nepovolená doména skončí zablokovaným spojením. Ani otevření stránky nezaručuje, že se na službě nic nezmění.

<a id="browser-snapshot"></a>

## browser_snapshot

Popíše aktuální stránku prohlížeče projektu. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** adresu, titulek a text stránky ze stromu přístupnosti; odkazy a ovládací prvky mají označení `e<N>`.

**Chyby:** `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Označení platí jen do další změny stránky.

<a id="browser-screenshot"></a>

## browser_screenshot

Uloží snímek aktuální stránky prohlížeče projektu do `~/tmp/screenshots/`. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `full_page` | ano/ne | ne | celá délka stránky, nejvýš 16 000 px |

**Vrací:** cestu ke snímku, šířku a výšku; snímek si agent prohlédne nástrojem `read_file`.

**Chyby:** `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Delší stránku ořízne na 16 000 px a uvede `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Řekne, na jaké stránce prohlížeč projektu je. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** adresu a titulek stránky a spojení zablokovaná od posledního volání.

**Chyby:** `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Stránku znovu nenačítá.

<a id="browser-back"></a>

## browser_back

Vrátí se v historii prohlížeče projektu o stránku zpět. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** adresu a titulek předchozí stránky.

**Chyby:** `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Bez předchozí stránky vrátí `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Klikne doprostřed prvku z posledního `browser_snapshot`. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `ref` | text | ano | označení prvku `e<N>` z posledního `browser_snapshot` |

**Vrací:** adresu a titulek stránky po kliknutí.

**Chyby:** `browser/view_only` v režimu pouze prohlížení, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Potřebuje plné ovládání v profilu projektu; bez profilu ho agent má vždy.

<a id="browser-fill"></a>

## browser_fill

Vyplní pole z posledního `browser_snapshot`. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `ref` | text | ano | označení prvku `e<N>` z posledního `browser_snapshot` |
| `value` | text | ano | text, který se do pole vloží; pole se nejdřív smaže |
| `submit` | ano/ne | ne | po vložení stiskne Enter |

**Vrací:** adresu a titulek stránky po vyplnění.

**Chyby:** `browser/view_only` v režimu pouze prohlížení, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` a společné chyby.

**Omezení:** Potřebuje plné ovládání v profilu projektu; bez profilu ho agent má vždy.

<a id="browser-select"></a>

## browser_select

Vybere položku seznamu z posledního `browser_snapshot`. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `ref` | text | ano | označení prvku `e<N>` z posledního `browser_snapshot` |
| `option` | text | ano | hodnota nebo viditelný text položky seznamu |

**Vrací:** adresu a titulek stránky po výběru.

**Chyby:** `browser/view_only` v režimu pouze prohlížení, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` a společné chyby; `browser/no_option`, když seznam položku nemá.

**Omezení:** Potřebuje plné ovládání v profilu projektu; bez profilu ho agent má vždy.

<a id="browser-download"></a>

## browser_download

Klikne na odkaz a počká na stažení souboru. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `ref` | text | ano | označení prvku `e<N>` z posledního `browser_snapshot` |

**Vrací:** cestu k souboru v `~/tmp/downloads/` a jeho velikost.

**Chyby:** `browser/view_only` v režimu pouze prohlížení, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` a společné chyby; chyba s velikostí, když se soubor nevejde do `~/tmp`, je větší než 1 GB nebo se nestáhne do 5 minut.

**Omezení:** Potřebuje plné ovládání v profilu projektu; bez profilu ho agent má vždy.

<a id="browser-close"></a>

## browser_close

Ukončí prohlížeč projektu otevřený nástroji prohlížeče. Viz [nástroje prohlížeče](#browser-tools).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** `closed`: zda prohlížeč běžel.

**Chyby:** společné chyby o projektu.

**Omezení:** Data prohlížeče bez profilu zmizí; připojený profil se při zapnuté záloze uloží.

<a id="init-git"></a>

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

<a id="enable-backup"></a>

## enable_backup

Zapne zálohu projektu do nového soukromého repozitáře na GitHubu uživatele.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** `enabled`, nebo `already_enabled`, když záloha už běží. Pak se nic
nezmění. Má-li projekt vlastní git nebo zálohu vypnul uživatel, rozhoduje
uživatel v okně: nástroj čeká nejvýš 45 s a vrátí `enabled`, `denied`, nebo
`pending` s radou zavolat ho později (žádost v okně zůstává).

**Chyby:** GitHub není připojený (uživatel ho připojí v okně Záloha na
GitHub); chyba GitHubu. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux. Když projekt nemá git, založí ho s větví `main`
a výchozím `.gitignore`, uloží první stav a odešle ho. Každý další `git push`
projektu jde do zálohy; přepsání historie, smazání větve a změna značky se
odmítnou. Token k GitHubu v Linuxu nikdy není.

<a id="close-project"></a>

## close_project

Uzavře projekt, například na pokyn „dneska končíme“. Ukončí jeho příkazy
včetně příkazů na pozadí, prohlížeč, zpřístupněné servery a spojení
s Linuxem a odpojí složku projektu. Nic neukládá ani neodesílá.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** `status: "closed"`, ukončené příkazy (`ended_commands`),
porty skončených zpřístupněných serverů (`ended_published_servers`), zda se
zavřel prohlížeč (`browser_ended`), co se stalo s profilem prohlížeče
(`profile`) a stav gitu (`git`: počet neuložených souborů `unsaved_files`
a stavů neodeslaných na GitHub `unpushed_states`). Má-li projekt neuložené
nebo neodeslané změny, `git.note` říká, že je appka neukládá ani neodesílá.

**Chyby:** společné chyby o projektu; `project_closing`, když se projekt
právě uzavírá.

**Omezení:** Linux nespouští. Rozpracovanou práci, kterou chcete zachovat,
uložte před voláním. Povolení zůstává: další volání se stejným tokenem
projekt hned znovu použije. Když projekt neběží, stav gitu je poslední
známý z okna.

Poslední známý stav gitu má čas zjištění (`last_known_at`); není-li žádný, odpověď má `git_status: "unknown"` a stav se zjistí při příští práci v projektu. Linux se kvůli uzavření nespouští, profil se jen odpojí.

<a id="get-environment"></a>

## get_environment

Popíše prostředí projektu. Na start Linuxu nečeká.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** cesty (`paths`: projekt, domov, `~/tmp`) a co z nich je trvalé;
verze Pythonu (`python`), nebo `not_known_yet`, když Linux neběží; povolené
domény (`allowed_domains`: výchozí, výjimky projektu, sady); jména tajemství
(`secret_names`, nikdy hodnoty); doinstalované balíčky
(`installed_packages`); předinstalované nástroje obrazu s verzí a popisem
(`tools`); běžící příkazy na pozadí; zpřístupněné servery;
stav zálohy; `home_recreated`, když byl domov vytvořen znovu prázdný;
šablonu projektu (`template`) se zapracovanou verzí a stavem stejným jako
u `check_template_update`, u projektu bez šablony nic.

**Chyby:** společné chyby o projektu.

**Omezení:** stav zálohy (`backup`) uvádí, zda je zapnutá, repozitář,
vzdálený repozitář v gitu, čas posledního odeslání a zda ji vypnul uživatel.

<a id="install-package"></a>

## install_package

Nainstaluje balíček Debianu (například `ffmpeg`) z oficiálního repozitáře
Debianu do systémové části Linuxu. Balíček je společný všem projektům.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `name` | text | ano | jméno balíčku Debianu: malá písmena, číslice a `+ _ . -`, na začátku písmeno nebo číslice; bez voleb, verzí a adres |

**Vrací:** `{"installed": "ffmpeg"}`; už nainstalovaný balíček je také
úspěch.

**Chyby:** jméno s volbou, adresou nebo jinými znaky odmítne; `Linux refused
…`, když balíček neexistuje. Dále společné chyby o projektu a o Linuxu.

**Omezení:** nainstalovaný balíček přečká restart Linuxu. Po aktualizaci
appky, která přinese nový Linux, se systémová část vymění a balíčky
z `install_package` zmizí; agent je nainstaluje znovu. Domovy projektů
zůstanou.

<a id="get-git-status"></a>

## get_git_status

Řekne, v jakém stavu jsou změny a verze projektu.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** jen čte; potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="start-change"></a>

## start_change

Založí změnu (větev `change/<datum>-<název>`) a přepne do ní. Rozdělanou změnu předtím uloží a odloží, neuložené úpravy hlavní větve přenese do nové změny.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `name` | text | ano | srozumitelný název změny |

**Vrací:** `{"started": "change/…"}` a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="save-state"></a>

## save_state

Uloží stav rozdělané změny (všechny úpravy) se srozumitelným popisem.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `message` | text | ano | co stav obsahuje |
| `change_name` | text | ne | když žádná změna není rozdělaná, nejdřív ji založí |

**Vrací:** `{"saved": true}`, nebo `false` s důvodem, když nebylo co uložit; a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** bez rozdělané změny a bez `change_name` chyba s radou změnu založit; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="show-diff"></a>

## show_diff

Ukáže rozdíly proti hlavní větvi, nebo proti zadanému uloženému stavu či verzi. Neuložené úpravy jsou zvlášť.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `against` | text | ne | uložený stav (commit), `main` nebo `v<N>` |
| `include_content` | ano/ne | ne | i obsah rozdílů, ne jen soubory |

**Vrací:** seznamy souborů s počty přidaných a odebraných řádků (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), volitelně `content`; a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** dlouhý obsah se zkrátí podle délky odpovědi; potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="postpone-change"></a>

## postpone_change

Uloží rozdělanou změnu a přepne do hlavní větve.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** bez rozdělané změny chyba; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="resume-change"></a>

## resume_change

Uloží a odloží rozdělanou změnu a přepne do zvolené odložené.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `change` | text | ano | název nebo větev změny z `get_git_status` |

**Vrací:** výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** neznámá změna; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="accept-change"></a>

## accept_change

Uloží rozdělanou změnu a přijme ji do hlavní větve (sloučení se zprávou `Accept change: <název>`).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál. Při konfliktu `accepted: false`, `conflict_files` a postup; hlavní větev i změna zůstanou beze změny.

**Chyby:** bez rozdělané změny chyba; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="discard-change"></a>

## discard_change

Zahodí změnu. Její uložené stavy zůstanou v historii ve větvi `discarded/<název>`.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `change` | text | ano | název nebo větev změny |

**Vrací:** `discarded` a `kept_in`; a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** neznámá změna; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="restore-state"></a>

## restore_state

Vrátí soubory projektu k uloženému stavu, hlavní větvi nebo verzi jako nový uložený stav; historie se nepřepisuje, návrat jde vzít zpět.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `target` | text | ano | uložený stav (commit), `main` nebo `v<N>` |

**Vrací:** `restored_to`, případně `protected_files_unchanged` se soubory, které se nezměnily, protože jsou chráněné; a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** neznámý cíl; projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** soubory vynechané v `.gitignore` ani chráněné soubory se nemění; potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="create-version"></a>

## create_version

Vydá verzi: značku `v<N>` na posledním stavu hlavní větve. Agent ji volá jen na pokyn uživatele.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** `{"created": "v3"}`, nebo `false` s důvodem, když je poslední stav už verzí; a výsledek operace a `project_git_status`: hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů a neodeslaných stavů, poslední verze, zda jsou v hlavní větvi přijaté změny bez verze, a `next_steps` s doporučením, co dál.

**Chyby:** projekt bez gitu odmítne s radou zavolat `init_git`; rozpracované sloučení nebo odpojený `HEAD` odmítne s popisem, jak je dokončit. Dále společné chyby o projektu a o Linuxu.

**Omezení:** potřebuje Linux; datum v názvu změny je podle času Linuxu (UTC). Na GitHub se nic neodesílá samo; se zapnutou zálohou odešle stavy agent příkazem `git push`.

<a id="remote-list"></a>

## remote_list

Vypíše soubory na vzdáleném serveru projektu.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `server` | text | ano | název vzdáleného serveru projektu |
| `path` | text | ne | složka vůči složce serveru; prázdná je složka serveru |
| `recursive` | ano/ne | ne | všechny soubory pod ní s cestami |

**Vrací:** projekt, server, složku na serveru (`remote_dir`) a místní složku (`local_dir`) a `entries` s názvem, typem, velikostí a časem změny.

**Chyby:** `unknown_server`, když projekt server toho názvu nemá (server jiného projektu nejde použít); server čekající na potvrzení uživatelem; `unknown_host_key` s otiskem, který potvrdí jen uživatel v okně; nedostupný server, odmítnuté přihlášení, neplatný certifikát FTPS; cesta mimo složku serveru nebo projektu; nedostatečné oprávnění serveru. Dále společné chyby o projektu.

**Omezení:** přenos dělá appka mimo Linux přímo ze sítě počítače; pravidla povolených adres Linuxu se na něj nevztahují, rozsah určuje jen nastavený server. Heslo ani klíč agent nikdy nedostane.

<a id="remote-download"></a>

## remote_download

Stáhne soubor ze vzdáleného serveru do složky projektu.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `server` | text | ano | název vzdáleného serveru projektu |
| `remote_path` | text | ano | soubor vůči složce serveru |
| `local_path` | text | ano | soubor ve složce projektu |

**Vrací:** projekt, server, složku na serveru (`remote_dir`) a místní složku (`local_dir`), počet souborů a bajtů.

**Chyby:** `unknown_server`, když projekt server toho názvu nemá (server jiného projektu nejde použít); server čekající na potvrzení uživatelem; `unknown_host_key` s otiskem, který potvrdí jen uživatel v okně; nedostupný server, odmítnuté přihlášení, neplatný certifikát FTPS; cesta mimo složku serveru nebo projektu; nedostatečné oprávnění serveru. Dále společné chyby o projektu.

**Omezení:** chráněné soubory projektu zapsat nejde; přenos dělá appka mimo Linux přímo ze sítě počítače; pravidla povolených adres Linuxu se na něj nevztahují, rozsah určuje jen nastavený server. Heslo ani klíč agent nikdy nedostane.

<a id="remote-upload"></a>

## remote_upload

Nahraje soubor projektu na vzdálený server; existující soubor přepíše.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `server` | text | ano | název vzdáleného serveru projektu |
| `local_path` | text | ano | soubor ve složce projektu |
| `remote_path` | text | ano | soubor vůči složce serveru |

**Vrací:** projekt, server, složku na serveru (`remote_dir`) a místní složku (`local_dir`), počet souborů a bajtů.

**Chyby:** `unknown_server`, když projekt server toho názvu nemá (server jiného projektu nejde použít); server čekající na potvrzení uživatelem; `unknown_host_key` s otiskem, který potvrdí jen uživatel v okně; nedostupný server, odmítnuté přihlášení, neplatný certifikát FTPS; cesta mimo složku serveru nebo projektu; nedostatečné oprávnění serveru. Dále společné chyby o projektu.

**Omezení:** jen se serverem s oprávněním číst a nahrávat; soubor se nahraje pod dočasným názvem a přejmenuje až celý; přenos dělá appka mimo Linux přímo ze sítě počítače; pravidla povolených adres Linuxu se na něj nevztahují, rozsah určuje jen nastavený server. Heslo ani klíč agent nikdy nedostane.

<a id="remote-sync"></a>

## remote_sync

Srovná složku na serveru se složkou projektu: nahraje jen změněné soubory (podle velikosti a času změny).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `server` | text | ano | název vzdáleného serveru projektu |
| `local_dir` | text | ne | složka projektu; prázdná je celý projekt |
| `version` | text | ne | verze `v<N>` místo `local_dir`; složka projektu se nezmění, potřebuje Linux |
| `remote_dir` | text | ne | složka vůči složce serveru |
| `dry_run` | ano/ne | ne | jen říct, co by se stalo |

**Vrací:** projekt, server, složku na serveru (`remote_dir`) a místní složku (`local_dir`) a `result`: nahrané, počet přeskočených, smazané (soubory a prázdné složky), chyby a bajty.

**Chyby:** `unknown_server`, když projekt server toho názvu nemá (server jiného projektu nejde použít); server čekající na potvrzení uživatelem; `unknown_host_key` s otiskem, který potvrdí jen uživatel v okně; nedostupný server, odmítnuté přihlášení, neplatný certifikát FTPS; cesta mimo složku serveru nebo projektu; nedostatečné oprávnění serveru. Dále společné chyby o projektu.

**Omezení:** jen se serverem s oprávněním číst a nahrávat (`read_write`), se `read` skončí chybou `permission_denied` dřív, než cokoli přenese; po nahrání smaže v cílové složce na serveru všechny soubory a prázdné složky, které ve zdroji nejsou, bez ohledu na to, kdo je vytvořil; `dry_run` je jen vypíše; přerušené srovnání dokončí další volání; `local_dir` a `version` najednou jsou chyba; u `version` rozhoduje při stejné velikosti souboru jeho obsah; přenos dělá appka mimo Linux přímo ze sítě počítače; pravidla povolených adres Linuxu se na něj nevztahují, rozsah určuje jen nastavený server. Heslo ani klíč agent nikdy nedostane.

<a id="remote-delete"></a>

## remote_delete

Smaže soubor na vzdáleném serveru.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `server` | text | ano | název vzdáleného serveru projektu |
| `remote_path` | text | ano | soubor vůči složce serveru |

**Vrací:** projekt, server, složku na serveru (`remote_dir`) a místní složku (`local_dir`) a `deleted: true`.

**Chyby:** `unknown_server`, když projekt server toho názvu nemá (server jiného projektu nejde použít); server čekající na potvrzení uživatelem; `unknown_host_key` s otiskem, který potvrdí jen uživatel v okně; nedostupný server, odmítnuté přihlášení, neplatný certifikát FTPS; cesta mimo složku serveru nebo projektu; nedostatečné oprávnění serveru. Dále společné chyby o projektu.

**Omezení:** jen se serverem s oprávněním `read_write`; přenos dělá appka mimo Linux přímo ze sítě počítače; pravidla povolených adres Linuxu se na něj nevztahují, rozsah určuje jen nastavený server. Heslo ani klíč agent nikdy nedostane.

<a id="propose-remote-server"></a>

## propose_remote_server

Navrhne vzdálený server projektu bez hesla. Uživatel v okně doplní heslo nebo klíč a server potvrdí; do té doby ho použít nejde.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `name` | text | ano | název serveru v projektu |
| `protocol` | text | ano | `sftp` nebo `ftps` |
| `host` | text | ano | doména nebo adresa |
| `port` | číslo | ne | výchozí 22 (SFTP), 21 (FTPS) |
| `username` | text | ano | uživatel na serveru |
| `auth` | text | ne | `password` (výchozí) nebo `key` (jen SFTP) |
| `remote_dir` | text | ano | absolutní složka na serveru, mimo kterou se agent nedostane |
| `permission` | text | ne | `read` nebo `read_write` (výchozí; nahrávání, přepisování i mazání) |

**Vrací:** `{"status": "pending"}` s radou požádat uživatele o potvrzení.

**Chyby:** neplatné údaje (relativní složka, klíč u FTPS, prázdné jméno). Dále společné chyby o projektu.

**Omezení:** nové navržení serveru stejného názvu ho změní a vyžaduje nové potvrzení.

<a id="list-templates"></a>

## list_templates

Vypíše šablony projektů, které uživatel přidal v okně.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| – | | | |

**Vrací:** `templates` s `template_id`, názvem, poslední verzí, zdrojem
(`file`, nebo `url`; samotný odkaz nikdy), velikostí v bajtech a časem přidání.

**Chyby:** žádné zvláštní.

**Omezení:** šablonu přidává jen uživatel v okně; agent ji přidat nemůže.

<a id="check-template-update"></a>

## check_template_update

Zkontroluje, jestli má šablona projektu novější verzi. U šablony z odkazu
appka stáhne seznam verzí, u šablony ze souboru porovná přijaté verze.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** stav (`status`):

| Stav | Význam a další krok |
|---|---|
| `up_to_date` | projekt má nejnovější verzi |
| `awaiting_user` | nová verze čeká na potvrzení uživatelem v okně; obsah změn agent zatím nedostane, počkat na uživatele |
| `migration_pending` | uživatel potvrdil, verze je na řadě k zapracování; pokračovat `get_template_update` |
| `invalid_link` | odkaz šablony už neplatí; projekt se nemění, nový odkaz vloží uživatel |
| `unavailable` | zdroj šablony teď neodpovídá; zkusit později |
| `no_template` | projekt nevznikl ze šablony |
| `template_removed` | uživatel šablonu odebral ze seznamu; další verze nebudou |

**Chyby:** společné chyby o projektu.

**Omezení:** kontrola stejně proběhne i sama při každém povolení projektu.
Odkaz šablony agent nikdy nedostane.

<a id="get-template-update"></a>

## get_template_update

Vrátí verzi šablony na řadě k zapracování. Funguje jen po potvrzení
uživatelem (stav `migration_pending`).

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |

**Vrací:** šablonu, zapracovanou verzi, verzi na řadě, její pokyny
(`boxmybot-migration.md`) a soubory, které se mezi předchozí a touto verzí
změnily, každý s jedním druhem:

| Druh | Co s ním dělat |
|---|---|
| `added` | nový v šabloně; vytvořit |
| `removed` | v šabloně zrušený; odebrat, pokud to pokyny nebo uživatel nechtějí jinak |
| `unchanged_by_user` | uživatel ho od předchozí verze neměnil; nahradit novým obsahem |
| `changed_by_user` | uživatel ho změnil nebo chybí; sloučit tak, aby se jeho změny neztratily, a když si nejste jistí, zeptat se uživatele |
| `protected` | chráněný soubor (například `.vscode`); zapíše ho appka sama po `complete_template_version`, jen když ho uživatel potvrdil |

**Chyby:** společné chyby o projektu; nic k zapracování, dokud uživatel
nepotvrdí.

**Omezení:** verze se zapracovávají postupně, vždy nejnižší čekající.

<a id="read-template-file"></a>

## read_template_file

Přečte soubor uložené verze šablony, třeba kvůli sloučení se souborem
uživatele.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `version` | text | ano | verze šablony, i předchozí (zapracovaná) |
| `path` | text | ano | cesta souboru v šabloně |

**Vrací:** obsah souboru se stejnými pravidly jako `read_file`.

**Chyby:** společné chyby o projektu; neznámá verze nebo cesta.

**Omezení:** jen uložené verze šablony projektu; soubory popisu šablony a soubory mimo šablonu nevrací.

<a id="complete-template-version"></a>

## complete_template_version

Ohlásí, že verze na řadě je zapracovaná.

| Parametr | Typ | Povinný | Význam |
|---|---|---|---|
| `token` | text | ano | token projektu z `request_project` |
| `version` | text | ano | verze na řadě |

**Vrací:** novou zapracovanou verzi a co zbývá. Appka zapíše potvrzené
chráněné soubory této verze; soubor, který uživatel změnil, nechá beze změny
a uživateli v detailu projektu ukáže rozdíl.

**Chyby:** společné chyby o projektu; ohlásit jde jen verzi na řadě, chyba
uvádí, která to je.

**Omezení:** po poslední verzi je šablona projektu aktuální. Rozpracované
zapracování přežije restart appky i odebrání povolení.

<a id="get-template-prompt"></a>

## get_template_prompt (zrušeno)

Nástroj už neexistuje. Šablona je jen zip se soubory projektu; pokyny pro
agenta jsou v projektu ze šablony obvykle v souboru `AGENTS.md`.

<a id="typical-tasks"></a>

## Typické úlohy

Příklady jsou ze skutečného běhu appky s projektem `web`. U volání je název
nástroje a parametry, pod ním odpověď.

<a id="task-environment"></a>

### Zjištění prostředí

Zvláštní nástroj na to zatím není, agent se zeptá příkazem.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

Při prvním příkazu odpověď přijde až po startu Linuxu, obvykle za 10 až 25 sekund.

<a id="task-edit-file"></a>

### Čtení a úprava souboru

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Když úsek v souboru není, nic se nezmění a agent dostane chybu:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Skript v Pythonu

V projektu je tabulka `ceny.csv`. Agent zapíše skript a spustí ho:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Balíček pro Python se stáhne bez ptaní, adresy PyPI jsou ve výchozím seznamu:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Žádost o přístup k internetu

Příkaz, který potřebuje nepovolenou adresu, skončí chybou a odpověď
`run_command` má `blocked_connections` s doménou, portem, protokolem a důvodem.
Agent pak zavolá `request_domain` s důvodem. V okně appky se nahoře objeví
žádost s tlačítky Povolit a Zamítnout a přijde systémové upozornění. Po
povolení agent příkaz zopakuje.

<a id="task-web-server"></a>

### Webový server na pozadí

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

Jak stránka vypadá, zjistí agent nástrojem `take_screenshot`, chyby na ní
nástrojem `get_page_status`. Poprvé k tomu appka nabídne nainstalovat doplněk
Prohlížeč.

<a id="task-save-version"></a>

### Uložení verze

```text
init_git {"token": "bmb_…"}

created
```

Jméno a e-mail autora agent uvede přímo v příkazu, jinak bude autorem
`BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Bez zapnuté zálohy je verze uložená jen ve složce projektu; se zálohou ji agent odešle příkazem `git push`.
