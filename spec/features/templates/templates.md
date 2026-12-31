# Šablony projektů

## Formát zipu (`templates/R2`, `templates/R9`)

Šablona je zip se soubory a složkami projektu; jeho obsah se v projektu objeví ve stejné struktuře, kromě souborů popisu šablony níže. V kořeni zipu musí být:

- `boxmybot-template.yaml` (UTF-8):
  - `id`: identifikátor šablony, UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, hexadecimální číslice, appka převede na malá písmena); autor ho vygeneruje náhodně jednou a mezi verzemi nemění (`templates/R9`). Je to `template_id`.
  - `name`: název šablony, 1–60 znaků (NFC, ořezané mezery).
  - `version`: číslo verze, 1 až 4 nezáporná celá čísla oddělená tečkou (`2`, `2.3`, `2.3.1`); porovnávají se číselně po částech, chybějící část je 0 (`2.3` = `2.3.0`). Verze s tečkou musí být v YAML řetězec (`version: "1.10"`), protože bez uvozovek ji YAML přečte jako desetinné číslo; desetinné číslo appka odmítne s radou dát verzi do uvozovek. Celé číslo (`version: 2`) přijme.
  - `public_key`: veřejný klíč autora ve formátu OpenSSH, jen typ Ed25519 (`ssh-ed25519 AAAA…`, komentář se ignoruje) (`templates/R15`).
- `boxmybot-signature.sig` (volitelný u první verze): podpis verze (§Podpis verze).
- `boxmybot-migration.md` (UTF-8, volitelný u první verze): migrační pokyny pro agenta, jak projekt převést z předchozí verze na tuto (`templates/R9`). Zip každé verze nese pokyny jen ke své verzi.

Tyto soubory popisu šablony appka čte, do projektu je nekopíruje (`projects/R15`). Doporučené soubory (pokyny pro agenta, např. `AGENTS.md`, a licence), jak šabloně dát identifikátor, verzi a pokyny, a úplný malý příklad popisuje dokumentace (`documentation/R10`); doporučené soubory appka nečte ani nevyžaduje.

Odmítne se s důvodem: poškozený zip, zip nad 50 MB (`templates/R2`), chybějící nebo neplatný `boxmybot-template.yaml` (chybí nebo je neplatné `id`, `name`, `version` či `public_key`), zip bez jiného souboru, cesty mimo zip (`..`, absolutní), odkazy, soubor nad 100 MB nebo celkem nad 1 GB po rozbalení, `.git` v zipu.

## Podpis verze (`templates/R15`)

Podpis je podpis SSH (formát `SSHSIG`, jako `ssh-keygen -Y sign -n boxmybot-template`, hash SHA-512) se jmenným prostorem `boxmybot-template`, uložený jako `boxmybot-signature.sig` v kořeni zipu. Podepisuje se **otisk obsahu**: text UTF-8, první řádek `boxmybot-template-content-v1`, pak pro každý soubor zipu kromě `boxmybot-signature.sig` jeden řádek `<sha256 obsahu, malá hex>  <cesta v zipu>` (cesty s `/`, NFC, seřazené podle bajtů UTF-8), každý řádek ukončený `\n`. Podpis tak pokrývá obsah i `boxmybot-template.yaml` s klíčem, migrační pokyny a nezávisí na kompresi zipu. Ověření je pomocná knihovna (implementace `ssh-key`/`sshsig` nebo rovnocenná, bez spouštění `ssh-keygen`). Dokumentace (`documentation/R10`) popíše vytvoření klíče (`ssh-keygen -t ed25519`), podepsání verze a výměnu klíče a přiloží malý skript (Python 3 bez dalších balíčků), který otisk vytvoří, zavolá `ssh-keygen -Y sign` a zip sestaví.

