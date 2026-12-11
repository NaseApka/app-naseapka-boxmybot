# TODO – požadavky MCP Buddy (přerušeno 12. 12. 2026)

## Hotové
- Všechny oblasti v `req/` platí pro Windows, Mac i Ubuntu, `check_reqvis.py` prochází. Zadání editora školení i 12 mezer od editora specifikace jsou zapsané.
- Naposledy (11.–12. 12. 2026): licence GPL-3.0-or-later a veřejný repozitář včetně `req/` a `spec/` jako vědomá výjimka z ochrany know-how (`constraints/R1`, `R2`, `R5`, `platform/R3`, `R14`); indikace stavu agenta a Linuxu u projektu (`ui/R13`) dokreslená do `vis/ui/hlavni-okno/01`, `07` a `vis/projects/detail/01`.
- Doručené generace potvrzené (architektura b5594ab5, šablona až v24). Žádný požadavek na architekturu ani šablonu nevisí.

## Rozpracované
- Obrázky pro `ui/R13` jsou vykreslené přes `render_vis` a opravené (useknutý text). Všech 32 obrázků vykresleno a zarovnáno 11. 12. 2026.

## Další krok
- Zadavatel prohlédne zarovnané obrázky v panelu.
- Zadavateli připomenout jeho otevřené body (sekce „Čeká na zadavatele“ níže), hlavně klíče vydání a veřejnou adresu a kontrolu v24 šablony (`SPEC.md`, `MIGRATIONS.md`).

## Jak se zadavatelem
Otázky po jedné v terminálu, ne v panelu, vždy s celým navrženým zněním. Buddy je obecný nástroj (`purpose/R3`): každý požadavek formulovat jako schopnost appky, ne jako podporu tvorby webu; slovo „hosting“ nepoužívat, říkat „vzdálený server“. Školení patří jen do `success-criteria`, na jeho obsah se neptat.

## Zadání od editora školení „Vyrob si web“ (11. 12. 2026) – zapsáno kromě podpisu a distribuce
Plné znění: `generations/messages/0a4c1654aede.md`, doplnění k hostingu `generations/messages/67fb268dfa35.md`. Projít se zadavatelem po bodech, po jedné otázce s celým zněním. Je to obecný nástroj: do `req/` psát schopnosti appky, ne školení ani Forpsi.

Rozpory, rozhoduje zadavatel:
1. Mac: rozhodnuto 11. 12. 2026, zůstává podmínkou školení, `platform/R1` beze změny. Zadavatel kvůli tomu případně zaplatí pronájem cloudového Macu.
2. Termíny: rozhodnuto 11. 12. 2026, hotovo do 8. 1. 2027 (`constraints/R6`, zapsáno), `success-criteria/R1`, `R5` beze změny.
3. Rozhodnuto a zapsáno 11. 12. 2026: domény povoluje jen uživatel, `network/R9` zrušen.
4. Podpis: zadání ho neřeší vůbec, `platform/R3` u Macu podpis vyžaduje.

Protokoly rozhodnuty a zapsány 11. 12. 2026 (`network/R2`, `R3`, `R12`, `R15` až `R17`). UDP zůstává zablokované (plyne z `network/R2`).

Sady adres a zablokovaná spojení rozhodnuty a zapsány 11. 12. 2026 (`network/R5`, `R7`, `R8`, `R10`, `R18`, `ui/R3`).

Drobná doplnění zapsána 11. 12. 2026 (`network/R1`, `github/R4`, `R7`, `ui/R5`, `browser/R4`, `sandbox/R4`).

Změny a verze rozhodnuty a zapsány 11. 12. 2026 (`github/R5`, `R14` až `R16`, `mcp/R21`); zadavatel to bere jako pokus („zkusme, uvidíme“), po vyzkoušení se k tomu vrátit. Znění `mcp/R21` viděl až po zápisu.

Zobecnění a vzdálené servery rozhodnuty a zapsány 11. 12. 2026 (`remote/R1` až `R7`, `github/R16`, `mcp/R16`, `R21`, `sandbox/R4`, `platform/R1`, `documentation/R1`, `success-criteria/R6`).

