# Žádosti agenta

Agenta simuluji spojkou `boxmybot-connect.exe` (JSON-RPC přes stdin).

## S1 Připojení agenta
Pokrývá: mcp/R4, ui/R13
1. Připojím spojku s `clientInfo` „Claude“.

Očekávám: v okně přibude agent s časem; ikona má značku připojení.

## S2 Žádost o projekt
Pokrývá: mcp/R6, mcp/R22, ui/R15, ui/R6
1. Agent požádá o projekt s dlouhým názvem.
2. V okně 800×600 zkontroluji žádost, pak Povolím.
3. Povolení odeberu v Povolené projekty.

Očekávám: žádost nahoře, celá viditelná s Povolit a Zamítnout; ikona „čeká na vás žádost“ a systémové upozornění; po rozhodnutí se ikona vrátí; povolení je v seznamu s Odebrat.

## Jméno agenta a uvolnění složky
Pokrývá: changelog „Srozumitelné jméno agenta v žádostech“, „Složka projektu nezůstane zamčená“
1. Agent požádá o projekt, žádost povolím a nechám ho spustit webový server na pozadí a zpřístupnit ho.
2. Kliknu Odebrat a hned složku projektu přejmenuji.

Očekávám: žádost, oznámení i seznam povolených projektů ukazují Claude nebo ChatGPT/Codex; oznámení je pod jménem BoxMyBot; přejmenování projde a web projektu přestane odpovídat.

## Příkaz náročný na paměť
Pokrývá: changelog „Příkaz náročný na paměť nezastaví Linux“
1. Agent spustí příkaz, který spotřebuje všechnu paměť (`tail /dev/zero`), a hned po něm další.

Očekávám: první příkaz skončí do časového limitu se zprávou o nedostatku paměti a radou, jak ji přidat; druhý proběhne normálně.

## Povolení téhož agenta v jednom řádku
Pokrývá: mcp/R22, changelog „Přehlednější povolené projekty“
1. Claude požádá o stejný projekt ve více konverzacích, v chatu (`claude-ai`) i v záložce Code (`local-agent-mode-…`), pak o něj požádá i ChatGPT/Codex. Vše povolím.
2. Podívám se do Povolených projektů a do detailu projektu, pak u Claude kliknu Odebrat.

Očekávám: každý agent má jeden řádek, Claude s počtem povolení; po Odebrat přestanou platit všechna povolení Claude a ChatGPT/Codex pracuje dál.

## Stav práce agenta u projektu
Pokrývá: ui/R13
1. Claude pracuje s projektem ve dvou konverzacích, ChatGPT/Codex v jedné.
2. U Claude kliknu Odebrat, pak všechny agenty odpojím.

Očekávám: karta i detail ukazují každého agenta jednou; po odebrání a po odpojení se do 2 sekund změní na „naposledy před …“.

## Upozornění na založení projektu
Pokrývá: mcp/R6, ui/R6
1. Agent požádá o založení nového projektu.

Očekávám: okno i systémové upozornění říkají, že agent žádá o založení projektu.

## Dva příkazy naráz při startu Linuxu
Pokrývá: mcp/R9, sandbox/R9, changelog „Spolehlivý první příkaz v novém projektu“
1. Linux je vypnutý. Agent ve dvou konverzacích pošle naráz první příkaz do nového projektu.

Očekávám: oba příkazy počkají na start Linuxu a projdou; žádný neskončí chybou. Totéž do už běžícího Linuxu do nového projektu.
