# Změny, uložené stavy a verze

Platí pro každý projekt s gitem (`github/R12`), se zálohou i bez ní. Projekt bez gitu nástroje i tlačítka odmítnou s nabídkou git zapnout (`init_git`, v detailu tlačítko).

## Pojmy

- **Hlavní větev** `main`. Ve větvi, kterou založil uživatel jinak (např. `master`), se za hlavní bere větev, na kterou ukazuje `origin/HEAD`, jinak ta jediná z `main`/`master`, která existuje. Nejde-li určit, nástroje vrátí chybu s radou větev přejmenovat na `main`.
- **Změna** (`github/R15`) je větev `change/<YYYY-MM-DD>-<slug>`: datum založení a `slug` z názvu (malá písmena bez diakritiky, číslice a `-`, nejvýš 40 znaků; obsazený název dostane `-2`, `-3`). Srozumitelný název se uloží jako popis větve (`branch.<name>.description` v `.git/config`; zapisuje ho jádro přímo, protože soubor je pro Linux chráněný, `projects/R16`) a zároveň je první řádek zprávy prvního uloženého stavu; když popis chybí, název se odvodí ze `slug`.
- **Stav změny** se odvozuje jen z gitu, appka si ho nikam zvlášť neukládá:
  - **rozdělaná** – změna, ve které je projekt právě přepnutý (`HEAD`). Je vždy nejvýš jedna, protože přepnutý jde být jen do jedné větve;
  - **odložená** – jiná větev `change/…`, která není celá v hlavní větvi a nemá zahozenou dvojici;
  - **přijatá** – její poslední stav je obsažený v hlavní větvi;
  - **zahozená** – existuje k ní větev `discarded/<stejný název>`.
- **Uložený stav** (`github/R5`) je commit ve změně se srozumitelným popisem.
- **Verze** (`github/R16`) je anotovaná značka `v<N>` na commitu hlavní větve, verzi nejde smazat ani přejmenovat (`github/R16`, `github/R7`), `N` je o jedna vyšší než nejvyšší existující `v<číslo>`, popis značky `Version <N> – <YYYY-MM-DD>`. Jiné značky si agent vytváří sám (`github/R4`), za verze se nepočítají. Verze vzniká jen na žádost uživatele: tlačítkem Vydat verzi v detailu projektu, nebo nástrojem `create_version`, který agent volá na pokyn uživatele (`github/R16`); appka ani pravidla pro agenta ji nevytvářejí samy.

## Operace

Operace provádí jádro příkazy `git` v Linuxu pod uživatelem projektu (spustí Linux podle `sandbox/R10`). Volá je MCP nástroj (`mcp/R21`) i tlačítko v detailu projektu. Každá operace, která by mohla přijít o neuloženou práci, ji nejdřív uloží jako stav rozdělané změny se zprávou `Auto-save before <operace>`; když rozdělaná změna není a úpravy jsou v hlavní větvi, založí pro ně změnu „Neuložené úpravy z <D. M. YYYY HH:MM>“ (větev `change/<YYYY-MM-DD>-unsaved-<HHMM>`) (`github/R15`). Hlavní větev se tedy nikdy nemění jinak než přijetím.

| Operace | Chování |
|---|---|
| založit změnu | Je-li rozdělaná jiná změna, nejdřív ji uloží a odloží. Založí větev z hlavní větve a přepne do ní. Neuložené úpravy v hlavní větvi přenese do nové změny. |
| uložit stav | `git add -A` a commit ve rozdělané změně se zadaným popisem. Bez rozdělané změny chyba s pokynem změnu založit (nebo parametr `change_name`, který ji rovnou založí). Bez úprav nic nevznikne a odpověď to řekne. U zálohovaného projektu stav hned odešle (`github/R5`); selhání odeslání nevrací uložení zpět, odpověď ho uvede. |
| rozdíly | Proti hlavní větvi, nebo proti zadanému uloženému stavu či verzi; neuložené úpravy zvlášť. Seznam souborů s počtem řádků a volitelně obsah rozdílu podle limitu odpovědi (`mcp/R13`). |
| odložit | Uloží a přepne do hlavní větve. |
| vrátit se ke změně | Uloží a odloží rozdělanou, přepne do zvolené odložené. |
| přijmout | Uloží a sloučí změnu do hlavní větve (`git merge --no-ff`, zpráva `Accept change: <název>`). Při konfliktu sloučení zruší (`git merge --abort`), hlavní větev i změna zůstanou beze změny a projekt zůstane v rozdělané změně. U zálohovaného projektu se odešle hlavní větev i změna. |
| zahodit | Uloží rozdělanou, vytvoří `discarded/<název>` na jejím posledním stavu, smaže místní `change/<název>` a přepne do hlavní větve. Uložené stavy tak zůstanou v historii i na GitHubu a detail projektu zahozenou změnu už neukazuje (`github/R15`). Na GitHubu zůstane i původní větev, protože ji smazat nejde (`github/R7`); `discarded/<název>` se odešle také. |
| vrátit k dřívějšímu stavu (`github/R14`) | Cíl: uložený stav rozdělané změny, přijatý stav hlavní větve, nebo verze. Nejdřív uloží současný stav. Pak soubory projektu nastaví na obsah cíle a uloží to jako nový stav `Restore to <cíl>`; historie se nepřepisuje a návrat jde vzít zpět dalším návratem k předchozímu stavu. U uloženého stavu rozdělané změny vznikne nový stav v ní. U přijatého stavu nebo verze se rozdělaná odloží a vznikne nová změna `Restore to <cíl>`. |

