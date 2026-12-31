# Git a záloha na GitHub

Změny, uložené stavy a verze jsou v `changes.md`. Zde „uložený stav“ je commit, „verze“ značka `v<N>` (`github/R16`).

## Připojení účtu (`github/R2`)

Přihlášení v prohlížeči postupem GitHubu pro zařízení (device flow): okno ukáže kód s tlačítkem Zkopírovat a otevřít GitHub, vysvětlí založení účtu a čeká na potvrzení. Vyžaduje jednu OAuth aplikaci NašíApky s povoleným device flow; v appce je jen její veřejné `client_id`, žádné tajemství. Rozsah `repo`. Token je v úložišti pověření. Připojený je nejvýš jeden účet.

Odpojení token smaže; projekty a repozitáře zůstanou, odesílání hlásí, že GitHub není připojený. Appka uvede odkaz, kde jde oprávnění zrušit i na GitHubu. Neplatný token se projeví výzvou k novému připojení.

## Git bez zálohy (`github/R12`)

`init_git` funguje bez účtu GitHub i bez spuštěného Linuxu. Jádro založí prázdný repozitář s větví `main` a výchozí `.gitignore` podle kroků 2 a 3 níže, ale bez vzdáleného repozitáře. Stav neukládá a nic neodesílá, to dělá agent (`changes.md`, příkazy `git`). Má-li projekt `.git` (složku i soubor), nezmění se v něm nic a nástroj vrátí `already_exists`.

Detail projektu dál ukazuje, že projekt zálohovaný není. Pozdější zapnutí zálohy je zapnutí projektu s vlastním gitem.

## Zapnutí zálohy (`github/R3`)

Z detailu projektu nebo `enable_backup`. Bez připojeného účtu skončí návodem připojit ho v okně. Projekt bez vlastního gitu se zapne hned, i na žádost agenta. Kroky (každý jde bezpečně zopakovat):

1. Založit **soukromý** repozitář podle názvu projektu převedeného na povolené znaky; existuje-li název na účtu, přidat číslo. Existující repozitář se nikdy nepoužije bez uživatele.
2. Chybí-li `.git` (nebo je to jen neúplný zbytek po nezdařeném `git init`, tedy složka bez `HEAD`, objektů i větví), jádro založí ve složce projektu prázdný repozitář s větví `main`, vzdáleným `origin` (běžná adresa `https://github.com/…`) a jejím sledováním. Zapisuje přímo, protože `.git/config` je pro Linux chráněný (`projects/R16`).
3. Chybí-li `.gitignore`, vytvořit výchozí: `.env*` (kromě `.env.example`), `*.pem`, `*.key`, `*.pfx`, `id_rsa*`, `credentials*.json`, `node_modules/`, `.venv/`, `venv/`, `__pycache__/`, `dist/`, `build/`, `tmp/`, `*.log`, `.DS_Store`, `Thumbs.db`.
4. V Linuxu pod uživatelem projektu uložit první stav a odeslat ho.

### Projekt s vlastním gitem (`github/R10`)

Zapnutí vždy potvrdí uživatel v okně, i když o ně požádal agent. Žádost agenta se chová jako žádost o doménu (`features/network/domains.md`): ikona, upozornění, čekání nejvýš 45 s, pak `pending`. Potvrzení říká, že se odešle celá dosavadní historie včetně souborů z ní už smazaných.

| Napojení (kterýkoli vzdálený repozitář v gitu) | Kam zálohovat |
|---|---|
| žádné | nový soukromý repozitář |
| soukromý repozitář, jehož vlastníkem je připojený účet (ověří se přes API GitHubu) | uživatel vybere: tento, nebo nový soukromý |
| jiné (veřejný, cizí, firemní, mimo GitHub) nebo neověřitelné | jen nový soukromý; původní napojení zůstane beze změny |

- Nový repozitář se přidá jako `origin`, je-li volný, jinak jako `backup` (případně `backup-2`). Stávající vzdálené repozitáře, větve, jejich názvy ani `.gitignore` se nemění, jen aktuální větev nově sleduje zálohu.
- Odešlou se všechny místní větve a značky. Neuložené změny appka neukládá, projeví se ve stavu zálohy.
- Před odesláním se historie ověří (`git fsck`). Záloha se nezapne a okno i agent dostanou důvod, když je `.git` soubor (worktree, submodul), historie je neúplná (mělké nebo částečné stažení), odkazuje na objekty jinde (`alternates`), je poškozená, používá Git LFS, obsahuje soubor nad 100 MB nebo se rozchází s vybraným repozitářem. Nový repozitář se zakládá až po této kontrole.
- Git bez jediného uloženého stavu se po potvrzení chová jako nový projekt.

