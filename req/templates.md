# Šablony projektů

## R1 · funkční · zákazník
Uživatel v okně appky nebo agent přes MCP založí nový projekt ([[projects/R1]]) ze šablony. Soubory šablony se zkopírují do složky projektu, založí se git ([[github/R12]]) a projekt je od té chvíle na šabloně nezávislý.

## R2 · funkční · zákazník
Šablona je jeden soubor zip. Uživatel ho v okně appky vybere nebo do okna přetáhne a před přidáním vidí název, popis, autora a verzi šablony. Agent šablonu přidat nemůže. Soubory chráněné podle [[projects/R16]] se ze šablony převezmou jen po potvrzení uživatelem, stejně jako v [[github/R11]]. Poškozený zip nebo zip, který není šablonou, appka odmítne a řekne proč. Šablona má nejvýš 50 MB, větší appka odmítne.

## R3 · funkční · zákazník
Šablona může mít vlastní licenci, např. že ji smí používat jen absolventi určitého školení. Appka ji při přidání zobrazí a bez výslovného souhlasu uživatele šablonu nepřidá; agent souhlasit nemůže. Datum souhlasu a znění licence si uloží a licenci vloží do každého projektu ze šablony. Splnění podmínek appka neověřuje, je to na uživateli.

## R4 · funkční · zákazník
Přidané šablony i se souhlasy se ukládají do servisního repozitáře ([[backup/R1]]) a na novém počítači se obnoví s ostatním nastavením. Bez zálohy zůstávají jen v tomto počítači.

## R5 · funkční · zákazník
Novější verzi šablony uživatel přidá stejně jako první. Nahradí v seznamu starší, dosavadní projekty se nezmění. Změnila-li se licence, appka si vyžádá nový souhlas.

## R6 · funkční · zákazník
Zip ([[R2]]) může obsahovat i nastavení projektu: povolené adresy a sady ([[network/R5]]), vzdálené servery bez hesel ([[remote/R2]]), potřebné balíčky Linuxu ([[sandbox/R5]]), jména tajemství, která má uživatel doplnit ([[projects/R9]]), a pokyny pro agenta. Při založení projektu appka nastavení srozumitelně ukáže a platí, až když ho uživatel jedním kliknutím potvrdí; jednotlivé položky může vynechat. Založí-li projekt agent, potvrzuje ho uživatel také. Hesla ani hodnoty tajemství šablona obsahovat nesmí.

## R7 · funkční · zákazník
Šablona může obsahovat úvodní prompt pro agenta: co je to za projekt, jak se v něm pracuje a co má agent vědět předem. Agent ho dostane přes MCP, když v projektu z této šablony začíná pracovat, nebo když uživatel řekne, že chce pracovat s danou šablonou; vyžádat si ho může i znovu. Uživatel si prompt může v okně appky přečíst, i před přidáním šablony ([[R2]]). Prompt jen radí, žádná oprávnění agentovi nepřidává.

## R8 · funkční · zákazník
Uživatel může šablonu ze seznamu odebrat; projekty z ní vzniklé zůstanou beze změny a ze zálohy nastavení ([[R4]]) šablona zmizí.