Při návratu se nemění soubory vynechané `.gitignore` ani chráněné soubory (`projects/R16`): obnova se omezí na sledované soubory mimo chráněné cesty (stejná funkce jako `features/projects/files.md`). Liší-li se chráněný soubor od cíle, odpověď i okno ho vyjmenují s vysvětlením, že zůstal beze změny.

Verze: **vydat verzi** jen nad hlavní větví, kterou neopouští rozdělaná změna; značka se dá na poslední commit hlavní větve. Je-li ten commit už označený verzí, nic nevznikne a odpověď to řekne. U zálohovaného projektu se značka odešle.

## Odpověď

Každý nástroj (`mcp/R21`) vrací kromě výsledku i strukturovaný **stav projektu** (`project_git_status`): hlavní větev, rozdělaná změna (název, větev, datum, počet uložených stavů), odložené změny, počet neuložených souborů, počet neodeslaných stavů, poslední verze a zda má hlavní větev novější přijaté změny než poslední verze, a pole `next_steps` s krátkými doporučeními (např. „save the state“, „accept the change“, „resolve the conflict“). U konfliktu navíc `conflict_files` a postup: v rozdělané změně sloučit hlavní větev příkazem `git merge main`, vyřešit soubory, uložit stav a změnu znovu přijmout. Okno u konfliktu nabídne tlačítko Zkopírovat zprávu pro agenta se stejným obsahem.

Běžné příkazy `git` dál fungují (`github/R4`); nástroje stav čtou vždy z gitu, takže jejich kombinace nic nerozbije. Když agent stav uvede do podoby, kterou tabulka výš nepopisuje (např. rozpracované sloučení, odpojený `HEAD`), nástroje měnící stav vrátí chybu s popisem a doporučením, `get_git_status` funguje vždy.

## Detail projektu (`github/R15`, `github/R16`, `ui/R3`)

Část Změny: rozdělaná změna s datem a počtem uložených stavů, odložené změny (vrátit se, zahodit), tlačítka Přijmout, Odložit, Vrátit k… (výběr uloženého stavu, přijatého stavu nebo verze), seznam verzí s datem, upozornění „V hlavní větvi jsou přijaté změny bez verze“ s tlačítkem Vydat verzi. Zahození a návrat vyžadují potvrzení. Při běžícím Linuxu se stav čte z gitu, jinak se ukáže poslední známý s poznámkou o čase; kvůli zobrazení se Linux nespouští.

## Akceptační kritéria

1. Založení, uložení, odložení, návrat ke změně, přijetí a zahození projdou přes MCP i v okně; rozdělaná je vždy nejvýš jedna a hlavní větev se mění jen přijetím (`github/R15`, `mcp/R21`).
2. Konflikt při přijetí ponechá hlavní větev i změnu beze změny a odpověď vyjmenuje soubory (`github/R15`).
3. Zahozená změna zmizí z odložených a její stavy zůstanou dosažitelné v `discarded/…` (`github/R15`).
4. Návrat k uloženému stavu, přijatému stavu i verzi nepřepíše historii, jde vzít zpět a nezmění soubory v `.gitignore` ani chráněné; ty vyjmenuje (`github/R14`).
5. Žádná operace nepřijde o neuložené úpravy (`mcp/R21`).
6. Vydání verze vytvoří `v<N>` s datem na hlavní větvi; detail ukáže seznam verzí a novější přijaté změny (`github/R16`).
7. Každá odpověď obsahuje stav projektu a `next_steps` (`mcp/R21`).
8. Projekt bez gitu nástroje odmítnou s nabídkou git zapnout (`github/R14`).
