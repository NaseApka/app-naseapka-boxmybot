# Šablony

## S1 Přidání neplatné šablony
Pokrývá: templates/R2
1. Přidám jako šablonu obyčejný zip, který šablonou není.

Očekávám: odmítnutí s důvodem.

## S2 Nový projekt ze šablony bez šablon
Pokrývá: templates/R1
1. Kliknu Nový projekt ze šablony, když žádnou nemám.

Očekávám: vysvětlení, jak šablonu získat/přidat.

## S3 Neplatné zipy z `builds/templates`
Pokrývá: templates/R2
1. Postupně přidám `invalid-damaged`, `invalid-empty`, `invalid-git-folder`, `invalid-path-outside`.

Očekávám: každý odmítnutý v okně Přidat šablonu s českým srozumitelným důvodem (poškozený zip, prázdná šablona, složka .git, soubor mimo složku s cestou) a radou, co dělat.

## S4 Přidání, nová verze a odebrání
Pokrývá: templates/R2, templates/R5, templates/R8
1. Přidám platnou šablonu (zip s `boxmybot-template.yaml` podle dokumentace; `builds/templates/valid-web-v-pythonu.zip`, má-li popis): náhled ukáže název a verzi z popisu, původ a strom souborů s velikostmi.
2. Přidám tentýž zip znovu (stejné `id` i verze).
3. Šablonu odeberu.

Očekávám: šablona v seznamu s verzí, původem, velikostí a datem; stejná nebo nižší verze téže šablony je odmítnuta s důvodem („Verze 1.0 není novější než 1.0.“); po odebrání projekty ze šablony zůstanou beze změny a detail projektu ukáže, že šablona byla odebrána.

## S5 Projekt ze šablony v okně i od agenta
Pokrývá: templates/R1
1. V okně (Nový projekt ze šablony) zadám název složky, vyberu šablonu a založím projekt.
2. Náhradní agent zavolá `list_templates`, `request_project` s `create` a `template`, po povolení hned `run_command` (`ls -a; git log --oneline; git tag`).

Očekávám: složka má obsah zipu a git s prvním stavem „Projekt ze šablony <název>“ bez značky; `list_templates` vrátí `template_id`, název, velikost, kdy přidána; žádost v okně uvádí šablonu; agent má první stav k dispozici hned po povolení.

## Příprava pro S6–S14 (aktualizace šablon)
Testovací šablona „Test aktualizace“ s jedním náhodným `id` ve třech verzích, vyrobená podle dokumentace (`doc/boxmybot`, documentation/R10) v scratchpadu:
- `1.0`: `README.md`, `src/app.py`, `AGENTS.md`, chráněný soubor podle projects/R16 (`.vscode/settings.json`);
- `1.1`: změněné `src/app.py` a `README.md`, nový `src/util.py`, `boxmybot-migration.md` s pokynem;
- `1.2`: změněný chráněný soubor, odebraný `src/util.py`, `boxmybot-migration.md`.
- Vadné varianty: zip s jiným `id` a vyšší verzí; zip se stejnou verzí; zip s nižší verzí.
Zdroj na odkazu: veřejné repo testovacího účtu GitHubu (`test_account` github), soubor JSON podle rozhraní zdroje (spec §Rozhraní zdroje) a zipy verzí jako raw soubory; odkaz s parametrem `?token=…`. Neplatný odkaz = adresa, která vrací 404 nebo 403. Kontejner internet nemá, odkaz se proto testuje ve virtuálu windows11 nebo ubuntu.

## S6 Dokumentace stačí k výrobě šablony
Pokrývá: documentation/R10, templates/R9
1. Podle dokumentace appky (bez znalosti specifikace) vyrobím šablonu verze 1.0, 1.1 a soubor zdroje pro odkaz.
2. Projdu úplný malý příklad šablony z dokumentace a přidám ho do appky.

Očekávám: dokumentace vysvětlí zip, `boxmybot-template.yaml` (identifikátor, název, verze), migrační pokyny, doporučené soubory, co appka odmítne a formát zdroje na odkazu; příklad appka přijme bez úprav.

