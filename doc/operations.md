# BoxMyBot — provoz

Desktopová appka pro Windows. Běží na počítači uživatele, ne na serveru.
Balíček pro Linux je určený pro Ubuntu 26.04 LTS a na skutečném počítači se teprve zkouší.

Appka je ve vývoji. Zatím umí vybrat složku pro projekty, ukázat jejich seznam,
běžet na pozadí s ikonou a připojenému agentovi dovolí pracovat se soubory
a spouštět příkazy v Linuxu, zálohovat projekty a nastavení na GitHub.
Návod k propojení s agentem a záloha hesel v ní ještě nejsou. Tenhle dokument
popisuje současný stav.

## Instalace

Appka potřebuje Windows 10 (sestavení 17763 a novější) nebo 11, procesor
x86-64 se 4 jádry a 8 GB paměti. Instalátor vyjmenuje, co počítač nesplňuje,
a nechá na uživateli, zda pokračovat.

- Instalátor `boxmybot-<verze>-x86_64-windows-setup.exe` nainstaluje
  appku pro aktuálního uživatele bez práv správce do
  `%LOCALAPPDATA%\Programs\boxmybot\`.
- Archiv `boxmybot-<verze>-x86_64-windows.zip` stačí rozbalit
  a spustit `boxmybot.exe`.

Balíčky pro žádný systém nejsou digitálně podepsané, systém proto může
varovat nebo appku zablokovat; postup je v `README.md`. Verzi ukáže okno „O aplikaci“.

## Běh na pozadí

Appka běží jako ikona v oznamovací oblasti. Zavřením okna neskončí, ukončí ji
položka „Ukončit“ v nabídce ikony. Při prvním startu po instalaci si zapne
spouštění po přihlášení; uživatel ho vypne v okně Nastavení.

Na macOS (verze zatím nevychází, na Macu neověřeno) je ikona v horní liště;
kliknutí otevře menu, okno otevře položka „Otevřít“. V Docku je appka jen
s otevřeným oknem a Cmd+Q zavře jen okno. Spouštění po přihlášení je soubor
v `~/Library/LaunchAgents/`; zákaz v Nastavení systému appka nevidí. Spojka
`boxmybot-connect` leží v `boxmybot.app/Contents/MacOS/`.
Aktualizace stáhne `.dmg`, ověří podpis nové appky, vymění ji a spustí; když
výměna nebo spuštění selže, vrátí předchozí verzi. Pád nové verze až po
spuštění nepozná. Spuštěná z `.dmg` nebo dočasné cesty appka ukáže hlášku
a skončí.

## Linux

Příkazy agenta běží v malém Linuxu v emulátoru QEMU, který je v balíčku
appky. Spustí ho první příkaz agenta a vypne se sám po 30 minutách bez práce,
při ukončení appky hned. Proces `qemu-system-x86_64.exe` běží v izolaci
Windows (AppContainer): nemá síť a kromě svých souborů nic nepřečte. Nejde-li
izolace vytvořit, Linux se nespustí. Z projektů vidí jen ty, ve kterých agent
pracuje, a soubory mu podává appka.

Na Ubuntu je QEMU složené z balíčků Alpine a běží v izolaci systému (Landlock
a seccomp): čte jen své soubory, nevytvoří síťové spojení a skončí s appkou.
Potřebuje jádro 6.7 nebo novější. Bez přístupu k `/dev/kvm` běží pomaleji
a okno to jednou oznámí; přístup appka sama nenastavuje. Chybu izolace najdete
v důvodu, proč se Linux nespustil („the emulator cannot be isolated“).

Uživatel ho vypne i ručně tlačítkem Vypnout Linux v hlavním okně nebo
v nabídce ikony; běží-li příkazy na pozadí, okno se nejdřív zeptá. Paměť
Linuxu (512 MB až 4 GB, nejvýš polovina paměti počítače) se volí v Nastavení
a platí od jeho dalšího startu.

Když se Linux nespustí, agent dostane důvod a další příkaz to zkusí znovu.
Spadne-li, rozpracované příkazy skončí chybou a spustí ho zase další příkaz.

## Obnova zámků balíčků

Linux pro příkazy a QEMU se skládají z balíčků Alpine a MSYS2 v přesných
verzích zapsaných v `package/*.lock`. Repozitáře starší verze časem smažou;
sestavení pak skončí chybou, která balíčky vyjmenuje, a jinou verzi nevezme.
Hotových vydání se to netýká.

Před každým vydáním, aby neslo i bezpečnostní opravy balíčků:

1. `make update-locks` (asi 3 minuty, potřebuje `gpg` a Python 3.14): zjistí aktuální
   verze, ověří podpisy a vypíše změny. Když něco selže, zámky zůstanou původní.
2. `make prebuilt` sestaví obraz Linuxu a QEMU pro Windows.
3. `sh scripts/test_vm.sh <složka>` a `BOXMYBOT_VM=<složka> cargo test --test linux`
   vyzkouší emulátor i jeho izolaci. Změnilo-li se QEMU pro Windows, vyzkoušejte
   ve Windows i `--test`.
4. `make check dist` a změněné zámky uložte do repozitáře.

Balíčky MSYS2 smí být podepsané jen klíči správců z `package/vm/msys2-packagers.asc`.
Přibude-li nový správce, příkaz skončí chybou podpisu; klíč doplňte až po
porovnání otisku s https://github.com/msys2/MSYS2-keyring.

## Nová verze

Appka se sama neaktualizuje. Novější instalátor se spustí přes nainstalovanou
verzi: běžící appku ukončí a vymění, nastavení a data nechá být.

## Odinstalace

Odinstaluje se v nastavení Windows mezi nainstalovanými aplikacemi. Nastavení
a data zůstanou, pokud uživatel nezaškrtne „Smazat i moje data a nastavení“.
Spouštění po
přihlášení se zruší vždy. Složka s projekty se nemaže nikdy. Propojení
v Claude a Codexu si uživatel odebere sám, postup je na poslední stránce
odinstalace.

## Kde má appka svoje

| Co | Kde ve Windows |
|---|---|
| `settings.yaml`: složka pro projekty, vzhled a další volby | `%APPDATA%\naseapka\boxmybot\config\` |
| `state.yaml`: vnitřní stav appky na tomto počítači; u povolených projektů jen otisk SHA-256 tokenu agenta, ne token | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `logs/`: záznamy o činnosti a o pádech pro diagnostiku (§Záznamy o činnosti); smí se smazat | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `linux\data.qcow2`: disk Linuxu s domovy projektů, roste podle potřeby až do 32 GB; po vypnutí Linuxu se zmenší, pokud by to uvolnilo víc než 1 GB (`qemu-img` v AppContaineru emulátoru, do nového souboru a výměna) | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `linux\sizes.json`: poslední zjištěné velikosti domovů a disku Linuxu pro okno; smí se smazat | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| pomocné soubory běžící appky, jdou kdykoli vytvořit znovu | `%LOCALAPPDATA%\naseapka\boxmybot\cache\` |
| spouštění po přihlášení | registr, `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |

Soubory projektů jsou jen ve složce, kterou uživatel vybral. Appka si do ní
nic svého neukládá. Git a výchozí `.gitignore` v ní založí jen na žádost
agenta. Kromě disku Linuxu mají soubory appky řádově kilobajty.

## Přístupové údaje

Appka sama žádné nepotřebuje. Pro zálohu na GitHub si uživatel v okně
připojí svůj účet GitHub. Přihlašuje se v prohlížeči kódem (OAuth aplikace
NašíApky, v appce je jen její veřejné `client_id`) a token appka uloží do
Správce pověření Windows (na Linuxu klíčenka přes Secret Service) jako `boxmybot/github/token`. Odpojení
nebo odinstalace token smaže. Tajemství projektů, která zadá uživatel
v detailu projektu, ukládá jen do Správce pověření Windows (položky s předponou
`boxmybot/`). Odinstalace je smaže. Do souborů appky, protokolu ani
složek projektů se hodnoty nezapisují.

Na Macu je v Klíčence jen jedna položka appky, klíč `boxmybot/` /
`vault-key`. Token i tajemství leží zašifrované tímto klíčem v souboru
`vault.bin` v místních datech appky (`~/Library/Application
Support/cz.naseapka.boxmybot/`). Appka má jen místní podpis, takže se po
každé aktualizaci macOS jednou zeptá na heslo účtu, aby nová verze klíč
přečetla. Volba „Always Allow“ dotaz do další aktualizace vypne. Bez klíče
soubor nejde přečíst; Nastavení pak nabídne uložená hesla a tajemství
smazat. Odinstalace smaže klíč i soubor.

## Co appka volá ven

- Kontrola nové verze na GitHubu (vypíná se v Nastavení).
- Se zapnutou zálohou API GitHubu (`api.github.com`) a git na `github.com`.
  Spojení otevírá jen appka s tokenem připojeného účtu: zakládá soukromé
  repozitáře, odesílá a stahuje zálohy projektů a zapisuje zálohu nastavení.
  Git v Linuxu mluví jen s appkou, token v Linuxu nikdy není.
- Příkazy agenta v Linuxu jen na povolené adresy (výchozí: balíčky pro Python
  a Alpine Linux, `install_package` z oficiálního repozitáře Alpine).
- Vzdálené servery projektů (SFTP, FTPS), které nastavil a potvrdil uživatel;
  spojení otevírá appka přímo z počítače. Nahrává složku projektu, nebo
  vydanou verzi, kterou přečte gitem v Linuxu. Hesla a klíče jsou ve Správci
  pověření.
- Kontrola „Zkontrolovat, že vše funguje“ otevře spojení na `pypi.org` přímo
  z appky a z Linuxu a zkusí spojení na `example.com`, které appka musí
  zablokovat.

Odkaz na web NašíApky v okně „O aplikaci“ otevře až uživatel ve svém
prohlížeči.

Když selže instalace skriptem nebo instalátorem, zůstane v cache malý soubor
`install-failure.txt` s časem, krokem a kódem selhání, bez osobních údajů.
Appka ho po příštím startu převezme do záznamů o činnosti a smaže.

## Záznamy o činnosti

Appka si ve složce `logs/` ve svých datech vede záznamy, jeden řádek JSON na
událost. Nic z nich nikam neposílá.

| Soubory | Co v nich je | Jak dlouho |
|---|---|---|
| `operational-…` | start a konec appky a Linuxu, volání nástrojů, příkazy, zablokovaná spojení, zálohy, přenosy a chyby | 14 dní, nejvýš 50 MB |
| `security-…` | povolení a zamítnutí, změny vzdálených serverů, připojení agentů a GitHubu, odmítnuté pokusy o překročení hranic | 90 dní, nejvýš 5 MB |

Záznam má čas (UTC), část appky, událost, kód chyby a náhodné číslo projektu.
Vše, co vyvolalo jedno volání agenta, má stejné `request_id`. Opakovaná stejná
chyba se zapíše jednou a pak souhrnem s počtem (`repeat_count`). Hesla, obsah
souborů, argumenty ani výstup příkazů a názvy projektů a souborů v záznamech
nejsou; u příkazu je jen název programu.

Uživatel je uloží do jednoho souboru v Nastavení, oddíl Záznamy. Odinstalace je
smaže vždy.

Soubor `logs/running` existuje, jen když appka běží. Najde-li ho při startu,
ohlásí, že minule nečekaně skončila.

## Kontrola, že vše funguje

Tlačítko v hlavním okně, nebo z příkazové řádky:

```
boxmybot.exe --test
```

Kroky se vypisují průběžně, na konci je text pro AI, pokud něco selhalo.
Návratový kód je 0, když vše prošlo, jinak 1. Neběží-li appka, `--test` ji po
dobu kontroly spustí. Kontrola pracuje ve zkušebním projektu mimo složku
s projekty (`diagnostics-project` v místních datech appky), který agenti
nevidí a který se po kontrole, případně při dalším startu, smaže.

## Zálohy

Projekty se zapnutou zálohou jsou v soukromých repozitářích na GitHubu
uživatele s celou historií. Stavy do nich odesílá agent běžným `git push`,
přepsat nebo smazat historii na GitHubu nejde. Bez zálohy zůstává projekt jen
ve složce na počítači.

Záloha nastavení (zapíná se v Nastavení nebo po připojení GitHubu) ukládá do
soukromého repozitáře `boxmybot-settings` nastavení, seznam projektů, výjimky
sítě, vzdálené servery, jména tajemství a přidané šablony. Hesla a hodnoty
tajemství jdou do zálohy jen se zapnutou zálohou hesel, zašifrované v souboru
`secrets.age` (formát age). Klíč vznikne z obnovovacího kódu, který zná jen
uživatel; appka si pamatuje jen odvozený klíč ve Správci pověření. Appka zálohu aktualizuje do 30 s po
změně. Při chybě to zkusí znovu po 1, 5 a pak každých 30 minut.

Ruční rozšifrování `secrets.age` bez appky: identita age je
scrypt(kód, sůl; N = 2^18, r = 8, p = 1, 32 bajtů) zapsaná jako
`AGE-SECRET-KEY-1…` (bech32). Kód se zadává jako 25 znaků velkými písmeny bez
pomlček, sůl je `kdf_salt` (base64) v `boxmybot-backup.json`. Například
v Pythonu s balíčkem `bech32`:

```
import base64, hashlib, bech32
key = hashlib.scrypt(b"KOD25ZNAKU...", salt=base64.b64decode("<kdf_salt>"),
                     n=2**18, r=8, p=1, dklen=32, maxmem=2**30)
print(bech32.bech32_encode("age-secret-key-", bech32.convertbits(key, 8, 5)).upper())
```

Výstup uložte do souboru a spusťte `age -d -i identita.txt secrets.age`.

Na novém počítači stačí připojit GitHub a v okně Záloha na GitHub zvolit
Obnovit ze zálohy. Projekty se zálohou se stáhnou, povolené adresy a servery
platí až po potvrzení v detailu projektu a hesla se zadávají znovu.

Bez zálohy nastavení má smysl zálohovat složku s projekty a případně
`settings.yaml`. Nastavení se obnoví tak, že se appka ukončí a soubor se vrátí
na původní místo. Bez něj appka jen znovu nabídne výběr složky. `state.yaml`
patří k jednomu počítači a na jiný se nepřenáší, stejně jako disk Linuxu.
V něm jsou jen nástroje a dočasné soubory, které agent umí připravit znovu.
Nejde-li Linux spustit kvůli poškozenému disku, stačí appku ukončit a složku
`linux` smazat.

Poškozený `settings.yaml` appka nepřepíše, nespustí se s ním a řekne to
v okénku s chybou. Pomůže soubor opravit, nebo smazat a složku vybrat znovu.

## Známé limity

- Upozornění na neodeslané změny projektu vychází z času změny souborů, ne
  z gitu.
- Zip šablony odebrané ze seznamu zůstává v repozitáři zálohy nastavení.

- Appka nerozlišuje programy téhož uživatele Windows: připojit se a pracovat
  s projekty smí každý program, který přihlášený uživatel spustí. Po síti ani
  z jiného účtu se připojit nejde.
- Zápis mnoha malých souborů z Linuxu do složky projektu je pomalý, desítky
  milisekund na soubor. Agent má pokyn držet balíčky a mezivýsledky v domově.
- Změnu obsahu souboru provedenou v počítači zaznamenají programy v Linuxu
  do sekundy. Nový, smazaný nebo přejmenovaný soubor je hned vidět ve výpisu,
  ale některé programy sledující soubory je potřeba restartovat.
- Projekty jsou v Linuxu oddělené uživateli. Kdo by v něm získal práva správce,
  viděl by domovy všech projektů a připojené složky povolených projektů, nic
  dalšího na počítači.
- Jádro jednou za minutu porovná uživatele v Linuxu se záznamy v `state.yaml`.
  Uživatele bez záznamu i s domovem samo smaže a zapíše to do výstupu jádra.
  `~/tmp` je v paměti Linuxu (nejvýš 1 GB na projekt) a nezapisuje se na disk.
- První spuštění Linuxu po instalaci může zdržet antivirus, který čte nové
  soubory.
- Instalátor počítá logické procesory, takže dvoujádrový procesor se čtyřmi
  vlákny neohlásí.
- Zákaz spouštění ve Správci úloh Windows appka nevidí.
- Složka pro projekty nesmí být na síti ani obsahovat soubory appky, tedy ani
  celá domovská složka uživatele.
