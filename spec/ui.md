# Okno a ikona

Texty jsou rodově neutrální a srozumitelné netechnikovi. Překlady, vzhled, okno Nastavení, okno O aplikaci a chování ikony jsou ze šablony.

## Jazyky (`ui/R16`)

Okno, nabídka ikony, popisky ikony, upozornění systému, hlášky a diagnostika (`ui/R5`) jsou v osmi jazycích: `cs`, `en`, `de`, `fr`, `es`, `pl`, `it`, `pt` (evropská portugalština), každý v `locales/<jazyk>/app.ftl` (šablona §Překlady). V `i18n::SOURCES` je první `en`, takže je náhradním jazykem, když jazyk systému appka nemá; český text zůstává zdrojem, ze kterého se ostatní jazyky překládají ve stejné změně. Uživatel může jazyk změnit v Nastavení; volba je ze šablony (výchozí „podle systému“, nabízí všech osm jazyků pojmenovaných samy sebou, ukládá se do `settings.yaml`) a platí hned pro okno, nabídku ikony i upozornění, bez restartu. Texty, které appka sama vyrábí z dat (názvy domén, cest, chybové výstupy programů v Linuxu), se nepřekládají. Data od autorů šablon projektů (název, popis, úvodní prompt) se ukazují tak, jak jsou. Přehled změn „Co je nového“ v okně O aplikaci je v jazyce rozhraní a po přepnutí jazyka se hned přepne (šablona v56 §Changelog a verze): `title` a `text` každého záznamu v `CHANGELOG.yaml` jsou mapa se všemi osmi jazyky, i u starších záznamů; čeština je zdroj, ostatní se překládají ve stejné změně. Pevné texty, které míří k agentovi přes MCP, nejsou texty okna a zůstávají podle `features/mcp/`. Vlastní barvy jsou určené pro světlý i tmavý režim.

## Ikona v oznamovací oblasti (`ui/R6`)

| Stav | Kdy | Popisek |
|---|---|---|
| `normal` | jinak | BoxMyBot |
| `error` | trvá chyba, kterou má uživatel řešit | BoxMyBot – něco nefunguje |
| `stopped` | uživatel zastavil práci (`ui/R14`) | BoxMyBot – práce zastavena |
| `attention` | čeká žádost na uživatele: projekt (`mcp/R6`), adresa (`network/R12`), zapnutí zálohy (`github/R10`), vzdálený server (`remote/R2`), instalace doplňku (`addons/R2`) | BoxMyBot – čeká na vás žádost |

Ve Windows jádro po instalaci jednou nastaví, aby byla ikona vidět přímo v liště (ve Windows 11 `IsPromoted` u záznamu appky v `HKCU\Control Panel\NotifyIconSettings`, který systém založí po prvním zobrazení ikony), a poznamená si to do `tray_promoted` (`entities.md`). Potom nastavení nemění, takže ikonu schovanou uživatelem nechá schovanou. Nejde-li to (záznam chybí, Windows 10), zůstane ikona mezi skrytými bez hlášky. Na Macu horní lišta, na Ubuntu `ubuntu.md` §Ikona.

Je-li připojený aspoň jeden agent (otevřené spojení spojky, `ui/R13`), ikona má ve všech stavech značku připojení a popisek i menu ukazují „Připojení agenti: N“. `attention` má přednost před `stopped` a ta před `error`. Menu: Otevřít; **Zastavit práci** (červeně), po zastavení **Pokračovat** (`ui/R14`); Vypnout Linux (jen když běží nebo startuje; běžící příkazy na pozadí vyžadují potvrzení, `sandbox/R11`); Ukončit (běžící příkazy na pozadí také vyžadují potvrzení). Průběh ukončení je v `runtime.md` §Ukončení.

Systémové upozornění přijde při nové žádosti, při nové verzi (`platform/R4`) a při nové chybě. Kliknutí otevře okno, kde jsou žádosti, chyby i nová verze nahoře. Stejná událost se neupozorňuje opakovaně. Ve Windows přichází pod jménem „BoxMyBot“ a ikonou appky (registrace odesílatele ze šablony v39, `DisplayName` je „BoxMyBot“, ne id appky).

## Spouštění (`ui/R17`)

