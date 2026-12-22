# Backlog

## B-3 Bezpečné volání cizích API
Stav: nápad
Popis: BoxMyBot by v budoucnu mohl agentům bezpečně zprostředkovat i volání cizích API. Uživatel by v okně appky nastavil adresu a přihlašovací údaje, appka by je doplňovala sama a agent by je nikdy neviděl, stejně jako dnes u GitHubu. Navazuje na obecný účel appky (req/purpose.md R3). Mimo dnešní rozsah; zadavatel to 11. 12. 2026 zmínil jen jako možnost do budoucna, rozsah ani priorita nejsou určené.

## B-5 Výroba vlastních šablon
Stav: nápad
Popis: Zadavatel odložil 11. 12. 2026. Uživatel by z hotového projektu jedním tlačítkem vyrobil šablonu (zip podle templates/R2 a R6) včetně nastavení a případné licence a mohl ji předat dál. Appka by před uložením vynechala hesla, hodnoty tajemství a historii gitu a ukázala, co šablona obsahuje. Přidávání a používání šablon už je v aktuálním rozsahu (oblast templates).

## B-6 Spouštění příkazů na vzdáleném serveru přes SSH
Stav: nápad
Popis: Zadavatel odložil 11. 12. 2026. Dnes appka umí se vzdáleným serverem jen přenášet soubory (SFTP, FTPS; req/remote.md). Návrh: nejvyšší oprávnění „i spouštět příkazy“, ve výchozím stavu vypnuté, s upozorněním, že agent pak smí na serveru vše, co přihlášený účet, i mimo zvolenou složku. Agent dostane stdout, stderr a návratový kód, přihlašovací údaje ne.