## S7 Nová verze ze souboru – odmítnutí
Pokrývá: templates/R5
1. U šablony „Test aktualizace“ 1.1 (zdroj soubor) zvolím Nahrát novou verzi a postupně vyberu zip s jiným `id`, se stejnou verzí a s nižší verzí.
2. Jeden z nich zkusím i přetáhnout na seznam šablon.

Očekávám: každý odmítnut s důvodem v jazyce appky („Soubor je jiná šablona“, „Verze x není novější než y“); šablona i projekty z ní beze změny.

## S8 Nová verze ze souboru – nabídka v projektu
Pokrývá: templates/R5, templates/R11, ui/R6
1. Mám projekt z verze 1.0. Nahraju verzi 1.1 výběrem souboru, verzi 1.2 přetažením.
2. Otevřu hlavní okno a detail projektu.

Očekávám: hned po nahrání vznikne jedna žádost o verzi šablony (doplněná na 1.2) se změnou ikony; v žádosti projekt, šablona, původ „soubor“, verze 1.0 → 1.2, chybějící verze, migrační pokyny a seznam přidaných/změněných/odebraných souborů, chráněný soubor s políčkem; detail ukazuje „verze čeká na potvrzení“ se Zobrazit změny a Potvrdit. Agent přes `check_template_update` ví jen, že žádost čeká.

## S9 Odmítnutí a opětovná nabídka
Pokrývá: templates/R11
1. Žádost z S8 odmítnu.
2. Agent zavolá `check_template_update`, případně projekt znovu povolím agentovi.

Očekávám: po odmítnutí se projekt nezmění; při další kontrole se žádost ukáže znovu.

## S10 Zapracování dvou verzí agentem
Pokrývá: templates/R12, templates/R13, github/R14
1. V projektu z 1.0 ručně změním `README.md`, `src/app.py` nechám.
2. Potvrdím žádost 1.0 → 1.2 se zaškrtnutým chráněným souborem.
3. Náhradní agent: `get_template_update`, `read_template_file`, zapíše soubory, `complete_template_version` 1.1; zkusí ohlásit 1.1 znovu a 1.2 předem; pak zapracuje 1.2.
4. Mezi verzemi restartuji appku.
5. Vrátím se k uloženému stavu „Před zapracováním šablony …“.

Očekávám: appka nejdřív uloží stav projektu; agent dostane nejdřív 1.1; `README.md` je `changed_by_user`, `src/app.py` `unchanged_by_user`; špatná verze vrátí chybu s verzí na řadě; detail ukazuje „zapracováno 1 z 2“ i po restartu; chráněný soubor zapíše appka sama; nakonec detail „aktuální šablona“ s verzí 1.2; návrat vrátí projekt do stavu před zapracováním.

## S11 Chráněný soubor změněný uživatelem a nepotvrzený
Pokrývá: templates/R11, templates/R12, projects/R16
1. Varianta A: chráněný soubor ve složce předem změním, verzi s jeho změnou potvrdím se zaškrtnutím.
2. Varianta B: potvrdím bez zaškrtnutí chráněných souborů.

Očekávám: A – soubor zůstane můj, detail řekne, že novou verzi nepřevzal, tlačítko Porovnat ukáže rozdíl; B – chráněný soubor se nezmění.

## S12 Projekt bez gitu
Pokrývá: templates/R12, github/R12
1. U projektu ze šablony vypnu/odstraním git (nebo projekt bez gitu propojím se šablonou podle dostupné cesty) a potvrdím novou verzi.

Očekávám: zapracování nezačne, appka srozumitelně nabídne zapnout git.

