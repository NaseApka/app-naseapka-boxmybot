# TODO – požadavky MCP Buddy (přerušeno 10. 12. 2026)

## Hotové
- Všechny oblasti v `req/` včetně povinných; `check_reqvis.py` prochází.
- Všech osm mezer od editora specifikace (zpráva `generations/messages/d11f9425c880.md`) je probraných se zadavatelem a zapsaných, kromě stránky ke stažení (viz distribuce níže).
- Čtyři vizualizace ve `vis/` (všechny kromě bezpečnostního schématu jako sady stránek): `ui/prvni-spusteni`, `ui/hlavni-okno`, `projects/detail`, `sandbox/bezpecnostni-schema`. První tři zadavatel v panelu schválil, dvě z nich (`hlavni-okno`, `detail`) se potom ještě drobně změnily podle nových požadavků. Odmítnutí bezpečnostního schématu byl omyl, schéma platí.

## Jak se zadavatelem
Otázky po jedné v terminálu, ne v panelu, vždy s celým navrženým zněním. Buddy je obecný nástroj: školení patří jen do `success-criteria`, na jeho obsah se neptat.

## Rozpracované
1. **Distribuce, zadavatel si není jistý a zatím ji nechce řešit:** šablona (`SPEC.md` §Automatická aktualizace) navíc dovoluje automatickou aktualizaci jen appce s veřejným repozitářem, `platform/R4` je s tím v rozporu; jak se účastníci k appce dostanou, odkud se aktualizuje (`platform/R4`; soukromý repozitář nejde číst bez přihlášení) a kde bude návod ke stažení. Návrh veřejné stránky (`platform/R12`) neplatí a není zapsaný. Dořešit před prvním školením, počítá s tím `success-criteria/R4`.

## Čeká na jiné
- Zadavatel: do podmínek školení doplnit právo účastníka appku používat (`constraints/R2`), před prvním školením; text licence má vidět právník.
- Zadavatel: založit na GitHubu OAuth aplikaci NašíApky s povoleným device flow (`github/R2`); do appky jde jen veřejné `client_id`.
- Zadavatel: schválit zprávu pro `app-backlog-editor` (placený certifikát jako záložní cesta, macOS). Bezplatný podpis odpadl, placený certifikát je jediná cesta k podpisu.

## Ověří prototyp, podle výsledku upravit `req/`
- `mcp/R3`, `mcp/R5`, `platform/R5`: připojení Claude Desktop a Codexu spojkou přes rouru na skutečných Windows, i po aktualizaci appky; z Linuxu ani z jiného účtu se připojit nesmí.
- `mcp/R3`: `.mcpb` v záložce Code aplikace Claude Desktop.
- `mcp/R20`: výchozí stav obou agentů na čisté instalaci. Zadavatel čeká, že vlastní příkazy jsou vypnuté, podle dokumentace nejsou. Budou-li opravdu vypnuté, krok z návodu vypustit.
- `projects/R12`: projde-li skutečná událost pro všechny změny souborů, navrhnout vypuštění známého limitu.
- `platform/R8`, `sandbox/R12`: čísla o paměti jsou odhad.

## Pro editora specifikace (zatím neposláno)
- `mcp/R20`, Claude Code: v `~/.claude/settings.json` `permissions.deny: ["Bash", "PowerShell"]` a `blockReadsOutsideWorkingDirectories` + `blockWritesOutsideWorkingDirectories` (druhé od verze 2.1.314). Na Windows nemá vlastní sandbox.
- `mcp/R20`, Codex: `[features] shell_tool = false` a vlastní profil oprávnění jen pro složku projektu (`default_permissions`, beta). Režim sandboxu `unelevated` neumí zakázat čtení, `elevated` chce jednorázově správce. Zdroj: `learn.chatgpt.com/docs/permissions`, `/docs/windows/windows-sandbox`.
- `mcp/R5`: agent se připojuje spojkou a rourou ze šablony v14, bez portu a bez tokenu. Programy téhož uživatele se nerozlišují (zadavatel rozhodnutí o tokenu 10. 12. 2026 nechal na editorovi požadavků).
- `projects/R16`: `.git/config` je pro agenta jen ke čtení, `git push -u` a `git config` v projektu proto selžou; sledovanou větev nastaví appka předem.
- Příznak spustitelnosti souborů ve složce projektu (Windows ho nemá): jak ho v Linuxu ukazovat.
- `network/R4`: verze Pythonu nesmí vyžadovat povolení GitHubu; najít jiný zdroj, nebo stahovat přes appku.
- `github/R7`: git v Linuxu posílá požadavky appce, ta ve Windows doplní přihlášení a předá je GitHubu (jen repozitář projektu).
- `sandbox/R12`: zadavatel navrhl pro odkládání paměti qcow2; samostatný soubor smazaný po vypnutí.

## Další krok
Předat dávku „požadavky MCP Buddy: první verze“ (staging dělá člověk).

## Odloženo zadavatelem (10. 12. 2026): zdrojové kódy GPL programů
Rozhodnout před předáním appky prvním účastníkům, neschváleno. Mezera od editora specifikace (`generations/messages/ab24487e115b.md`): `platform/R6` řeší jen QEMU, a to pouhým odkazem, který u GPL verze 2 nejspíš nestačí; programy v obrazu Linuxu (jádro, BusyBox, bash, git, sshfs) neřeší vůbec. Ověřit s právníkem spolu s textem licence.

Možnosti: (1) archiv u NašíApky a písemná nabídka v balíčku, doporučeno; (2) zdrojové kódy ke stažení vedle instalátoru, závisí na distribuci; (3) jen odkazy na cizí zdroje, povinnost nejspíš nesplní.

Navržené znění `platform/R6` pro možnost 1 (nahradí dnešní text, `constraints/R5` beze změny):
> Balíček appky obsahuje seznam přibalených cizích programů pod GPL a podobnými licencemi, tedy QEMU ([[sandbox/R1]]) i programů v Linuxu ([[sandbox/R4]]), s verzí, licencí a původem. U nich je písemná nabídka, že NašeApka komukoli na požádání na info@naseapka.cz poskytne jejich úplný zdrojový kód včetně úprav a postupu sestavení, nejvýš za cenu nákladů na předání. Nabídka platí nejméně 3 roky od posledního předání dané verze appky. Zdrojové kódy přesně těchto verzí se archivují automaticky při každém vydání; bez úplného archivu se vydání nevytvoří.
