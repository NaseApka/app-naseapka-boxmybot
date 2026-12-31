# Propojení s agentem

Rozdíly na Macu jsou v `macos.md` §Propojení s agentem.

## Spojka

Server, spojka, předávání zpráv, verze a chování při restartu jádra jsou ze šablony (§Místní MCP server, featura `mcp`). Appka k nim přidává jen umístění kopií:

- Claude Desktop má spojku uvnitř balíčku `.mcpb`.
- Codex spouští kopii v místních datech appky, ve složce bez hlavní binárky. Cesta se nemění ani aktualizací; jádro kopii aktualizuje i tehdy, když ji agent právě používá (přejmenováním staré).

Návody nikdy neodkazují na spojku v instalačním adresáři, protože ta po ztrátě jádra skončí. Odmítne-li jádro nepodporovanou verzi, řekne i okno, co udělat: u Claude znovu připravit a nainstalovat `.mcpb`, u Codexu restartovat agenta, protože kopii už jádro vyměnilo.

## Kdo se smí připojit (`mcp/R5`)

Ověření je celé ze šablony: roura jádra je přístupná jen přihlášenému uživateli a žádný síťový port se neotevírá. Token, párování ani vlastní zprávy spojky nevznikají. Programy téhož uživatele se nerozlišují; je to známý limit a patří do `doc/operations.md`.

Emulátor běží pod týmž uživatelem, ale v AppContaineru, kterému práva roury přístup nedávají. Webová stránka se k rouře nedostane ani v prohlížeči appky, který běží v Linuxu (`features/browser/page.md`).

## Přehled agentů

Agent se ohlásí zprávou `initialize`, nebo u protokolu bez ní (MCP 2026-07-28) údaji o klientovi v požadavku: `_meta`, klíč `io.modelcontextprotocol/clientInfo`, v `server/discover` a ve volání nástroje. Jádro si po ohlášení k názvu klienta uloží jeho verzi a čas (`entities.md` §AgentClient); podle údajů v požadavku nejvýš jednou za minutu.

| Agent | Název, pod kterým se hlásí | Zobrazí se |
|---|---|---|
| Claude Desktop, chat | `claude-ai` | Claude |
| Claude Desktop, záložka Code | `local-agent-mode-<název serveru>` | Claude |
| Codex | `codex-mcp-client` | ChatGPT/Codex |

Oba záznamy Claude okno ukáže jako jeden řádek s posledním časem. Ostatní agenty ukáže tak, jak se hlásí. Název slouží jen k zobrazení, nikdy k rozhodování o přístupu. Propojení ruší uživatel v nastavení agenta; návod říká kde.

## Návod v okně (`mcp/R3`, `mcp/R20`)

Appka nikdy nezapisuje do nastavení agentů (`mcp/R2`); smí je přečíst, aby připravila úplný text. Návod pro každého agenta:

**Claude Desktop (chat a záložka Code)**

Tlačítko „Uložit rozšíření“ uloží `boxmybot.mcpb` do Stažených souborů a ukáže ho označený ve správci souborů. Appka soubor neotevírá: Claude ve Windows příponu `.mcpb` neregistruje a systém by nabídl jiný program. Návod pod tlačítkem vede krok za krokem, s názvy přesně podle Claude: vlevo dole jméno účtu → Settings → Desktop app → Extensions → Advanced settings → Install extension → vybrat `boxmybot.mcpb` ve Stažených souborech → Preview → Install → potvrdit Install. Přetažení souboru na stránku Extensions návod uvede jako druhou možnost, až ho prototyp ověří. Postup je na všech systémech stejný, dokud prototyp na Macu a Ubuntu neukáže rozdíl.

Text do `%USERPROFILE%\.claude\settings.json` appka nenabízí a soubor nečte; propojení dělá výhradně `.mcpb`.

**ChatGPT/Codex**

Okno nabídne jen blok appky, tabulku `[mcp_servers.<jméno>]`: `command` s cestou ke spojce, `startup_timeout_sec = 30`, protože výchozích 10 s nemusí stačit, když spojka čeká na start jádra, a `tool_timeout_sec = 240`; s tlačítkem Zkopírovat, Otevřít soubor a postupem: blok vložit na konec `%USERPROFILE%\.codex\config.toml` (soubor založit, chybí-li), nebo jím nahradit stávající tabulku `[mcp_servers.<jméno>]`, a uložit. Volby, které určují, co smí agent vlastní cestou (`sandbox_mode`, `default_permissions`, `[permissions.…]`, `[features]`), blok neobsahuje (`mcp/R20`).

Appka soubor jen čte (`mcp/R2`), při otevření návodu a po návratu do okna. Obsahuje-li tabulku `[mcp_servers.<jméno>]` se správnou cestou ke spojce a uvedenými časovými limity (další klíče v ní nevadí), okno řekne „Už je nastaveno“ a blok skryje pod „Zobrazit nastavení“. Liší-li se tabulka, okno ukáže jen ji s vyznačenými rozdílnými klíči a opravený blok k nahrazení. Je-li soubor neplatný TOML, ukáže číslo řádku chyby a blok appky; chybí-li soubor nebo tabulka, ukáže blok k vložení. Blok se neukládá na disk, jen do schránky.