Zamykání projektů (ochrana před záměnou projektu agentem) zadavatel 11. 12. 2026 odložil do backlogu.

Záloha nastavení a hesel zapsána 11. 12. 2026 (`backup/R1` až `R6`, `github/R1`) s úpravami zadavatele: obnovovací kód jde i vytisknout jako QR, e-maily appka sama neposílá.

Instalace příkazem a podpis rozhodnuty a zapsány 11. 12. 2026 (`platform/R2`, `R3`, `R7`, `R11`, `R14`, `non-goals/R2`). Vývojářský účet Applu není potřeba. Postup zadavatele: nejdřív vyzkouší sám u sebe, pak pár lidí osobně, kteří případné varování schválí; objeví-li se výrazné varování nebo blokace, řešit certifikát pro Windows před dalšími lidmi. Žádost do šablony odeslaná 11. 12. 2026.

Samostatný účet počítače rozhodnut a zapsán 11. 12. 2026 (`ui/R11`, `documentation/R9`). Chybí obrázek úvodní obrazovky, navrhnout do sady `ui/prvni-spusteni`.

Šablony projektů zapsány 11. 12. 2026 (`templates/R1` až `R6`): zip s licencí a nastavením. Výroba vlastních šablon poslána do backlogu. Formát zipu určí specifikace; editor školení ho bude potřebovat v dokumentaci, navrhnout `documentation/R10`.

Body D a E zapsány 11. 12. 2026 (`sandbox/R10`, `ui/R6`), prompt šablony `templates/R7`.

Linux rozhodnut a zapsán 11. 12. 2026: Windows (i ARM, jen Windows 11), Mac, Ubuntu 24.04+ x86-64, všechny tři do 8. 1. 2027 bez výjimky; systémy se v požadavcích vyjmenovávají jen v `platform/R1`. Žádost do šablony odeslaná 11. 12. 2026.

Režimy okna zapsány 11. 12. 2026 (`ui/R12`), bod F hotový.

Zdrojové kódy GPL zapsány 11. 12. 2026 (`platform/R6`); znění má spolu s licencí vidět právník.

`documentation/R10` zapsán 11. 12. 2026. Obrázky nakresleny 11. 12. 2026 (zadavatel chtěl všechny): `projects/detail` (6 stránek), `ui/hlavni-okno/02`, `04`, `05`, `ui/prvni-spusteni` (nová 01, ostatní posunuté), `ui/rezimy`, `remote/server`, `backup/obnova`, `templates/sablony`, `sandbox/bezpecnostni-schema`. Vykreslení kreslíři neověřili (chybí PlantUML), zadavatel je ještě neviděl. Hotovo: `documentation/R10` (formát zipu šablony), seznam obrázků k překreslení a nové obrázky (úvodní obrazovka, vzdálené servery, záloha, šablony).

### Na konec otázek: body od zadavatele (11. 12. 2026)
**A. Šablony projektů.** Účastník dostane na školení šablonu, např. na tvorbu webu, a druhý projekt si podle ní založí sám. Informace o dostupných šablonách má být uložená v servisním repozitáři (zadavatel: „metarepo“). Šablona má mít licenci, kterou uživatel musí aspoň potvrdit, ve smyslu „jen pro lidi, kteří prošli školením XY“. K vyjasnění: co šablona obsahuje, odkud se do appky dostane (soukromý repozitář nejde číst bez přístupu), kdy se licence potvrzuje a jestli se potvrzení ukládá, jestli stačí potvrzení bez ověření, aktualizace šablon, jestli si uživatel smí dělat vlastní. Appka zůstává obecná, konkrétní šablona je obsah.

