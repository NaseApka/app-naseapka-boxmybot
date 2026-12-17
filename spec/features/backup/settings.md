# Záloha nastavení a hesel

Zálohu projektů (repozitář projektu) popisuje `features/github/backup.md`. Tady jde o zálohu nastavení appky do jednoho servisního repozitáře (`backup/R1`).

## Servisní repozitář (`backup/R1`)

Po připojení GitHubu (`github/R2`) okno jednou nabídne zálohu nastavení; nabídka jde zavřít a zapnout později v Nastavení. Po souhlasu jádro přes API GitHubu založí **soukromý** repozitář `boxmybot-settings` (je-li jméno obsazené repozitářem, který nezaložila appka, přidá číslo). Appka ho pozná podle souboru `boxmybot-backup.json` v kořeni.

- Repozitář spravuje jen jádro přes API GitHubu (obsah souborů a commity), nikdy přes Linux; agent k němu nemá nástroj ani přístup.
- Seznam repozitářů ke stažení jako projekt (`github/R6`) servisní repozitáře vynechá (podle `boxmybot-backup.json`).
- Zálohy jsou ve složkách `backups/<backup_id>/` (`backup_id` je náhodné). Výchozí je jedna záloha „Hlavní záloha“, kterou appka založí s repozitářem; do ní zálohují všechny počítače uživatele (`backup/R1`). Každý zápis přepíše předchozí stav zálohy, platí stav počítače, který zálohoval naposledy; historii drží git. Současné zápisy dvou počítačů se nesloučí: commit přes API se opírá o poslední známý commit a při konfliktu jádro načte nový stav a zapíše svůj znovu.
- `boxmybot-backup.json` obsahuje seznam záloh (`backup_id`, název, vytvořeno), kontrolní hodnotu obnovovacího kódu (§Obnovovací kód) a sůl `kdf_salt` (§Šifrování).

Obsah složky zálohy:

| Soubor | Obsah |
|---|---|
| `backup.json` | název zálohy; název počítače, systém a verze appky, které zálohovaly naposledy; `updated_at` |
| `settings.json` | nastavení appky bez cest specifických pro počítač kromě `root_dir` (pro nabídku při obnově) |
| `projects.json` | projekty s daty: název složky, vazba zálohy (repozitář), výjimky a sady sítě (`network/R5`), vzdálené servery bez hesel (`remote/R2`), přidané šablony a souhlasy s licencí (`templates/R4`), jména tajemství |
| `secrets.age` | zašifrovaná hesla (§Šifrování), jen když je záloha hesel zapnutá |

Po každé změně zálohovaných dat jádro do 30 s (změny se slučují) zapíše nový commit; nemění-li se obsah, commit nevzniká. Selhání (síť, neplatný token, smazaný repozitář) okno ukáže v Nastavení s časem posledního úspěchu a jádro to zkouší znovu po 1, 5 a pak každých 30 minut a při každé další změně (`backup/R6`). Smazaný repozitář se znovu nezakládá bez uživatele.

## Více záloh (`backup/R7`)

V Nastavení oddíl Záloha nastavení ukazuje zálohy repozitáře (název, kdy a z jakého počítače naposledy) a do které zálohuje tento počítač. Tlačítko „Založit další zálohu“ se zeptá na název (neprázdný, jedinečný v repozitáři, nejvýš 60 znaků), založí složku a tento počítač začne zálohovat do ní. Volbou jiné zálohy se počítač přepne; jeho data se do ní zapíšou hned.

Při zapnutí zálohy (i přepnutí): je-li v repozitáři jedna záloha, použije se bez ptaní; jsou-li dvě a víc, uživatel vybere. Zálohoval-li do vybrané zálohy jiný počítač (`backup.json`), okno upozorní: „Do zálohy <název> už zálohoval jiný počítač. Zálohy se budou přepisovat. Platí stav počítače, který zálohoval naposledy.“ a zapne ji až po potvrzení.

## Šifrování (`backup/R2`)

Formát **age** (knihovna `age`), ne vlastní šifrování. `secrets.age` je zašifrovaný pro příjemce X25519, jehož identitu (soukromý klíč) jádro deterministicky odvodí z obnovovacího kódu (§Obnovovací kód):

- klíč = scrypt(normalizovaný kód, sůl repozitáře; N = 2^18, r = 8, p = 1, délka 32 bajtů), použitý jako identita age X25519 (`AGE-SECRET-KEY-1…`); normalizovaný kód je 25 znaků velkými písmeny bez mezer a pomlček;
- sůl repozitáře je 16 náhodných bajtů v `boxmybot-backup.json` (`kdf_salt`, base64), vznikne s prvním kódem a s novým kódem (`backup/R4`) se mění.

Šifrování heslem (scrypt příjemce age) se nepoužívá: soubor tak zašifrovaný by šlo vytvořit jen s kódem samotným, který se neukládá. Šifruje se na počítači, do repozitáře jde jen `secrets.age`. Postup ručního rozšifrování (odvození identity z kódu a `age -d -i <identita>`) uvede provozní dokumentace appky.

Obsah: hesla a klíče vzdálených serverů (`remote/R2`, `remote/R4`), hodnoty tajemství projektů (`projects/R9`). Token GitHubu se nezálohuje nikdy.