Návod dál srozumitelně říká: agent na začátku chatu požádá o projekt a uživatel mu ho v okně povolí nebo zamítne; povolení jde kdykoli odebrat (`mcp/R6`, `mcp/R22`); agent se může ptát na povolení nástrojů BoxMyBot a má se povolit; za následky vlastních rozhodnutí uživatele appka neručí (`constraints/R4`); agenta je potřeba restartovat. O práci mimo appku říká jedinou větu: „BoxMyBot hlídá jen to, co agent dělá přes něj. Co smí jinak, se nastavuje přímo v agentovi.“ Žádné nastavení k tomu nedoporučuje (`mcp/R20`). Propojit jde jednoho agenta nebo oba; oba pak pracují souběžně, každý přes svou spojku (`mcp/R3`, `mcp/R9`). Claude Code v terminálu nepokrývá.

## Text do pokynů projektu (`mcp/R23`)

Detail projektu (`ui.md`) nabízí v obou režimech okna rámeček „Text do pokynů projektu v Claude nebo ChatGPT (nepovinné)“ s textem a tlačítkem Zkopírovat:

> V tomto projektu pracuj přes BoxMyBot, projekt <název projektu>.

Název je aktuální název projektu v appce, tedy ten, který agent předá v `request_project`. Text jde jen do schránky. Appka nezjišťuje, zda ho uživatel použil, nic si k tomu neukládá, nepřipomíná ho a nezobrazuje kvůli němu dotaz ani varování. Text nic nevynucuje a povolení projektu nenahrazuje (`mcp/R6`).

## Ověření propojení (`mcp/R4`)

Po ohlášení agenta, kterého se návod týká (§Přehled agentů), okno bez obnovování ukáže „Propojeno“, jeho jméno a čas posledního spojení. Připojí-li se klient s neznámým názvem, okno ukáže „Připojil se“ a jeho název. Dokud nepřijde, ukazuje „Čeká se na připojení“ a po 2 minutách radu.

## Ověření

Prototyp na čisté instalaci obou agentů; do jeho výsledku jsou přesná znění nastavení předpoklad:

- `.mcpb`: instalace přes nastavení Claude a spuštění spojky vyzkoušeny 15. 12. 2026 ve Windows (Claude Desktop 19.9903.1 z Microsoft Store). Zbývá přetažení na stránku Extensions, instalace na Macu a Ubuntu a volání nástroje v chatu i v záložce Code;
- z jiného účtu Windows ani z AppContaineru emulátoru se k rouře připojit nejde;
- text do pokynů projektu: agent v novém chatu sám požádá o správný projekt a se soubory a příkazy pracuje přes appku, v Claude (chat i záložka Code) i v ChatGPT/Codexu (`mcp/R23`). Nestačí-li znění, nahlásit editorovi specifikace;
- Codex: vyzkoušeno 15. 12. 2026 ve Windows (OpenAI.Codex 26.1209.5187): vložený text zachoval dosavadní volby a nástroj BoxMyBot odpověděl. Zbývá zjistit, zda `startup_timeout_sec` stačí při studeném startu jádra, a totéž na Macu a Ubuntu.

## Akceptační kritéria

1. K rouře se nepřipojí proces z jiného účtu Windows ani z AppContaineru emulátoru a MCP nenaslouchá na žádném síťovém portu (`mcp/R5`).
2. Balíček `.mcpb` ani text ke zkopírování neobsahuje žádný tajný údaj (`mcp/R18`).
3. Soubory nastavení agentů appka nezmění (`mcp/R2`); připravený text zachová jejich dosavadní volby.
4. Okno ani připravený text nenabízejí nastavení, které omezuje práci agenta mimo appku; u obou agentů je v návodu jediná věta podle §Návod v okně. Blok pro Codex obsahuje jen tabulku `[mcp_servers.<jméno>]`, žádnou z voleb `sandbox_mode`, `default_permissions`, `[permissions.…]` a `[features]` (`mcp/R20`).
4a. Appka `config.toml` nikdy nezapíše; se správnou tabulkou okno ukáže „Už je nastaveno“, s chybnou ukáže jen dotčenou tabulku k opravě, s neplatným TOML číslo řádku (`mcp/R2`, `mcp/R3`).
5. Spojka starší verze se po aktualizaci jádra připojí znovu sama a volání projde; nepodporovaná dostane chybu s návodem. Ověřuje test se zprávami starší verze (`platform/R5`).
6. V přehledu se objeví agent, který pošle `initialize`, i agent, který ho neposílá a uvádí údaje jen v požadavcích; chat a záložka Code jsou jeden řádek „Claude“ (`mcp/R4`).
8. Claude i Codex propojené zároveň pracují souběžně ve dvou projektech a oba jsou v přehledu agentů (`mcp/R3`, `mcp/R9`).
7. Aktualizace appky propojení nepřeruší natrvalo a nevyžaduje nové propojení; nejvýš je potřeba restartovat agenta (`platform/R5`).
9. „Uložit rozšíření“ uloží soubor a ukáže ho označený ve správci souborů, nespustí jeho otevření; podle návodu pod tlačítkem člověk rozšíření v Claude nainstaluje (`mcp/R3`).
10. Zkopírovaný text do pokynů obsahuje aktuální název projektu; nepoužije-li ho uživatel, appka se nechová jinak a nic nepřipomíná. S textem v pokynech projektu agent v novém chatu sám požádá o správný projekt a pracuje přes appku; ověřuje člověk u obou agentů (`mcp/R23`).