**B. Distribuce a izolace.** Doporučení jiného agenta, které zadavatel vložil k probrání. Není schválené a technická tvrzení nejsou ověřená:
- Instalace na Windows, Macu i Linuxu jedním řádkem v terminálu: `curl` stáhne a rozbalí appku do domovské složky, bez správce a bez správce balíčků. `curl` a `tar` na Macu nenastavují quarantine (Gatekeeper nekontroluje), `curl.exe` (Windows 10 od 1803) nenastavuje Mark-of-the-Web (SmartScreen mlčí).
- Podpis na Macu jen ad hoc (`codesign -s -`) s entitlementem `com.apple.security.virtualization` (pro QEMU `com.apple.security.hypervisor`), jako poslední krok sestavení; bez účtu Applu a notarizace, ty až pro zákazníky bez terminálu. Windows bez podpisu.
- Sdílenou složku projektů na Macu dávat mimo Documents a Desktop, jinak se po aktualizacích znovu objeví dotazy na přístup.
- Kdo se bojí o data, založí si pro práci s agentem samostatného uživatele počítače: účet bez práv správce, nepřihlašovat v něm vlastní cloud (iCloud, Microsoft a OneDrive, Google, SharePoint), nikdy nezadávat heslo správce bez jasného důvodu. Touch ID a Windows Hello fungují dál, mezi účty se přepíná bez odhlášení. Linux: ověřit privátní domovy (Ubuntu od 21.04 má 750) a přístup k `/dev/kvm`. Nechrání sdílené složky (`/Users/Shared`, `C:\Users\Public`), externí disky, USB a služby na localhostu. V nejhorším se pracovní účet smaže a založí znovu.
- Střety s `req/`: `platform/R2` (instalátor a `.dmg`), `R3` (Mac jen podepsaný a ověřený Applem), `R7` (návod k varováním), `R4` (aktualizace), `R13` (odinstalátor Windows), `success-criteria/R4` (příprava bez technických znalostí, terminál), `non-goals/R1` (Linux není v rozsahu). Souvisí s nerozhodnutou distribucí níže (bod 1) a rozporem 4.

**C. Nejlepší možná virtualizace.** Kde to jde, tedy na Linuxu a na Macu, má appka použít nejlepší dostupnou virtualizaci. Mac už to má (`sandbox/R1`, virtualizace vestavěná v macOS). Linux jako počítač uživatele je mimo rozsah (`non-goals/R1`), bod B s ním ale počítá: rozhodnout, jestli do rozsahu patří; pak nejspíš KVM. Windows zůstává u softwarového režimu (`sandbox/R2`, nic se nezapíná).

**D. Čekání na start Linuxu** (implementátor, `generations/messages/7e14243dcd22.md`). `sandbox/R10` s Claude Desktop nefunguje: Claude neumí čekat, volal desetkrát za sebou a vzdal to; Codex čekat uměl. Start trval asi 10 až 25 sekund. Návrh: volání během startu počká nejvýš 30 sekund a pak se rovnou provede, teprve potom dnešní odpověď. Rozhodne zadavatel; po schválení změnit `sandbox/R10`.

**E. Ikona ve Windows vždy vidět vedle hodin** (nápad zadavatele přes implementátora, `generations/messages/01c502e054c5.md`). Windows 11 nové ikony schovává, jde to změnit nedokumentovaným nastavením, ve Windows 10 neověřeno. Doporučení implementátora: nastavit jednou po instalaci, po pozdějším schování uživatelem nevracet, při neúspěchu nic nehlásit. Rozhodne zadavatel; po schválení změnit `ui/R6`.

**F. Dva režimy okna** (zadavatel 11. 12. 2026): začátečnický a pokročilý. Začátečnický ukazuje co nejméně složitých věcí. Projít, co do kterého patří (`ui`, `network/R15`, `github/R15`, `remote`, `backup`), který je výchozí a jak se přepíná; bezpečnostní upozornění zůstávají v obou.

Už pokryto: body 9 (`mcp/R3`, `R4`, `R20`) a 15 (`projects/R7`).

