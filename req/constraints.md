# Omezení projektu

## R1 · omezení · zákazník
Appku vydává NašeApka pod svým jménem. Zdrojový kód je ve veřejném repozitáři na GitHubu, aby ho kdokoli mohl prohlédnout, zkontrolovat jeho bezpečnost a přispět do něj. Veřejné jsou i požadavky a specifikace appky.

## R2 · omezení · zákazník
Appka je open source pod licencí GPL-3.0-or-later. Text licence je v repozitáři i v instalačním balíčku ([[platform/R2]]).

## R4 · omezení · zákazník
Appka je bezpečná ve výchozím nastavení a při používání podle návodu ([[mcp/R3]], [[mcp/R20]]): agent sám, bez rozhodnutí uživatele, nepřekročí hranice, které appka hlídá ([[success-criteria/R2]]). Za následky vlastních rozhodnutí uživatele appka neručí, např. když povolí další domény, nechá agenta pracovat mimo appku, přidá mu jiná rozšíření, pracuje s cizím kódem nebo spustí či otevře, co agent vytvořil. Kde takové rozhodnutí dělá v appce, appka mu předem krátce a srozumitelně řekne, co riskuje. Hranici odpovědnosti uvádí i návod.

## R5 · omezení · konzultant
Součástí vlastního programu appky smí být jen cizí knihovny, jejichž licence je slučitelná s licencí podle [[R2]]. Samostatné programy, např. QEMU ([[platform/R6]]), smí být v balíčku vedle něj. Balíček obsahuje licence všech cizích součástí.

## R6 · omezení · zákazník
Appka se vším, co požadavky označují jako součást aktuálního rozsahu, je na všech podporovaných systémech ([[platform/R1]]) hotová do 8. 1. 2027. Hotová znamená, že na každém z nich projde diagnostika ([[ui/R5]]) a automatické testy a že přípravu podle [[success-criteria/R4]] zvládli 3 lidé, kteří appku neznají. Není-li to 8. 1. 2027 splněné, posune se začátek školení, rozsah ani bezpečnostní pravidla se kvůli termínu neomezují.

## R7 · omezení · zákazník
Appka se jmenuje BoxMyBot. Takto se píše ve všech textech pro uživatele; v identifikátorech, příkazech a názvech souborů a balíčků je `boxmybot`. Oficiální doména appky je `boxmybot.com`. Dřívější jméno MCP Buddy se už nikde nepoužívá. Splněno, když se dřívější jméno nevyskytuje v appce, instalaci, dokumentaci ([[documentation/R1]]) ani v názvu a adresách repozitáře.
