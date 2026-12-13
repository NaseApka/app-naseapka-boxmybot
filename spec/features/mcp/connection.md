# Propojení s agentem

Rozdíly na Macu jsou v `macos.md` §Propojení s agentem.

## Spojka

Server, spojka, předávání zpráv, verze a chování při restartu jádra jsou ze šablony (§Místní MCP server, featura `mcp`). Appka k nim přidává jen umístění kopií:

- Claude Desktop má spojku uvnitř balíčku `.mcpb`.
- Codex spouští kopii v místních datech appky, ve složce bez hlavní binárky. Cesta se nemění ani aktualizací; jádro kopii aktualizuje i tehdy, když ji agent právě používá (přejmenováním staré).

Návody nikdy neodkazují na spojku v instalačním adresáři, protože ta po ztrátě jádra skončí. Odmítne-li jádro nepodporovanou verzi, řekne i okno, co udělat: u Claude znovu připravit a nainstalovat `.mcpb`, u Codexu restartovat agenta, protože kopii už jádro vyměnilo.

## Kdo se smí připojit (`mcp/R5`)

Ověření je celé ze šablony: roura jádra je přístupná jen přihlášenému uživateli a žádný síťový port se neotevírá. Token, párování ani vlastní zprávy spojky nevznikají. Programy téhož uživatele se nerozlišují; je to známý limit a patří do `doc/operations.md`.

Emulátor běží pod týmž uživatelem, ale v AppContaineru, kterému práva roury přístup nedávají. Webová stránka se k rouře nedostane ani v Chromiu appky.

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
1. Uložit a otevřít `mcp-buddy.mcpb` (vytvoří se při kliknutí do Stažených souborů), v Claude potvrdit instalaci.
2. Bezpečné nastavení: Zkopírovat, Otevřít soubor `%USERPROFILE%\.claude\settings.json`, nahradit celý obsah, uložit. Text zachovává dosavadní nastavení a přidává zákaz nástrojů `Bash` a `PowerShell` v `permissions.deny` a volby `blockReadsOutsideWorkingDirectories` a `blockWritesOutsideWorkingDirectories`. Návod uvádí nejnižší verzi Claude, která volby zná.

**ChatGPT/Codex**
1. Jeden text pro `%USERPROFILE%\.codex\config.toml`, stejným postupem: propojení (`mcp_servers`, příkaz spojky, časový limit nástroje 240 s) i bezpečné nastavení (`[features] shell_tool = false`, vlastní profil `default_permissions` se čtením a zápisem jen ve složce projektu). Je-li v souboru `sandbox_mode`, který profil vyřazuje, text ho vynechá.

Nejde-li existující soubor přečíst nebo je neplatný, appka nabídne jen vlastní část a řekne to. Text nastavení se neukládá na disk, jen do schránky.

Návod dál srozumitelně říká: agent na začátku chatu požádá o projekt a uživatel mu ho v okně povolí nebo zamítne; povolení jde kdykoli odebrat (`mcp/R6`, `mcp/R22`); agent se může ptát na povolení nástrojů MCP Buddy a má se povolit; bez bezpečného nastavení umí agent číst soubory a spouštět příkazy i mimo appku a to appka nechrání; nastavení platí pro všechny projekty v daném agentovi; neomezuje jiná rozšíření a MCP servery; za následky vlastních rozhodnutí uživatele appka neručí (`constraints/R4`); agenta je potřeba restartovat. Propojit jde jednoho agenta nebo oba; oba pak pracují souběžně, každý přes svou spojku (`mcp/R3`, `mcp/R9`). Claude Code v terminálu nepokrývá.

## Ověření propojení (`mcp/R4`)

Po ohlášení agenta, kterého se návod týká (§Přehled agentů), okno bez obnovování ukáže „Propojeno“, jeho jméno a čas posledního spojení. Připojí-li se klient s neznámým názvem, okno ukáže „Připojil se“ a jeho název. Dokud nepřijde, ukazuje „Čeká se na připojení“ a po 2 minutách radu.

## Ověření

Prototyp na čisté instalaci obou agentů; do jeho výsledku jsou přesná znění nastavení předpoklad:

- `.mcpb` se spojkou typu `binary` funguje v chatu i v záložce Code;
- z jiného účtu Windows ani z AppContaineru emulátoru se k rouře připojit nejde;
- Claude: zákaz nástrojů a obě volby platí v Claude Desktop i v záložce Code;
- Codex: přesné klíče profilu a vypnutí příkazů podle aktuální dokumentace; ve Windows se čtení mimo projekt opravdu zakáže i v režimu sandboxu, který nevyžaduje správce;
- výchozí stav obou agentů bez nastavení. Jsou-li příkazy vypnuté samy, výsledek se předá editorovi požadavků.

## Akceptační kritéria

1. K rouře se nepřipojí proces z jiného účtu Windows ani z AppContaineru emulátoru a MCP nenaslouchá na žádném síťovém portu (`mcp/R5`).
2. Balíček `.mcpb` ani text ke zkopírování neobsahuje žádný tajný údaj (`mcp/R18`).
3. Soubory nastavení agentů appka nezmění (`mcp/R2`); připravený text zachová jejich dosavadní volby.
4. S doporučeným nastavením agent vlastní cestou nespustí příkaz ani nepřečte soubor mimo složku projektu; ověřuje člověk u obou agentů (`mcp/R20`).
5. Spojka starší verze se po aktualizaci jádra připojí znovu sama a volání projde; nepodporovaná dostane chybu s návodem. Ověřuje test se zprávami starší verze (`platform/R5`).
6. V přehledu se objeví agent, který pošle `initialize`, i agent, který ho neposílá a uvádí údaje jen v požadavcích; chat a záložka Code jsou jeden řádek „Claude“ (`mcp/R4`).
8. Claude i Codex propojené zároveň pracují souběžně ve dvou projektech a oba jsou v přehledu agentů (`mcp/R3`, `mcp/R9`).
7. Aktualizace appky propojení nepřeruší natrvalo a nevyžaduje nové propojení; nejvýš je potřeba restartovat agenta (`platform/R5`).