Otevře-li uživatel okno (z ikony, zástupce nebo spuštěním programu), dokud jádro není připravené (neodpovídá na spojení okna nebo hlásí stav `starting`), okno se ukáže do 2 s s textem „BoxMyBot se spouští…“ a ukazatelem průběhu; ostatní ovládání je skryté. Ukazatel ukazuje kroky startu jádra, které jádro hlásí (např. kontrola dat, úklid rozpracovaných operací podle `features/app/repair.md`); nehlásí-li jádro žádný krok, je neurčitý. Po 30 s od otevření okno doplní ve Windows „První spuštění po aktualizaci může trvat několik minut, protože antivirus kontroluje nové soubory. Nemusíte nic dělat.“, v ostatních systémech „Start trvá déle než obvykle. Nemusíte nic dělat.“ (`ui/R17`) Jakmile je jádro připravené, okno ukáže běžný obsah. Pevná cílová doba startu není. Selže-li start jádra, okno místo průběhu ukáže chybu podle §Chyby.

## Úvodní obrazovka (`ui/R11`)

Po instalaci se okno otevře úvodní obrazovkou, dřív než cokoli jiného: krátké přivítání, jaký problém appka řeší, a tlačítko **Pokračovat**. U něj je trvale viditelný text: „Pokračováním souhlasíte s licencí appky. Appka se poskytuje tak, jak je, bez záruky.“ Vedle něj odkaz **Zobrazit licenci** otevře v okně posuvný dialog s úplným zněním souboru `LICENSE` přibaleného k appce (`constraints/R2`), beze změny a bez překladu, i bez internetu; zavření dialogu vrátí na obrazovku. Znění se čte z balíčku, v kódu ani v překladech se neopakuje. Samostatné zaškrtávací pole pro licenci obrazovka nemá. Nejde-li soubor přečíst, dialog ukáže chybu podle §Chyby. Samostatný účet počítače appka nenabízí ani nedoporučuje (`non-goals/R4`).

Stisk Pokračovat uloží `app_license_accepted_at` (`entities.md`) a následuje první spuštění. Dokud není uložený, jádro nepřijme spojení spojky (agent dostane chybu „BoxMyBot is waiting for the user to finish setup in its window.“), nespustí Linux ani kontrolu prostředí (diagnostiku, `ui/R5`) a nezaloží ani nezpřístupní žádnou složku; ikona je ve stavu `attention`. Zavře-li uživatel okno, obrazovka se ukáže při dalším otevření. Souhlas platí i po aktualizaci (`platform/R5`). Nová instalace bez zachovaných dat se ptá znovu.

## První spuštění (`ui/R7`)

1. Kořenový adresář: předvyplněno `%USERPROFILE%\BoxMyBot`, na Macu a Ubuntu `~/BoxMyBot`; tlačítka Použít a Vybrat jinou složku. Složka se založí až potvrzením. Má-li vybraná složka podsložky, appka je před potvrzením vyjmenuje jako budoucí projekty přístupné agentovi.
2. Jen ve Windows, není-li zapnutá funkce Windows Hypervisor Platform: nabídka zrychlení Linuxu (`sandbox/R14`, `features/sandbox/linux.md` §Rychlá virtualizace ve Windows) s tlačítky Zapnout a Teď ne a větou, že to jde i později v Nastavení. Po zapnutí řekne, že rychlejší režim se použije po restartu počítače, který si uživatel naplánuje sám; appka restart nespouští. Při vypnuté virtualizaci ve firmwaru nebo jiné chybě místo nabídky důvod a Pokračovat.
3. Propojení s agentem (`features/mcp/connection.md`); jde přeskočit.

Appka odmítne adresář, který obsahuje data nebo instalaci appky nebo v nich leží (typicky celý disk, `C:\Users`, domovská složka), protože by agent získal přístup k nastavení appky (`projects/R15`), a síťovou cestu, kde nefunguje koš ani sledování změn (`projects/R8`, `projects/R12`). Řekne proč.

## Hlavní okno (`ui/R1`, `ui/R2`)

