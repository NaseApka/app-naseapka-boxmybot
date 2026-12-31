# Záloha nastavení a hesel

Zálohu projektů (repozitář projektu) popisuje `features/github/backup.md`. Tady jde o zálohu nastavení appky do jednoho servisního repozitáře (`backup/R1`).

## Servisní repozitář (`backup/R1`)

Po připojení GitHubu (`github/R2`) okno jednou nabídne zálohu nastavení; nabídka jde zavřít a zapnout později v Nastavení. Po souhlasu jádro přes API GitHubu založí **soukromý** repozitář `boxmybot-settings` (je-li jméno obsazené repozitářem, který nezaložila appka, přidá číslo). Appka ho pozná podle souboru `boxmybot-backup.json` v kořeni.

- Repozitář spravuje jen jádro přes API GitHubu (obsah souborů a commity), nikdy přes Linux; agent k němu nemá nástroj ani přístup.
- Seznam repozitářů ke stažení jako projekt (`github/R6`) servisní repozitáře vynechá (podle `boxmybot-backup.json`).
- `boxmybot-backup.json` obsahuje verzi formátu, kontrolní hodnotu obnovovacího kódu (§Obnovovací kód) a sůl `kdf_salt` (§Šifrování).

Data jsou ve třech vrstvách (`backup/R1`, `backup/R7`), rozdělení řeší §Vrstvy a slučování:

| Soubor | Vrstva | Obsah |
|---|---|---|
| `machines/<machine_id>/machine.json` | nastavení počítače | název počítače, systém a verze appky, `updated_at`; `root_dir`; stažené projekty (`project_id` → název složky v `root_dir`); připojení profilů k projektům (`profile_id` → `project_id`) |
| `shared/app.json` | sdílené nastavení appky | obecné nastavení appky bez cest specifických pro počítač; seznam šablon bez odkazů (`templates/R4`); profily prohlížeče: id, název, režim pro agenta, SHA-256 uloženého archivu (`browser/R10`, `browser/R12`) |
| `shared/templates/<template_id>.zip` | sdílené nastavení appky | zip šablony (`features/templates/templates.md` §Záloha) |
| `shared/projects/<project_id>.json` | sdílené nastavení projektů | název projektu, vazba zálohy (repozitář), výjimky a sady sítě (`network/R5`), vzdálené servery bez hesel (`remote/R2`), jména tajemství (`projects/R9`), šablona projektu a zapracovaná verze (`templates/R13`) |
| `shared/secrets.age` | sdílené nastavení projektů | zašifrovaná hesla a hodnoty tajemství (§Šifrování), jen když je záloha hesel zapnutá |
| `shared/profiles/<profile_id>.tar.zst.age` | sdílené nastavení appky | zašifrovaná data profilu bez cache, jen se zapnutou zálohou hesel (`features/browser/control.md` §Záloha profilu) |

`machine_id` je náhodné id, které počítač vytvoří při prvním zapnutí zálohy nebo obnově a drží v lokálním nastavení. `project_id` je náhodné id projektu, které vznikne při jeho prvním zápisu do zálohy a lokálně se váže ke složce projektu (`projects/R17`); podle něj se sdílené nastavení projektu páruje se staženým projektem na každém počítači.

Po každé změně zálohovaných dat jádro do 30 s (změny se slučují) zapíše nový commit; nemění-li se obsah, commit nevzniká. Commit přes API se opírá o poslední známý commit; při konfliktu jádro načte nový stav, sloučí (§Vrstvy a slučování) a zapíše znovu. Selhání (síť, neplatný token, smazaný repozitář) okno ukáže v Nastavení s časem posledního úspěchu a jádro to zkouší znovu po 1, 5 a pak každých 30 minut a při každé další změně (`backup/R6`). Smazaný repozitář se znovu nezakládá bez uživatele.

## Vrstvy a slučování (`backup/R7`)

- **Nastavení počítače** zapisuje jen počítač, kterému patří (`machines/<machine_id>/`); ostatní počítače ho nepřepisují a čtou z něj jen název a čas pro výpis v Nastavení.
- **Sdílené nastavení appky a projektů** (`shared/`) je stejné na všech počítačích uživatele. Každá položka nese `updated_at` (UTC) a `updated_by` (`machine_id`). Položkou je: jedno nastavení appky, jedna šablona, jeden profil (metadata i data), u projektu repozitář, jedna povolená trojice nebo sada sítě, jeden vzdálený server, jedno tajemství (jméno i hodnota), jedno heslo nebo klíč serveru. Smazání položky se zapíše jako náhrobek s `updated_at` (držený 90 dní), aby ho starší stav jiného počítače nevrátil.
- **Synchronizace**: běžící appka načte stav `shared/` při spuštění, pak jednou za minutu a před každým zápisem. Rozdílné položky sloučí: změny různých položek se zachovají všechny; u téže položky změněné na dvou počítačích od poslední společné verze platí vyšší `updated_at`. Přepíše-li se tak místní změna, okno ukáže upozornění „Položka <název> byla změněna na počítači <název počítače>. Vaše hodnota <hodnota> byla přepsána.“; u hesel a tajemství se hodnota neukazuje, jen jméno. Hesla a tajemství se slučují po rozšifrování `secrets.age` stejným pravidlem.
- Synchronizace sdíleného nastavení nikdy nemění nastavení počítače: nestáhne ani neodstraní projekt, nezmění `root_dir` ani připojení profilů. Sdílené nastavení projektu, který na tomto počítači stažený není, se jen drží pro pozdější stažení (§Obnova).
- Výjimky sítě a vzdálené servery, které přišly synchronizací z jiného počítače, platí hned; potvrzení vyžaduje jen obnova na novém počítači (`backup/R5`).
- V Nastavení oddíl Záloha nastavení ukazuje stav zálohy („zálohováno“ s časem, „čeká na odeslání“, chyba) a počítače, které do repozitáře zálohují (název, kdy naposledy).

