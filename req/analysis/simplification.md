# BoxMyBot – zjednodušení provozu a údržby

Revize pracovního stromu 25. 12. 2026 včetně rozpracovaných změn proti `95bad83`. Vycházím z požadavků v `req/` a návrhu v `spec/`. U několika nejčastějších operací připojuji i místa v kódu. Čísla řádků jsou orientační. Jde o statickou revizi. Počty operací lze odvodit z kódu, velikost zrychlení by bylo potřeba změřit.

**Doporučení.** Začít odstraněním dvojího výpočtu stavu Gitu a opakovaného načítání `state.yaml`. Obojí je vidět přímo v kódu. Pak upravit pravidla, kdy se má spouštět Linux a které projekty musí appka při jednotlivém požadavku kontrolovat.

Měřítkem je, zda člověk zvládne bezpečně začít do 30 minut, agent dostane jen povolený přístup a s malým počtem volání dokončí práci ([purpose/R1–R3](../purpose.md), [success-criteria/R2](../success-criteria.md) a R4). Požadavek [constraints/R6](../constraints.md) vylučuje krácení rozsahu kvůli termínu. Nejvíc se dá získat vynecháním práce na projektech, souborech a verzích, kterých se daná akce vůbec netýká.

Analýza je podklad pro rozhodnutí. Schválené požadavky zůstávají v [req](../README.md). Izolace podle [sandbox/R3, R7, R8 a R18](../sandbox.md) je pro všechny návrhy pevná podmínka. Při optimalizaci musí dál projít testy odpojení, odebrání přístupu, výměny složky a pádu Linuxu během zápisu podle [spec/runtime.md](../../spec/runtime.md#L122).

## 1. Sedm změn bez nového postupu pro uživatele

Pořadí vyjadřuje doporučenou prioritu. Přínos i náročnost jsou odhady. Čísla v závorce odkazují na podrobnosti níže.

| Priorita | Změna | Očekávaný přínos | Náročnost | Kde začít |
|---|---|---|---|---|
| 1 | Méně příkazů Gitu (1.3) | Velký u projektů s historií změn | Malá až střední | Kód |
| 2 | Načítání stavu appky (1.2) | Velký při více projektech | Malá až střední | Kód |
| 3 | Start a vypínání Linuxu podle potřeby (1.4) | Velký při práci na hostiteli | Malá až střední | Požadavky a specifikace |
| 4 | Měření velikosti domovů (1.5) | Velký u rozsáhlých prostředí | Malá | Specifikace a kód |
| 5 | Kontrola jen dotčeného projektu (1.1) | Střední až velký při více projektech | Malá | Požadavky a specifikace |
| 6 | Jeden export profilu (1.6) | Střední při ukončování práce | Střední | Specifikace zálohování |
| 7 | Generování části dokumentace (1.7) | Velký při údržbě osmi překladů | Střední | Příprava vydání |

### 1.1 Kontrolovat konkrétní projekt při volání a celý seznam na pozadí

**Změnit [projects/R17](../projects.md) a [`spec/features/projects/projects.md:25`](../../spec/features/projects/projects.md#L25).** Dnes obojí požaduje porovnat složky, stav a domovy v Linuxu také před každým požadavkem na jednotlivý projekt. K přečtení jednoho řádku ze souboru v A nemá být potřeba zjišťovat, zda má projekt B ještě domov.

**Navrhované znění části R17 o kontrolách**

> Před každým požadavkem appka ověří oprávnění a vazbu na konkrétní složku projektu. Pokud požadavek potřebuje Linux, ověří i prostředí tohoto projektu. Soulad všech projektů zkontroluje při startu a potom nejméně jednou za minutu, domovy při běžícím Linuxu. Zjištěnou ztrátu složky řeší hned.

Kontrolovat záměnu složky i při stejné cestě, vazbu na otevřený kořen a odmítnutí přístupu při nejistotě. Globální úklid nesmí rozhodovat, komu aktuální požadavek zpřístupní soubory. Kód už část práce odděluje. [`src/linux.rs:522`](../../src/linux.rs#L522) porovnává seznam uživatelů a [`src/tools.rs:1768`](../../src/tools.rs#L1768) řeší jeden projekt. Nezaváděl bych další plošné kontroly jen kvůli doslovnému splnění požadavku.

**Dopad.** Zmizí-li během práce v A složka projektu B, appka na to může upozornit až při příští minutové kontrole. Pokus pracovat s B musí selhat ihned. Výpis všech projektů dál může projít celý seznam.

### 1.2 Omezit opakované čtení stavu appky

**Úprava kódu, MCP rozhraní může zůstat stejné.** [`src/tools.rs:1768`](../../src/tools.rs#L1768) volá `change_state` kvůli tokenu, pak `stopped()` stav načte znovu a `log_call` na řádku 885 ho čte kvůli identifikátoru projektu. [`src/store.rs:447–475`](../../src/store.rs#L447) načítá YAML, při změnové operaci ho celý kopíruje a při každém načtení kontroluje všechny dvojice cest. Se 100 projekty a třemi načteními je to 14 850 porovnání dvojic ještě bez vlastní práce. `same_folder` přitom převádí obě cesty po složkách. Soubor se zapisuje jen při změně.

Pro `n` různých projektů připadá na jedno načtení `n × (n − 1) / 2` dvojic. Tabulka počítá pouze kontroly duplicit při třech načteních platného souboru. Počet načtení závisí na konkrétním nástroji a průběhu volání.

| Evidované projekty | Porovnání dvojic při třech načteních |
|---:|---:|
| 10 | 135 |
| 50 | 3 675 |
| 100 | 14 850 |
| 500 | 374 250 |

Z jedné kontroly předat dál ID projektu, klienta a výsledek ověření. U logování použít už zjištěné ID. Duplicitní cesty kontrolovat při načtení množinou se stejnými pravidly pro velikost písmen. Zachovat živý signál zastavení, odebrání oprávnění během práce a okamžitou kontrolu před zveřejněním výsledku. Pro první krok stačí vynechat opakované čtení kvůli logu a kvadratické porovnávání. Změnu úložiště bych kvůli tomu nezaváděl.

Ověřit i zamítnuté volání. Záznam musí zůstat použitelný bez ukládání tokenu a bez přisouzení požadavku nesprávnému projektu ([logging/R1–R4](../logging.md), [mcp/R22](../mcp.md)).

### 1.3 U Gitu počítat jen údaje, které odpověď skutečně použije

**Ponechat [mcp/R21](../mcp.md) a [github/R14–R16](../github.md).** Společná obsluha pro MCP a tlačítka v okně už je dobré rozhodnutí. [`spec/features/github/changes.md:36`](../../spec/features/github/changes.md#L36) požaduje aktuální stav v každé odpovědi. Ten agentovi ušetří další dotaz. Výpočet se dá zlevnit.

- [`src/git_changes.rs:623`](../../src/git_changes.rs#L623) v `show_diff` získá stav, ale na konci ho `answer` na řádku 881 získá znovu. Když agent zadá základ porovnání, první stav není potřeba. Jinak před výpočtem stačí určit hlavní větev. Na konci jednou sestavit aktuální stav.
- `status` a `read_branches_ahead` na řádcích 380 a 489 připravují i historii pro návrat v okně a tři příkazy na každou větev změny. U 20 větví jde o 60 položek navíc v dávce. Kód je už sdružuje pro přenos SSH ([`src/tools.rs:1358`](../../src/tools.rs#L1358)), Git ale stále vykonává jednotlivé příkazy. Nejprve vyřadit zahozené a přijaté změny z podrobného výpočtu. Historii návratů číst až pro `overview`. Název z historie hledat jen při chybějícím popisu.
- Po operaci měnící soubory získat čerstvý stav. Agent smí dál používat přímo příkazy Git, takže dlouhodobá kopie stavu by zastarávala.

V [dávce pro větve](../../src/git_changes.rs#L489) jde o ověření začlenění větve, počet commitů a historii jejich názvů. U větve, která už byla přijata, může být stále potřeba první údaj. Další dva lze vynechat. Zachovat výjimku pro právě otevřenou změnu i kontrolu, že jde o repozitář. Při měření počítat jednotlivé příkazy Gitu i počet dávek přes SSH, aby rozdělení jedné dávky na více volání nesmazalo úsporu.

### 1.4 Spustit Linux při první potřebě

**Sjednotit [sandbox/R9](../sandbox.md), [ui/R9](../ui.md), [ui/R13](../ui.md), [`spec/features/mcp/interface.md:16`](../../spec/features/mcp/interface.md#L16) a [`spec/features/sandbox/linux.md:59`](../../spec/features/sandbox/linux.md#L59).** Rozhraní říká, že první nástroj spouští Linux, i když řada nástrojů může odpovědět bez něj. [`src/tools.rs:1655`](../../src/tools.rs#L1655) už umí samotný seznam projektů získat z hostitele. Zapsal bych do zadání právě tohle chování.

> Linux se spustí při první operaci uživatele nebo agenta, která jej potřebuje. Pouhý výpis projektů, žádost o přístup, čtení a úprava souboru přímo v projektu ani zamítnuté volání jej nespustí.

| Operace | Spustit Linux podle návrhu? |
|---|---|
| Výpis projektů, žádost o přístup k existujícímu projektu | Ne |
| Čtení, úprava a hledání textu v `~/project` | Ne |
| Nastavení domény, výpis šablon | Ne |
| Nahrání existujícího souboru z projektu na vzdálený server | Ne |
| Práce v `~/tmp`, příkaz Pythonu, vývojový server | Ano |
| Snímek stránky nebo otevření prohlížeče | Ano |
| `remote_sync` se zdrojem ve verzi Gitu | Ano |

Stejnou logiku použít u vypínání ([sandbox/R11](../sandbox.md)). Samotné volání obsloužené na hostiteli by nemělo držet VM dalších 30 minut. Zachovat výjimky pro běžící úlohy, přenosy a ruční okno. Během čekání na povolení projektu se tím VM nepředehřeje. Porovnal bych čas do prvního dokončeného příkazu i počet startů při práci čistě se soubory. Při úpravě samotného textu tak VM může zůstat vypnutá.

V okně oddělit údaj o aktivitě agenta od běhu Linuxu. Agent může právě upravovat soubor a Linux může být vypnutý. Při souběžných požadavcích na Linux zachovat jeden společný start a pravidla čekání podle [sandbox/R10](../sandbox.md).

### 1.5 Měřit velikost domova jen podle potřeby

**[sandbox/R13](../sandbox.md), [`spec/features/sandbox/linux.md:24`](../../spec/features/sandbox/linux.md#L24), [`src/linux.rs:152`](../../src/linux.rs#L152).** Při aktivitě se až každých pět minut spouští `du -sxk /home/*/`. Cena roste i s počtem cizích neaktivních projektů plných závislostí. Údaj o obsazeném místě není potřeba k vlastní práci agenta.

Celkovou velikost disků ukazovat dál. Velikost konkrétního domova dopočítat při otevření detailu, pokud údaj chybí nebo je po práci zastaralý. Zobrazit dosavadní hodnotu s časem měření. Při vypnutém Linuxu jej kvůli velikosti nestartovat.

Příklad s deseti projekty obsahujícími `node_modules` a Python prostředí ukazuje rozdíl. Při práci v jednom projektu appka dnes může projít i všech devět neaktivních domovů. Po změně by zobrazení detailu A měřilo pouze A. Při otevřeném detailu lze ponechat dosavadní interval pro obnovení údaje, pokud v projektu proběhla práce.

### 1.6 Jeden export profilu při ukončení práce

**[browser/R12](../browser.md), [projects/R19](../projects.md), [`spec/features/browser/control.md:61–72`](../../spec/features/browser/control.md#L61), [uzavření projektu](../../spec/features/projects/closing.md#L5), [`spec/features/backup/settings.md:25,59`](../../spec/features/backup/settings.md#L25).** Zavření prohlížeče, odpojení profilu a uzavření projektu jsou tři důvody uložit stejný stav. Specifikace neurčuje, jak je sloučit. Trojí export je možné riziko návrhu, počet exportů v implementaci jsem neověřoval. Kontrola otisku na hostiteli dnes podle návrhu šetří odeslání na GitHub, ale až po vytvoření a přenosu archivu z Linuxu.

- Při jednom ukončení relace provést export nejvýš jednou. Odpojení a uzavření projektu převezmou výsledek, dokud profil nebyl znovu použit nebo změněn. Před dalším použitím profilu zajistit neměnnou kopii pro zálohu. Při výpadku sítě opakovat odeslání z chráněné zašifrované kopie. Okno musí rozlišit „čeká na odeslání“ a „zálohováno“.
- Upřesnit R12. Současný návrh při jediné změně odesílá celý změněný profil bez cache. Pokud to stačí, říct to výslovně. Ukládání rozdílů uvnitř profilu je podstatně složitější slib.
- Shodný obsah stačí k vynechání odeslání jen pro tutéž zálohu, existující archiv a stejného příjemce. Postup „Nový kód“ výslovně popisuje hesla a kontrolní hodnotu. Doplnit i profily. Ověřit obnovení nezměněného profilu z jiné zálohy i po změně kódu. Kde data chybí a nejdou přešifrovat, ukázat to uživateli.

Po neúspěšném exportu nebo po pádu s nejasným stavem považovat profil za potenciálně změněný. Při vypnuté záloze profilů žádný archiv pro zálohu nevytvářet. K dřívějším datům se z předchozího projektu nesmí nikdo dostat ani během opakování přenosu ([browser/R13](../browser.md)).

### 1.7 Generovat společnou část dokumentace MCP

**[documentation/R7](../documentation.md) a R14, [ui/R16](../ui.md), [`spec/features/app/documentation.md:32,39`](../../spec/features/app/documentation.md#L32).** Test už porovnává dokumentaci s `tools/list`. Ze stejného schématu při vydání vygenerovat názvy, typy, povinnost a uvedené výchozí hodnoty parametrů ve všech osmi verzích. Ručně překládat účel, postupy, příklady a řešení chyb. Nepřidávat druhý katalog rozhraní. Tam, kde schéma údaj nemá, uvést ho ve společné předloze. Web už dokumentaci přebírá.

Při změně jednoho parametru tak stačí aktualizovat schéma a případné vysvětlení. Kontrolu všech osmi jazyků zachovat nad výslednou příručkou. Při testu přidat do vzorového schématu volitelný parametr a ověřit, že se ve všech překladech objeví právě jednou a nezmění ručně psané příklady.

## 2. Rozpory a zbytečné výjimky v zadání

### Dodržet stávající pravidlo izolace místní sítě

**[network/R16](../network.md), [`spec/features/network/domains.md:22`](../../spec/features/network/domains.md#L22) a 107, [`spec/entities.md:110`](../../spec/entities.md#L110), [`spec/macos.md:59`](../../spec/macos.md#L59), [`src/gate.rs:395`](../../src/gate.rs#L395).** Požadavek místní síť pro provoz Linuxu zakazuje i u povoleného jména. Specifikace povoluje ručně zadané přesné jméno a kvůli tomu eviduje, kdo doménu původně navrhl. Kód toto rozlišení používá.

Zachovat zákaz podle R16 a sladit s ním specifikaci, implementaci a akceptační kritérium 10. Odpadne evidence `agent_originated_domains`, zvláštní chování při opětovném zadání výjimky a část rozdílů mezi UI, YAML a žádostí agenta. Zachovat kontrolu skutečného cíle každého spojení, povolení podle projektu i lokální zveřejnění serveru. Samostatně nakonfigurované vzdálené servery obsluhuje appka mimo Linux. **Reálná změna chování** nastane u člověka, který již přes tuto výjimku přistupuje z VM na interní server.

### Opravit matici měření bez oslabení cílů

**[sandbox/R17](../sandbox.md), [`spec/runtime.md:89`](../../spec/runtime.md#L89), [`spec/macos.md:40`](../../spec/macos.md#L40).** Specifikace srovnává dva způsoby přenosu v témže sestavení. Stará aplikace 0.1.1 není potřeba. Zbývá požadavek na softwarovou emulaci i na Macu, kde ji návrh vůbec nenabízí. Stačí psát „na každém podporovaném systému ve všech režimech virtualizace, které na něm aplikace podporuje“. Nemá smysl vytvářet zvláštní verzi pro měření režimu, který nikdo nedostane.

### Sjednotit pravidla pro zastavení práce a přístup ke katalogu šablon

**[ui/R14](../ui.md) a [`spec/ui.md:73`](../../spec/ui.md#L73).** Po stisknutí Zastavit práci bych odmítl i `list_projects`, jak požaduje R14. Jedna kontrola při vstupu do obsluhy nástrojů, před startem Linuxu, vytvořením žádosti a obnovením platnosti tokenu. Zvlášť zůstává přerušení již běžící práce. Samotné spojení MCP může zůstat otevřené.

**[mcp/R1](../mcp.md), [templates/R7](../templates.md) a [`spec/features/mcp/interface.md:5,62`](../../spec/features/mcp/interface.md#L5).** Sjednotit výčet operací bez projektu. Pokud má agent vybírat ze šablon i před založením projektu, výslovně povolit čtení katalogu a promptu podle ID šablony. Čtení podle projektu dál vyžaduje token. Opravit i testy a společný úvod příručky. Jinak bude jedna část appky požadovat token k projektu, který ještě nevznikl.

### Nekopírovat celé nastavení Codexu do schránky

**[mcp/R2–R3](../mcp.md), R20, [`spec/features/mcp/connection.md:44–46`](../../spec/features/mcp/connection.md#L44), [`src/agent_setup.rs:54`](../../src/agent_setup.rs#L54).** Při prvním propojení nabídnout jen vlastní tabulku k připojení na konec souboru. Existující konfiguraci lze přečíst kvůli kolizím. Když je propojení správně, říct „Už je nastaveno“. Pro případy, kdy je potřeba oprava, ukázat přesně dotčený blok. Zachovat ruční potvrzení a ověření spojení. Odpadne přenos cizích nastavení přes schránku a riziko přepsání změny udělané mezi kopírováním a vložením. Vyzkoušet s nováčky, zvlášť opravu nestandardně zapsané konfigurace. Pokud je oprava složitější, omezit změnu na první propojení.

## 3. Čekání a přenosy

### Rozlišit čekání na uvolnění prohlížeče a dlouhé stažení

**[browser/R5](../browser.md) a R9, [`spec/features/browser/control.md:19,49,86`](../../spec/features/browser/control.md#L19), [`spec/features/mcp/connection.md:44`](../../spec/features/mcp/connection.md#L44), [`src/agent_setup.rs:19`](../../src/agent_setup.rs#L19).** Na dokončení krátkého snímku se vyplatí počkat. Když jiný projekt drží dlouhou interaktivní relaci, vrátit `browser/busy` rovnou, bez jména projektu. Dnes je předepsáno 30 sekund, přitom nečinná relace agenta může trvat deset minut. Aktualizovat kritérium 11. Nevýhodou bude další pokus, pokud druhá relace skončí za pár sekund.

Pro `browser_download` návrh dovoluje pět minut, ale konfigurace Codexu čeká 240 sekund. Nejjednodušší je sladit čas pro celé volání včetně přípravy a předání výsledku. Po zahájení stahování už agent nemá slepě opakovat kliknutí. Zkouška s pomalým přenosem musí skončit jedním kliknutím a jednoznačnou odpovědí.

### Oddělit přenos změn od bezpečného mazání na serveru

**[remote/R1](../remote.md), R3, R5, [`spec/features/remote/files.md:49–51`](../../spec/features/remote/files.md#L49).** S verzí z Gitu může i `dry_run` číst celý vzdálený obsah souborů stejné délky. Nejdřív změřit objem dat na běžném webu. Použít spolehlivý otisk ze serveru, pokud ho příslušné spojení poskytuje, jinak ponechat porovnání obsahu. Pouhá shoda délky by při návratu ke staré verzi vynechala změny.

Důležitější je rozdíl mezi „appka nahrála“ a „appka vytvořila“. Přepsáním uživatelova dříve existujícího souboru se nesmí získat právo ho příště smazat. Evidence `uploaded_paths` podle dnešního popisu nestačí. Evidovat pro mazání pouze prokazatelně vytvořené soubory a při nejistotě je přeskočit. FTPS pro cizí servery má vlastní účel i po změně přenosu do VM.

## 4. Další zjednodušení, která by uživatel pocítil

Tady už jde o volbu produktu. Každá položka má konkrétní cenu pro uživatele.

| Návrh | Co odpadne | Co člověk pozná | Doporučení |
|---|---|---|---|
| Vynechat jméno programu, který obsadil port. [network/R1](../network.md), [`spec/features/network/published-servers.md:13–15`](../../spec/features/network/published-servers.md#L13) | Zjišťování vlastníka portu pro jednotlivé OS a jeho testy | Stálý i náhradní port, vysvětlení i návrat fungují dál. Při ručním řešení kolize si sám zjistí, co port drží. | Škrtl bych jako první. |
| Záloha patří jednomu počítači, při obnově lze vybrat libovolnou. [backup/R1](../backup.md), R7, [`spec/features/backup/settings.md`](../../spec/features/backup/settings.md) §Více záloh | Rozhodování, který z více počítačů právě přepsal společnou zálohu. Každý zapisuje jen do své složky ve stejném repozitáři. | Uživatel s jedním počítačem pracuje stejně. Po přechodu na nový přístroj zůstane i stará záloha. Dva stroje už střídavě neaktualizují jeden stav. | Doporučuji, pokud sdílený poslední zápis není výslovný pracovní postup. Zachovat společný kód i ochranu souběžných zápisů do repozitáře. |
| Uložit úvodní text a pokyny při založení projektu. [templates/R5–R8](../templates.md), [`spec/features/templates/templates.md:34,42,50`](../../spec/features/templates/templates.md#L34) | Dohledávání původní verze šablony jen kvůli promptu | Po aktualizaci fungují původní pokyny. Po odebrání šablony by mohly zůstat, zatímco specifikace dnes říká, že přestanou být dostupné. | Uchovat v datech appky mimo projekt. Výslovně dohodnout mazání a obnovu této kopie včetně dopadu licence. |

## 5. Co ověřit před dalšími škrty

- **Disk VM.** [sandbox/R13](../sandbox.md) požaduje skutečné vrácení místa. [`spec/features/sandbox/linux.md:22`](../../spec/features/sandbox/linux.md#L22) počítá s průběžným uvolňováním, `fstrim` a podmíněným přepisem obrazu. V [`src/vm_process.rs:947`](../../src/vm_process.rs#L947) vstupuje do rozhodnutí délka souboru. U řídkého souboru může být výrazně větší než skutečně zabrané místo. Na Macu se používají řídké obrazy `.img` a [`spec/macos.md:39`](../../spec/macos.md#L39) připouští nevrácené místo jako známý limit. To samo požadavek R13 nesplňuje. Na každé platformě změřit fyzicky obsazené místo před a po vypnutí i dobu vypnutí. Kde bez přepisu projde test 5 GB / 200 MB i opakovaně, vynechat tam přepis při běžném vypnutí. Pojistku neodstraňovat naslepo.
- **Diagnostika a vydání.** [`spec/features/app/diagnostics.md:18`](../../spec/features/app/diagnostics.md#L18) dává člověku v příkazové řádce 60 s na otevření stránky. V automatizovaném běhu, který na člověka nečeká, krok rovnou označit jako přeskočený. Zachovat skutečný test běžného prohlížeče v ověřování vydání ([ui/R10](../ui.md)). Neskracovat kontrolu obnovy po aktualizaci, licencí a otisků balíčků. Windows ZIP má podle [`scripts/release.py:177`](../../scripts/release.py#L177) účel i při přípravě otisků.
- **Doplňky a žádosti.** Sloučení žádostí o tentýž doplněk už je navržené v [`spec/features/app/addons.md`](../../spec/features/app/addons.md). Zachovat. Se startem Linuxu lze sdílet čekání a pravidlo, že opakování je bezpečné pouze před provedením operace. Souhlasy pro konkrétní projekty, domény a servery dál vyhodnocovat samostatně.
- **Přístup k souborům.** Zdrojové soubory a hotové výsledky ponechat přímo v projektu na hostiteli. Závislosti, databáze, cache a mezivýsledky patří do pracovního domova v Linuxu ([projects/R3](../projects.md), R20). Zrušení pomalejšího SFTP přes SSH by podle [`spec/runtime.md:78–87`](../../spec/runtime.md#L78) odstranilo i cestu pro nedostatek nebo poruchu datových portů. Přímý přenos i záložní cesta mají sdílet pravidla přístupu. Pro Vite zachovat oznámení změn z hostitele a sloučit opakované události nad týmž souborem nebo adresářem v limitu [projects/R12](../projects.md).
- **Bezpečnost a paměť.** Ponechat oddělené jádro a okno kvůli limitu v klidu ([platform/R8](../platform.md), R16), izolaci virtuálního stroje a projektů bez práv správce, tokeny, kontrolu cíle spojení a oddělení hesel GitHubu ([github/R4](../github.md), R7). Snímky lokální stránky nesmějí zdědit přihlášení z uživatelova profilu ([browser/R1–R5](../browser.md), R13). Provozní a bezpečnostní záznamy mají různou dobu uchování a význam ([logging/R1–R4](../logging.md)). Sdílet maskování a zápis, zachovat rozdílná pravidla.

U existujících symbolických odkazů a junctions zachovat [projects/R14](../projects.md) a [kontroly skutečného cíle](../../spec/features/projects/files.md#L13). Plošný zákaz by mohl rozbít stávající projekty a stále by bylo nutné řešit výměnu cesty během přístupu.

## 6. Jak rychle poznat, zda změny pomohly

| Zkouška před a po | Co sledovat |
|---|---|
| Výpis projektů, povolení, 100 krátkých čtení. Opakovat s 1 a 100 evidovanými projekty. | Starty VM, načtení YAML, kontroly cizích projektů, medián a 95. percentil odezvy. Během série odebrat token a zastavit práci. |
| Stejný rozdíl v repozitáři s 0 a 20 větvemi změn včetně uzavřených | Počet příkazů Git, čas, shodu výsledku, správné chování po změně provedené přímo Gitem. |
| Práce v malém A vedle neaktivního B s velkým množstvím závislostí | Počet průchodů B, zatížení v klidu a čas prvního příkazu po studeném startu. |
| Zavřít projekt s profilem, odpojit síť, obnovit ji, změnit kód a provést obnovu | Jeden export za stejné ukončení, žádné hlášení úspěchu před uložením, obnovení dat profilu i po změně kódu. |
| Přejmenovat složku B během práce v A a hned požádat o B | Okamžité odmítnutí přístupu, upozornění do minuty. Ověřit i náhradu složky při stejné cestě během otevřené relace. |
| Změnit schéma nástroje MCP a sestavit osm příruček | Shoda parametrů, typů a povinnosti, zachování překladů a příkladů. |
| Přepsat existující soubor na vzdáleném serveru a pak ho vynechat při srovnání s mazáním | Cizí soubor zůstane zachovaný. Při zkoušce návratu ke staré verzi ověřit i odlišný obsah stejné délky. |

Pro srovnání výkonu držet stejná data, počítač a režim virtualizace. Studený start hodnotit odděleně od běžné odezvy. Uvést i počet operací, aby bylo možné rozlišit úsporu práce v appce od zrychlení samotného přenosu souborů.