Shora: tlačítko Zastavit práci (§Zastavit práci); čekající žádosti (projekt, adresa, záloha, vzdálený server, doplněk s průběhem instalace, `features/app/addons.md` §Žádost agenta, nová verze šablony projektu, `features/templates/templates.md` §Kontrola a nabídka verze); chyby s radou; pruh nové verze (šablona); agenti, kteří se připojili, s časem posledního spojení, a odkaz na návod k propojení; povolené projekty s Odebrat (`features/mcp/project-access.md`); kořenový adresář s tlačítky Otevřít složku a Změnit; seznam projektů s počtem; celková velikost disku Linuxu (`sandbox/R13`) a režim Linuxu, rychlá virtualizace nebo pomalý softwarový režim, ve Windows s tlačítkem Zrychlit (`sandbox/R15`). Řádek projektu: název, běžící příkazy, upozornění na neodeslanou zálohu. Chybějící projekt je červeně označený „složka nenalezena“ s tlačítky Připojit k jiné složce a Smazat data; zjištění chybějící složky otevře okno s varováním (`features/projects/projects.md` §Chybějící složka, `projects/R17`). Prázdný seznam vysvětlí, že projekt je podsložka a že ho umí založit i agent. Dále Nový projekt ze šablony a seznam šablon s přidáním (výběr souboru i přetažení) a odebráním (`features/templates/templates.md`), Nastavení, Zkontrolovat, že vše funguje (`features/app/diagnostics.md`) a Záloha na GitHub (`features/github/backup.md`). Po připojení GitHubu okno nabídne zálohu nastavení a Obnovit ze zálohy (`features/backup/settings.md`).

## Detail projektu (`ui/R3`)

- **Chyba projektu:** nahoře v detailu, je-li u projektu hlášená chyba prostředí, s tlačítkem Opravit (`features/app/repair.md` §Oprava projektu, `repair/R3`).
- **Povolené adresy:** výjimky projektu s doménou, protokolem a portem, přidání (protokol předvyplní port) a odebrání; sady (`network/R18`) přidané a odebírané jedním kliknutím, s náhledem adres a nabídkou nové verze ke schválení; seznam zablokovaných spojení s doménou, protokolem, portem a důvodem, zaškrtnutím se povolí (kromě místní sítě a tohoto počítače); rozbalitelný výchozí seznam jen pro čtení; odkaz Otevřít konfigurační soubor (`network/R6`, `ui/R3`). Na první pohled adresy bez protokolu a portu; protokol, port a seznam zablokovaných spojení jsou po rozbalení „Podrobnosti“ (`ui/R12`).
- **Šablona:** u projektu ze šablony název, zapracovaná verze, Zkontrolovat novou verzi a stav šablony (`templates/R13`, `templates/R14`, `features/templates/templates.md` §Zapracování).
- **Změny a verze:** rozdělaná a odložené změny, přijmout, odložit, zahodit, vrátit k…, seznam verzí, vydat verzi (`features/github/changes.md`).
- **Místo v Linuxu:** velikost domova projektu a čas měření, nebo „zatím nezměřeno“ (`sandbox/R13`, `features/sandbox/linux.md` §Místo na disku).
- **Vzdálené servery:** řádek „Vzdálené servery (N)“, kliknutím se otevře oddíl se servery: přidání, potvrzení žádosti agenta, potvrzení otisku, Vyzkoušet připojení (`features/remote/files.md`, `ui/R12`). Čekající žádost agenta o server je vidět hned v řádku i v čekajících žádostech hlavního okna.
- **Zpřístupněné servery:** hned viditelné adresy jako odkazy k otevření (`ui/R12`), s Otevřít a Vypnout, u dočasné adresy důvod (`features/network/published-servers.md`).
- **Tajemství:** seznam jmen, přidat, nahradit, smazat. Trvale viditelný text: „Agent může tato tajemství získat, protože je dostávají jeho příkazy. Ukládejte jen údaje s omezeným oprávněním, které jde snadno zneplatnit.“ (`projects/R11`)
- **Záloha:** zapnout, vypnout, stav, zpráva pro agenta, vynechané soubory (`features/github/backup.md`).
- **Povolení agentů:** povolení projektu, jeden řádek na agenta, s Odebrat (`mcp/R22`, `features/mcp/project-access.md`).
- **Text do pokynů projektu:** nepovinný text s názvem projektu a tlačítkem Zkopírovat (`mcp/R23`, `features/mcp/connection.md` §Text do pokynů projektu).
- **Bez gitu:** projekt bez gitu má trvale viditelné upozornění: „Soubory tohoto projektu nejsou chráněné. Co agent přepíše nebo smaže, nejde v BoxMyBot vrátit. Do projektu dávejte kopie, ne jediné originály, a zapněte ukládání verzí.“ s tlačítkem Zapnout git (`projects/R18`, `github/R12`).
- **Profil prohlížeče:** bez profilu výběr profilu s Připojit a text „Projekt bez profilu používá prohlížeč bez uložených dat.“; s profilem jeho název, režim pro agenta, Odpojit; odmítnutí připojení profilu jiného projektu s jeho názvem (`browser/R10`, `features/browser/control.md` §Profil prohlížeče).
- **Otevřít prohlížeč:** otevře ruční okno v záložce běžného prohlížeče, s textem „Otevře se v záložce běžného prohlížeče.“ (`browser/R8`, `features/browser/control.md` §Ruční okno).
- **Uzavřít projekt:** uzavře projekt a ukáže výsledek: co se ukončilo, profil uložen a odpojen, neuložené a neodeslané změny s větou, že je appka neukládá ani neodesílá (`projects/R19`, `features/projects/closing.md` §Uzavření projektu).
- **Obnovit prostředí** a **Smazat projekt** (`features/projects/projects.md`); u smazání s připojeným profilem zaškrtávací pole „Smazat i profil prohlížeče <název>“ (`projects/R8`).

