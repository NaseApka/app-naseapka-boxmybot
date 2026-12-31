# Web a README (`documentation/R11`, `documentation/R14`)

Veřejný web appky na `https://boxmybot.com`, na GitHub Pages z veřejného repozitáře appky (`constraints/R1`, `constraints/R7`). Instalace ani aktualizace na něm nezávisí (`distribution.md` §Veřejná adresa).

## Jazyky (`documentation/R14`)

Web je v osmi jazycích: `cs`, `en`, `de`, `fr`, `es`, `pl`, `it`, `pt` (kódy ISO 639-1, stejné jako v `documentation.md` a `ui.md`). Každý jazyk má celý web pod `/<jazyk>/`, se stejnými stránkami, adresami stránek i kotvami; liší se jen texty.

- **Volba jazyka:** kořen `/` je malá stránka, která skriptem vybere první jazyk ze seznamu jazyků prohlížeče (`navigator.languages`, porovnává se jen kód před pomlčkou), který web má, jinak `en`, a přesměruje na `/<jazyk>/`. Bez JavaScriptu přesměruje na `/en/` (`<noscript>` s `meta refresh`) a ukáže odkazy na všechny jazyky. Nic se neukládá, žádná cookie.
- **Přepínač jazyka** je na každé stránce: odkazy na tutéž stránku ve všech jazycích, každý jazyk pojmenovaný sám sebou (Čeština, English, Deutsch, Français, Español, Polski, Italiano, Português). Stránky mají `lang` podle jazyka a `<link rel="alternate" hreflang>` na ostatní jazyky.
- **Dřívější adresy:** adresy z doby jednojazyčného webu (bez `/<jazyk>/`, zapsané v `doc/site-anchors.txt`) zůstávají jako přesměrování na tutéž stránku v jazyce vybraném jako u kořene; kotva v adrese se zachová.

## Obsah

Texty webu se celé vyrábějí z `doc/boxmybot/<jazyk>/` (`documentation.md`); žádný text nemá vlastní kopii. Obrázky se berou z `assets/media/` (bod Obrázky níž), claim do titulku z `assets/<jazyk>/site.yaml`.

| Stránka | Zdroj |
|---|---|
| úvodní stránka | `README.md` složky jazyka: co appka dělá a pro koho je, a za tím instalační příkaz pro každý podporovaný systém, převzatý při sestavení z `installation.md` téhož jazyka |
| dokumentace | ostatní soubory složky jazyka, jeden soubor = jedna stránka |

- Úvodní stránka začíná odkazy na své hlavní části: co appka dělá, pro koho je, instalace (zvlášť Windows, Mac, Linux), dokumentace.
- Každý blok příkazu má tlačítko pro zkopírování (popisek v jazyce stránky). Bez JavaScriptu je příkaz čitelný a jde označit. Příkazy jsou ve všech jazycích stejné.
- Každá stránka má v navigaci i odkazy na zdrojový kód, licenci (`LICENSE` v repozitáři, `constraints/R2`) a vydání (GitHub Releases, `platform/R14`) a uvádí popisovanou verzi, ve všech jazycích stejnou. Tyto odkazy ven přidává sestavení webu, v `doc/boxmybot/` nejsou; jejich popisky v osmi jazycích má `assets/<jazyk>/site.yaml`.
- Odkazy mezi soubory `.md` se převedou na stránky webu v témže jazyce.
- **Obrázky** jsou tytéž jako v `README.md` repozitáře, jiné nevznikají (`documentation/R3`, `documentation/R11`: srozumitelně ukázat, co appka dělá):
  - úvodní stránka začíná bannerem `assets/media/banner.png`;
  - stránka dokumentace o bezpečnosti (ta, na kterou v README obrázky navazují; jinak úvodní stránka) ukáže `assets/media/security-layers.png` a schéma izolace pro každý systém, `assets/media/isolation-layers-{windows,macos,linux}.svg`, ve stejném pořadí a s týmž popiskem jako README téhož jazyka;
  - ikona appky `assets/media/app.png` (jediný zdroj ikony, šablona `SPEC.md` §Ikona appky) je v hlavičce každé stránky;
  - web má favicon a každá stránka na něj odkazuje; jeho velikosti (a případný `.ico`) odvodí sestavení webu z `app.png`, do `assets/` se neukládají.
  Obrázek, který obsahuje text, má variantu pro každý jazyk `assets/media/<název>.<jazyk>.<přípona>` (např. `isolation-layers-windows.de.svg`) a stránka použije variantu svého jazyka; chybí-li, sestavení selže. Jazykové varianty mají jen tři schémata izolace; `banner.png`, `security-layers.png` a `app.png` text k překladu nemají a jsou jednojazyčné. Kde obrázek na stránce stojí, určuje sestavení webu, ne soubory v `doc/boxmybot/`; texty se kvůli nim nemění. Alternativní text obrázku je v jazyce stránky, z `assets/<jazyk>/site.yaml`.
