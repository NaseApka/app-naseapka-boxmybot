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
| `attention` | čeká žádost na uživatele: projekt (`mcp/R6`), adresa (`network/R12`), zapnutí zálohy (`github/R10`), vzdálený server (`remote/R2`), nastavení ze šablony (`templates/R6`) | BoxMyBot – čeká na vás žádost |

Ve Windows jádro po instalaci jednou nastaví, aby byla ikona vidět přímo v liště (ve Windows 11 `IsPromoted` u záznamu appky v `HKCU\Control Panel\NotifyIconSettings`, který systém založí po prvním zobrazení ikony), a poznamená si to do `tray_promoted` (`entities.md`). Potom nastavení nemění, takže ikonu schovanou uživatelem nechá schovanou. Nejde-li to (záznam chybí, Windows 10), zůstane ikona mezi skrytými bez hlášky. Na Macu horní lišta, na Ubuntu `ubuntu.md` §Ikona.

Je-li připojený aspoň jeden agent (otevřené spojení spojky, `ui/R13`), ikona má ve všech stavech značku připojení a popisek i menu ukazují „Připojení agenti: N“. `attention` má přednost před `stopped` a ta před `error`. Menu: Otevřít; **Zastavit práci** (červeně), po zastavení **Pokračovat** (`ui/R14`); Vypnout Linux (jen když běží nebo startuje; běžící příkazy na pozadí vyžadují potvrzení, `sandbox/R11`); Ukončit (běžící příkazy na pozadí také vyžadují potvrzení). Průběh ukončení je v `runtime.md` §Ukončení.

Systémové upozornění přijde při nové žádosti, při nové verzi (`platform/R4`) a při nové chybě. Kliknutí otevře okno, kde jsou žádosti, chyby i nová verze nahoře. Stejná událost se neupozorňuje opakovaně. Ve Windows přichází pod jménem „BoxMyBot“ a ikonou appky (registrace odesílatele ze šablony v39, `DisplayName` je „BoxMyBot“, ne id appky).

## Úvodní obrazovka (`ui/R11`)

Po instalaci se okno otevře úvodní obrazovkou, dřív než cokoli jiného. Text: kdo chce mít svá data od agenta co nejlépe oddělená, může appku používat v samostatném účtu počítače; vysvětlí proč. Dvě volby jako přepínače, žádná předvolená, a pod nimi tlačítko **Pokračovat**, neaktivní, dokud uživatel jednu nevybere. Co se stane po stisku Pokračovat:

- **Souhlasím, pokračovat v tomto účtu** – volba se uloží (`account_choice: this_account`) a následuje první spuštění.
- **Chci samostatný účet** – ukáže text pro AI s tlačítkem Zkopírovat. Text žádá AI, aby uživatele provedla v jeho systému založením účtu bez práv správce, přepnutím do něj a instalací appky příkazem s přepínačem `--separate-account` (`features/app/distribution.md` §Instalace příkazem); obsahuje název systému a jeho verzi a celý instalační příkaz. Pod textem tlačítko Odebrat BoxMyBot z tohoto účtu, které spustí odinstalaci (`platform/R13`), a Zpět.

U tlačítka Pokračovat je před volbou i při obou volbách trvale viditelný text: „Pokračováním souhlasíte s licencí appky. Appka se poskytuje tak, jak je, bez záruky.“ Vedle něj odkaz **Zobrazit licenci** otevře v okně posuvný dialog s úplným zněním souboru `LICENSE` přibaleného k appce (`constraints/R2`), beze změny a bez překladu, i bez internetu; zavření dialogu vrátí na obrazovku se zachovanou volbou. Znění se čte z balíčku, v kódu ani v překladech se neopakuje. Samostatné zaškrtávací pole pro licenci obrazovka nemá a souhlas se zvlášť neukládá. Nejde-li soubor přečíst, dialog ukáže chybu podle §Chyby.

Dokud volba není uložená, jádro nepřijme spojení spojky (agent dostane chybu „BoxMyBot is waiting for the user to finish setup in its window.“), nespustí Linux a nezaloží ani nezpřístupní žádnou složku; ikona je ve stavu `attention`. Zavře-li uživatel okno, obrazovka se ukáže při dalším otevření. První spuštění s `--separate-account` uloží `account_choice: separate` a obrazovku přeskočí. Volba platí i po aktualizaci (`platform/R5`); nová instalace bez zachovaných dat se ptá znovu.