## Stav práce na projektu (`ui/R13`)

V řádku projektu v hlavním okně i v záhlaví detailu projektu je trvale vidět:

- **Agent:** „Pracuje Claude“ (název podle `clientInfo` spojení, `features/mcp/connection.md` §Přehled agentů; neznámý klient pod svým názvem) a „naposledy před …“; bez požadavku od spuštění jádra „Agent nepracuje“. Agent pracuje s projektem, jen dokud na projektu právě běží jeho volání nebo příkaz na popředí; jinak „naposledy před …“ (u uzavřeného projektu a při vypnutém Linuxu tedy vždy). Běžící příkazy na pozadí se za „pracuje“ nepočítají. Po odebrání přístupu (`mcp/R22`, `features/mcp/project-access.md`) agent na projektu nepracuje, i když je jeho spojení otevřené; okno hned ukáže „naposledy před …“. Pracuje zase až od prvního požadavku s novým povolením; volání odmítnuté kvůli neplatnému tokenu se jako požadavek na projekt nepočítá. Více agentů na jednom projektu se vypíše všechny, agent se stejným názvem pro uživatele (např. Claude v chatu i v záložce Code) jednou: pracuje, když pracuje aspoň jedno jeho spojení, a „naposledy“ je čas nejnovějšího požadavku.
- **Linux:** „Linux běží“, když Linux běží a uživatel projektu je v něm založený a přihlášený; „Linux běží, tento projekt ho zatím nepoužívá“, když Linux běží, ale uživatel projektu v něm založený a přihlášený není; „Linux se spouští“ ve stavu `starting`; „Linux je vypnutý, spustí se, až ho práce bude potřebovat“, jen když Linux neběží (`stopped`, `stopping`, `failed`; `sandbox/R9`). Stav Linuxu u projektu nikdy neodporuje stavu Linuxu jinde v okně.
- **Příkazy na pozadí:** počet běžících (`mcp/R15`), jen když je nenulový.

Údaje drží jádro v paměti (`ProjectActivity`, `entities.md`), neukládají se; po restartu jádra začínají prázdné. Jádro posílá změnu oknu hned, ne pravidelným dotazováním, takže se okno změní do 2 sekund od požadavku.

## Zastavit práci (`ui/R14`)

Červené tlačítko „Zastavit práci“ je vždy nahoře v hlavním okně (i nad úvodem, nad žádostmi a v detailu projektu) a v menu ikony. Stisk bez potvrzení:

1. jádro přepne do stavu `stopped` (uloží ho v `state.yaml`, takže trvá i po restartu appky) a od té chvíle každé volání nástroje kromě `list_projects` odmítne výsledkem s chybou `user_stopped`: „The user stopped all work in BoxMyBot. Do not retry; wait until the user resumes.“ Čekající žádosti agenta zamítne;
2. souběžně ukončí všechny příkazy včetně příkazů na pozadí, vestavěný prohlížeč, instalace doplňků, přenosy na vzdálené servery a odesílání na GitHub (git v Linuxu i zápisy jádra přes API) a vypne Linux jako `runtime.md` §Ukončení, nejpozději po 4 s násilně. Zpřístupněné servery tím přestanou běžet;
3. okno ukáže, co bylo přerušeno: příkazy (projekt, začátek textu příkazu, jak dlouho běžel), přenosy a odesílání (projekt, cíl, kolik se stihlo), u přerušeného přenosu upozornění, že cíl může být neúplný.

