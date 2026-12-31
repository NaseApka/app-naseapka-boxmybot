# Samooprava

## R1 · kvalitativní · zákazník
Přerušení instalace, aktualizace ([[platform/R4]]), instalace doplňku ([[addons/R2]]) nebo systémového balíčku ([[sandbox/R5]]) pádem počítače, výpadkem proudu nebo ukončením appky nenechá appku nepoužitelnou. Při dalším spuštění appka nedokončenou operaci sama pozná a dokončí ji, nebo vrátí stav před ní, a řekne uživateli, co udělala. Splněno, když automatický test přeruší každou z těchto operací v náhodném okamžiku a po dalším spuštění bez zásahu uživatele projde diagnostika ([[ui/R5]]).

## R2 · funkční · zákazník
Když appka zjistí, že je poškozená systémová část Linuxu nebo jeho balíčkovací systém ([[sandbox/R16]]), sama ji vytvoří znovu z instalačního balíčku a doinstaluje doplňky ([[addons/R1]]). Domovy ani data projektů ([[projects/R6]]) se tím nezmění. Uživateli řekne, co opravila.

## R3 · funkční · zákazník
U neúspěšného kroku diagnostiky ([[ui/R5]]) nabídne okno tlačítko „Opravit“, které provede příslušnou opravu: obnovu Linuxu ([[R2]]) nebo přeinstalaci doplňku. Když appka hlásí chybu u konkrétního projektu, třeba rozbité balíčky nebo opakovaně selhávající příkazy, nabídne tlačítko „Opravit“ v detailu projektu ([[ui/R3]]): po potvrzení s upozorněním, že se smaže domov projektu, obnoví jeho prostředí ([[projects/R7]]); soubory projektu zůstanou. Jako poslední možnost nabídne „Opravit appku“, tedy přeinstalaci programu, při které zůstanou nastavení, hesla i data projektů. Splněno, když každou chybu, kterou appka sama nespraví podle [[R1]] a [[R2]], uživatel opraví jedním tlačítkem bez terminálu.

## R4 · funkční · zákazník
Když oprava ([[R3]]) nepomůže nebo diagnostika selže, nabídne okno „Nahlásit problém“. Appka otevře v poštovním programu uživatele připravený e-mail na podporu NašíApky s popisem chyby, verzí appky a systému. K e-mailu nabídne přiložit soubor záznamů ([[logging/R6]]), který si uživatel může předem prohlédnout. Nemá-li uživatel poštovní program, appka nabídne text zprávy zkopírovat a soubor uložit. Odeslání vždy potvrdí uživatel sám.