## Rozpracované
1. **Distribuce:** rozhodnuta (`platform/R14`); adresa: GitHub Releases (šablona v25, cesta `github`, `platform/R14`).
2. **Mac je podmínka školení** (zadavatel 11. 12. 2026, `platform/R1`). Termíny v `success-criteria/R1` a `R5` zůstávají, zadavatel to potvrdil po upozornění na riziko, že se Mac do konce ledna nestihne. Pravidla pro Mac jsou schválená a zapsaná. Zkoušet se bude na Macu půjčeném přes internet (zadavatel 11. 12. 2026). Musí to být celý fyzický Mac s procesorem Apple, ne virtuální: ve virtuálním na M1 a M2 nejspíš nepůjde spustit Linux (`sandbox/R1`). Totéž nejspíš platí pro stroje GitHubu v CI.

## Čeká na jiné
- Zadavatel: appka je pod GPL-3.0-or-later ve veřejném repozitáři (`constraints/R1`, `R2`, 11. 12. 2026). Zveřejnění `req/`, `spec/` a kódu ze šablony zadavatel 11. 12. 2026 přijal jako vědomou výjimku z ochrany know-how. Zbývá zvážit smlouvu s přispěvateli (CLA) a ochranu jména appky.
- Zadavatel: klíče vydání jsou v šabloně (v26); nastavit tajemství `RELEASE_SIGNING_KEY` v prostředí `release` repa appky. Před prvním vydáním zveřejnit repo a zapnout neměnná vydání (Settings → General → Releases → „Enable release immutability“), šablona v25.
- Šablona: požadavky 076867622b9e (instalace a vydání; v22 splnila krok 1 z 7) a 7bc31748b5e2 (Linux, Windows na ARM) jsou otevřené.
- Zadavatel: založit na GitHubu OAuth aplikaci NašíApky s povoleným device flow (`github/R2`); do appky jde jen veřejné `client_id`.
- Zadavatel: schválit zprávu pro `app-backlog-editor` (placený certifikát pro Windows jako záložní cesta; volitelné zrychlení Linuxu na Windows). Bezplatný podpis odpadl, placený certifikát je jediná cesta k podpisu.

## Ověří prototyp, podle výsledku upravit `req/`
- `platform/R2`, `R3`, `R9`: instalace příkazem na čistém Windows 10 a 11, zvlášť s výchozím Defenderem a se zapnutým Smart App Control (to nejspíš blokuje nepodepsané programy i bez značky „z internetu“), a na čistém Macu. Udělat co nejdřív, vyřízení certifikátu trvá dny až týdny.
- `mcp/R3`, `mcp/R5`, `platform/R5`: připojení Claude Desktop a Codexu spojkou přes rouru na skutečných Windows, i po aktualizaci appky; z Linuxu ani z jiného účtu se připojit nesmí.
- `mcp/R3`: `.mcpb` v záložce Code aplikace Claude Desktop.
- `mcp/R20`: výchozí stav obou agentů na čisté instalaci. Zadavatel čeká, že vlastní příkazy jsou vypnuté, podle dokumentace nejsou. Budou-li opravdu vypnuté, krok z návodu vypustit.
- `projects/R12`: projde-li skutečná událost pro všechny změny souborů, navrhnout vypuštění známého limitu.
- `platform/R8`, `sandbox/R12`: čísla o paměti jsou odhad.
- Mac, `sandbox/R1`, `R7`: spuštění Linuxu přes Virtualization.framework z appky; jestli přístup k souborům jde dál hlídat přes appku (`projects/R3`, `R14`, `R16`), vestavěné sdílení složek výjimky neumí; jestli procesor Apple potřebuje vlastní sestavení všech součástí Linuxu.
- Mac, `mcp/R20`: jestli jde Claude a Codex omezit stejným nastavením jako ve Windows.
- Mac, `platform/R8`: spotřeba paměti.
- Mac, `platform/R4`, `R5`: jestli se místně podepsaná appka po aktualizaci znovu ptá na přístup ke klíčence a na oprávnění; kdyby ano, odporuje to `platform/R5`.

Mezery od editora specifikace (`generations/messages/594ede9ff828.md`, 12 bodů) rozhodnuty a zapsány 11. 12. 2026.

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
1. Předat dosud nepředané změny do stagingu (dělá člověk).
2. Zadavatel prohlédne nové obrázky v panelu.
