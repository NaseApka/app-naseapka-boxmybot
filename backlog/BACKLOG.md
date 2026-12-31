# Backlog

## B-23 Doba trvání jednotlivých kroků diagnostiky
Stav: připraveno
Popis: Zadavatel 21. 12. 2026. Diagnostika celého řetězce (req/ui.md R5, tlačítko v okně i `--test`) má u každého kroku vedle výsledku ukázat i to, jak dlouho trval. Délky kroků se mají zobrazit na obrazovce a zároveň zapsat do logu, aby je uživatel mohl poslat podpoře jako doklad (např. „tady Linux nabíhá 10 minut, je to nepoužitelné“).

## B-33 Instalace prohlížeče do 2 minut
Stav: připraveno
Popis: Zadavatel 30. 12. 2026. Instalace prohlížeče ve virtuálním Linuxu projektu má na běžném počítači proběhnout ideálně do 2 minut, a to i ve virtuálu (VM).

## B-34 Nahlásit problém na Linuxu neuvádí antivirus
Stav: připraveno
Popis: Odložený drobný nález U-163 z vydání 0.3.0 (detail v ux/findings.md U-163). Na Linuxu text zprávy „Nahlásit problém“ obsahuje „antivirus“ bez hodnoty, přitom antivirus má smysl jen ve Windows; na Linuxu se nemá uvádět.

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

## B-15 Práce s fotkami a grafikou
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-17 Napojení na e-mailovou schránku
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-18 Napojení na marketingové nástroje (e-mail marketing, sociální sítě, návštěvnost webu)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-20 Podpora dalších chatbotů (např. Google Gemini)
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah.

## B-21 Práce na dálku
Stav: nápad
Popis: Pochází z README (sekce „Co je v plánu?“), Jarek 18. 12. 2026 přesunul mimo aktuální rozsah. Webový chatbot připojený k BoxMyBotu na uživatelově počítači. Poznámka: odporuje dnešní záruce, že se k appce nejde připojit z internetu. Před převzetím do požadavků je nutné výslovně rozhodnout, jak se s ní srovná.

## B-26 Nahrání souboru do webového formuláře v prohlížeči agenta
Stav: nápad
Popis: Z rozboru AI kurzu (25 lekcí pro netechniky) 29. 12. 2026; obecná funkce, ne jen pro kurz (audience/R1, purpose/R3). Agent v prohlížeči projektu (browser/R9) vybere soubor a nahraje ho do formuláře. Smí jen ze složky projektu a z ~/tmp (rozhodnutí člověka; stejný princip jako stahování do ~/tmp a zákaz přístupu mimo projekt podle projects/R4). Důvod: lekce 17 (zveřejnění příspěvků na sociálních sítích) a 18 (zveřejnění krátkých videí); bez toho agent obrázek ani video nezveřejní. Člověk: „musíme umět“.

## B-27 Plánované / opakované spouštění (otevřená úvaha)
Stav: nápad
Popis: Z rozboru AI kurzu 29. 12. 2026; obecná funkce. Otevřená úvaha, bez rozhodnutí a bez detailů. Možnosti k prověření: (a) využít plánované úlohy samotných agentů nebo jejich desktopových aplikací (Claude, ChatGPT) a jen to popsat, (b) plán (cron) v appce, který v čase spustí skript v Linuxu projektu, (c) plán v appce, který jen zobrazí upozornění „měl bys spustit agenta a udělat X“. Souvisí: Linux se po 30 min nečinnosti vypíná (sandbox/R11), appka nesmí zapisovat do nastavení agentů (mcp/R2). Důvod: lekce 22 (Automatizace opakovaných úkolů), částečně 17 a 19.

## B-28 Další připojené složky v projektu
Stav: nápad
Popis: Z rozboru AI kurzu 29. 12. 2026; obecná funkce. Uživatel k projektu připojí další složku z počítače, např. sdílený disk synchronizovaný OneDrivem/SharePointem nebo společnou složku (typicky ústava firmy) připojenou do více projektů zároveň; agent ji vidí uvnitř projektu jako běžnou složku. U každé připojené složky uživatel zvolí čtení, nebo čtení a zápis; výchozí je jen čtení (rozhodnutí člověka – ústavu či ceník má agent používat, ne nepozorovaně měnit, a změna se šíří do dalších projektů a ke kolegům). Předpoklad k potvrzení: připojená složka není součástí gitu ani zálohy projektu na GitHub. Důvod: lekce 24 (firemní znalosti na jednom místě pro celý tým) a lekce 3 (AI ústava sdílená mezi projekty). Sdílení s týmem se má dít přes sdílený disk, ne přes soukromé repozitáře na GitHubu.