Linux se ve stavu `stopped` nespustí ani akcí uživatele. Tlačítko **Pokračovat** stav zruší; povolení projektů (`mcp/R22`) zůstávají a nic se samo neobnoví, další volání agenta Linux spustí jako obvykle.

## Dialogy a vzhled (šablona v27, v28, v31, v39)

Potvrzení (smazání, obnova prostředí, odebrání povolení, výjimky), varování o chybějící složce (`projects/R17`), Nastavení, O aplikaci a rozšířený detail žádostí jsou modální dialogy uvnitř hlavního okna podle šablony §Dialogy (`app::dialog`), ne samostatná okna. Potřebuje-li dialog ukázat jádro při zavřeném okně, otevře hlavní okno a dialog v něm. Žádosti agentů (projekt, adresa, záloha, vzdálený server, doplněk) a žádost o verzi šablony dialogem nejsou: zůstávají jako položky nahoře v hlavním okně, aby jich mohlo čekat víc najednou a dialog neblokoval tlačítko Zastavit práci.

Hlavní okno (`ui/R15`) se otevírá 900 × 640 (`WINDOW_SIZE`) a nejde zmenšit pod 800 × 600 (`MIN_WINDOW_SIZE`, víc než minimum šablony 480 × 360). Je-li pracovní plocha obrazovky menší, okno se otevře maximalizované a minimum se sníží na její velikost, nejméně však na minimum šablony. Tlačítko Zastavit práci a čekající žádosti jsou v pevné horní části nad posouvaným obsahem. Pevná část má nejvýš polovinu výšky okna: Zastavit práci je v ní vždy vidět a žádosti pod ním se při přesažení posouvají vlastním posuvníkem (`app::scroll_area`), takže seznam projektů a chyby zůstávají vidět (`ui/R15`); ostatní obsah (seznam projektů, detail) se posouvá; každá posuvná oblast vzniká přes `app::scroll_area` šablony, aby po kliknutí neodskočila. Řádek žádosti se v šířce 800 bodů zalomí tak, aby text i tlačítka Povolit a Zamítnout byly celé vidět. Ovládací prvky mají společný vzhled ze `style.rs` (šablona §Vzhled ovládacích prvků); řádky projektů, žádosti a karty v detailu projektu jsou seskupené do `egui::Frame::group`. Vlastní barvy tlačítek dávají jen dvě věci, obě ze `style.rs` pro světlý i tmavý režim:

- **Zastavit práci** (§Zastavit práci): plně červené tlačítko s bílým textem; žádné jiné tlačítko plnou červenou nemá.
- **Nevratné akce** (Smazat, Smazat projekt, Smazat data, Obnovit prostředí, Složku jsem smazal(a) – smazat data): styl nevratné akce šablony (§Vzhled ovládacích prvků, `style::danger_button`), umístění a mezeru dává šablona §Dialogy.

Potvrzení (smazání, obnova prostředí, odebrání povolení, výjimky) a varování o chybějící složce jsou potvrzovací dialogy šablony (`app::confirm_dialog`): akce a Zrušit, bez Zavřít; Esc a kliknutí mimo znamenají Zrušit a Enter nic nespustí. Nastavení, O aplikaci a detail žádostí jsou informační dialogy (`app::dialog`) se Zavřít.

## Jeden režim okna (`ui/R12`)

Okno má jediný režim, přepínač neexistuje. Na první pohled ukazuje projekty, žádosti agenta, zálohu a základní nastavení; povolené adresy bez protokolu a portu, změny v projektu jen jako „hotové / rozdělané“, zpřístupněné stránky serverů jako odkazy, vzdálené servery jako řádek s počtem.

Podrobnosti jsou o krok dál, po rozbalení „Podrobnosti“ v příslušném oddílu nebo v nabídce: protokoly a porty, seznam zablokovaných spojení, podrobnosti vzdálených serverů a změn (soubory, rozdíly, odložené změny), technický detail kroků diagnostiky. Stav rozbalení se neukládá.

Žádosti agenta, bezpečnostní upozornění, potvrzení a chyby jsou vždy vidět hned, nikdy ne až po rozbalení, a nic se nepovoluje samo.

## Nastavení

