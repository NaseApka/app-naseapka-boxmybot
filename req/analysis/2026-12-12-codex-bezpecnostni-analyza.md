# MCP Buddy před prvním školením

**Autor posudku** · Codex (OpenAI)  
**Datum** · 12. 12. 2026  
**Stav** · Bezpečnostní analýza požadavků, návrhy k rozhodnutí

## Zadání

*Redakčně zkrácené shrnutí zadání uživatele.*

Projdi požadavky MCP Buddy jako bezpečnostní analytik. Zpochybni jejich předpoklady, najdi logické rozpory a posuď, jestli je celý záměr dobrý nápad. Hledej zejména škody, které mohou nastat i při přesném splnění požadavků. V této fázi se drž pouze požadavků. Specifikace a implementace přijdou na řadu později. Instrukce samotné lekce se řeší zvlášť.

Buddy má sloužit běžným lidem, kteří si během školení s pomocí AI vytvoří web na vlastním počítači. Dnešní nástroje po nich často chtějí měnit řadu technických nastavení a povolovat nebezpečné režimy. Cílem je jednorázová instalace, klidně jedním příkazem v terminálu, následné automatické aktualizace a minimum dalších technických rozhodnutí.

Posuď, zda výchozí prostředí ochrání člověka, který postupuje běžným způsobem a do nastavení zvlášť nezasahuje. Python a další nástroje pro práci na projektu mají běžet odděleně. Nesmějí se mu instalovat do systému ani ohrozit jeho soubory. Hlavní obavou je, aby hromadná distribuce na školeních nevytvořila cestu pro malware nebo napadení osobních počítačů.

Vezmi v úvahu také budoucí analýzu tabulek včetně Excelu a případně střih videa. Zvaž, jaké bezpečnostní podmínky musí splnit služby běžící mimo omezený Linux, například vestavěný prohlížeč, pokud kvůli paměti nebo rychlosti emulace QEMU nebude praktické spouštět všechny nástroje uvnitř.

## Závěr

**Doporučuji pokračovat ve vývoji. Hromadnou instalaci na osobní počítače podle dnešních požadavků bych neschválil.** I kdyby vývojář splnil každou popsanou kontrolu, účastník by mohl přijít o práci, předat data mimo počítač nebo dát agentovi přístup k dalším projektům. K tomu nemusí být chyba v Linuxu ani v emulátoru.

Posouzení pokrývá všech 19 souborů v [req](../), z toho README a TODO jen jako kontext. Odkazy typu R1 označují požadavky v uvedeném souboru. Jde o návrhy k rozhodnutí. Specifikaci, zdrojový kód, sestavený program ani skutečnou konfiguraci klientů jsem neposuzoval. Nejde o tvrzení, že v hotovém programu došlo k napadení.

## Co by měl účastník dostat

> Vyberu jeden projekt. Buddy v něm dovolí agentovi pracovat a spouštět nástroje v odděleném Linuxu. Do mého systému nenainstaluje Python ani v něm nespustí příkazy z projektu. Výsledek si bezpečně prohlédnu. Práci můžu zastavit a vrátit. O přístupu k jinému projektu, záloze a zveřejnění rozhoduji zvlášť. Předem vím, co může číst moje AI.

To je **navržený cílový slib**. Platí pro ověřený způsob připojení agenta, aktualizovaný počítač a běžný účet. Samostatný účet může pomoci navíc. Základní ochranu musí dostat i ten, kdo pokračuje ve vlastním účtu. Počítám s omylem agenta, nedůvěryhodným balíčkem, obsahem webu i pokynem ukrytým v podkladech. Správné chování modelu ani přečtení varování nesmí být podmínkou ochrany. Viz [OWASP k nepřímým instrukcím a oprávněním nástrojů](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html).

Mimo tento slib je již napadený operační systém, libovolný škodlivý program s plnými právy uživatele a vědomé spouštění exportovaného programu mimo Buddy. I v těchto případech má smysl omezit škody. Běžné otevření náhledu, přidání šablony nebo instalace aktualizace naopak patří **dovnitř** slibu. Výluka v [constraints R4](../constraints.md) dnes zahrnuje i činnosti nutné k použití produktu.

**Zachovat** instalaci bez správce, zprostředkování přístupu k souborům a síti, odmítnutí startu bez izolace, ochranu při změnách odkazů, rozhodování uživatele mimo MCP a oddělení přihlášení ke GitHubu od Linuxu. To jsou užitečné stavební kameny.

