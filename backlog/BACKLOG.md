# Backlog

## B-2 Placený certifikát k podpisu verze pro Windows (záložní cesta)
Stav: nápad
Popis: Verze pro Windows se zatím vydává nepodepsaná (req/platform.md R3) a podpis certifikátem není v aktuálním rozsahu (req/non-goals.md R2). Pokud zkouška u prvních uživatelů ukáže výrazné varování nebo blokaci Windows či Microsoft Defenderu (pravděpodobně Smart App Control), podepisovat verzi pro Windows placeným certifikátem dřív, než ji dostanou další lidé. Bezplatný podpis pro open source podle req/TODO.md odpadl, placený certifikát je tedy jediná cesta. Vyřízení certifikátu trvá dny až týdny. Mac se podle rozhodnutí zadavatele z 11. 12. 2026 podepisuje jen místně, bez účtu Applu, a do této položky nepatří.

## B-3 Bezpečné volání cizích API
Stav: nápad
Popis: MCP Buddy by v budoucnu mohl agentům bezpečně zprostředkovat i volání cizích API. Uživatel by v okně appky nastavil adresu a přihlašovací údaje, appka by je doplňovala sama a agent by je nikdy neviděl, stejně jako dnes u GitHubu. Navazuje na obecný účel appky (req/purpose.md R3). Mimo dnešní rozsah; zadavatel to 11. 12. 2026 zmínil jen jako možnost do budoucna, rozsah ani priorita nejsou určené.

## B-4 Zamykání projektů
Stav: nápad
Popis: Zadavatel nápad 11. 12. 2026 odložil („teďka nebudeme dělat“).

Proč: agent v každém volání uvádí, ve kterém projektu pracuje (mcp/R1), a může uvést kterýkoli. Když se splete, může číst nebo měnit soubory jiného projektu. Svázat agenta s jedním projektem nejspíš nepůjde, protože Claude Desktop může používat jedno propojení pro víc rozhovorů najednou (neověřený předpoklad). Přenosy na vzdálený server jsou mezi projekty oddělené už dnes (remote/R7).

Navržené znění: Uživatel může projekt v okně appky zamknout a odemknout, agent to udělat nemůže. V zamčeném projektu agent nic nepřečte, nezmění, nespustí ani nepřenese; ve výpisu projektů (mcp/R6) vidí jen jeho název a že je zamčený. Pokus o práci v něm skončí chybou, která to vysvětlí, a nevyvolá dotaz na uživatele. Zamknutí ukončí běžící příkazy projektu; okno na to předem upozorní. Nový projekt je odemčený. Projekt, se kterým agent 14 dní nepracoval, se zamkne sám a okno to ukáže (ui/R2).

## B-5 Výroba vlastních šablon
Stav: nápad
Popis: Odloženo 11. 12. 2026 kvůli termínu 8. 1. 2027. Uživatel by z hotového projektu jedním tlačítkem vyrobil šablonu (zip podle templates/R2 a R6) včetně nastavení a případné licence a mohl ji předat dál. Appka by před uložením vynechala hesla, hodnoty tajemství a historii gitu a ukázala, co šablona obsahuje. Přidávání a používání šablon už je v aktuálním rozsahu (oblast templates).

## B-6 Spouštění příkazů na vzdáleném serveru přes SSH
Stav: nápad
Popis: Zadavatel odložil 11. 12. 2026. Dnes appka umí se vzdáleným serverem jen přenášet soubory (SFTP, FTPS; req/remote.md). Návrh: nejvyšší oprávnění „i spouštět příkazy“, ve výchozím stavu vypnuté, s upozorněním, že agent pak smí na serveru vše, co přihlášený účet, i mimo zvolenou složku. Agent dostane stdout, stderr a návratový kód, přihlašovací údaje ne.
