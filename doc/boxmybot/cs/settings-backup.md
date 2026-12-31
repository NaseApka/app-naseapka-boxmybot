# Záloha nastavení a hesel

Záloha nastavení uloží nastavení appky, seznam projektů a jejich povolení do
**soukromého repozitáře na vašem GitHubu**. Hesla a tajemství se do něj
ukládají jen zašifrovaná obnovovacím kódem. Na novém počítači pak appku
obnovíte i se vším, co jste v ní nastavili.

Je to něco jiného než záloha projektů: soubory každého projektu se zálohují do
jeho vlastního repozitáře (okno **Záloha na GitHub**).

<a id="what"></a>

## Co se zálohuje a co ne

| Zálohuje se | Nezálohuje se |
|---|---|
| nastavení appky (vzhled, jazyk, paměť pro Linux, kontrola nových verzí) | soubory projektů (ty mají vlastní zálohu) |
| projekty: název složky a vazba na jejich zálohu | přístup ke GitHubu (po obnově ho připojíte znovu) |
| povolené adresy a sady adres na internetu | připojení agentů, Claude ani Codexu |
| vzdálené servery, bez hesel | nic z Linuxu projektů |
| přidané šablony projektů (poslední verze), u projektů jejich šablona a zapracovaná verze | |
| jména tajemství projektů | |
| za každý počítač: jeho název, složka pro projekty a které projekty na něm jsou | |
| **jen s obnovovacím kódem:** hesla a klíče vzdálených serverů, hodnoty tajemství projektů, odkazy šablon a profily prohlížeče, zašifrované | |

Appka repozitář zakládá a spravuje sama, agent k němu nemá přístup. Mezi
repozitáři ke stažení jako projekt se neukazuje. Po každé změně se záloha
aktualizuje do 30 sekund. Nastavení ukazuje „Zálohováno“ s časem, „Čeká na
odeslání“, nebo chybu. Když se zálohu nepodaří odeslat (např. bez internetu),
appka to sama zkouší znovu po 1, 5 a pak každých 30 minutách a při každé další
změně.

<a id="turn-on"></a>

## Zapnutí

1. Připojte GitHub v okně **Záloha na GitHub**.
2. Appka jednou nabídne zálohu nastavení. Zaškrtněte **Souhlasím se zálohou
   nastavení** a zvolte **Zapnout zálohu**. Nabídku můžete odložit tlačítkem
   **Teď ne** a zálohu zapnout později v **Nastavení → Záloha nastavení**.

Tím se zálohuje vše kromě hesel a tajemství. Pro ně potřebujete obnovovací kód.

<a id="code"></a>

## Obnovovací kód

> **Pozor:** kdo získá obnovovací kód **i** přístup k vašemu GitHubu, přečte
> zálohovaná hesla. Zapněte si proto dvoufázové ověření na GitHubu i u svého
> e-mailu.

1. V **Nastavení → Záloha hesel** zvolte **Vytvořit obnovovací kód**. Kód má
   25 znaků v pěti skupinách, např. `7K3QD-…`.
2. Uschovejte si ho jedním nebo oběma způsoby:
   - **Vytisknout stránku**: appka uloží do Stažených souborů stránku s kódem
     a QR kódem a otevře ji v prohlížeči k tisku;
   - **Otevřít v poště**: připraví e-mail s kódem, který odešlete sami sobě
     (nebo **Zkopírovat text zprávy**, **Uložit stránku s kódem jako soubor**).
     Appka sama nic neodesílá.
3. Kód zadejte zpět do okna (opište ho z papíru nebo vložte z e-mailu)
   a zvolte **Potvrdit**. Teprve pak se hesla začnou zálohovat.

Kód vzniká jen ve vašem počítači. NašeApka ho nezná a nemůže ho poslat znovu.
Uschovejte ho jinde než na počítači, který zálohujete, například vytištěný
doma. Appka nemá žádné hlavní heslo; kód je jediný klíč k zálohovaným heslům.

Když kód opisujete, na velikosti písmen, mezerách ani pomlčkách nezáleží.
Překlep v jednom znaku nebo prohození dvou sousedních appka pozná a řekne, ve
které skupině je.

<a id="lost-or-leaked"></a>

## Ztracený nebo uniklý kód

V **Nastavení → Záloha hesel**:

- **Nahradit ztracený kód**: vznikne nový kód, který uschováte a potvrdíte
  stejně jako první. Další zálohy jsou zašifrované už jen novým kódem.
- **Kód unikl**: navíc okno vyjmenuje všechna hesla a tajemství, která byla
  v kterékoli dřívější záloze, a všechny profily prohlížeče, které v ní kdy
  byly. Hesla změňte a v profilech se ze služeb odhlaste: starší zálohy
  zůstávají v historii repozitáře a starý kód je otevře.