**Zapamatovaný klíč** (`public_key` v §ProjectTemplate, `entities.md`) je `public_key` verze, se kterou byla šablona přidána; první verze se podpisem neověřuje. Každá další verze (ze souboru i z odkazu, u odkazu i každá chybějící verze v pořadí) se ověří proti klíči zapamatovanému po předchozí přijaté verzi. Výsledek:

- **podepsaná autorem**: podpis platí pro zapamatovaný klíč. Má-li verze v `public_key` jiný klíč, jde o výměnu klíče: verze se přijme bez varování a zapamatuje se její `public_key`;
- **bez podpisu**: `boxmybot-signature.sig` chybí, nejde přečíst, nebo podpis neplatí pro zapamatovaný ani pro vlastní `public_key` verze;
- **jiný klíč**: podpis platí jen pro vlastní `public_key` verze, ne pro zapamatovaný klíč.

Verzi bez podpisu nebo s jiným klíčem appka nepřijme, dokud ji uživatel v okně výslovně nepřijme tlačítkem Přesto přijmout po červeném varování („POZOR: verze nemá podpis autora. Nemusí pocházet od autora šablony.“, resp. „POZOR: verze je podepsaná jiným klíčem, než dosud. Nemusí pocházet od autora šablony.“). Po přijetí verze s jiným klíčem se zapamatuje její `public_key`; po přijetí verze bez podpisu zůstane zapamatovaný klíč beze změny. Neplatnou verzi z odkazu, kterou uživatel nepřijal, appka nabídne znovu při další kontrole. Agent nemá k podpisům ani k přijetí žádný nástroj; `check_template_update` vrátí jen `awaiting_user`.

Známý limit do `doc/operations.md` a do dokumentace (`documentation/R8`): kdo získá soukromý klíč autora, vydá verzi, kterou appka přijme jako pravou; autor klíč chrání a při úniku vydá šablonu znovu s novým `id`.

## Zdroj šablony (`templates/R10`)

Šablona má jeden zdroj, buď **soubor** (`file`), nebo **odkaz** (`url`).

**Odkaz** je adresa `https://` vložená v okně. Celý odkaz je tajemství (může nést token): jádro ho drží v úložišti pověření pod `template_id` (`mcp/R18`), nikdy ho nezapíše do `templates.yaml`, záznamu (`features/app/logging.md`), chyby ani výstupu MCP a do Linuxu ho nepředá. V okně se ukazuje jen hostitel. Stahuje jádro samo mimo Linux přes HTTPS s ověřením certifikátu; povolené domény projektů (`network/R5`) se na to nevztahují. Přesměrování jen na `https://`.

**Rozhraní zdroje** (určuje BoxMyBot, popisuje dokumentace, `documentation/R10`):

1. `GET <odkaz>` vrátí JSON (`Content-Type: application/json`, nejvýš 1 MB):
   ```json
   {
     "boxmybot_template_source": 1,
     "id": "<UUID šablony>",
     "versions": [
       { "version": "2.3", "url": "https://…/2.3.zip", "sha256": "<64 hex>" }
     ]
   }
   ```
   `versions` obsahuje všechny verze, které jde stáhnout; nejnovější je nejvyšší `version`. `url` je absolutní `https://`, nebo relativní vůči odkazu; smí nést vlastní token.
2. Verze se stáhne `GET` na její `url`; zip musí odpovídat `sha256`, jeho `boxmybot-template.yaml` musí mít stejné `id` a `version` jako záznam. Jinak je verze vadná a appka ji odmítne s důvodem.
3. **Neplatný odkaz** zdroj oznámí stavem HTTP 401, 403, 404 nebo 410 u kteréhokoli z obou dotazů (`templates/R14`). Jiná odpověď, neplatný JSON, vypršení času (30 s na odpověď) nebo chyba sítě znamenají **nedostupný zdroj**.

## Přidání (`templates/R2`, `templates/R10`)

