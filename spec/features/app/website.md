# Web a README (`documentation/R11`)

Veřejný web appky na `https://boxmybot.com`, na GitHub Pages z veřejného repozitáře appky (`constraints/R1`, `constraints/R7`). Instalace ani aktualizace na něm nezávisí (`distribution.md` §Veřejná adresa).

## Obsah

Web se celý vyrábí z `doc/boxmybot/` (`documentation.md`); žádný text nemá vlastní kopii.

| Stránka | Zdroj |
|---|---|
| úvodní stránka | `README.md` složky: co appka dělá a pro koho je, a za tím instalační příkaz pro každý podporovaný systém, převzatý při sestavení z `installation.md` |
| dokumentace | ostatní soubory složky, jeden soubor = jedna stránka |

- Úvodní stránka začíná odkazy na své hlavní části: co appka dělá, pro koho je, instalace (zvlášť Windows, Mac, Linux), dokumentace.
- Každý blok příkazu má tlačítko **Zkopírovat**. Bez JavaScriptu je příkaz čitelný a jde označit.
- Každá stránka má v navigaci i odkazy na zdrojový kód, licenci (`LICENSE` v repozitáři, `constraints/R2`) a vydání (GitHub Releases, `platform/R14`) a uvádí popisovanou verzi. Tyto odkazy ven přidává sestavení webu, v `doc/boxmybot/` nejsou.
- Odkazy mezi soubory `.md` se převedou na stránky webu.
- Web je česky a čitelný i na telefonu.

## Sestavení

Hotový generátor statických stránek, např. mdBook, v pevné verzi s ověřením SHA-256; vlastní generátor nevzniká. Skript `scripts/build_site.py` připraví vstup (úvodní stránka, osnova, odkazy ven), spustí generátor a zkontroluje výsledek. Jde spustit i bez zveřejnění, `make site`, výstup v `dist/site/`.

**Bez sledování:** web nenastavuje cookies, nemá měření návštěvnosti a nenačítá nic z cizí adresy; písma, styly i skripty jsou jeho součástí. Uložení vzhledu v prohlížeči generátorem, pokud ho má, zůstává jen v něm.

## Stálé odkazy

- Každý nadpis druhé a třetí úrovně v `doc/boxmybot/` i v `README.md` repozitáře má před sebou vlastní kotvu `<a id="…"></a>`: anglicky, malými písmeny a s pomlčkami, jedinečná v souboru. Funguje stejně na GitHubu i na webu a nezávisí na textu nadpisu. Instalace má kotvy `install`, `install-windows`, `install-macos`, `install-linux`.
- Na webu je u každého nadpisu viditelný odkaz na něj.
- Jednou vydaná adresa stránky a kotva se nemění a nemaže. Seznam je v `doc/site-anchors.txt`; test selže, když některá ze seznamu chybí, novou do něj přidá tatáž změna.

`README.md` repozitáře (vlastní ho editor obsahu appky) má obsah podle `distribution.md` §Návod ke stažení, na začátku odkazy na své hlavní části a odkaz na web. Adresa webu patří i do `homepage` v `assets/github.yaml`.

## Zveřejnění

Workflow `pages.yml` v repozitáři appky:

1. spustí ho zveřejnění vydání (`release: published`, tedy až když člověk zveřejní koncept) a jde spustit i ručně;
2. vezme vždy tag **nejnovějšího** zveřejněného vydání, ne stav `main`, takže web nepopisuje nevydanou verzi;
3. sestaví a zkontroluje web a nasadí ho akcemi GitHubu pro Pages. Při chybě zůstane předchozí web a workflow skončí chybou.

Jednou předem nastaví člověk (postup v `doc/development.md`): v Settings → Pages zdroj GitHub Actions, vlastní doménu `boxmybot.com` a vynucené HTTPS; ověření domény v účtu na GitHubu; DNS záznamy domény a `www`; v prostředí `github-pages` povolené nasazení z `main` i z tagů `v*` (výchozí nastavení tagy nepouští).

## Akceptační kritéria

1. Na úvodní stránce jsou instalační příkazy pro všechny podporované systémy, shodné s `installation.md`, každý s tlačítkem Zkopírovat; ověřuje test nad sestaveným webem.
2. Test nad sestaveným webem: všechny soubory `doc/boxmybot/` mají stránku, žádný vnitřní odkaz ani kotva nevede nikam, žádný zdroj se nenačítá z cizí adresy a nenastavuje se cookie.
3. Každá adresa z `doc/site-anchors.txt` existuje a nadpisy bez kotvy v `doc/boxmybot/` i v `README.md` test odmítne.
4. Po zveřejnění vydání web bez další práce uvádí jeho verzi; při ruční kontrole po vydání se porovná s nejnovějším vydáním.
5. Člověk, který nezná GitHub, na webu najde postup instalace pro svůj systém; ověří se při ruční kontrole před vydáním nad místně sestaveným webem.