V Klíčence/úložišti pověření jádro drží odvozenou identitu age pro šifrování dalších záloh a ověření kódu, ne samotný kód; každá záloha šifruje celý soubor znovu pro příjemce této identity.

## Obnovovací kód (`backup/R3`)

- 25 znaků z abecedy Crockford Base32 (bez I, L, O, U) ve skupinách po 5 oddělených pomlčkou; posledních 5 znaků je kontrolní součet. Překlep v jednom znaku nebo prohození sousedních appka pozná a řekne, ve které skupině (`backup/R5`). Velká/malá písmena, mezery a pomlčky se při zadání ignorují.
- Kód je jeden pro celý repozitář a platí pro všechny jeho zálohy. Má-li repozitář už kód (kontrolní hodnota v `boxmybot-backup.json`), appka nový nevytváří a pro zálohu hesel žádá stávající kód; zadaný kód ověří proti kontrolní hodnotě. Kontrolní hodnota je soubor age se známým textem zašifrovaný pro příjemce odvozeného z kódu (§Šifrování); zadaný kód je správný, když jím odvozená identita kontrolní hodnotu rozšifruje. Kód z ní nejde zjistit jinak než hádáním přes scrypt.
- Kód vznikne jen na počítači, NašeApka ani agent ho nedostanou, nikam se neodesílá.
- **Tisk**: appka vytvoří stránku HTML (kód textem i jako QR, knihovna `qrcode`), uloží ji do Stažených souborů pod názvem „BoxMyBot – obnovovací kód zálohy.html“ a otevře ji v běžném prohlížeči k tisku.
- **E-mail**: tlačítko otevře zprávu `mailto:` s předmětem „BoxMyBot – obnovovací kód zálohy“ a textem; tlačítko Zkopírovat text zprávy a uložení téže stránky jako souboru k přiložení. Appka nic sama neodesílá.
- Stránka i zpráva vysvětlí, k čemu kód je, že bez něj nejdou hesla obnovit, a postup obnovy (§Obnova).
- Záloha hesel se zapne až po zadání kódu zpět do okna (opsaného nebo vloženého). Do té doby se zálohuje vše kromě `secrets.age`.
- Hlavní heslo appka nemá.

## Nový kód (`backup/R4`)

V Nastavení „Vytvořit nový kód“: vznikne nový kód, po jeho potvrzení (§Obnovovací kód) vznikne nová sůl a z nového kódu nová identita, pro jejíhož příjemce se zašifruje `secrets.age` zálohy tohoto počítače a kontrolní hodnota. Ostatní zálohy repozitáře nelze přešifrovat bez jejich hesel; jsou-li v nich `secrets.age`, okno je vyjmenuje a řekne, že se starým kódem otevřou jen do příští zálohy z jejich počítačů. Jiný počítač, jehož identita age neodpovídá nové kontrolní hodnotě, přestane zálohovat hesla a požádá o nový kód.

- „Ztratil jsem kód“: jen nový kód.
- „Kód mohl uniknout“: navíc okno vyjmenuje všechna hesla a tajemství, která byla v kterékoli dřívější záloze (z historie repozitáře), s doporučením je změnit, protože historie se nepřepisuje.

Před zapnutím zálohy hesel okno upozorní, že kdo získá kód i přístup k GitHubu, přečte zálohovaná hesla, a doporučí dvoufázové ověření na GitHubu i u e-mailu.

## Obnova (`backup/R5`)

Na novém počítači po připojení GitHubu okno nabídne „Obnovit ze zálohy“, pokud účet servisní repozitář má. Je-li v repozitáři jedna záloha, použije se bez ptaní; jinak uživatel vybere zálohu (název, kdy a z jakého počítače naposledy, `backup/R7`). Pak zadá kód: vloží, opíše, nebo vybere obrázek s QR (knihovna `rqrr`); lze i „Pokračovat bez kódu“.

1. Nastavení appky se převezme; `root_dir` se nabídne k potvrzení nebo změně.
2. Projekty se zálohou se stáhnou jako při `github/R6` (existující složka se nepřepíše). Projekty bez zálohy se založí jen jako nastavení, pokud složka existuje; ty, jejichž složka chybí, se neobnoví a okno je vyjmenuje (`backup/R5`).
3. Výjimky sítě, sady a vzdálené servery se ukážou v seznamu a platí až po potvrzení, všechny najednou nebo po jednom; nepotvrzené se nepoužijí a zůstanou nabídnuté v detailu projektu.
4. S kódem se hesla a tajemství zapíšou do úložiště pověření. Bez kódu (nebo se špatným kódem po opakování) okno vyjmenuje hesla a tajemství k ručnímu zadání.
5. Šablony se obnoví podle `features/templates/templates.md` §Záloha.

Obnovený počítač potom zálohuje do obnovené zálohy (`backup/R7`).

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
8. Dva počítače zapnuté do Hlavní zálohy: druhý dostane upozornění na přepisování a stávající kód (nový nevznikne); v záloze je stav počítače, který zálohoval naposledy, a obnova bez výběru použije jedinou zálohu (`backup/R1`, `backup/R3`, `backup/R7`).
9. Po založení další zálohy zálohuje počítač do ní; obnova pak nabídne výběr ze dvou (`backup/R7`).