Jen v okně; MCP nástroj pro přidání neexistuje. Ze **souboru** výběrem nebo přetažením zipu, z **odkazu** vložením adresy: okno předá odkaz jádru, jádro stáhne seznam verzí a nejnovější verzi, ověří je a oknu vrátí náhled bez odkazu; okno samo nic nestahuje a odkaz si nedrží. Po Přidat jádro uloží odkaz a staženou verzi; zrušený náhled jádro zahodí. Před přidáním okno ukáže název, verzi, původ (soubor, nebo hostitel odkazu) a obsah jako strom složek a souborů s velikostmi (prvních 500 položek, zbytek jako počet).

- Soubory chráněné podle `projects/R16` okno vyjmenuje jako u `github/R11`; nepotvrzené se při zakládání projektu nevytvoří.
- Šablona se uloží do dat appky (`templates/<template_id>/<version>.zip`) a do `templates.yaml` (`entities.md` §ProjectTemplate).
- Je-li v seznamu šablona se stejným `id`, nejde o přidání, ale o novou verzi (§Nová verze ze souboru); pro odkaz okno řekne, že šablona už v seznamu je. Shodný název s jiným `id` nevadí, okno u šablon ukazuje název i verzi.

## Založení projektu (`templates/R1`)

V okně (Nový projekt → ze šablony) nebo nástrojem `request_project` s `create: true` a `template` (`template_id` nebo název; je-li název nejednoznačný, chyba se seznamem `template_id`), po povolení uživatelem. Z jedné šablony jde zakládat projekty opakovaně. Použije se poslední přijatá verze šablony. Postup:

1. Založí se složka projektu (stejná pravidla jako `request_project` s `create: true`) a rozbalí se do ní obsah zipu (bez souborů popisu šablony a nepotvrzených chráněných souborů).
2. Jádro založí git jako `init_git` (`github/R12`) a uloží první stav (commit v hlavní větvi, bez značky verze) s popisem „Projekt ze šablony <název> <verze>“ (`github/R16`).
3. Do záznamu projektu zapíše `template_id` a zapracovanou verzi (`entities.md` §ProjectTemplateLink).

`list_templates` (bez tokenu, `mcp/R1`) vrátí přidané šablony: `template_id`, název, poslední verzi, zdroj (`file`, `url`, bez odkazu), velikost, kdy přidána.

## Nová verze ze souboru (`templates/R5`)

U šablony se zdrojem soubor okno nabídne Nahrát novou verzi (výběr i přetažení; přetažení zipu se stejným `id` na seznam šablon totéž). Appka ji přijme, jen když `id` souhlasí a `version` je vyšší než poslední přijatá; jinak odmítne s důvodem („Soubor je jiná šablona“, „Verze <x> není novější než <y>“) a šablona zůstane beze změny. Kontroly formátu a chráněných souborů platí jako u přidání a verze se ověří podle §Podpis verze; okno ukáže výsledek ověření a u verze bez podpisu nebo s jiným klíčem červené varování s Přesto přijmout a Zrušit. Přijatá verze se uloží vedle dosavadních a projekty ze šablony ji dostanou nabídkou (§Kontrola a nabídka verze). U šablony se zdrojem odkaz se nová verze nenahrává, přichází z odkazu.

## Uložené verze

Jádro drží v `templates/<template_id>/` zip každé přijaté nebo stažené verze, dokud ji některý projekt ze šablony potřebuje jako zapracovanou verzi, k zapracování, nebo je poslední přijatou verzí šablony; ostatní při startu smaže. Starší verze tak zůstává k porovnání se soubory uživatele (§Zapracování).

## Kontrola a nabídka verze (`templates/R11`)

U projektu se záznamem šablony (`ProjectTemplateLink`) a šablonou v seznamu:

