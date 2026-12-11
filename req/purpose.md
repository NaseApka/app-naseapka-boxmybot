# Účel

## R1 · scénář · zákazník
MCP Buddy zpřístupní agentnímu systému s podporou MCP (Claude, ChatGPT a další) bezpečně lokální disk a spouštění běžných nástrojů (Python, awk, cat, sed apod.) uvnitř izolovaného Linuxu ([[sandbox/R1]]), aniž by agent dostal přístup k čemukoli, co mu uživatel nepovolil.

## R2 · scénář · zákazník
Agentovi stačí povolit jen MCP Buddy; uživatel mu v Claude ani ChatGPT nemusí povolovat přístup k celému počítači. Agent dostane přes MCP jednu konkrétní složku ([[projects/R1]]) a příkazy v ní spouští pod uživatelem, který není root ([[projects/R2]]), v softwarově emulovaném Linuxu ([[sandbox/R2]]).

## R3 · scénář · zákazník
MCP Buddy je obecná appka, která agentům umožňuje pracovat s jejich okolím: s místním diskem ([[projects/R3]]), příkazy ([[mcp/R8]]), sítí a internetem ([[network/R2]]) a vzdálenými službami, např. GitHubem ([[github/R1]]). Dělá to bezpečně, takže o přístupech rozhoduje uživatel a hesla se k agentovi nedostanou, a efektivně pro agenty, takže k výsledku potřebují málo volání a krátké odpovědi. Žádná funkce není určená jen pro jedno použití.
