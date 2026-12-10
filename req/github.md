# Záloha projektů na GitHub

## R1 · scénář · zákazník
Uživatel bez technických znalostí má projekty zálohované na svém GitHubu. Přijde-li o počítač, na novém nainstaluje appku, připojí GitHub a projekty si stáhne zpět.

## R2 · funkční · zákazník
Uživatel v okně appky ([[ui/R1]]) jednou připojí svůj GitHub přihlášením v prohlížeči, platí pro všechny projekty. Nemá-li účet, appka ho navede k založení. Napojení jde kdykoli odpojit.

## R3 · funkční · zákazník
Uživatel v detailu projektu ([[ui/R3]]) nebo agent přes MCP zapne zálohu projektu: appka založí na GitHubu soukromý repozitář, připraví git ve složce projektu a odešle první verzi. Chybí-li `.gitignore`, vytvoří výchozí, který vynechá stažené balíčky, dočasné soubory a soubory s hesly. Tyto soubory jsou jedinou výjimkou z [[projects/R15]].

## R4 · funkční · zákazník
Agent pracuje s repozitářem běžnými příkazy `git` v Linuxu ([[mcp/R8]]): stav, rozdíly, historie, hledání, uložení verze, odeslání a stažení. Git je součástí Linuxu ([[sandbox/R4]]); do Windows se žádný git ani nástroj GitHubu neinstaluje.

## R5 · funkční · konzultant
Pravidla prostředí ([[mcp/R16]]) agentovi říkají, aby v zálohovaném projektu po každé dokončené změně uložil verzi a odeslal ji. Detail projektu ukazuje čas poslední zálohy a upozorní na neodeslané změny.
@schváleno: zákazník

## R6 · funkční · zákazník
Uživatel v okně appky vybere ze seznamu svých repozitářů na GitHubu a appka je stáhne jako projekty ([[projects/R1]]) včetně historie. Existující složku nikdy nepřepíše.

## R7 · omezení · konzultant
Přihlašovací údaje drží appka v úložišti pověření Windows ([[mcp/R18]]) a do Linuxu je nepředává. S přihlášením uživatele se příkazy `git` projektu dostanou jen k jeho vlastnímu repozitáři. Cizí veřejné repozitáře ([[R13]]) jdou stahovat bez přihlášení, a jen když má projekt povolenou jejich doménu ([[network/R5]]). Appka odmítne smazání větve a přepsání historie na GitHubu, aby agent nemohl zálohu zničit.
@schváleno: zákazník

## R8 · funkční · konzultant
Uložené verze mají jako autora uživatele připojeného účtu GitHub ([[R2]]), s adresou, která neprozrazuje jeho skutečný e-mail. Jméno a adresu nastaví appka sama, i po obnově prostředí ([[projects/R7]]). Kryptograficky se verze nepodepisují.

## R9 · funkční · zákazník
U neodeslaných změn ([[R5]]) detail projektu ([[ui/R3]]) klidným tónem řekne, že poslední změny ještě nejsou zálohované, a nabídne tlačítkem zkopírovat zprávu pro agenta, který projekt uvede do pořádku a zálohuje. Appka sama na pokyn uživatele nezálohuje, aby se neuložil rozpracovaný stav. Zálohu projektu jde v detailu vypnout: projekt se přestane odesílat a detail na nezálohované změny neupozorňuje; repozitář na GitHubu i soubory projektu zůstanou beze změny.

## R10 · funkční · konzultant
Má-li projekt při zapnutí zálohy ([[R3]]) už vlastní git, appka zachová jeho historii a uživatel zapnutí vždy potvrdí v okně appky, i když o ně požádal agent. Potvrzení říká, že se na GitHub odešle i celá dosavadní historie, včetně souborů z ní už smazaných. Není-li git napojený na žádný repozitář, appka založí nový soukromý. Je-li napojený na soukromý repozitář v účtu připojeného uživatele ([[R2]]), appka nabídne zálohovat do něj, nebo do nového soukromého. V ostatních případech (repozitář veřejný, cizí, firemní nebo mimo GitHub) appka zálohuje jen do nového soukromého a původní napojení ponechá beze změny. Nejde-li historii do zálohy bezpečně převzít, záloha se nezapne a appka řekne proč.
@schváleno: zákazník

## R11 · omezení · konzultant
Obsahuje-li stahovaný repozitář ([[R6]]) soubory chráněné podle [[projects/R16]], appka projekt stáhne bez nich a uživateli ukáže jejich seznam s vysvětlením, že mohou ve Windows samy spouštět příkazy. Uživatel si může jejich obsah zobrazit a po výslovném potvrzení je přidat; výchozí volba je nepřidat a agent o přidání rozhodnout nemůže. Vynechané soubory zůstanou v repozitáři na GitHubu beze změny a další uložené verze je nesmažou. Totéž platí pro chráněné soubory, které se do projektu dostanou pozdějším stažením změn z GitHubu. Splněno, když v automatickém testu chráněný soubor vložený agentem do uložené verze po stažení projektu nevznikne ve Windows bez potvrzení uživatele.
@schváleno: zákazník

## R12 · funkční · konzultant
Git jde v projektu používat i bez zálohy a bez účtu GitHub. Založí ho appka na žádost agenta přes MCP; agent sám ho ve složce projektu založit nemůže ([[projects/R16]]). Appka připraví `.gitignore` stejně jako v [[R3]] a nic nikam neodesílá. Agent pak pracuje s verzemi běžnými příkazy `git` ([[R4]]) jen na tomto počítači. Není-li připojený GitHub, mají verze jako autora obecné jméno a adresu, které nastaví appka. Má-li projekt git už založený, appka ho nechá beze změny. Detail projektu dál ukazuje, že projekt zálohovaný není. Pozdější zapnutí zálohy dosavadní historii zachová ([[R10]]).
@schváleno: zákazník

## R13 · omezení · konzultant
Cizí repozitáře nejde stáhnout přímo do složky projektu příkazem `git clone` ani jako submodul ([[projects/R16]]). Agent je stáhne do domova projektu mimo `~/project`. Tam buď zůstanou a projekt je odtud používá, nebo z nich agent zkopíruje potřebné soubory do projektu, bez jejich gitu a bez chráněných souborů, a ty se pak ukládají jako součást projektu. Repozitář v domově se nezálohuje a po obnově prostředí ([[projects/R7]]) ho agent stáhne znovu. Pravidla prostředí ([[mcp/R16]]) mu tento postup řeknou. Vlastní repozitáře uživatel stahuje jako projekty v okně appky ([[R6]]).
@schváleno: zákazník
