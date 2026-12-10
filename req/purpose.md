# Účel

## R1 · scénář · zákazník
MCP Buddy zpřístupní agentnímu systému s podporou MCP (Claude, ChatGPT a další) bezpečně lokální disk a spouštění běžných nástrojů (Python, awk, cat, sed apod.) uvnitř izolovaného Linuxu ([[sandbox/R1]]), aniž by agent dostal přístup k čemukoli, co mu uživatel nepovolil.

## R2 · scénář · zákazník
Agentovi stačí povolit jen MCP Buddy; uživatel mu v Claude ani ChatGPT nemusí povolovat přístup k celému počítači. Agent dostane přes MCP jednu konkrétní složku ([[projects/R1]]) a příkazy v ní spouští pod uživatelem, který není root ([[projects/R2]]), v softwarově emulovaném Linuxu ([[sandbox/R2]]).