- Web je čitelný i na telefonu.
- **Titulky stránek** (`<title>`): úvodní stránka „BoxMyBot – <claim>“ s claimem jazyka stránky (`documentation/R14`), ostatní „<nadpis stránky> – BoxMyBot“; oddělovačem je pomlčka „–“ s mezerami.
- **`assets/<jazyk>/site.yaml`** (vlastní editor obsahu appky, jeden pro každý z osmi jazyků) má pole: `claim` (krátké heslo appky, jeden řádek), `copy_button` (popisek tlačítka pro zkopírování), `nav_source`, `nav_license`, `nav_releases`, `version_label` (popisky odkazů ven a verze), `language_name` (název jazyka v něm samém) a `image_alt` s alternativním textem pro `banner`, `security_layers`, `isolation_windows`, `isolation_macos`, `isolation_linux` a `app_icon`. Všechny soubory mají stejná pole, žádné není prázdné; jinak sestavení selže. Jiný text sestavení webu nemá.

## Sestavení

Hotový generátor statických stránek, např. mdBook, v pevné verzi s ověřením SHA-256; vlastní generátor nevzniká. Skript `scripts/build_site.py` připraví vstup (úvodní stránka, osnova, odkazy ven, kopie použitých obrázků z `assets/media/` do webu), spustí generátor a zkontroluje výsledek. Jde spustit i bez zveřejnění, `make site`, výstup v `dist/site/`.

**Bez sledování:** web nenastavuje cookies, nemá měření návštěvnosti a nenačítá nic z cizí adresy; písma, styly i skripty jsou jeho součástí. Uložení vzhledu v prohlížeči generátorem, pokud ho má, zůstává jen v něm.

## Stálé odkazy

- Každý nadpis druhé a třetí úrovně v `doc/boxmybot/<jazyk>/` i v každém jazyce README repozitáře má před sebou vlastní kotvu `<a id="…"></a>`: anglicky, malými písmeny a s pomlčkami, jedinečná v souboru. Funguje stejně na GitHubu i na webu a nezávisí na textu nadpisu. Instalace má kotvy `install`, `install-windows`, `install-macos`, `install-linux`. Táž stránka nebo README má ve všech jazycích stejnou sadu kotev ve stejném pořadí.
- Na webu je u každého nadpisu viditelný odkaz na něj.
- Jednou vydaná adresa stránky a kotva se nemění a nemaže. Seznam je v `doc/site-anchors.txt` (adresy bez jazyka; každá platí pro všech osm `/<jazyk>/` a dřívější adresy bez jazyka i jako přesměrování); test selže, když některá ze seznamu chybí, novou do něj přidá tatáž změna. Zrušená stránka ze seznamu nezmizí: její adresa a kotvy přesměrují na úvod stránky `installation` v témže jazyce.

