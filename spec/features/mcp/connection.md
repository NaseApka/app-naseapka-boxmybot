# Propojení s agentem

## Spojka

Agent spouští spojku jako místní MCP server (stdio). Spojka jen ověří propojení a předává zprávy mezi agentem a rourou jádra; žádnou logiku nástrojů nemá, takže její starší kopie funguje i s novějším jádrem. Neběží-li jádro, počká 20 s a pak vrátí srozumitelnou chybu, že je třeba spustit MCP Buddy. Po přerušení (aktualizace appky) se připojí znovu při dalším požadavku; rozpracovaný požadavek skončí chybou.

Aktualizaci appky přežívá, protože **nikdy neběží z instalačního adresáře** a neblokuje jeho výměnu. Spuštěná odtamtud (kromě `--version`) skončí chybou s odkazem na návod. Zprávy, kterými se ověřuje a předává MCP, se mezi verzemi nemění neslučitelně.

- Claude Desktop má spojku uvnitř balíčku `.mcpb`.
- Codex spouští kopii v místních datech appky. Cesta se nemění ani aktualizací; jádro kopii aktualizuje i tehdy, když ji agent právě používá (přejmenováním staré).

## Token (`mcp/R5`, `mcp/R18`)

1. Při přípravě propojení jádro vytvoří `connection_id` a náhodný párovací kód (nejméně 128 bitů). Platí 1 hodinu a jen pro jedno spárování; nový kód pro téhož agenta ruší předchozí nepoužitý. Kód se drží jen v paměti jádra.
2. Balíček nebo text nastavení obsahuje `connection_id` a párovací kód, **nikdy token**.
3. Spojka při prvním spuštění kód předloží, jádro vytvoří token a uloží ho do úložiště pověření. Totéž propojení smí během 60 s předložit kód vícekrát (agent spouští spojku i víckrát naráz) a dostane tentýž token.
4. Příště spojka přečte token z úložiště pověření podle `connection_id`.
5. Jádro každé spojení spojky ověří před první zprávou MCP; bez platného tokenu nebo kódu ho odmítne a nic neprovede.

Uživatel propojení v okně zruší; token se smaže a běžící spojení skončí.

## Návod v okně (`mcp/R3`, `mcp/R20`)

Appka nikdy nezapisuje do nastavení agentů (`mcp/R2`); smí je přečíst, aby připravila úplný text. Návod pro každého agenta:

**Claude Desktop (chat a záložka Code)**
1. Uložit a otevřít `mcp-buddy.mcpb` (vytvoří se při kliknutí do Stažených souborů), v Claude potvrdit instalaci.
2. Bezpečné nastavení: Zkopírovat, Otevřít soubor `%USERPROFILE%\.claude\settings.json`, nahradit celý obsah, uložit. Text zachovává dosavadní nastavení a přidává zákaz nástrojů `Bash` a `PowerShell` v `permissions.deny` a volby `blockReadsOutsideWorkingDirectories` a `blockWritesOutsideWorkingDirectories`. Návod uvádí nejnižší verzi Claude, která volby zná.

**ChatGPT/Codex**
1. Jeden text pro `%USERPROFILE%\.codex\config.toml`, stejným postupem: propojení (`mcp_servers`, příkaz a argumenty spojky, časový limit nástroje 240 s) i bezpečné nastavení (`[features] shell_tool = false`, vlastní profil `default_permissions` se čtením a zápisem jen ve složce projektu). Je-li v souboru `sandbox_mode`, který profil vyřazuje, text ho vynechá.

Nejde-li existující soubor přečíst nebo je neplatný, appka nabídne jen vlastní část a řekne to. Text nastavení se neukládá na disk, jen do schránky.

Návod dál srozumitelně říká: agent se může ptát na povolení nástrojů MCP Buddy a má se povolit; bez bezpečného nastavení umí agent číst soubory a spouštět příkazy i mimo appku a to appka nechrání; nastavení platí pro všechny projekty v daném agentovi; neomezuje jiná rozšíření a MCP servery; za následky vlastních rozhodnutí uživatele appka neručí (`constraints/R4`); agenta je potřeba restartovat. Claude Code v terminálu nepokrývá.

## Ověření propojení (`mcp/R4`)

Po ověřeném `initialize` okno bez obnovování ukáže „Propojeno“, jméno klienta a čas posledního spojení. Dokud nepřijde, ukazuje „Čeká se na připojení“ a po 2 minutách radu. Vypršelý nebo použitý kód nabídne připravit propojení znovu.

## Ověření

Prototyp na čisté instalaci obou agentů; do jeho výsledku jsou přesná znění nastavení předpoklad:

- `.mcpb` se spojkou typu `binary` funguje v chatu i v záložce Code;
- Claude: zákaz nástrojů a obě volby platí v Claude Desktop i v záložce Code;
- Codex: přesné klíče profilu a vypnutí příkazů podle aktuální dokumentace; ve Windows se čtení mimo projekt opravdu zakáže i v režimu sandboxu, který nevyžaduje správce;
- výchozí stav obou agentů bez nastavení. Jsou-li příkazy vypnuté samy, výsledek se předá editorovi požadavků.

## Akceptační kritéria

1. Spojení bez tokenu, s cizím tokenem nebo s vypršelým kódem je odmítnuto (`mcp/R5`).
2. Token není v žádném souboru, který vytvoří appka, ani v textu ke zkopírování (`mcp/R18`).
3. Soubory nastavení agentů appka nezmění (`mcp/R2`); připravený text zachová jejich dosavadní volby.
4. S doporučeným nastavením agent vlastní cestou nespustí příkaz ani nepřečte soubor mimo složku projektu; ověřuje člověk u obou agentů (`mcp/R20`).
5. Aktualizace appky propojení nepřeruší natrvalo a nevyžaduje nové párování (`platform/R5`).