Na Macu a Ubuntu přibývá Odinstalovat BoxMyBot (`macos.md` §Odinstalace, `ubuntu.md`). Přibývá i oddíl Záloha nastavení se stavem, kódem (vytvořit, nový kód, „kód mohl uniknout“) a vypnutím (`features/backup/settings.md`) a oddíl Záznamy (`features/app/logging.md` §Uložení do souboru). Ze šablony je v Nastavení i „Opravit appku…“ (`features/app/repair.md` §Program appky, `repair/R3`).

Oddíl **Profily prohlížeče** (`browser/R10`–`R12`, `features/browser/control.md`): tabulka s názvem, režimem pro agenta, projektem, ke kterému je profil připojený (nebo „nepřipojený“), a stavem zálohy („zálohováno“, „jen zde“, „příliš velký pro zálohu“); Nový profil (název a režim, výchozí Pouze prohlížení), Přejmenovat, změna režimu, Odpojit (u připojeného profilu, i když projekt chybí nebo leží v jiném kořenovém adresáři, `projects/R17`) a Smazat. Texty režimů: „Pouze prohlížení: agent smí otevírat adresy a dělat snímky. Stránka sama může něco odeslat už při načtení.“ a „Plné ovládání: agent smí i klikat a vyplňovat formuláře.“ Bez zálohy oddíl červeně upozorní: „Profily jsou jen na tomto počítači. Při ztrátě počítače se přihlášení v nich neobnoví.“ s odkazem na Správu zálohy na GitHubu. Smazání připojeného profilu odmítne s názvem projektu.

K volbám šablony přibývá paměť pro Linux s vysvětlením, že se projeví po příštím spuštění Linuxu (`platform/R8`), ve Windows zrychlení Linuxu (`sandbox/R14`) a oddíl Doplňky (`features/app/addons.md` §Doplňky v Nastavení, `addons/R3`).

Spouštění po přihlášení je proti šabloně ve výchozím stavu **zapnuté** (`ui/R8`): jádro ho zapne jednou, při prvním startu po instalaci, a poznamená si to do `autostart_initialized` (`entities.md`). Potom ho mění jen uživatel.

## Upozornění na riziko (`constraints/R4`)

Kde uživatel rozhoduje o něčem, co appka dál nehlídá, řekne mu to okno jednou krátkou větou přímo u ovládacího prvku, bez dalšího dialogu:

| Místo | Co sděluje |
|---|---|
| povolení domény | agent na ni může odeslat data projektu; u hvězdičky co všechno zahrnuje |
| povolení SSH/SFTP | povolení přenosu souborů dovolí i spouštět příkazy na tom serveru, pokud je server dovolí (`network/R15`) |
| povolení jiného TCP | appka obsah spojení nepozná (`network/R15`) |
| sada služby, kam může kdokoli nahrávat obsah | agent odtud může stáhnout cokoli, co tam kdokoli nahrál (`network/R18`) |
| Otevřít stránku v běžném prohlížeči | stránku vytvořil agent a povolené domény se na ni nevztahují |
| přidání vynechaného souboru | soubor může na počítači sám spouštět příkazy |

Tajemství mají vlastní text výše. Hranici odpovědnosti uvádí i návod k propojení.

## Chyby (`ui/R4`)

Každá chyba říká, co nefunguje, co to znamená a co udělat; technický detail je rozbalitelný. Při startu jádro ověří jen kořenový adresář. Chybí-li, nabídne Zkusit znovu a Vybrat jiný; projekty agentovi do té doby vracejí chybu. Pád části appky, opakované selhání a neodpovídající Linux ukazuje podle `features/app/logging.md` §Pád a nefunkční části, s tlačítkem Spustit diagnostiku (`logging/R5`).

## Akceptační kritéria

