# Omezení projektu

## R1 · omezení · zákazník
Appku vydává NašeApka pod svým jménem. Zdrojový kód je v soukromém repozitáři na GitHubu. Appku zatím dostávají jen účastníci školení.

## R2 · omezení · zákazník
Appka má vlastní licenci NašíApky, všechna práva vyhrazena. Text licence je v repozitáři i v instalačním balíčku ([[platform/R2]]). Právo účastníka školení appku používat určují podmínky školení.

## R4 · omezení · zákazník
Appka je bezpečná ve výchozím nastavení a při používání podle návodu ([[mcp/R3]], [[mcp/R20]]): agent sám, bez rozhodnutí uživatele, nepřekročí hranice, které appka hlídá ([[success-criteria/R2]]). Za následky vlastních rozhodnutí uživatele appka neručí, např. když povolí další domény, vynechá doporučené omezení agenta, přidá mu jiná rozšíření, pracuje s cizím kódem nebo spustí či otevře, co agent vytvořil. Kde takové rozhodnutí dělá v appce, appka mu předem krátce a srozumitelně řekne, co riskuje. Hranici odpovědnosti uvádí i návod.

## R5 · omezení · konzultant
Součástí vlastního programu appky smí být jen cizí knihovny, jejichž licence dovoluje šířit ho pod licencí podle [[R2]], tedy ne GPL. Samostatné programy pod GPL, např. QEMU ([[platform/R6]]), smí být v balíčku vedle něj. Balíček obsahuje licence všech cizích součástí.