### Vypnutí (`github/R9`)

V detailu projektu. Jádro pak odeslání odmítne s textem, že zálohu vypnul uživatel, a detail na neodeslané změny neupozorňuje. Nové zapnutí je zapnutí projektu s vlastním gitem, takže ho agent bez uživatele neprovede.

## Cesta k GitHubu (`github/R4`, `github/R7`)

Odesílají se větve i značky; agent je vytváří i odesílá běžnými příkazy `git` (`github/R4`).

Příkazy `git` projektu nemluví s GitHubem přímo a v Linuxu nikdy není token:

1. Konfigurace gitu spravovaná appkou (`/etc/boxmybot/users/<linux_user>.gitconfig`, zapisuje ji root, mimo složku projektu a domov, pro agenta jen pro čtení) přesměruje přes `url.<relay>.insteadOf` adresu zálohy projektu (`https://github.com/<owner>/<repo>.git` i `git@github.com:<owner>/<repo>.git`) na `http://git.boxmybot.internal/backup.git`. Jiných adres se přesměrování netýká. Tatáž konfigurace nastavuje autora a jen pro repozitář v `~/project` také `core.fileMode=false`, `core.symlinks=false` a `core.checkStat=minimal` (`sshfs` přiděluje čísla inode znovu po každém připojení, git by jinak po připojení znovu četl obsah všech souborů); v domově odkazy a práva fungují běžně. Platí i pro projekt bez zálohy, jen bez přesměrování.
2. Jméno `git.boxmybot.internal` vede bránou projektu přímo do jádra. Jádro je relay pro smart HTTP gitu: stažení (`git-upload-pack`) i odeslání (`git-receive-pack`) předá rovnou GitHubu a přidá přihlášení. Repozitář určí podle projektu, ze kterého spojení přišlo, nikdy podle adresy od agenta. V Linuxu není žádná kopie repozitáře ani služební uživatel. Chyba GitHubu (např. soubor nad 100 MB) se ukáže agentovi.
3. Jádro propustí jen protokol gitu k repozitáři projektu; u vypnuté zálohy (`github/R9`) odeslání odmítne.
4. U každého odeslání (`git-receive-pack`) jádro mimo Linux přečte seznam požadovaných změn odkazů a celé odeslání odmítne (nic na GitHub nepošle), když některá:
   - maže větev nebo značku (nová hodnota nulová);
   - mění existující značku (`refs/tags/…` s nenulovou starou hodnotou);
   - mění jiný odkaz než `refs/heads/…` a `refs/tags/…`.

   Přepsání historie větve jádro z odeslaných dat nepozná, proto větve na GitHubu přímo nemění: data odešle pod dočasné odkazy `refs/boxmybot/incoming/<náhodné id>/…` a větev pak posune voláním API GitHubu „Update a reference“ s `force: false`, které jiný než rychlý posun odmítne; novou větev založí „Create a reference“. Značky vzniknou jen jako nové. Dočasné odkazy jádro po dokončení smaže, i po chybě. Výsledek vrátí gitu jako běžné hlášení odeslání, odmítnutý odkaz s důvodem `rejected by BoxMyBot: <reason>` (`github/R7`).

Na jiné repozitáře se přihlášení nikdy nepoužije. Cizí veřejné repozitáře stahuje git přímo přes bránu projektu bez přihlášení, jen z povolené domény (`github/R13`, `features/network/domains.md`); místo dotazu na přihlášení skončí hned chybou. Git LFS se nepodporuje. Uživatel může mimo appku používat vlastní git beze změny.

## Autor (`github/R8`)

Jméno z účtu (jinak login), adresa `<id>+<login>@users.noreply.github.com`. Bez připojeného účtu jméno `BoxMyBot user` a adresa `user@boxmybot.invalid` (`github/R12`). Po připojení nebo odpojení účtu platí nový autor pro další verze, starší se nepřepisují. Uložené stavy ani verze se nepodepisují.

## Stav zálohy (`github/R5`, `github/R9`)

Detail ukazuje čas posledního úspěšného odeslání. Neodeslané změny: při běžícím Linuxu podle gitu (neuložené úpravy i neodeslané stavy), jinak podle souborů změněných po posledním odeslání s textem „možná neodeslané změny“; kvůli stavu se Linux nespouští. Text je klidný: „Poslední změny ještě nejsou zálohované. Požádejte agenta, ať je uloží a odešle.“ s tlačítkem Zkopírovat zprávu pro agenta; zpráva uvede název projektu a požádá agenta, ať uloží stav a odešle ho. Appka sama zálohu na pokyn uživatele nespouští. Pravidlo pro agenta je v `features/mcp/interface.md`.