1. Po přihlášení je vidět jen ikona, okno se neotevře a neběží emulátor ani proces okna (`ui/R8`, `ui/R9`).
2. Zavření okna ukončí jeho proces, agent pracuje dál (`ui/R6`).
3. Čekající žádost změní ikonu a po rozhodnutí se ikona vrátí (`ui/R6`).
4. Vypnuté spouštění po přihlášení zůstane vypnuté i po aktualizaci (`ui/R8`, `platform/R5`).
5. Výběr složky s podsložkami je před potvrzením ukáže (`ui/R7`); výběr domovské složky je odmítnut s vysvětlením (`projects/R15`).
6. Nedostupný kořenový adresář ukáže chybu s radou a Linux se kvůli kontrole nespustí (`ui/R4`).
7. Před stiskem Pokračovat na úvodní obrazovce agent nedostane žádný nástroj, nevznikne žádná složka a nespustí se Linux ani kontrola prostředí; souhlas přežije aktualizaci. Text o licenci a záruce je vidět a Zobrazit licenci ukáže bez internetu přesné znění přibaleného `LICENSE`. Obrazovka nemá volbu samostatného účtu (`ui/R11`, `non-goals/R4`).
8. Žádost agenta, bezpečnostní upozornění a chyba jsou vidět bez rozbalování; protokol, port a zablokovaná spojení jsou až po rozbalení „Podrobnosti“; okno nemá přepínač režimu (`ui/R12`).
9. Ve Windows 11 je ikona po instalaci vidět v liště; když ji uživatel schová a appka se restartuje, zůstane schovaná (`ui/R6`).
10. Do 2 sekund po prvním požadavku agenta na projekt ukáže řádek projektu i detail jméno agenta a stav Linuxu „se spouští“ nebo „běží“; ikona má značku připojení, dokud je spojka připojená. Běží-li Linux jen kvůli jinému projektu, řádek i detail ukazují „Linux běží, tento projekt ho zatím nepoužívá“, ne že je vypnutý. Po Odebrat okno u agenta s otevřeným spojením hned přestane ukazovat „Pracuje“ a ukáže „naposledy před …“, volání se starým tokenem to nezmění a první požadavek s novým povolením ano; dvě spojení agenta se stejným názvem jsou jeden údaj (`ui/R13`, `mcp/R22`).
18. Test: při běžícím volání nebo příkazu na popředí ukazuje projekt „Pracuje <agent>“; po jeho konci, i když dál běží příkaz na pozadí, „naposledy před …“; u uzavřeného projektu a při vypnutém Linuxu vždy „naposledy před …“ (`ui/R13`).
11. Do 5 sekund po stisku Zastavit práci (v okně i v menu ikony) neběží žádný příkaz, přenos ani Linux; volání agenta vrací `user_stopped` i po restartu appky, dokud uživatel nestiskne Pokračovat; povolení projektů zůstanou (`ui/R14`).
12. Detail projektu bez gitu ukazuje upozornění na nechráněné soubory (`projects/R18`).
13. V okně 800 × 600 test najde celé viditelné tlačítko Zastavit práci i obě tlačítka žádosti o projekt s dlouhým názvem; okno nejde zmenšit pod 800 × 600 (`ui/R15`).
14. Potvrzovací dialog smazání má jen tlačítka akce a Zrušit; Esc i klik mimo dialog nic nesmažou; nevratné tlačítko má styl nevratné akce šablony a jen Zastavit práci je plně červené ve světlém i tmavém režimu (`ui/R14`, `projects/R17`).
15. `locales/` má osm jazyků se stejnými klíči (`check_i18n.py`); test pro každý jazyk nastaví jazyk systému a ověří, že okno, nabídka ikony i výsledek diagnostiky s chybou berou texty jen z daného jazyka, včetně „Co je nového“, a s jazykem `ja` anglicky (`ui/R16`, `ui/R5`).
17. Test: po volbě jiného jazyka v Nastavení se okno, nabídka ikony i záznamy „Co je nového“ v okně O aplikaci bez restartu přepnou a volba vydrží nové spuštění; volba „podle systému“ vrátí jazyk systému (`ui/R16`).
18. Při 800 × 600 a pěti čekajících žádostech (dvě nové verze šablony, tři žádosti o projekt) je vidět Zastavit práci, aspoň jedna žádost celá a část seznamu projektů; žádosti i obsah jde posunout kolečkem myši (`ui/R15`).
16. Při ruční kontrole před vydáním se v každém jazyce projde hlavní okno a diagnostika: žádný text v jiném jazyce ani v „Co je nového“ a nic se neořízne v okně 800 × 600 (`ui/R16`, `ui/R15`).
19. Spouštění: při uměle zpožděném startu jádra okno do 2 s od otevření ukazuje „BoxMyBot se spouští…“ s ukazatelem průběhu a po 30 s i vysvětlení odpovídající systému (ve Windows o antiviru, jinde o delším startu); po připravení jádra se ukáže běžný obsah (`ui/R17`).
