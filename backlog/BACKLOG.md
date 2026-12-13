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

## B-7 Podpora běžných cloudových úložišť
Stav: nápad
Popis: Zadavatel 12. 12. 2026, směr: MCP Buddy jako centrální místo, přes které agenti bezpečně (v jeho rámci izolace a povolení) řeší lidem věci, ve kterých „plavou“. Podpora úložišť, která lidé znají nebo si snadno koupí (Google Disk/Dokumenty, Microsoft 365/OneDrive, Dropbox apod.). Musí stát na stejném bezpečnostním rámci jako dnešní Buddy (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-8 Zálohy počítače na úložiště
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Zálohy počítače přes ověřené nástroje typu Borg/Vorta na úložiště podle B-7. Musí stát na stejném bezpečnostním rámci jako dnešní Buddy (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-9 Správce hesel
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Podporovaná klíčenka typu KeePassXC napojená na prohlížeč, se zálohou na GitHub spolu se zálohou nastavení Buddyho. Motivace: lidé mají hesla roztroušená (např. si je fotí do galerie a pak je hledají). Musí stát na stejném bezpečnostním rámci jako dnešní Buddy (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-10 Zálohy fotek a hledání obličejů
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Zálohy fotek z mobilu i z disku na jedno místo a hledání obličejů ve fotkách. Musí stát na stejném bezpečnostním rámci jako dnešní Buddy (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-11 Přidávání souborů do projektu
Stav: nápad
Popis: Zadavatel 12. 12. 2026: teď se neřeší, ale řešit se bude muset. Agenti (ChatGPT/Codex, Claude) neumí obrázek nebo soubor vložený do chatu uložit na disk. Když soubory do projektu vkládá appka jako kopii, chrání se tím i originály uživatele (podnět z bezpečnostní analýzy: příkaz agenta může přepsat jediné originály, např. fotky). Možnosti k rozhodnutí:
A) Appka soubory kopíruje do projektu ze správce souborů systému: místní nabídka „Odeslat do MCP Buddy“ (Windows Průzkumník „Odeslat do“, Mac rychlá akce ve Finderu, Ubuntu Soubory/Nautilus), Ctrl+C ve správci a Ctrl+V v okně appky, přetažení do okna. Appka se zeptá na projekt, originál nikdy nemění, agent přes MCP zjistí, co uživatel naposledy přidal.
B) Jednodušší: v projektu je adresář `upload` vynechaný z gitu (`.gitignore`). Uživatel tam soubory dává, agenti mají instrukce si je odtud jen vzít a použít jinde a domluvit se s uživatelem, jestli je z `upload` smazat, nebo nechat. Případně „garbage collector“: appka nebo agent upozorní, že položky v `upload` delší dobu nikdo nepoužil, a nabídne smazání.
Zadavatel neví, která varianta je lepší; je potřeba vyzkoušet, co je pro začátečníky nejpohodlnější.

## B-12 Rozšiřitelnost o doplňkové moduly
Stav: nápad
Popis: Námět zadavatele, směr zatím nerozhodnutý. MCP Buddy má sadu schopností a uživatel si do něj přidává moduly. Každý modul přidá agentovi přes MCP další nástroje (služby). Moduly se stahují z repozitáře (katalogu), podobně jako knihovny. Kdo modul nepotřebuje, nemá ho nainstalovaný a nezabírá mu místo (např. modely pro přepis řeči mají několik GB).
Příklady modulů: Linux (dnešní sandbox v QEMU; zadavatel se ptá, jestli by i Linux neměl být jen jedním z modulů, ne pevnou součástí appky); stříhání a převod videa a zvuku (FFmpeg); přepis řeči (Whisper) včetně práce s dlouhými přepisy; rozpoznávání obrazu (OpenCV, např. hledání obličejů ve fotkách); spolupráce se správcem hesel (KeePassXC); malý program, který stahuje záznamy přímo z Plaudu.
Souvislost: velká média (video, dlouhé nahrávky hovorů, přepisy) a pomalé zpracování obrazu a zvuku mají běžet přímo na počítači uživatele, ne v emulovaném Linuxu; na disk Linuxu se takové soubory nemají dostat. Otevřené: jak u nativně běžících modulů zachovat izolaci agenta (req/sandbox.md R7, R10) a kdo a jak bude moduly v katalogu ověřovat a podepisovat. Navazuje na B-7, B-9 a B-10.