README repozitáře (vlastní ho editor obsahu appky) je v osmi jazycích (`documentation/R14`): `README.md` v kořeni je anglicky (jazyk, který dostane i návštěvník webu s nepodporovaným jazykem), ostatní jazyky v `assets/<jazyk>/README.md` (šablona v53 §Obsah a README appky). Každý má obsah podle `distribution.md` §Návod ke stažení, hned pod nadpisem řádek s odkazy na ostatní jazyky (kořenový na `assets/<jazyk>/README.md`, jazykové na kořenový a na sebe navzájem), dál odkazy na své hlavní části a odkaz na web v témže jazyce (`https://boxmybot.com/<jazyk>/`). Všech osm má stejné části, stejné příkazy a stejnou verzi. Adresa webu patří i do `homepage` v `assets/github.yaml`.

## Zveřejnění

Workflow `pages.yml` v repozitáři appky:

1. spustí ho zveřejnění vydání (`release: published`, tedy až když člověk zveřejní koncept) a jde spustit i ručně; na zveřejnění předběžného vydání (kandidáta `v<verze>-rc.<n>`, šablona v57 §Kandidát na vydání) nereaguje;
2. vezme vždy tag **nejnovějšího** zveřejněného vydání, které není předběžné, ne stav `main`, takže web nepopisuje nevydanou verzi ani kandidáta;
3. sestaví a zkontroluje web a nasadí ho akcemi GitHubu pro Pages. Při chybě zůstane předchozí web a workflow skončí chybou.

Jednou předem nastaví člověk (postup v `doc/development.md`): v Settings → Pages zdroj GitHub Actions, vlastní doménu `boxmybot.com` a vynucené HTTPS; ověření domény v účtu na GitHubu; DNS záznamy domény a `www`; v prostředí `github-pages` povolené nasazení z `main` i z tagů `v*` (výchozí nastavení tagy nepouští).

## Akceptační kritéria

1. Na úvodní stránce každého jazyka jsou instalační příkazy pro všechny podporované systémy, shodné s `installation.md`, každý s tlačítkem pro zkopírování; ověřuje test nad sestaveným webem.
2. Test nad sestaveným webem: všechny soubory `doc/boxmybot/<jazyk>/` mají stránku ve všech osmi jazycích, žádný vnitřní odkaz ani kotva nevede nikam, žádný zdroj se nenačítá z cizí adresy a nenastavuje se cookie.
3. Test nad sestaveným webem v každém jazyce: banner, obrázek vrstev, tři schémata izolace a ikona v hlavičce jsou na svých stránkách, favicon existuje a odkazuje na něj každá stránka, soubory existují v sestaveném webu, obrázky s textem jsou ve variantě jazyka stránky, mají alternativní text v jazyce stránky a žádný se nenačítá z cizí adresy.
4. Test nad sestaveným webem: titulek úvodní stránky každého jazyka je „BoxMyBot – “ a claim z `assets/<jazyk>/site.yaml`, titulek každé další stránky je její nadpis a „ – BoxMyBot“; žádný titulek neopakuje „BoxMyBot“ dvakrát.
5. Každá adresa z `doc/site-anchors.txt` existuje ve všech osmi jazycích i jako přesměrování bez jazyka; nadpisy bez kotvy a stránky, jejichž kotvy se mezi jazyky liší, test odmítne v `doc/boxmybot/` i v README.
6. Po zveřejnění vydání web bez další práce uvádí jeho verzi ve všech jazycích; při ruční kontrole po vydání se porovná s nejnovějším vydáním.
7. Člověk, který nezná GitHub, na webu najde postup instalace pro svůj systém; ověří se při ruční kontrole před vydáním nad místně sestaveným webem.
8. Test nad sestaveným webem: kořen se skriptem pro prohlížeč s jazyky `de-AT, en` přejde na `/de/`, s `ja` na `/en/`, bez skriptu na `/en/`; každá stránka má přepínač na tutéž stránku v osmi jazycích a správné `lang` (`documentation/R14`).
9. Test nad repozitářem: README existuje v osmi jazycích se stejnými kotvami, příkazy a verzí a každý má přepínač jazyků (`documentation/R14`).
