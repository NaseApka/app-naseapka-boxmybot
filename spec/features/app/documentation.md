# Dokumentace

Složka `doc/boxmybot/`, v `cml_metadata.yaml` exportovaná jako artefakt `doc_boxmybot` (`path: doc/boxmybot/`, `kind: directory`). Má podsložku pro každý z osmi jazyků (`documentation/R14`): `cs`, `en`, `de`, `fr`, `es`, `pl`, `it`, `pt`, každá se stejnými soubory podle tabulky níž. Je pro uživatele a pro toho, kdo s appkou učí, ne pro vývojáře; čte ji i editor školení, který z repa nevidí nic jiného (`documentation/R1`). Píše ji implementátor vedle dokumentů `doc/` podle architektury; nenahrazuje je ani návod ke stažení (`distribution.md`). Ze stejných souborů vzniká veřejný web (`website.md`, `documentation/R11`), který určuje i kotvy nadpisů.

## Pravidla

- **Jazyky** (`documentation/R14`): zdrojem znění je čeština (`cs/`); ostatní jazyky jsou její překlad, který implementátor upraví ve stejné změně jako češtinu. Všechny jazyky mají stejné soubory, stejné nadpisy (v překladu) se stejnými kotvami ve stejném pořadí, stejné příkazy, příklady volání a odpovědi MCP a stejnou verzi. Názvy prvků okna se v každém jazyce shodují s texty okna v tomtéž jazyce (`locales/<jazyk>/app.ftl`, `ui.md`). Rodově neutrální text platí v každém jazyce.
- Pro uživatele bez technických znalostí a pro toho, kdo je appku učí. Vývojářské pojmy jen tam, kde bez nich nejde popsat rozhraní MCP, a vysvětlené.
- Složka je úplná sama o sobě: neodkazuje na `req/`, `spec/`, kód ani jiné dokumenty v repu a neuvádí jejich id.
- Obecný popis appky: obsah ani průběh konkrétního školení v ní není (`audience/R1`).
- Popisuje jen chování aktuální verze, jejíž číslo uvádí `README.md` každého jazyka. Co je v požadavcích, ale appka to ještě neumí, označí „Zatím nefunguje“ (v jazyce složky) (`documentation/R2`). Nyní to platí nejméně pro automatickou aktualizaci (`platform/R4`) a pro verze pro systémy, které se ještě nevydávají.
- Mění se ve stejné změně jako chování, které popisuje. Při rozporu platí chování podle `spec/` a opraví se dokumentace.

## Soubory

| Soubor | Obsah |
|---|---|
| `README.md` | verze appky, rozcestník, slovník; jaký problém appka řeší (agent na běžném počítači, bezpečnost dat, oddělení od zbytku systému), pro koho je, čím se práce liší od agenta pracujícího přímo v systému (`documentation/R3`, `purpose/R3`) |
| `capabilities.md` | co appka dělá, na co se dá spolehnout (jen složka projektu, příkazy v odděleném Linuxu, internet jen na povolené domény, tajemství), co nedělá a nezaručuje včetně toho, že hlídá jen práci agenta přes ni (`mcp/R20`), a hranice odpovědnosti (`documentation/R4`, `constraints/R4`, `non-goals/R1`, `non-goals/R3`) |
| `installation.md` | zvlášť pro každý podporovaný systém (`platform/R1`), krok za krokem: požadavky a jak je zjistit, otevření terminálu a instalační příkaz, úvodní obrazovka, varování nebo blokace systémem, co dělat, když instalace selže: opsat krok a kód z hlášky a poslat je NašíApce; u Linuxu ověřený systém Ubuntu 26.04 LTS a výzva dát NašíApce vědět kvůli jinému systému nebo pomoci s ověřením (`platform/R1`); nová verze, odinstalace a co po ní zůstane (`documentation/R5`); záznamy o činnosti: co obsahují, jak je uložit do souboru pro podporu nebo AI a že je odinstalace smaže (`logging/R6`) |
| `separate-account.md` | samostatný účet počítače pro každý systém: proč, založení účtu bez práv správce, nepřihlašovat se v něm k vlastním cloudovým úložištím a účtům, heslo správce nezadávat bez jasného důvodu, přepínání mezi účty; co oddělení nechrání (sdílené složky, externí disky, služby běžící na počítači) a že agentní aplikaci i GitHub je v novém účtu potřeba nastavit znovu (`documentation/R9`, `ui/R11`) |
| `project-templates.md` | jak vyrobit šablonu projektu: obsah zipu, název, popis, autor, verze, licence, nastavení projektu, úvodní prompt, co appka odmítne, a úplný malý příklad, který jde rovnou použít; obsah podle specifikace šablon projektů (`documentation/R10`) |
| `connecting-agents.md` | zvlášť Claude a Codex, zvlášť pro každý systém, na kterém agent běží: propojení, nepovinný text do pokynů projektu (`mcp/R23`), ověření spojení, co dělat, když se agent nepřipojí, odebrání propojení (`documentation/R6`); obsah podle `features/mcp/connection.md`, `macos.md` a `ubuntu.md` |
| `mcp-interface.md` | úplné rozhraní MCP, viz níže (`documentation/R7`) |
| `features.md` | úplný přehled funkcí: u každé funkce, kterou požadavky slibují uživateli a kterou uživatel v appce najde (okno podle `ui.md`, nástroje MCP, záloha, šablony, nastavení), co umí, k čemu slouží a jak se používá; podrobnosti odkazuje do ostatních souborů složky (`documentation/R12`) |
| `settings-backup.md` | záloha nastavení a hesel podle `features/backup/settings.md`: co se zálohuje a co ne (`backup/R2`), vytvoření a bezpečné uschování obnovovacího kódu (`backup/R3`), co dělat při jeho ztrátě nebo úniku (`backup/R4`), obnova na novém počítači s kódem i bez něj (`backup/R5`), vypnutí zálohy a smazání repozitáře (`backup/R6`), více záloh a počítačů (`backup/R7`); výslovně, že kdo získá kód i přístup ke GitHubu, přečte zálohovaná hesla, a doporučení dvoufázového ověření (`documentation/R13`) |
| `limitations.md` | omezení a známé problémy s dopadem na uživatele a případným řešením (`documentation/R8`) |