## Stažení projektů (`github/R6`)

Seznam repozitářů účtu s hledáním a výběrem více položek. Každý se stáhne do nové podsložky s celou historií a zapnutou zálohou. Existuje-li složka toho názvu, repozitář se přeskočí s vysvětlením a nic se nezmění. Stahuje se do dočasné složky mimo kořenový adresář a do něj se přesune až celý; přerušené stažení nezanechá projekt. Ukazuje se průběh a výsledek po repozitářích.

## Chráněné soubory z GitHubu (`github/R11`)

Platí pro stažení projektu i pro každé pozdější stažení změn.

1. Soubory z GitHubu zapisuje jen git v Linuxu přes vrstvu z `features/projects/files.md`. Ta chráněnou cestu odmítne vždy; na gitu tedy bezpečnost nestojí.
2. Seznam vynechaných souborů spočítá jádro při stažení, které jde přes relay (§Cesta k GitHubu): z požadovaných stavů (řádky `want` v požadavku `git-upload-pack`) načte jejich strom přes API GitHubu „Get a tree“ (`recursive`) a projde ho toutéž funkcí, kterou používá vrstva. Platí i pro první stažení projektu (`github/R6`), které jde stejnou cestou. Uloží ho do `withheld_files` a detail ho ukáže s vysvětlením, že soubory mohou na počítači samy spouštět příkazy.
3. Git je má vynechat bez chyby a další uložené stavy je nesmějí smazat. Použije se hotový `sparse-checkout` gitu: jádro do něj před stažením zapíše chráněné cesty, které ve složce nejsou nebo se proti příchozímu stavu liší. Chráněné soubory, které ve složce jsou a neliší se, zůstávají běžnou součástí uložených stavů.
4. Uživatel si u každého souboru zobrazí obsah (u binárního typ a velikost) a po výslovném potvrzení ho přidá; předvolené je nepřidat. Jádro ho pak zapíše samo přesně v zobrazeném znění. Přes MCP to nejde.
5. Změna už přidaného souboru na GitHubu se chová stejně: na počítači zůstane dosavadní znění, dokud uživatel nové nepotvrdí.

Neprojde-li bod 3 v prototypu, stažení změn skončí srozumitelnou chybou beze změny složky a implementátor to nahlásí; vlastní náhrada gitu nevzniká.

## Akceptační kritéria

1. Nový počítač: připojit GitHub, vybrat projekty; historie, změny, verze i soubory odpovídají (`github/R1`, `github/R6`).
2. `git push --force` přepisující historii, smazání větve, smazání a přesunutí značky selžou a GitHub se nezmění, i když agent předtím libovolně změnil `.git` projektu (háčky, konfigurace, vzdálené adresy); automatický test pro každou kombinaci. Běžný `git push` větve i nové značky projde a dočasné odkazy na GitHubu nezůstanou (`github/R4`, `github/R7`).
3. Token není v Linuxu: v souborech, prostředí, procesech ani v provozu mezi Linuxem a jádrem (`github/R7`).
4. Projekt se nedostane k jinému soukromému repozitáři téhož účtu (`github/R7`).
5. Chráněný soubor, který agent vložil do uloženého stavu i nízkoúrovňovým příkazem gitu, po stažení projektu ani změn na počítači nevznikne bez potvrzení; další uložený stav ho na GitHubu nesmaže (`github/R11`).
6. Projekt s vlastním gitem se na žádost agenta bez potvrzení neodešle; u veřejného `origin` vznikne nový soukromý repozitář a `origin` zůstane (`github/R10`).
7. Mělce stažená historie zálohu nezapne, uvede důvod a na GitHubu nic nevznikne (`github/R10`).
8. Po vypnutí zálohy `git push` nic neodešle a agent ji sám nezapne (`github/R9`).
9. Bez účtu GitHub `init_git` založí git, agent uloží stav a nic se neodešle; druhé volání ani volání nad existujícím gitem nic nezmění. Po pozdějším zapnutí zálohy je na GitHubu celá historie (`github/R12`, `github/R10`).
10. `git clone` veřejného repozitáře do domova projde jen s povolenou doménou a bez přihlášení; soukromý repozitář připojeného účtu se tak stáhnout nedá a `git clone` do `~/project` selže (`github/R13`, `github/R7`).
11. Repozitář je soukromý a uložené stavy nesou adresu `noreply` (`github/R3`, `github/R8`).