## B-7 Podpora běžných cloudových úložišť
Stav: nápad
Popis: Zadavatel 12. 12. 2026, směr: BoxMyBot jako centrální místo, přes které agenti bezpečně (v jeho rámci izolace a povolení) řeší lidem věci, ve kterých „plavou“. Podpora úložišť, která lidé znají nebo si snadno koupí (Google Disk/Dokumenty, Microsoft 365/OneDrive, Dropbox apod.). Musí stát na stejném bezpečnostním rámci jako dnešní BoxMyBot (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-8 Zálohy počítače na úložiště
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Zálohy počítače přes ověřené nástroje typu Borg/Vorta na úložiště podle B-7. Musí stát na stejném bezpečnostním rámci jako dnešní BoxMyBot (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-9 Správce hesel
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Podporovaná klíčenka typu KeePassXC napojená na prohlížeč, se zálohou na GitHub spolu se zálohou nastavení BoxMyBotu. Motivace: lidé mají hesla roztroušená (např. si je fotí do galerie a pak je hledají). Musí stát na stejném bezpečnostním rámci jako dnešní BoxMyBot (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-10 Zálohy fotek a hledání obličejů
Stav: nápad
Popis: Zadavatel 12. 12. 2026, stejný směr jako B-7. Zálohy fotek z mobilu i z disku na jedno místo a hledání obličejů ve fotkách. Musí stát na stejném bezpečnostním rámci jako dnešní BoxMyBot (povolení uživatelem, izolace, agent nedostane hesla). Zadavatel se k tomu chce vrátit a vyzkoušet to.

## B-11 Přidávání souborů do projektu
Stav: nápad
Popis: Zadavatel 12. 12. 2026: teď se neřeší, ale řešit se bude muset. Agenti (ChatGPT/Codex, Claude) neumí obrázek nebo soubor vložený do chatu uložit na disk. Když soubory do projektu vkládá appka jako kopii, chrání se tím i originály uživatele (podnět z bezpečnostní analýzy: příkaz agenta může přepsat jediné originály, např. fotky). Možnosti k rozhodnutí:
A) Appka soubory kopíruje do projektu ze správce souborů systému: místní nabídka „Odeslat do BoxMyBot“ (Windows Průzkumník „Odeslat do“, Mac rychlá akce ve Finderu, Ubuntu Soubory/Nautilus), Ctrl+C ve správci a Ctrl+V v okně appky, přetažení do okna. Appka se zeptá na projekt, originál nikdy nemění, agent přes MCP zjistí, co uživatel naposledy přidal.
B) Jednodušší: v projektu je adresář `upload` vynechaný z gitu (`.gitignore`). Uživatel tam soubory dává, agenti mají instrukce si je odtud jen vzít a použít jinde a domluvit se s uživatelem, jestli je z `upload` smazat, nebo nechat. Případně „garbage collector“: appka nebo agent upozorní, že položky v `upload` delší dobu nikdo nepoužil, a nabídne smazání.
Zadavatel neví, která varianta je lepší; je potřeba vyzkoušet, co je pro začátečníky nejpohodlnější.

## B-12 Rozšiřitelnost o doplňkové moduly
Stav: nápad
Popis: Námět zadavatele, směr zatím nerozhodnutý. BoxMyBot má sadu schopností a uživatel si do něj přidává moduly. Každý modul přidá agentovi přes MCP další nástroje (služby). Moduly se stahují z repozitáře (katalogu), podobně jako knihovny. Kdo modul nepotřebuje, nemá ho nainstalovaný a nezabírá mu místo (např. modely pro přepis řeči mají několik GB).
Příklady modulů: Linux (dnešní sandbox v QEMU; zadavatel se ptá, jestli by i Linux neměl být jen jedním z modulů, ne pevnou součástí appky); stříhání a převod videa a zvuku (FFmpeg); přepis řeči (Whisper) včetně práce s dlouhými přepisy; rozpoznávání obrazu (OpenCV, např. hledání obličejů ve fotkách); spolupráce se správcem hesel (KeePassXC); malý program, který stahuje záznamy přímo z Plaudu.
Souvislost: velká média (video, dlouhé nahrávky hovorů, přepisy) a pomalé zpracování obrazu a zvuku mají běžet přímo na počítači uživatele, ne v emulovaném Linuxu; na disk Linuxu se takové soubory nemají dostat. Otevřené: jak u nativně běžících modulů zachovat izolaci agenta (req/sandbox.md R3, R7) a kdo a jak bude moduly v katalogu ověřovat a podepisovat. Navazuje na B-7, B-9 a B-10.

## B-13 Podpis balíčků ověřeným vydavatelem
Stav: nápad
Popis: Zadavatel rozhodl, že zatím budou balíčky pro Windows, Mac i Linux nepodepsané a podpis se dořeší později (platform/R3, non-goals/R3).
Dosavadní záměr pro Windows: certifikát bezplatné služby pro open source projekty SignPath Foundation; jako vydavatele by systém ukázal tuto nadaci. Postup: přečíst podmínky na signpath.org/terms, mít veřejné repo a už vydanou (nepodepsanou) verzi, na stránce projektu zveřejnit pravidla podepisování a informaci o soukromí, podat žádost. Každé podepsání pak schvaluje člověk. Šablona má podpis přes SignPath také mezi odloženými.
Mac by vyžadoval placený účet Applu a ověření Applem. Pro Linux zatím záměr není.
Důvod vrátit se k tomu: varování nebo blokace systému či antiviru při instalaci u uživatelů.
Záložní cesta pro Windows, pokud bezplatný podpis nevyjde: placený certifikát. Jeho vyřízení trvá dny až týdny. Pokud zkouška u prvních uživatelů ukáže výrazné varování nebo blokaci Windows či Microsoft Defenderu (pravděpodobně Smart App Control), vyřešit podpis dřív, než verzi dostanou další lidé.

## B-14 Práce s videem (střih, titulky)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-15 Práce s fotkami a grafikou
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-16 Práce s dokumenty Office (texty, tabulky, prezentace)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-17 Napojení na e-mailovou schránku
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-18 Napojení na marketingové nástroje (e-mail marketing, sociální sítě, návštěvnost webu)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-19 Pravidelné úlohy, které se spouštějí samy
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-20 Podpora dalších chatbotů (např. Google Gemini)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-21 Práce na dálku
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah. Webový chatbot připojený k BoxMyBotu na uživatelově počítači. Poznámka: odporuje dnešní záruce, že se k appce nejde připojit z internetu. Před převzetím do požadavků je nutné výslovně rozhodnout, jak se s ní srovná.

## B-23 Doba trvání jednotlivých kroků diagnostiky
Stav: nápad
Popis: Zadavatel 21. 12. 2026. Diagnostika celého řetězce (req/ui.md R5, tlačítko v okně i `--test`) má u každého kroku vedle výsledku ukázat i to, jak dlouho trval. Délky kroků se mají zobrazit na obrazovce a zároveň zapsat do logu, aby je uživatel mohl poslat podpoře jako doklad (např. „tady Linux nabíhá 10 minut, je to nepoužitelné“).

## B-24 Volba uživatelského účtu před instalací, ne po ní
Stav: nápad
Popis: Zadavatel 21. 12. 2026. Dnes úvodní obrazovka po instalaci (req/ui.md R11) nabízí pokračovat v tomto účtu, nebo založit samostatný účet a appku nainstalovat znovu v něm. Zadavateli to nedává smysl: nainstalovat appku v jednom účtu a na konci zjistit, že má být jinde. Volba má padnout dřív, zvenku: při školení / návodu k instalaci se člověk rozhodne, jestli appku chce pod svým účtem, nebo pod samostatným, a podle toho se nainstaluje rovnou v tom správném. Úvodní obrazovka po instalaci zůstane jen kvůli souhlasu s licencí; volba účtu z ní zmizí úplně.