`limitations.md` obsahuje všechny známé limity pojmenované v `req/` a `spec/`, nejméně: soubory mimo historii gitu appka před změnou nechrání, do projektu patří kopie, ne jediné originály (`projects/R18`); Windows 10 jen s ESU a nejdéle do 12. 10. 2027 (`platform/R1`); programy téhož uživatele se nerozlišují (`mcp/R5`), oddělení povolených projektů jen uživateli Linuxu (`sandbox/R8`), nepodepsané balíčky bez ověřeného vydavatele a možné varování nebo blokace systémem (`platform/R3`, `platform/R7`, `non-goals/R3`), nepodporované Macy a Linux ověřený jen na Ubuntu 26.04 LTS (`non-goals/R1`, `platform/R1`), pomalý softwarový režim bez KVM na Ubuntu (`sandbox/R2`), neohlášený dvoujádrový procesor se čtyřmi vlákny (`distribution.md`), jen protokoly HTTPS, HTTP, SSH/SFTP, FTPS a TCP, bez UDP (`features/network/domains.md`), pomalý zápis mnoha malých souborů (`runtime.md`), symlinky ve složce projektu (`projects/R14`), na Macu zákaz spouštění po přihlášení v Nastavení systému, který appka nevidí, a pád nové verze po aktualizaci, který appka nepozná (`macos.md`). Technické limity v `doc/operations.md` a zde si nesmějí odporovat.

## Rozhraní MCP

`mcp-interface.md` má úvod se společnými pravidly (žádost o projekt a `token` u každého volání, `project_access_required`, `user_stopped`, přístupné cesty, limit velikosti a času, `linux_starting`, oříznutí odpovědi, potvrzení uživatelem) a pro každý nástroj, který aktuální verze nabízí v `tools/list`, nadpis `## <název nástroje>` s částmi: co dělá, parametry (typ, povinnost, výchozí hodnota), co vrací, chyby (příčina a další krok), omezení. Appka nabízí jen nástroje; že resources ani prompty nemá, dokument výslovně řekne. Nástroje z `features/mcp/interface.md`, které aktuální verze ještě nenabízí, jsou vyjmenované v jedné tabulce s označením „Zatím nefunguje“ a vlastní nadpis nemají (`documentation/R2`).

Následují typické úlohy, každá s příkladem volání a odpovědi: zjištění prostředí, čtení a úprava souboru, spuštění skriptu v Pythonu s balíčkem, žádost o doménu, webový server na pozadí se snímkem stránky, uložení verze se zálohou. Odpovědi v příkladech odpovídají skutečným odpovědím appky, bez osobních údajů a tajemství. Úloha, která potřebuje dosud nenabízený nástroj, je uvedená s označením „Zatím nefunguje“ bez příkladu.

## Akceptační kritéria

1. Každá z osmi jazykových složek `doc/boxmybot/<jazyk>/` obsahuje všechny soubory z tabulky a nic navíc (`documentation/R14`) a `cml_metadata.yaml` artefakt `doc_boxmybot` (`documentation/R1`).
2. Automatický test porovná nadpisy nástrojů v `mcp-interface.md` každého jazyka s `tools/list` a názvy parametrů každého nástroje s jeho schématem; chybějící i přebývající je chyba. Nástroj z tabulky „Zatím nefunguje“ v `tools/list` být nesmí (`documentation/R2`, `documentation/R7`).
3. Automatický test ověří, že verze v `README.md` každého jazyka odpovídá verzi appky a že odkazy nevedou mimo složku (`documentation/R2`).
4. Postupy instalace, propojení a odinstalace se před vydáním projdou podle dokumentace při ruční kontrole (`distribution.md`) na systémech, pro které se vydává (`documentation/R5`, `documentation/R6`).
5. Žádná funkce, která v aktuální verzi není, není popsaná bez označení „Zatím nefunguje“ (`documentation/R2`).
6. Při ruční kontrole před vydáním se každý prvek okna (`ui.md`) a každá funkce z ostatních specifikací, kterou uživatel v appce najde, dohledá ve `features.md` s popisem, k čemu slouží a jak se používá; chybějící je chyba (`documentation/R12`).
7. `settings-backup.md` obsahuje všechny body z tabulky včetně varování o kódu a GitHubu a doporučení dvoufázového ověření (`documentation/R13`).
8. Automatický test ověří, že soubory téhož jména mají ve všech jazycích stejné kotvy ve stejném pořadí a stejné bloky kódu (`documentation/R14`).
9. Při ruční kontrole před vydáním se u každého jazyka namátkou projde jeden soubor: je celý v daném jazyce a odpovídá češtině (`documentation/R14`).
