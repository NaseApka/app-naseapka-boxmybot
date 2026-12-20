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
| nastavení appky a složka pro projekty | soubory projektů (ty mají vlastní zálohu) |
| projekty: název složky a vazba na jejich zálohu | přístup ke GitHubu (po obnově ho připojíte znovu) |
| povolené adresy a sady adres na internetu | připojení agentů, Claude ani Codexu |
| vzdálené servery, bez hesel | nic z Linuxu projektů |
| přidané šablony projektů a souhlasy s jejich licencí | |
| jména tajemství projektů | |
| **jen s obnovovacím kódem:** hesla a klíče vzdálených serverů a hodnoty tajemství projektů, zašifrované | |

Appka repozitář zakládá a spravuje sama, agent k němu nemá přístup. Mezi
repozitáři ke stažení jako projekt se neukazuje. Po každé změně se záloha
aktualizuje do 30 sekund. Když se to nepodaří (např. bez internetu), Nastavení
to ukáže s časem posledního úspěchu a appka to sama zkouší znovu.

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
  v kterékoli dřívější záloze. Změňte je: starší zálohy zůstávají v historii
  repozitáře a starý kód je otevře.

Zálohy z jiných počítačů (viz níže) zůstanou zašifrované starým kódem, dokud
z nich znovu nezálohujete; okno je vyjmenuje. Jiný počítač po změně kódu
přestane zálohovat hesla a požádá o nový kód.

<a id="restore"></a>

## Obnova na novém počítači

1. Nainstalujte BoxMyBot a připojte GitHub v okně **Záloha na GitHub**.
2. Appka nabídne **Obnovit ze zálohy**. Je-li záloh víc, vyberte, ze které.
3. Zadejte obnovovací kód: opište ho, vložte, nebo zvolte **Načíst obrázek
   s QR** a vyberte fotku vytištěné stránky. Bez kódu zvolte **Pokračovat bez
   kódu**.
4. Appka nabídne složku pro projekty, kterou používala záloha
   (**Použít tuto složku**), nebo vyberete jinou.

Co se stane:

- Nastavení appky se převezme.
- Projekty se zálohou na GitHubu se stáhnou. Existující složka se nepřepíše.
  Projekty bez zálohy se obnoví jen tehdy, když jejich složka v počítači je;
  ostatní okno vyjmenuje.
- Povolené adresy a vzdálené servery **neplatí, dokud je nepotvrdíte**
  v detailu projektu (všechny najednou nebo vybrané).
- S kódem se obnoví hesla a tajemství. **Bez kódu** (nebo se špatným kódem)
  okno vyjmenuje hesla a tajemství, která zadáte znovu ručně v detailu
  projektu.
- Obnoví se i šablony projektů a souhlasy s jejich licencí.

Obnovený počítač potom zálohuje do zálohy, ze které se obnovil.

<a id="more"></a>

## Více záloh a počítačů

Výchozí je jedna záloha **Hlavní záloha**, do které zálohují všechny vaše
počítače. Platí vždy stav počítače, který zálohoval naposledy; starší stavy
zůstávají v historii repozitáře.

Chcete-li mít každý počítač zvlášť, v **Nastavení → Záloha nastavení** zvolte
**Založit další zálohu**, zadejte název (nejvýš 60 znaků, jiný než ostatní)
a zvolte **Založit**. Tento počítač pak zálohuje do ní. V seznamu **Zálohovat
do** můžete počítač přepnout do jiné zálohy.

Když zapínáte zálohu na dalším počítači a záloha už existuje, appka:

- při jedné záloze ji použije, při více se zeptá, kterou;
- upozorní, že do zálohy už zálohoval jiný počítač a zálohy se budou
  přepisovat; zapne ji až po potvrzení;
- pro zálohu hesel chce **stávající** obnovovací kód, nový nevytváří.

<a id="turn-off"></a>

## Vypnutí a smazání repozitáře

V **Nastavení → Záloha nastavení** zvolte **Vypnout zálohu**. Appka přestane
zálohovat a zapomene klíč k heslům. Repozitář na GitHubu zůstane i s historií,
v níž jsou hesla stále zašifrovaná.

Repozitář smažete na GitHubu: otevřete repozitář `boxmybot-settings` (případně
s číslem), **Settings**, dole **Danger zone → Delete this repository**.

Odpojení GitHubu zálohu pozastaví.