- **Odkaz**: jádro stáhne seznam verzí při každém povolení projektu agentovi (`request_project` s výsledkem `granted`, i navázaném na platné povolení, `mcp/R6`), tlačítkem Zkontrolovat novou verzi v detailu projektu a nástrojem `check_template_update`. Kontrola běží na pozadí a povolení ani volání nezdrží; nástroj vrátí výsledek kontroly.
- **Soubor**: novou verzí je přijatá verze vyšší než zapracovaná; zjistí se bez stahování při týchž příležitostech a hned po nahrání.

Je-li nejnovější verze vyšší než zapracovaná a není rozpracované zapracování, vznikne **žádost o verzi šablony** mezi čekajícími žádostmi v hlavním okně (`ui.md` §Hlavní okno) se změnou ikony a upozorněním (`ui/R6`). Obsahuje: projekt, šablonu, původ (soubor, nebo hostitel odkazu), zapracovanou a novou verzi, chybějící verze, obsah změn (pokyny `boxmybot-migration.md` každé chybějící verze a seznam přidaných, změněných a odebraných souborů proti předchozí verzi) chráněné soubory k potvrzení s potvrzovacím políčkem a u každé chybějící verze výsledek ověření podpisu (§Podpis verze); tlačítka Potvrdit a Odmítnout. Je-li některá verze bez podpisu nebo s jiným klíčem, žádost nese červené varování té verze a místo Potvrdit tlačítko Přesto přijmout. U odkazu se před zobrazením stáhnou všechny chybějící verze (po jedné, do `templates/<template_id>/`), aby byl obsah změn úplný. Pro jeden projekt je nejvýš jedna žádost; novější verze ji doplní.

- **Odmítnout**: nic se nezmění; při další kontrole žádost vznikne znovu.
- **Potvrdit**: přejde se k zapracování. Bez zaškrtnutého potvrzení chráněných souborů se chráněné soubory nepřevezmou (§Zapracování).

Agent se o verzi před potvrzením nedozví nic víc než to, že žádost čeká (`check_template_update`); obsah k zapracování dostane až po potvrzení.

## Zapracování (`templates/R12`, `templates/R13`)

Po potvrzení:

1. Chybějí-li zipy některých verzí, jádro je stáhne po jedné do dat appky (mimo složku projektu, `projects/R15`).
2. Jádro uloží současný stav projektu jako před návratem (`github/R14`, `features/github/changes.md`) s popisem „Před zapracováním šablony <název> <verze>“; k němu se jde vrátit. Projekt bez gitu zapracování nezačne a appka nabídne git zapnout (`github/R12`).
3. Projekt přejde do stavu rozpracovaného zapracování se seznamem verzí k zapracování (`pending_versions`), vzestupně.

Agent verze zapracuje postupně, vždy nejnižší čekající:

- `get_template_update` (`token`) vrátí šablonu, zapracovanou verzi, verzi na řadě, její pokyny a seznam souborů verze s porovnáním proti předchozí (zapracované) verzi a složce projektu: `added` (nový v šabloně), `removed` (v šabloně zrušený), `unchanged_by_user` (soubor ve složce je stejný jako v předchozí verzi), `changed_by_user` (uživatel ho od předchozí verze změnil, nebo chybí), `protected` (chráněný podle `projects/R16`, viz níže). Soubory beze změny mezi verzemi neuvádí.
- `read_template_file` (`token`, `version`, `path`) vrátí obsah souboru dané uložené verze (pravidla `read_file`, `mcp/R7`); `version` může být i předchozí verze kvůli sloučení.
- Agent soubory zapisuje běžnými nástroji: `unchanged_by_user` nahradí novým obsahem, `changed_by_user` sloučí tak, aby se změny uživatele neztratily, a když si není jistý, zeptá se uživatele. Toto pravidlo je v `instructions` serveru a v popisu nástroje (`mcp/R16`).
- `complete_template_version` (`token`, `version`) ohlásí verzi zapracovanou: jádro zapíše chráněné soubory této verze (jen potvrzené; soubor, který uživatel od předchozí verze změnil, nechá beze změny, v detailu řekne, že jeho novou verzi nepřevzalo, a tlačítkem Porovnat ukáže rozdíl současného souboru a nové verze), posune zapracovanou verzi a odebere ji z čekajících (`templates/R13`). Ohlásit jde jen verzi na řadě; jinak chyba s verzí na řadě.