## První spuštění (`ui/R7`)

1. Kořenový adresář: předvyplněno `%USERPROFILE%\BoxMyBot`, na Macu a Ubuntu `~/BoxMyBot`; tlačítka Použít a Vybrat jinou složku. Složka se založí až potvrzením. Má-li vybraná složka podsložky, appka je před potvrzením vyjmenuje jako budoucí projekty přístupné agentovi.
2. Propojení s agentem (`features/mcp/connection.md`); jde přeskočit.

Appka odmítne adresář, který obsahuje data nebo instalaci appky nebo v nich leží (typicky celý disk, `C:\Users`, domovská složka), protože by agent získal přístup k nastavení appky (`projects/R15`), a síťovou cestu, kde nefunguje koš ani sledování změn (`projects/R8`, `projects/R12`). Řekne proč.

## Hlavní okno (`ui/R1`, `ui/R2`)

Shora: tlačítko Zastavit práci (§Zastavit práci); čekající žádosti (projekt, adresa, záloha, vzdálený server, nastavení ze šablony); chyby s radou; pruh nové verze (šablona); agenti, kteří se připojili, s časem posledního spojení, a odkaz na návod k propojení; povolené projekty s Odebrat (`features/mcp/project-access.md`); kořenový adresář s tlačítky Otevřít složku a Změnit; seznam projektů s počtem; celková velikost disku Linuxu (`sandbox/R13`). Řádek projektu: název, běžící příkazy, upozornění na neodeslanou zálohu a „Čeká na potvrzení nastavení ze šablony“ (`features/templates/templates.md` §Založení, `templates/R6`). Chybějící projekt je červeně označený „složka nenalezena“ s tlačítky Připojit k jiné složce a Smazat data; zjištění chybějící složky otevře okno s varováním (`features/projects/projects.md` §Chybějící složka, `projects/R17`). Prázdný seznam vysvětlí, že projekt je podsložka a že ho umí založit i agent. Dále Nový projekt ze šablony a seznam šablon s přidáním (výběr souboru i přetažení) a odebráním (`features/templates/templates.md`), Nastavení, Zkontrolovat, že vše funguje (`features/app/diagnostics.md`) a Záloha na GitHub (`features/github/backup.md`). Po připojení GitHubu okno nabídne zálohu nastavení a Obnovit ze zálohy (`features/backup/settings.md`).

## Detail projektu (`ui/R3`)

- **Povolené adresy:** výjimky projektu s doménou, protokolem a portem, přidání (protokol předvyplní port) a odebrání; sady (`network/R18`) přidané a odebírané jedním kliknutím, s náhledem adres a nabídkou nové verze ke schválení; seznam zablokovaných spojení s doménou, protokolem, portem a důvodem, zaškrtnutím se povolí (kromě místní sítě a tohoto počítače); rozbalitelný výchozí seznam jen pro čtení; odkaz Otevřít konfigurační soubor (`network/R6`, `ui/R3`). V začátečnickém režimu bez protokolu, portu a seznamu zablokovaných spojení (`ui/R12`).
- **Změny a verze:** rozdělaná a odložené změny, přijmout, odložit, zahodit, vrátit k…, seznam verzí, vydat verzi (`features/github/changes.md`).
- **Místo v Linuxu:** velikost domova projektu a čas zjištění (`sandbox/R13`, `features/sandbox/linux.md` §Místo na disku).
- **Vzdálené servery:** přidání, potvrzení žádosti agenta, potvrzení otisku, Vyzkoušet připojení (`features/remote/files.md`).
- **Zpřístupněné servery:** adresy s Otevřít a Vypnout, u dočasné adresy důvod (`features/network/published-servers.md`).
- **Tajemství:** seznam jmen, přidat, nahradit, smazat. Trvale viditelný text: „Agent může tato tajemství získat, protože je dostávají jeho příkazy. Ukládejte jen údaje s omezeným oprávněním, které jde snadno zneplatnit.“ (`projects/R11`)
- **Záloha:** zapnout, vypnout, stav, zpráva pro agenta, vynechané soubory (`features/github/backup.md`).
- **Povolení agentů:** povolení projektu, jeden řádek na agenta, s Odebrat (`mcp/R22`, `features/mcp/project-access.md`).
- **Text do pokynů projektu:** nepovinný text s názvem projektu a tlačítkem Zkopírovat (`mcp/R23`, `features/mcp/connection.md` §Text do pokynů projektu).
- **Bez gitu:** projekt bez gitu má trvale viditelné upozornění: „Soubory tohoto projektu nejsou chráněné. Co agent přepíše nebo smaže, nejde v BoxMyBot vrátit. Do projektu dávejte kopie, ne jediné originály, a zapněte ukládání verzí.“ s tlačítkem Zapnout git (`projects/R18`, `github/R12`).
- **Obnovit prostředí** a **Smazat projekt** (`features/projects/projects.md`).