## S13 Šablona z odkazu – přidání, kontrola, neplatný a nedostupný zdroj
Pokrývá: templates/R10, templates/R11, templates/R14
Platforma: virtuál (internet).
1. Přidám šablonu vložením odkazu s tokenem: okno ukáže název, verzi, hostitele (ne celý odkaz) a obsah.
2. Vložím stejný odkaz znovu.
3. Založím projekt, do zdroje přidám verzi 1.1, povolím projekt agentovi; pak ještě tlačítko Zkontrolovat novou verzi v detailu.
4. Potvrdím a nechám zapracovat.
5. Zdroj přepnu na odpověď 404/403 (smažu soubor nebo změním token) a zkontroluji; pak zdroj nedostupný (vypnutá síť ve virtuálu) a zkontroluji; nakonec vložím nový platný odkaz.
6. Vadná verze: zip neodpovídá `sha256`.
7. Prohledám `templates.yaml`, záznamy, výstupy MCP, Linux (`run_command` grep token) a soubor zálohy.

Očekávám: odkaz se nikde neobjeví kromě zašifrovaného `secrets.age`; druhé vložení řekne, že šablona už v seznamu je; po povolení vznikne žádost s původem = hostitel, povolení se nezdrží; neplatný odkaz: „Šablonu nejde aktualizovat: odkaz už neplatí, například po odhlášení z kurzu. Projekt zůstal beze změny.“; nedostupný: „Zdroj šablony teď neodpovídá. Appka to zkusí znovu při další kontrole.“ a další kontrola to zkusí znovu; vadná verze odmítnuta s důvodem, zapracování nezačne a žádost zůstane s důvodem.

## S14 Šablony a aktualizace v záloze nastavení
Pokrývá: templates/R4, templates/R8, templates/R13, backup/R7
Platforma: dva počítače (kontejner + virtuál, nebo dvě instalace) se stejným servisním repozitářem.
1. Na počítači A přidám šablonu ze souboru a z odkazu (se zapnutou zálohou hesel) a zapracuji verzi 1.1 v projektu zálohovaném na GitHubu.
2. Na počítači B po synchronizaci / obnově stáhnu projekt.
3. Na A nahraju verzi 1.2.
4. Na A šablonu odeberu.

Očekávám: na B jsou obě šablony (z odkazu i s odkazem), projekt zná šablonu a zapracovanou verzi 1.1 a dostane nabídku 1.2; bez zálohy hesel okno vyzve k novému vložení odkazu; po odebrání šablona zmizí na obou počítačích i se zašifrovaným odkazem, čekající žádost zmizí a detail projektu ukáže „šablona odebrána“, projekt beze změny.

## S15 Podpis verze šablony
Pokrývá: templates/R15, templates/R5, templates/R10
Příprava: klíče A a B (`ssh-keygen -t ed25519`), verze podepsané skriptem z dokumentace (documentation/R10).
1. Přidám 1.0 s klíčem A (bez podpisu – první verze se neověřuje).
2. Nahraju 1.1 podepsanou A.
3. Nahraju 1.2 bez `boxmybot-signature.sig`, pak 1.2 s poškozeným podpisem – Zrušit; pak Přesto přijmout.
4. Nahraju 1.3 s `public_key` B podepsanou B (jiný klíč) – Přesto přijmout; pak 1.4 podepsanou B.
5. Výměna klíče: 1.5 s `public_key` C podepsaná dosavadním klíčem B; pak 1.6 podepsaná C.
6. Totéž pro chybějící verzi z odkazu (virtuál): nepřijatá verze se nabídne znovu při další kontrole.
7. Agent zkusí `check_template_update` u čekající nepodepsané verze.

Očekávám: 1.1 přijata bez varování s výsledkem ověření v okně; bez podpisu červeně „POZOR: verze nemá podpis autora. Nemusí pocházet od autora šablony.“, jiný klíč „POZOR: verze je podepsaná jiným klíčem, než dosud. …“ s Přesto přijmout a Zrušit; Zrušit nic nezmění; po přijetí jiného klíče platí B (1.4 bez varování); výměna klíče bez varování, pak platí C; agent dostane jen `awaiting_user`; `version: 1.10` bez uvozovek odmítnuto s radou dát verzi do uvozovek.