## Šifrování (`backup/R2`)

Formát **age** (knihovna `age`), ne vlastní šifrování. `secrets.age` je zašifrovaný pro příjemce X25519, jehož identitu (soukromý klíč) jádro deterministicky odvodí z obnovovacího kódu (§Obnovovací kód):

- klíč = scrypt(normalizovaný kód, sůl repozitáře; N = 2^18, r = 8, p = 1, délka 32 bajtů), použitý jako identita age X25519 (`AGE-SECRET-KEY-1…`); normalizovaný kód je 25 znaků velkými písmeny bez mezer a pomlček;
- sůl repozitáře je 16 náhodných bajtů v `boxmybot-backup.json` (`kdf_salt`, base64), vznikne s prvním kódem a s novým kódem (`backup/R4`) se mění.

Šifrování heslem (scrypt příjemce age) se nepoužívá: soubor tak zašifrovaný by šlo vytvořit jen s kódem samotným, který se neukládá. Šifruje se na počítači, do repozitáře jde jen `secrets.age`. Postup ručního rozšifrování (odvození identity z kódu a `age -d -i <identita>`) uvede provozní dokumentace appky.

Obsah: hesla a klíče vzdálených serverů (`remote/R2`, `remote/R4`), hodnoty tajemství projektů (`projects/R9`), odkazy šablon (`templates/R10`), každé jako položka s `updated_at` a `updated_by` (§Vrstvy a slučování). Data profilů prohlížeče se šifrují stejně, pro stejného příjemce, každý profil do vlastního souboru (`backup/R2`, `browser/R12`). Token GitHubu se nezálohuje nikdy.

V Klíčence/úložišti pověření jádro drží odvozenou identitu age pro šifrování dalších záloh a ověření kódu, ne samotný kód; každá záloha šifruje celý soubor znovu pro příjemce této identity.

## Obnovovací kód (`backup/R3`)

- 25 znaků z abecedy Crockford Base32 (bez I, L, O, U) ve skupinách po 5 oddělených pomlčkou; posledních 5 znaků je kontrolní součet. Překlep v jednom znaku nebo prohození sousedních appka pozná a řekne, ve které skupině (`backup/R5`). Velká/malá písmena, mezery a pomlčky se při zadání ignorují.
- Kód je jeden pro celý repozitář. Má-li repozitář už kód (kontrolní hodnota v `boxmybot-backup.json`), appka nový nevytváří a pro zálohu hesel žádá stávající kód; zadaný kód ověří proti kontrolní hodnotě. Kontrolní hodnota je soubor age se známým textem zašifrovaný pro příjemce odvozeného z kódu (§Šifrování); zadaný kód je správný, když jím odvozená identita kontrolní hodnotu rozšifruje. Kód z ní nejde zjistit jinak než hádáním přes scrypt.
- Kód vznikne jen na počítači, NašeApka ani agent ho nedostanou, nikam se neodesílá.
- **Tisk**: appka vytvoří stránku HTML (kód textem i jako QR, knihovna `qrcode`), uloží ji do Stažených souborů pod názvem „BoxMyBot – obnovovací kód zálohy.html“ a otevře ji v běžném prohlížeči k tisku.
- **E-mail**: tlačítko otevře zprávu `mailto:` s předmětem „BoxMyBot – obnovovací kód zálohy“ a textem; tlačítko Zkopírovat text zprávy a uložení téže stránky jako souboru k přiložení. Appka nic sama neodesílá.
- Stránka i zpráva vysvětlí, k čemu kód je, že bez něj nejdou hesla obnovit, a postup obnovy (§Obnova).
- Záloha hesel se zapne až po zadání kódu zpět do okna (opsaného nebo vloženého). Do té doby se zálohuje vše kromě `secrets.age`.
- Hlavní heslo appka nemá.

## Nový kód (`backup/R4`)

V Nastavení „Vytvořit nový kód“: vznikne nový kód, po jeho potvrzení (§Obnovovací kód) vznikne nová sůl a z nového kódu nová identita, pro jejíhož příjemce se znovu zašifruje `shared/secrets.age`, data profilů a kontrolní hodnota. Jiný počítač, jehož identita age neodpovídá nové kontrolní hodnotě, přestane číst a zapisovat hesla a profily a požádá o nový kód; ostatní sdílené nastavení synchronizuje dál.