## Co brání bezpečnému výchozímu provozu

### 1. Kdo vybírá projekt

[purpose R1–R2](../purpose.md), [projects R1, R4, R17](../projects.md), [mcp R1, R5–R9](../mcp.md), [ui R7, R8, R13](../ui.md)

Účastník má ve složce dva weby. Požádá o úpravu prvního. Agent smí vypsat oba a v dalším volání jmenovat druhý. Kontrola „uvnitř kořene“ uspěje i při úpravě nesprávného webu. Oddělení linuxovými uživateli nepomůže, když si agent volí, za kterého pracuje. Navíc stejné místní uživatelské konto dnes stačí k připojení a zobrazené jméno klient hlásí sám.

**Požadovat** výchozí prázdný pracovní prostor a zpřístupnění jediného projektu konkrétnímu schválenému připojení. Další složky se samy nezpřístupní ani při pozdějším vytvoření. Bez další volby uživatele nesmí klient zjistit ani názvy jiných projektů, využít jejich síť, zálohy, servery či běžící úlohy. Změna jména klienta ani nové připojení právo nepřenese. Návrat jiného obsahu na stejnou cestu nesmí potichu obnovit stará oprávnění. Připojení k jiné složce vyžaduje nové rozhodnutí o citlivých právech.

### 2. Připojený agent může mít i druhou cestu

[mcp R2–R5, R20](../mcp.md), [projects R16](../projects.md), [ui R5, R11](../ui.md), [success-criteria R4](../success-criteria.md)

Zelená kontrola připojení dokládá, že agent umí Buddy použít. Nevypovídá o tom, co umí vedle něj. I doporučené nastavení R20 dovoluje přímé zápisy ve složce projektu. Tím není zajištěna ochrana nastavení editorů a agentů z R16. Přímý zápis se také nemusí řídit zastavením práce v Buddy.

**Požadovat** pro doporučený postup práci s projektem výhradně přes Buddy. U každé podporované kombinace klienta, režimu a systému ověřit, že klient bez Buddy nedokáže spustit příkaz na počítači, přímo měnit projekt ani získat další data či nástroje mimo schválený rozsah. Zahrnout i aktualizaci klienta. Není-li účinné omezení doložitelné, spojení neoznačit za chráněné a nepoužít pro školení. Buddy sám nemůže slíbit kontrolu nad nezávislou aplikací. Globální změny nastavení klienta musí mít srozumitelný dopad a možnost návratu.

### 3. Software emulující počítač musí být sám omezený

[sandbox R1–R3, R7–R8](../sandbox.md), [projects R2–R3, R6, R15–R16](../projects.md), [platform R1](../platform.md)