Zapracovaná verze se se zapnutou zálohou nastavení synchronizuje jako položka sdíleného nastavení projektu (`backup/R7`, `templates/R13`); projekt stažený nebo obnovený na jiném počítači tak zná šablonu i zapracovanou verzi a dostává další verze, je-li tam šablona v seznamu (§Záloha). Rozpracované zapracování a čekající žádost patří jen počítači, kde vznikly. Po poslední verzi je šablona aktuální. Rozpracované zapracování přežije restart appky i odebrání povolení; nové verze se nenabízejí, dokud neskončí.

**Detail projektu** (`ui.md` §Detail projektu, `templates/R13`) ukazuje oddíl Šablona: název a zapracovanou verzi, tlačítko Zkontrolovat novou verzi (u odkazu) a jeden stav: aktuální šablona; verze čeká na potvrzení (s Zobrazit změny a Potvrdit); rozpracované zapracování (zapracováno x z n, zbývající verze, že stav je uložen a jde se k němu vrátit); neplatný odkaz; nedostupný zdroj; šablona odebrána.

## Neplatný a nedostupný zdroj (`templates/R14`)

- **Neplatný odkaz**: detail projektu i šablona v seznamu ukážou v jazyce appky „Šablonu nejde aktualizovat: odkaz už neplatí, například po odhlášení z kurzu. Projekt zůstal beze změny.“ Projekt se nemění; rozpracované zapracování s už staženými verzemi pokračuje. Okno nabídne vložit nový odkaz (stejné `id` se ověří při další kontrole).
- **Odkaz jiné šablony**: seznam verzí má jiné `id`, než má šablona: „Odkaz patří jiné šabloně. Vložte odkaz na šablonu <název>.“; dál jako neplatný odkaz.
- **Chybí odkaz** (šablona obnovená bez zálohy hesel, §Záloha): „Šablona nemá uložený odkaz. Vložte ho znovu.“ s nabídkou vložit odkaz; kontrola se do té doby neprovádí.
- **Vadná verze** (nesouhlasí `sha256`, `id` nebo `version`, neplatný zip): detail projektu i šablona ukážou důvod v jazyce appky („Verze <x> ze zdroje je vadná: <důvod>.“), projekt se nemění a další kontrola to zkusí znovu.
- **Nedostupný zdroj**: „Zdroj šablony teď neodpovídá. Appka to zkusí znovu při další kontrole.“; projekt beze změny.
- Selže-li stažení verze až po potvrzení, zapracování nezačne, stav projektu se neuloží a žádost zůstane s důvodem.

## Záloha (`templates/R4`)

Se zapnutou zálohou nastavení (`features/backup/settings.md`) je každá šablona položkou sdíleného nastavení appky: zip poslední verze v `shared/templates/<template_id>.zip` a záznam v `shared/app.json` (`backup/R7`). Odkaz je mezi zašifrovanými hesly v `shared/secrets.age` (`backup/R2`); bez zapnuté zálohy hesel se šablona z odkazu obnoví jen se zipem a okno vyzve k novému vložení odkazu. Na ostatních počítačích se synchronizací objeví také a na novém počítači se obnoví. Bez zálohy zůstávají jen na počítači.

## Odebrání (`templates/R8`)

Šablonu jde v okně odebrat ze seznamu; jádro smaže její zipy, záznam a odkaz z úložiště pověření. Projekty ze šablony se nemění, záznam šablony v projektu zůstane, ale další verze nedostanou: čekající žádost zmizí, rozpracované zapracování skončí (už zapracované verze zůstávají) a detail ukáže „šablona odebrána“. Se zálohou se odebrání zapíše jako náhrobek do sdíleného nastavení a šablona zmizí i se zašifrovaným odkazem ze zálohy a z ostatních počítačů (`backup/R7`).