## Stav práce na projektu (`ui/R13`)

V řádku projektu v hlavním okně i v záhlaví detailu projektu je trvale vidět:

- **Agent:** „Pracuje Claude“ (název podle `clientInfo` spojení, `features/mcp/connection.md` §Přehled agentů; neznámý klient pod svým názvem) a „naposledy před …“; bez požadavku od spuštění jádra „Agent nepracuje“. Agent pracuje s projektem, dokud je jeho spojení otevřené a poslední požadavek na projekt je mladší než 5 minut; pak už jen „naposledy před …“. Po odebrání přístupu (`mcp/R22`, `features/mcp/project-access.md`) agent na projektu nepracuje, i když je jeho spojení otevřené; okno hned ukáže „naposledy před …“. Pracuje zase až od prvního požadavku s novým povolením; volání odmítnuté kvůli neplatnému tokenu se jako požadavek na projekt nepočítá. Více agentů na jednom projektu se vypíše všechny, agent se stejným názvem pro uživatele (např. Claude v chatu i v záložce Code) jednou: pracuje, když pracuje aspoň jedno jeho spojení, a „naposledy“ je čas nejnovějšího požadavku.
- **Linux:** „Linux běží“, když Linux běží a uživatel projektu je v něm založený a přihlášený; „Linux běží, tento projekt ho zatím nepoužívá“, když Linux běží, ale uživatel projektu v něm založený a přihlášený není; „Linux se spouští“ ve stavu `starting`; „Linux je vypnutý, spustí se s dalším požadavkem agenta“, jen když Linux neběží (`stopped`, `stopping`, `failed`; `sandbox/R9`). Stav Linuxu u projektu nikdy neodporuje stavu Linuxu jinde v okně.
- **Příkazy na pozadí:** počet běžících (`mcp/R15`), jen když je nenulový.

Údaje drží jádro v paměti (`ProjectActivity`, `entities.md`), neukládají se; po restartu jádra začínají prázdné. Jádro posílá změnu oknu hned, ne pravidelným dotazováním, takže se okno změní do 2 sekund od požadavku. Indikace je v obou režimech stejná (`ui/R12`).

## Zastavit práci (`ui/R14`)

Červené tlačítko „Zastavit práci“ je vždy nahoře v hlavním okně (i nad úvodem, nad žádostmi a v detailu projektu, bez ohledu na režim okna) a v menu ikony. Stisk bez potvrzení:

1. jádro přepne do stavu `stopped` (uloží ho v `state.yaml`, takže trvá i po restartu appky) a od té chvíle každé volání nástroje kromě `list_projects` odmítne výsledkem s chybou `user_stopped`: „The user stopped all work in BoxMyBot. Do not retry; wait until the user resumes.“ Čekající žádosti agenta zamítne;
2. souběžně ukončí všechny příkazy včetně příkazů na pozadí, vestavěný prohlížeč, přenosy na vzdálené servery a odesílání na GitHub (git v Linuxu i zápisy jádra přes API) a vypne Linux jako `runtime.md` §Ukončení, nejpozději po 4 s násilně. Zpřístupněné servery tím přestanou běžet;
3. okno ukáže, co bylo přerušeno: příkazy (projekt, začátek textu příkazu, jak dlouho běžel), přenosy a odesílání (projekt, cíl, kolik se stihlo), u přerušeného přenosu upozornění, že cíl může být neúplný.