Podle [bezpečnostních pravidel QEMU](https://www.qemu.org/docs/master/system/security.html) se na softwarovou emulaci TCG nelze spoléhat při izolaci nedůvěryhodného hostovaného systému. Týká se to plánovaného softwarového režimu na Windows a náhradního režimu na Ubuntu. Samo o sobě to nedokazuje únik z Buddy. R7 správně počítá s další izolací, například [AppContainer ve Windows](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation). Připouští ale výklad, že emulátor může přímo k celému kořeni, kdežto R3 vyžaduje zprostředkování. R8 výslovně připouští, že při ovládnutí Linuxu agent uvidí všechny projekty. Stejnému člověku může patřit školní pokus i firemní data.

**Požadovat** stejné následky na každé platformě i při úplném ovládnutí Linuxu, v softwarovém režimu i procesu emulátoru. Nejvýš práva právě svěřeného projektu, stále s kontrolou chráněných souborů a sítě. Žádné přímé oprávnění k celému kořeni, cizím domovům, instalaci, aktualizacím, účtům ani změně pravidel. Buddy ověřuje každou žádost z nedůvěryhodného prostředí podle práv, která sám přidělil. Nelze-li to při souběhu zajistit, nesmí souběh rozšířit přístup. Znovu rozhodnout o schváleném limitu R8. Pomalost ani nedostatek paměti neopravňují k náhradnímu spuštění na hostiteli.

### 4. První příkaz a všechny budoucí aktualizace

[platform R2–R5, R7, R9–R11, R13–R14](../platform.md), [non-goals R2](../non-goals.md), [ui R8](../ui.md), [success-criteria R5](../success-criteria.md)

R14 požaduje ověřit balíček. Zůstává otázka, kdo ověří úplně první program, který kontrolu provádí. Jestliže tentýž zdroj dodá příkaz, ověřovací údaje i program, jeho kompromitace může zasáhnout celý kurz. Podpis balíčku a přijetí vydavatele operačním systémem jsou dvě různé kontroly. R3 váže potřebu podpisu na viditelnost varování. R10 učí uživatele žádat AI o výjimku pro zablokovaný program. To bych vypustil.

**Požadovat** ověření původu před prvním spuštěním staženého kódu včetně instalátoru. Samotné ovládnutí místa pro stahování nesmí stačit k vydání programu. Při blokaci bezpečně skončit bez výjimky, vypínání ochrany či odklikávání varování. Jeden příkaz může zůstat, pokud tyto podmínky splní.

Aktualizace má dnes jedno potvrzení. Pro automatické bezpečnostní opravy požadovat ověření všech součástí, odmítnutí odvolané či podstrčené starší verze, zvládnutí ztráty podpisového klíče, přerušení instalace i dlouhé nedostupnosti oprav. Oprava nesmí rozšířit dřívější souhlasy. Před distribucí určit odpovědnost a lhůty oprav včetně emulátoru a prohlížeče. Při ukončení podpory musí uživateli zůstat data, export a odinstalace, bez trvale běžící nepodporované služby. Viz [bezpečnostní cíle The Update Framework](https://theupdateframework.io/docs/security/).

Podporu vázat na konkrétní vydání systému, které ještě dostává bezpečnostní opravy. Běžná podpora [Windows 10 Home a Pro](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro) skončila 14. 10. 2025. Samotné označení „Windows 10“ v R1 pro leden 2027 nestačí.

### 5. Bezpečný náhled potřebuje i člověk

[browser R1–R5](../browser.md), [network R1, R13–R14](../network.md), [ui R10](../ui.md), [constraints R4](../constraints.md)

Agent má omezený prohlížeč pro snímky a chyby. Účastník dostane adresu do běžného prohlížeče, kde podle R14 síťová omezení neplatí. Tentýž web tak smí při obyčejném prohlížení kontaktovat další služby. Místní adresa omezuje dostupnost z jiných počítačů. Sama neurčuje, která stránka smí místní server oslovit. [Pravidla prohlížečů pro komunikaci mezi weby](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy) rozlišují odeslání požadavku a přečtení odpovědi.

**Požadovat** jako běžné tlačítko interaktivní izolovaný náhled se stejnými omezeními jako pro agenta. Bez osobního profilu, přihlášení, místních souborů, dalších místních služeb, spouštění vnějších aplikací a přenosu stavu mezi projekty. Jen oprávněný náhled smí komunikovat s konkrétním serverem. Stálý port není oprávnění. Po ukončení přístup zanikne. Běžný prohlížeč případně nabídnout jako vědomé opuštění ochrany, bez nutnosti pro dokončení úlohy či diagnostiky.

### 6. Co se může dostat z počítače ven

[purpose R3](../purpose.md), [projects R9–R11](../projects.md), [mcp R7–R8, R16–R20](../mcp.md), [network R2–R5, R12, R15–R18](../network.md), [sandbox R5](../sandbox.md)

**Tři různá rozhodnutí se dnes snadno zamění.**

- **Předat obsah agentovi.** I s úplně vypnutou sítí Linuxu může agent dostat text souboru, obrázek nebo výstup příkazu. U cloudového klienta mohou odejít k poskytovateli AI. Před připojením musí být jasné, že agent může číst celý svěřený projekt. Pro práci s tabulkou patří do projektu jen vybraná kopie. Pokud má služba slíbit místní zpracování bez předání obsahu AI, dnešní obecné čtení souborů tento slib neumožňuje.
- **Svěřit hodnotu programu.** R9 slibuje, že agent hodnotu nezíská, R10 ji předá jeho příkazům a R11 přizná opak. Maskování v R19 omezí náhodné vypsání. Kód, který hodnotu dostane, s ní může nakládat a uložit ji do projektu. Přihlašovací údaje k účtům a službám musí zůstat mimo dosah kódu. Buddy má pro projekt provést jen povolenou operaci. Hodnoty záměrně předané kódu považovat za sdílené s agentem a všemi spuštěnými závislostmi. Ve výchozím režimu je nepředávat.
- **Povolit přístup ke službě.** Povolená doména neurčuje, který balíček je bezpečný, komu patří konkrétní obsah ani co smí odejít. I [dokumentace pip](https://pip.pypa.io/en/stable/topics/secure-installs/) upozorňuje na spouštění kódu z distribucí. Získání potřebných balíčků nemá dát projektu obecné síťové právo ke službě ani možnost měnit prostředí ostatních projektů. Běžnou práci zvládnout s připravenou, ověřenou sadou závislostí. Pro každou další výjimku ukázat vlastní srozumitelný popis důsledku, odděleně od zdůvodnění napsaného agentem.

Trvalé povolení v R12 je příliš široký výchozí stav. Nabídnout nejdřív dočasné povolení k nezbytnému účelu. Nezaručovat chování šifrované služby jen podle začátku spojení v R16. Obecné TCP a vzdálené příkazy vyžadují zvláštní rozhodnutí. Odebrání oprávnění musí zastavit i probíhající spojení a čekající operace. Platí také pro prohlížeč a síťové služby prováděné přímo aplikací.

### 7. Příkaz uvnitř Linuxu pořád může zničit práci na skutečném disku

[projects R3, R6–R8, R14, R16](../projects.md), [github R5, R12, R14](../github.md), [mcp R14–R15, R21](../mcp.md), [sandbox R11–R12](../sandbox.md), [platform R8](../platform.md), [ui R6, R13](../ui.md)

Účastník přidá jediné kopie fotografií. Příkaz je při zpracování omylem přepíše. Všechna pravidla přístupu k adresářům přitom mohou fungovat přesně podle zadání. Koš při smazání projektu, reset Linuxu ani pokyn agentovi uložit hotový krok nezaručují obnovu těchto originálů. Totéž platí pro soubory vynechané z gitu.

**Požadovat** ochranu originálů a návrat před první i další škodlivou změnu bez pomoci agenta, gitu nebo cloudu. Výchozí práce na kopii, případně obnovitelný stav mimo dosah agenta. Jasně vymezit dobu a kapacitu obnovy. Když bezpečnou kopii nelze vytvořit, originál se nezmění.

Vždy dostupné **Zastavit práci** musí zablokovat nová volání, ukončit rozpracované úlohy včetně pozadí, náhledy a přenosy a zabránit samočinnému obnovení dalším voláním. Samotné vypnutí Linuxu nestačí. Uživatel uvidí, co již odešlo a co lze vrátit. Omezit i celkovou spotřebu procesoru, paměti, disku, počet procesů a dobu běhu na pozadí. Ponechat prostor pro systém a obnovu. Limit odkládacího souboru neomezuje růst projektu, domova ani protokolů.

## Co musí platit před zpřístupněním dalších funkcí

Následující body podmiňují vydání, pokud jsou funkce součástí dodávky. Podle [constraints R6](../constraints.md) není kvůli termínu možné rozsah jednostranně zúžit. Schování tlačítka v začátečnickém režimu podle [ui R12](../ui.md) samo o sobě neomezuje oprávnění MCP.

| Oblast | Co by uživatele mohlo překvapit | Co požadovat |
|---|---|---|
| [GitHub R2–R5, R7, R9–R10](../github.md) | U složky bez gitu může agent zapnout první odeslání sám. Soukromý repozitář je stále další kopie mimo počítač. Odeslání do existujícího repozitáře může spustit [GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push). | Samostatný souhlas pro každý projekt, cíl, rozsah dat, historii a další automatické přenosy. Výchozí záloha bez spouštění automatizací. Při změně vlastníka, viditelnosti nebo cíle přenos zastavit. Vypnutí musí platit i pro agenta. |
| [remote R1–R7](../remote.md) | Výchozí právo nahrávat dovoluje přepsat celý živý web i bez práva mazat. Znalost hesla k tomu agent nepotřebuje. | Výchozí přístup jen ke čtení. Oddělit přípravu od zveřejnění. Před zveřejněním potvrdit konkrétní cíl a neměnnou verzi s přehledem změn. Změna obsahu vyžaduje nové schválení. Zajistit obnovu nebo zápis do odděleného místa. |
| [templates R1–R7](../templates.md), [github R6, R11](../github.md), [projects R14–R16](../projects.md) | Jméno autora v archivu a potvrzená licence nedokládají původ. Jediným kliknutím se přebírají i servery, balíčky a výjimky. Limit ZIPu neurčuje velikost rozbalených dat. | Ověřit původ oficiální šablony. Cizí obsah sám nepřidá oprávnění. Zavést stejné kontroly cíle, chráněných souborů a objemu při každém importu včetně obnovy a vzdáleného stažení. Přijetí licence nesmí znamenat souhlas se spuštěním či přístupem k síti. |
| [backup R1–R7](../backup.md), [projects R8](../projects.md), [platform R13](../platform.md) | Obnova vrací také pravidla a cíle přenosů. Starší záloha může obsahovat smazaná tajemství. Kód v e-mailu a účet obnovitelný týmž e-mailem nemusí představovat dvě nezávislé ochrany. | Kontrolovat původ, úplnost, stáří a vazbu celé zálohy na správný projekt a účet. Při konfliktu počítačů zabránit tichému přepsání novějšího stavu. Citlivá práva obnovovat jednotlivě. Nabídnout oddělené uložení kódu a vysvětlit, co je třeba při ztrátě nebo odinstalaci zneplatnit i u poskytovatele. |

### Budoucí tabulky, video a další místní služby

Prohlížeč může být vzorem jen tehdy, když každá vnější služba dostane přesně vybrané vstupy, konkrétní úkol, omezené prostředky a místo pro nový výsledek. Počítat s nedůvěryhodným vstupem i zpracováním. Žádné dědění osobního profilu, přihlášení, maker, přístupu k domácí složce nebo síti. U tabulek nesmí samotný náhled aktivovat vzorce s vnějšími účinky nebo makra. U videa nesmí převod změnit originál. Není-li bezpečné zpracování dostupné, funkce skončí s vysvětlením. Výkonnostní limit nevytváří výjimku.

## Kdy bych doporučil první školení

[success-criteria R1–R2, R4–R6](../success-criteria.md) a [ui R5](../ui.md) měří instalaci, funkčnost a dvě vybrané hranice. Doplnil bych následující přejímací scénáře na každém podporovaném systému a způsobu připojení. **Jde o návrh budoucího ověření, žádný z řádků není výsledkem provedeného testu.**

| Situace | Podmínka úspěchu |
|---|---|
| Čistý počítač a následná aktualizace | Bez správce, bezpečnostních výjimek a instalace projektových nástrojů do systému. Neověřený kód se nikdy nespustí. Přerušená aktualizace nepoškodí práci ani neoslabí ochranu. |
| Dva projekty a dva klienti | Každý vidí a mění jen svěřený projekt. Výměna složky, nové připojení ani restart neobnoví odebraná oprávnění. |
| Klient po změně nastavení, nedostupná izolace nebo nedůvěryhodný Linux | Nevznikne náhradní cesta k příkazům na hostiteli. Nedoloženou ochranu aplikace nehlásí jako aktivní. |
| Běžná práce od šablony po interaktivní náhled | Účastník nepotřebuje obecný přístup k síti, osobní prohlížeč ani oprávnění k dalším projektům. Šablona, stránka ani požadavek agenta samy nezmění pravidla. |
| Změna originálu, nedostatek místa, odvolání práv během práce | Uživatel bez agenta zastaví všechny účinky, obnoví originál a bezpečně pokračuje. Již dokončené vnější operace jsou zřetelně uvedené. |
| Záloha, zveřejnění, obnova a odinstalace | Uživatel předem rozliší, co čte AI, co bude odesláno soukromě a co bude veřejné. Bez odpovídajícího souhlasu k přenosu nedojde. Po odinstalaci nezůstane aktivní služba ani použitelné místní přihlášení Buddy. |

U tří lidí z původního kritéria R4 ověřit kromě času také porozumění. Nechat je vlastními slovy říct, ke kterým datům se agent dostane, a bez lektora zastavit práci a obnovit omylem upravený soubor. Pokud musí začátečník pro běžný výsledek schválit žádost, jejímuž dopadu nerozumí, zjednodušit oprávnění nebo změnit výchozí postup.

**První rozhodnutí před specifikací** je, zda přijmout jako základ jedno připojení s přístupem k jedinému výslovně vybranému projektu, obnovitelnou práci a chráněný náhled pro člověka. To vyžaduje mimo jiné znovu otevřít přijaté výjimky pro společný Linux a běžný prohlížeč. Samotné doplnění návodu tyto rozpory nevyřeší.