## Akceptační kritéria

1. Agent nemůže šablonu přidat ani nahrát novou verzi (`templates/R2`, `templates/R5`).
2. Poškozený zip, zip nad 50 MB, bez platného `boxmybot-template.yaml`, s cestou mimo zip nebo s odkazem se odmítne s důvodem (`templates/R2`, `templates/R9`).
3. Před přidáním okno ukáže název, verzi, původ a obsah zipu (`templates/R2`).
4. Z jedné šablony vzniknou dva projekty; každý má obsah zipu bez souborů popisu šablony, git s prvním uloženým stavem bez značky verze a záznam šablony s verzí (`templates/R1`).
5. Nová verze ze souboru se stejným `id` a vyšší verzí se přijme; jiné `id`, stejná nebo nižší verze se odmítnou s důvodem a šablona se nezmění (`templates/R5`).
6. Odkaz se neobjeví v `templates.yaml`, v záznamech, v žádném výstupu MCP ani v Linuxu; v záloze je jen v `secrets.age` (`templates/R10`).
7. Zdroj podle §Rozhraní zdroje s novou verzí: po povolení projektu agentovi vznikne žádost s původem, verzemi, obsahem změn a změnou ikony; Odmítnout nic nezmění a při další kontrole se žádost ukáže znovu (`templates/R11`).
8. Po potvrzení dvou chybějících verzí appka uloží stav projektu, agent dostane nejdřív nižší verzi; soubor nezměněný uživatelem je `unchanged_by_user`, změněný `changed_by_user`; po `complete_template_version` obou verzí ukazuje detail aktuální šablonu a návrat k uloženému stavu vrátí projekt před zapracování (`templates/R12`, `templates/R13`).
9. Chráněný soubor ze šablony se při zapracování zapíše jen po potvrzení; soubor, který uživatel změnil, zůstane beze změny a detail řekne, že novou verzi nepřevzal, a ukáže ji k porovnání (`templates/R11`, `templates/R12`, `projects/R16`).
13. Projekt bez gitu zapracování nezačne a appka nabídne git zapnout (`templates/R12`, `github/R12`).
15. Verze nahraná ze souboru i z odkazu podepsaná zapamatovaným klíčem se přijme bez varování; verze s novým `public_key` podepsaná dosavadním klíčem se přijme bez varování a další verze se ověřuje novým klíčem (`templates/R15`).
16. Verze bez podpisu, se změněným souborem po podpisu, nebo podepsaná jiným klíčem se nepřijme; okno ukáže rozlišené červené varování a teprve Přesto přijmout ji přijme; po přijetí jiného klíče se ověřuje novým (`templates/R15`).
17. Zip bez `public_key` se odmítne s důvodem; agent žádným nástrojem verzi s varováním nepřijme (`templates/R2`, `templates/R15`).
14. Projekt obnovený nebo stažený na druhém počítači má po synchronizaci tutéž šablonu a zapracovanou verzi a dostane nabídku další verze (`templates/R13`, `backup/R7`).
10. Odpověď 403 zdroje ukáže hlášku o neplatném odkazu a projekt se nezmění; vypršení času ukáže nedostupný zdroj a další kontrola to zkusí znovu (`templates/R14`).
11. Odebraná šablona: projekty se nezmění, další verze nedostanou a šablona zmizí i ze zálohy včetně odkazu (`templates/R8`).
12. Šablona přidaná na jednom počítači je po synchronizaci k dispozici na druhém a po obnově ze zálohy na novém, šablona z odkazu i s odkazem, je-li zapnutá záloha hesel (`templates/R4`, `templates/R10`).