Linux se ve stavu `stopped` nespustí ani akcí uživatele. Tlačítko **Pokračovat** stav zruší; povolení projektů (`mcp/R22`) zůstávají a nic se samo neobnoví, další volání agenta Linux spustí jako obvykle.

## Dialogy a vzhled (šablona v27, v28, v31, v39)

Potvrzení (smazání, obnova prostředí, odebrání povolení, výjimky), varování o chybějící složce (`projects/R17`), Nastavení, O aplikaci a rozšířený detail žádostí jsou modální dialogy uvnitř hlavního okna podle šablony §Dialogy (`app::dialog`), ne samostatná okna. Potřebuje-li dialog ukázat jádro při zavřeném okně, otevře hlavní okno a dialog v něm. Žádosti agentů (projekt, adresa, záloha, vzdálený server) dialogem nejsou: zůstávají jako položky nahoře v hlavním okně, aby jich mohlo čekat víc najednou a dialog neblokoval tlačítko Zastavit práci.

Hlavní okno (`ui/R15`) se otevírá 900 × 640 (`WINDOW_SIZE`) a nejde zmenšit pod 800 × 600 (`MIN_WINDOW_SIZE`, víc než minimum šablony 480 × 360). Je-li pracovní plocha obrazovky menší, okno se otevře maximalizované a minimum se sníží na její velikost, nejméně však na minimum šablony. Tlačítko Zastavit práci a čekající žádosti jsou v pevné horní části nad posouvaným obsahem; ostatní obsah (seznam projektů, detail) se posouvá; každá posuvná oblast vzniká přes `app::scroll_area` šablony, aby po kliknutí neodskočila. Řádek žádosti se v šířce 800 bodů zalomí tak, aby text i tlačítka Povolit a Zamítnout byly celé vidět. Ovládací prvky mají společný vzhled ze `style.rs` (šablona §Vzhled ovládacích prvků); řádky projektů, žádosti a karty v detailu projektu jsou seskupené do `egui::Frame::group`. Vlastní barvy tlačítek dávají jen dvě věci, obě ze `style.rs` pro světlý i tmavý režim:

- **Zastavit práci** (§Zastavit práci): plně červené tlačítko s bílým textem; žádné jiné tlačítko plnou červenou nemá.
- **Nevratné akce** (Smazat, Smazat projekt, Smazat data, Obnovit prostředí, Složku jsem smazal(a) – smazat data): styl nevratné akce šablony (§Vzhled ovládacích prvků, `style::danger_button`), umístění a mezeru dává šablona §Dialogy.

Potvrzení (smazání, obnova prostředí, odebrání povolení, výjimky) a varování o chybějící složce jsou potvrzovací dialogy šablony (`app::confirm_dialog`): akce a Zrušit, bez Zavřít; Esc a kliknutí mimo znamenají Zrušit a Enter nic nespustí. Nastavení, O aplikaci a detail žádostí jsou informační dialogy (`app::dialog`) se Zavřít.

## Režim okna (`ui/R12`)

Okno má začátečnický a pokročilý režim, výchozí je začátečnický. Přepíná se v Nastavení a ukládá do `settings.yaml` (`ui_mode`). Přepnutí nic nemaže ani nemění, jen ukazuje víc nebo méně.

- **Začátečnický** ukazuje projekty, žádosti agenta, zálohu a zjednodušené nastavení. Povolené adresy bez protokolu a portu, změny v projektu jen jako „hotové / rozdělané“. Diagnostika jen výsledek po krocích s radou.
- **Pokročilý** navíc ukazuje protokoly a porty, seznam zablokovaných spojení, podrobnosti vzdálených serverů a změn a u diagnostiky technický detail každého kroku.

Žádosti agenta, bezpečnostní upozornění, potvrzení a chyby vypadají v obou režimech stejně a režim nic nepovoluje sám. Konkrétní rozdělení prvků detailu projektu určují soubory jednotlivých funkcí.

## Nastavení

Na Macu a Ubuntu přibývá Odinstalovat BoxMyBot (`macos.md` §Odinstalace, `ubuntu.md`). Přibývá i přepínač režimu okna a oddíl Záloha nastavení se stavem, kódem (vytvořit, nový kód, „kód mohl uniknout“) a vypnutím (`features/backup/settings.md`) a oddíl Záznamy (`features/app/logging.md` §Uložení do souboru).