- „Ztratil jsem kód“: jen nový kód.
- „Kód mohl uniknout“: navíc okno vyjmenuje všechna hesla a tajemství, která byla v kterékoli dřívější záloze (z historie repozitáře), s doporučením je změnit, a všechny profily prohlížeče, které kdy byly v záloze, s doporučením se v nich ze služeb odhlásit (v prohlížeči profilu, případně na službě ukončit všechny relace), protože historie se nepřepisuje (`backup/R4`, `browser/R10`).

Před zapnutím zálohy hesel okno upozorní, že kdo získá kód i přístup k GitHubu, přečte zálohovaná hesla, a doporučí dvoufázové ověření na GitHubu i u e-mailu.

## Obnova (`backup/R5`)

Na novém počítači po připojení GitHubu okno nabídne „Obnovit ze zálohy“, pokud účet servisní repozitář má. Uživatel zadá kód: vloží, opíše, nebo vybere obrázek s QR (knihovna `rqrr`); lze i „Pokračovat bez kódu“. Počítač dostane nové `machine_id`; nastavení jiných počítačů se nepřebírá.

1. Sdílené nastavení appky se převezme (`backup/R7`); `root_dir` si uživatel zvolí jako při prvním spuštění (`features/projects/projects.md`).
2. Okno nabídne seznam projektů ze sdíleného nastavení (název, repozitář, zda má zálohu na GitHubu); uživatel zaškrtne, které na tento počítač stáhne, výchozí jsou všechny. Zaškrtnuté projekty se zálohou se stáhnou jako při `github/R6` (existující složka se nepřepíše). Projekty bez zálohy se připojí jen k existující složce stejného názvu; ty, jejichž složka chybí, se neobnoví a okno je vyjmenuje (`backup/R5`). Nezaškrtnuté projekty zůstávají ve sdíleném nastavení a jdou stáhnout později nabídkou „Stáhnout projekt ze zálohy“ v seznamu projektů.
3. Výjimky sítě, sady a vzdálené servery obnovených projektů se ukážou v seznamu a platí až po potvrzení, všechny najednou nebo po jednom; nepotvrzené se nepoužijí a zůstanou nabídnuté v detailu projektu.
4. S kódem se hesla a tajemství zapíšou do úložiště pověření. Bez kódu (nebo se špatným kódem po opakování) okno vyjmenuje hesla a tajemství k ručnímu zadání; profily prohlížeče se neobnoví.
5. Šablony se obnoví podle `features/templates/templates.md` §Záloha.
6. S kódem se obnoví profily prohlížeče, nepřipojené a s upozorněním na možné nové přihlášení; bez kódu se neobnoví (`features/browser/control.md` §Záloha profilu, `backup/R5`).

Obnovený počítač potom synchronizuje sdílené nastavení a zálohuje své nastavení počítače (`backup/R7`).

## Vypnutí (`backup/R6`)

V Nastavení. Jádro přestane zapisovat, smaže identitu age z úložiště pověření. Repozitář nemaže; okno řekne, jak ho na GitHubu smazat (Settings → Danger zone) a že v něm zůstává zašifrovaná historie. Odpojení GitHubu zálohu pozastaví.

## Akceptační kritéria

1. Servisní repozitář je soukromý, žádný nástroj MCP s ním nepracuje a v seznamu ke stažení jako projekt není (`backup/R1`).
2. Repozitář neobsahuje žádné heslo, tajemství ani token v čitelné podobě; `secrets.age` jde rozšifrovat nástrojem `age` (`age -d -i`) s identitou odvozenou z kódu postupem z §Šifrování; automatický test to ověří s pevným kódem a solí (`backup/R2`).
3. Záloha hesel se nezapne bez zpětného zadání kódu; kód se nikam neodesílá ani neukládá (`backup/R3`).
4. Každá chyba v jednom znaku a záměna sousedních znaků kódu je odhalena (`backup/R5`).
5. Po novém kódu starý kód nové zálohy nerozšifruje; při úniku okno vyjmenuje hesla z historie (`backup/R4`).
6. Obnova na čistém počítači: projekty, nastavení a s kódem hesla; síťové výjimky a servery neplatí bez potvrzení; bez kódu okno vyjmenuje chybějící hesla (`backup/R5`).
7. Výpadek GitHubu se ukáže v okně a po obnovení se záloha dokončí sama (`backup/R6`).
8. Dva počítače se stejným repozitářem: druhý dostane stávající kód (nový nevznikne); doména přidaná v projektu na prvním platí po synchronizaci i na druhém, aniž by se na druhém změnily stažené projekty nebo `root_dir` (`backup/R3`, `backup/R7`).
9. Táž položka změněná na obou počítačích: platí novější a okno na počítači s přepsanou hodnotou ukáže upozornění s názvem položky a přepsanou hodnotou; změny různých položek se zachovají obě (`backup/R7`).
10. Smazaná položka se synchronizací starším stavem z jiného počítače nevrátí (`backup/R7`).
11. Obnova nabídne výběr projektů a stáhne jen vybrané; nevybrané jdou stáhnout později (`backup/R5`).