Appka hesla a profily v záloze hned zašifruje novým kódem. Vaše ostatní
počítače pak přestanou zálohovat hesla a profily a v Nastavení požádají
o nový kód; ostatní nastavení synchronizují dál.

<a id="restore"></a>

## Obnova na novém počítači

1. Nainstalujte BoxMyBot, vyberte složku pro projekty a připojte GitHub v okně
   **Záloha na GitHub**.
2. Appka nabídne **Obnovit ze zálohy** se seznamem projektů ze zálohy.
   Zaškrtněte, které chcete stáhnout na tento počítač; zaškrtnuté jsou všechny.
3. Zadejte obnovovací kód: opište ho, vložte, nebo zvolte **Načíst obrázek
   s QR** a vyberte fotku vytištěné stránky. Bez kódu zvolte **Pokračovat bez
   kódu**.

Co se stane:

- Převezme se sdílené nastavení appky a šablony projektů. Složka pro projekty
  zůstane ta, kterou jste vybrali; nastavení jiných počítačů se nepřebírá.
- Zaškrtnuté projekty se zálohou na GitHubu se stáhnou. Existující složka se
  nepřepíše. Projekty bez zálohy se připojí jen ke složce stejného názvu, která
  v počítači už je; ostatní okno vyjmenuje.
- Nezaškrtnuté projekty zůstanou v záloze. Stáhnete je později tlačítkem
  **Stáhnout projekt ze zálohy** v seznamu projektů.
- Povolené adresy a vzdálené servery obnovených projektů **neplatí, dokud je
  nepotvrdíte** v detailu projektu (všechny najednou nebo vybrané).
- S kódem se obnoví hesla, tajemství a profily prohlížeče (nepřipojené
  k projektu; služby mohou chtít nové přihlášení). **Bez kódu** (nebo se
  špatným kódem) okno vyjmenuje hesla a tajemství, která zadáte znovu ručně
  v detailu projektu, a profily se neobnoví.

Obnovený počítač se pak do zálohy přidá jako další počítač (viz níže).

<a id="more"></a>

## Více počítačů

Záloha má tři části:

- **nastavení počítače**: název počítače, jeho složka pro projekty, které
  projekty jsou na něm stažené a ke kterým projektům jsou připojené profily
  prohlížeče. Zapisuje ho jen tento počítač, ostatní z něj jen ukazují název
  a čas;
- **sdílené nastavení appky**: nastavení appky, šablony a profily prohlížeče;
- **sdílené nastavení projektů**: povolené adresy a sady, vzdálené servery,
  jména a hodnoty tajemství, vazba na zálohu projektu a šablona projektu se
  zapracovanou verzí. Projekt stažený na jiném počítači tak dostává nabídky
  dalších verzí šablony. Rozpracovaný převod na novou verzi patří jen
  počítači, kde začal.

Sdílené nastavení je stejné na všech vašich počítačích. Appka ho čte při
spuštění, pak každou minutu a před každým zápisem, a slučuje po položkách:
přidáte-li na jednom počítači adresu a na druhém šablonu, zůstane obojí. Když
se táž položka změní na dvou počítačích, platí novější změna a druhý počítač
ukáže upozornění, například: „Položka Vzhled byla změněna na počítači
Notebook. Vaše hodnota (tmavý) byla přepsána.“ U hesel a tajemství se hodnota
neukazuje. Smazaná položka se starším stavem jiného počítače nevrátí.

Šablona z odkazu se bez obnovovacího kódu obnoví jen se svým zipem; okno pak
vyzve k novému vložení odkazu.

Povolené adresy a servery, které přijdou z jiného počítače, platí hned.
Synchronizace nikdy nestahuje ani nemaže projekty a nemění složku pro
projekty. Projekt, který na tomto počítači není, zůstává v záloze ke stažení.

Když zapínáte zálohu na dalším počítači a záloha už existuje, appka ji
použije a jeho nastavení se se zálohou sloučí; u položek, které v záloze už
jsou, platí záloha. Pro zálohu hesel appka chce **stávající** obnovovací kód,
nový nevytváří. V **Nastavení → Záloha nastavení** vidíte všechny počítače,
které do zálohy zálohují, a kdy naposledy.

<a id="turn-off"></a>

## Vypnutí a smazání repozitáře

V **Nastavení → Záloha nastavení** zvolte **Vypnout zálohu**. Appka přestane
zálohovat a zapomene klíč k heslům. Repozitář na GitHubu zůstane i s historií,
v níž jsou hesla stále zašifrovaná.

Repozitář smažete na GitHubu: otevřete repozitář `boxmybot-settings` (případně
s číslem), **Settings**, dole **Danger zone → Delete this repository**.

Odpojení GitHubu zálohu pozastaví.
