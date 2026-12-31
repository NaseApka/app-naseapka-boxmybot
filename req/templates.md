# Šablony projektů

## R1 · funkční · zákazník
Uživatel v okně appky nebo agent přes MCP založí nový projekt ([[projects/R1]]) ze šablony v seznamu šablon ([[R4]]); z jedné šablony jde zakládat projekty opakovaně. Soubory šablony se zkopírují do složky projektu a založí se git ([[github/R12]]). Projekt si pamatuje, ze které šablony ([[R9]]) a verze vznikl, a dostává její nové verze podle [[R11]].

## R2 · funkční · zákazník
Šablona je jeden soubor zip se soubory a složkami projektu, identifikátorem, názvem a verzí ([[R9]]). Uživatel ho v okně appky vybere nebo do okna přetáhne a před přidáním vidí jeho obsah. Agent šablonu přidat nemůže. Soubory chráněné podle [[projects/R16]] se ze šablony převezmou jen po potvrzení uživatelem, stejně jako v [[github/R11]]. Poškozený zip nebo zip bez identifikátoru, verze a veřejného klíče ([[R15]]) appka odmítne a řekne proč. Šablona má nejvýš 50 MB, větší appka odmítne.

## R4 · funkční · zákazník
Přidané šablony se ukládají do sdíleného nastavení appky v servisním repozitáři ([[backup/R7]]) a na dalších počítačích jsou k dispozici také. Bez zálohy zůstávají jen v tomto počítači.

## R5 · funkční · zákazník
Uživatel u šablony ze souboru ([[R2]]) nahraje novou verzi výběrem nebo přetažením souboru. Appka ji přijme, jen když má soubor stejný identifikátor ([[R9]]) a vyšší verzi. Jiný identifikátor, stejná nebo nižší verze aktualizaci odmítnou s vysvětlením a šablona zůstane beze změny. Přijatou verzi dostanou projekty podle [[R11]].

## R8 · funkční · zákazník
Uživatel může šablonu ze seznamu odebrat; projekty z ní vzniklé zůstanou beze změny, další verze už nedostanou a ze zálohy nastavení ([[R4]]) šablona zmizí i s odkazem ([[R10]]).

## R9 · funkční · zákazník
Šablona nese dlouhý náhodný identifikátor, který ji odlišuje od ostatních a mezi verzemi se nemění, dále název, číslo verze a ke každé verzi migrační pokyny pro agenta, jak projekt z předchozí verze převést.

## R10 · funkční · zákazník
Zdrojem šablony je soubor ([[R2]]), nebo odkaz (URL), který uživatel vloží v okně appky. Odkaz může obsahovat tajný token. Appka ho drží jako tajemství ([[mcp/R18]]), agentovi ho neukáže a do Linuxu ho nepředá. Verze stahuje sama mimo Linux a v záloze je odkaz mezi zašifrovanými hesly ([[backup/R2]]). Jak zdroj sdělí nejnovější verzi, jak se stáhne konkrétní verze a jak zdroj oznámí neplatný odkaz, určuje BoxMyBot a popisuje dokumentace ([[documentation/R10]]).

## R11 · funkční · zákazník
U šablony z odkazu ([[R10]]) appka zjistí nejnovější verzi při každém otevření projektu z ní vzniklého ([[mcp/R6]]) a na pokyn uživatele v detailu projektu nebo agenta přes MCP. Novější verzi, ať z odkazu, nebo nahranou podle [[R5]], appka ukáže uživateli dotazem v okně ([[ui/R1]]) a změnou ikony ([[ui/R6]]). V dotazu je původ, verze, obsah změn a zda je verze podepsaná autorem šablony ([[R15]]). Agentovi ji předá k zapracování až po potvrzení uživatelem. Soubory chráněné podle [[projects/R16]] se převezmou jen po potvrzení, jako v [[R2]]. Odmítnutou verzi appka nabídne znovu při další kontrole.

## R12 · funkční · zákazník
Po potvrzení ([[R11]]) appka stáhne všechny chybějící verze po jedné mimo složku projektu ([[projects/R15]]) a agent je čte přes MCP. Před zapracováním appka uloží stav projektu, ke kterému se jde vrátit ([[github/R14]]); nemá-li projekt git, zapracování nezačne a appka nabídne git zapnout ([[github/R12]]). Agent zapracuje verze postupně podle jejich migračních pokynů ([[R9]]). Soubor, který uživatel od předchozí verze šablony nezměnil, nahradí. Změněný sloučí tak, aby se změny uživatele neztratily. Když si není jistý, zeptá se uživatele. Soubory chráněné podle [[projects/R16]] zapíše po ohlášení verze ([[R13]]) appka sama; chráněný soubor, který uživatel změnil, nechá beze změny, řekne mu, že jeho novou verzi nepřevzala, a ukáže ji k porovnání.

## R13 · funkční · zákazník
Po zapracování každé verze ([[R12]]) to agent ohlásí přes MCP a appka si u projektu zapamatuje zapracovanou verzi. Šablona projektu i zapracovaná verze patří do sdíleného nastavení projektu ([[backup/R7]]), takže projekt stažený nebo obnovený na jiném počítači dál dostává nové verze. Detail projektu ([[ui/R3]]) ukáže, zda má projekt aktuální šablonu, nebo na co čeká: verze k potvrzení, nebo rozpracované zapracování.

## R14 · funkční · zákazník
Když odkaz ([[R10]]) přestane platit, třeba po odhlášení z kurzu, appka to uživateli srozumitelně řekne v jazyce appky a projekt nechá beze změny. Nedostupný zdroj zkusí znovu při další kontrole ([[R11]]).

## R15 · funkční · zákazník
Šablona nese veřejný klíč svého autora a appka si ho zapamatuje z verze, se kterou byla šablona přidána ([[R2]], [[R10]]). Každá další verze, z odkazu i nahraná ze souboru ([[R5]]), musí být podepsaná soukromým klíčem k zapamatovanému veřejnému klíči a appka podpis ověří. Autor může klíč vyměnit: verze s novým veřejným klíčem, podepsaná dosavadním klíčem, se přijme bez varování a další verze appka ověřuje novým klíčem. Verzi bez platného podpisu nebo podepsanou jiným klíčem appka nepřijme. Výjimka: uživatel ji v okně appky výslovně přijme po výrazném červeném varování, které rozliší, zda verze podpis nemá, nebo ji podepsal jiný klíč než dosud a nemusí tedy pocházet od autora šablony. Po přijetí verze s jiným klíčem si appka zapamatuje ten nový. Agent nic z toho udělat nemůže. Známý limit: kdo získá soukromý klíč autora, může vydat verzi, kterou appka přijme jako pravou; autor proto klíč chrání a při úniku vydá šablonu znovu s novým identifikátorem.