K volbám šablony přibývá paměť pro Linux s vysvětlením, že se projeví po příštím spuštění Linuxu (`platform/R8`).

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

1. Po přihlášení je vidět jen ikona, okno se neotevře a neběží emulátor, Chromium ani proces okna (`ui/R8`, `ui/R9`).
2. Zavření okna ukončí jeho proces, agent pracuje dál (`ui/R6`).
3. Čekající žádost změní ikonu a po rozhodnutí se ikona vrátí (`ui/R6`).
4. Vypnuté spouštění po přihlášení zůstane vypnuté i po aktualizaci (`ui/R8`, `platform/R5`).
5. Výběr složky s podsložkami je před potvrzením ukáže (`ui/R7`); výběr domovské složky je odmítnut s vysvětlením (`projects/R15`).
6. Nedostupný kořenový adresář ukáže chybu s radou a Linux se kvůli kontrole nespustí (`ui/R4`).
7. Před volbou na úvodní obrazovce agent nedostane žádný nástroj a nevznikne žádná složka; po instalaci s `--separate-account` se obrazovka neukáže; volba přežije aktualizaci. Bez volby je Pokračovat neaktivní; text o licenci a záruce je vidět při obou volbách a Zobrazit licenci ukáže bez internetu přesné znění přibaleného `LICENSE` a nezmění volbu (`ui/R11`).
8. Přepnutí režimu a zpět nezmění žádné nastavení ani data; žádost agenta vypadá v obou režimech stejně (`ui/R12`).
9. Ve Windows 11 je ikona po instalaci vidět v liště; když ji uživatel schová a appka se restartuje, zůstane schovaná (`ui/R6`).
10. Do 2 sekund po prvním požadavku agenta na projekt ukáže řádek projektu i detail jméno agenta a stav Linuxu „se spouští“ nebo „běží“; ikona má značku připojení, dokud je spojka připojená; v obou režimech okna vypadá indikace stejně. Běží-li Linux jen kvůli jinému projektu, řádek i detail ukazují „Linux běží, tento projekt ho zatím nepoužívá“, ne že je vypnutý. Po Odebrat okno u agenta s otevřeným spojením hned přestane ukazovat „Pracuje“ a ukáže „naposledy před …“, volání se starým tokenem to nezmění a první požadavek s novým povolením ano; dvě spojení agenta se stejným názvem jsou jeden údaj (`ui/R13`, `mcp/R22`).
11. Do 5 sekund po stisku Zastavit práci (v okně i v menu ikony) neběží žádný příkaz, přenos ani Linux; volání agenta vrací `user_stopped` i po restartu appky, dokud uživatel nestiskne Pokračovat; povolení projektů zůstanou (`ui/R14`).
12. Detail projektu bez gitu ukazuje upozornění na nechráněné soubory (`projects/R18`).
13. V okně 800 × 600 test najde celé viditelné tlačítko Zastavit práci i obě tlačítka žádosti o projekt s dlouhým názvem; okno nejde zmenšit pod 800 × 600 (`ui/R15`).
14. Potvrzovací dialog smazání má jen tlačítka akce a Zrušit; Esc i klik mimo dialog nic nesmažou; nevratné tlačítko má styl nevratné akce šablony a jen Zastavit práci je plně červené ve světlém i tmavém režimu (`ui/R14`, `projects/R17`).
15. `locales/` má osm jazyků se stejnými klíči (`check_i18n.py`); test pro každý jazyk nastaví jazyk systému a ověří, že okno, nabídka ikony i výsledek diagnostiky s chybou berou texty jen z daného jazyka, včetně „Co je nového“, a s jazykem `ja` anglicky (`ui/R16`, `ui/R5`).
17. Test: po volbě jiného jazyka v Nastavení se okno, nabídka ikony i záznamy „Co je nového“ v okně O aplikaci bez restartu přepnou a volba vydrží nové spuštění; volba „podle systému“ vrátí jazyk systému (`ui/R16`).
16. Při ruční kontrole před vydáním se v každém jazyce projde hlavní okno a diagnostika: žádný text v jiném jazyce ani v „Co je nového“ a nic se neořízne v okně 800 × 600 (`ui/R16`, `ui/R15`).