## B-29 Práce s kancelářskými soubory a PDF
Stav: nápad
Popis: Z rozboru AI kurzu 29. 12. 2026; obecná funkce. Agent v Linuxu čte a upravuje docx, xlsx a pptx a vyrábí z nich PDF; předpoklad: vidí i náhled stránek, umí přepočítat vzorce a uložit stránku z prohlížeče jako PDF k tisku; nástroje jako doplněk instalovaný na žádost (addons/R1). Člověk předpokládá knihovny Pythonu; věrné PDF/náhled bude nejspíš chtít i převodní nástroj (např. LibreOffice) – volba nástrojů patří specifikaci. Makra VBA v Linuxu ověřit nejde, dokumentace to má říct. Důvod: lekce 10 (Excel), 11 (dokumenty), 13 (letáky), 14 (prezentace).

## B-30 Video – střih a přepis řeči (úvaha k dořešení)
Stav: nápad
Popis: Z rozboru AI kurzu 29. 12. 2026; obecná funkce. Střih a zpracování videa (ffmpeg z Debianu) a přepis řeči (např. Whisper) včetně titulků do videa; ideálně uvnitř Linuxu, pokud to výkonově nepůjde, tak mimo něj na počítači uživatele. Riziko: v pomalém softwarovém režimu Windows může být nepoužitelné; souvisí s rozporem U-126 (rychlý režim WHPX × AppContainer). Důvod: lekce 18 (krátká videa pro sítě z videa natočeného na mobil).

## B-31 Šablona projektu nese seznam povolených adres
Stav: nápad
Popis: Z rozboru AI kurzu 29. 12. 2026; obecná funkce. Šablona (templates/R2) obsahuje adresy, které projekt potřebuje; při založení projektu ze šablony je appka ukáže a uživatel je jedním kliknutím povolí, nebo zamítne. Další adresy navíc si agent vyžádá stávající cestou (network/R12). Důvod: každá lekce kurzu potřebuje jiné služby (analytika, sociální sítě, newsletter) a účastník má z jedné šablony dostat ukázkové soubory i potřebnou síť.

## B-32 Záložní (obnovovací) klíč autora šablony
Stav: nápad
Popis: Vedle hlavního podpisového klíče šablony (templates/R15) by autor měl ještě záložní klíč uložený mimo počítač (např. vytištěný); jeho veřejná část je v první verzi šablony a jen jím jde hlavní klíč zneplatnit nebo vyměnit. Důvod: dnes při krádeži soukromého klíče útočník podepíše cokoli i „řádně“ vymění klíč za svůj a autor nemá jak to zastavit (známý limit v templates/R15, řeší se jen novou šablonou s novým identifikátorem). Člověk 30. 12. 2026 zvolil jednoduchou variantu bez záložního klíče; tohle je pro případ, že se ukáže potřeba.

## B-35 Prohlížeč po odinstalaci a nové instalaci ukazuje „zabírá 0 MB“
Stav: vydáno ve 0.3.4
Popis: Nález U-164, odložený člověkem z vydání 0.3.0. Na Linuxu tester odinstaloval doplněk Prohlížeč a za ~2 s ho nainstaloval znovu; appka pak ukazovala velikost 0 MB. Implementátor ověřil, že odinstalace balíčky skutečně odstraní (3 kola včetně přerušené instalace, 177 balíčků, 939 MB), problém je tedy jen v zobrazené velikosti. Nejspíš vzniká po jiné předchozí historii (např. oprava appky nebo projektu), kdy balíčky v systému už byly. Testerův návrh: počítat velikost ze skutečně nainstalovaných balíčků. Mění to chování, takže to půjde přes spec. Neověřeno: přesný postup, který vede k 0 MB, Windows a macOS. Člověk ji vrátil do vydání 0.3.0, řeší se podle spec-2176b74f; do žádného balíčku ji nedávat.

## B-36 Testy na Windows s antiviry
Stav: nápad
Popis: Přidat testování appky na Windows s pěti nejrozšířenějšími antiviry (Česko i svět): 1. Microsoft Defender (výchozí ve Windows), 2. Avast Free (bez registrace; AVG má stejný motor, proto zvlášť ne), 3. ESET (jen placený, 30denní zkušební verze s e-mailem), 4. Bitdefender Free (účet Bitdefender Central), 5. Norton (jen zkušební verze). Pořadí je odhad (průzkumy AV-Comparatives 2026, OPSWAT, recenzní weby), spolehlivá aktuální čísla nejsou. Mimo výběr: Kaspersky (ruská firma, účet), McAfee (hlavně předinstalovaný na noteboocích). Co se ověřuje, zatím neurčeno.
