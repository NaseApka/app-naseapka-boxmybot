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

Otevře-li uživatel okno dřív, než je appka připravená, okno se ukáže hned
s textem „BoxMyBot se spouští…“ a průběhem startu (kontrola dat, úklid po
přerušené práci, spuštění Linuxu a propojení s agentem). Po 30 s doplní,
ve Windows že první start po aktualizaci může zdržet antivirus, jinde že
start trvá déle než obvykle. Krok startu si appka
zapisuje do souboru `starting.json` ve složce mezipaměti; nepovede-li se
start, okno místo průběhu ukáže chybu.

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

Příkazy agenta běží v malém Linuxu (Debian, aktuální stabilní vydání)
v emulátoru QEMU, který je v balíčku appky. Spustí ho první příkaz agenta a vypne se sám po 30 minutách bez práce,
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

Ve Windows se zapnutou funkcí Windows Hypervisor Platform běží Linux
s rychlou virtualizací (`-accel whpx`), jinak v pomalém softwarovém režimu
(TCG). Režim zjistí appka před každým startem; když start s WHPX selže, spustí
Linux jednou znovu v TCG a důvod zapíše do záznamů (`acceleration_fallback`).
Izolace je v obou režimech stejná, rychlý režim jí přidá jediné oprávnění:
schopnost AppContaineru `hypervisorPlatform`, tedy přístup k Windows Hypervisor
Platform. Bez ní Windows založení virtuálního stroje odmítne (E_ACCESSDENIED).
Síť ani přístup k dalším souborům tím proces nezíská; v pomalém režimu ji
nemá. Na Windows 10 (ověřeno na 19045) WHPX v AppContaineru nefunguje ani s ní, Linux tam běží
v pomalém režimu. Porty mezi appkou a Linuxem jsou sockety AF_UNIX v datové
složce emulátoru (`p1` až `p31`). Zapnutí nabízí tlačítko Zrychlit: spustí
`dism.exe /online /enable-feature /featurename:HypervisorPlatform /all /norestart`
s dotazem na práva správce; projeví se po restartu Windows, který appka nikdy
nespouští. Vypnutou virtualizaci v BIOS/UEFI appka pozná a řekne.

Systémová část Linuxu (obraz jen pro čtení a nad ním zapisovatelná vrstva
`linux\system.qcow2`, nejvýš 16 GB) drží balíčky z `install_package`
a doplňky i po vypnutí Linuxu. Přinese-li nová verze appky jiný obraz (jeho id
je v souboru `vm/image-id` a v `state.yaml` jako `system_image_id`), appka
`system.qcow2` smaže a založí prázdný; domovy projektů v `data.qcow2` se
nemění. Balíčky agenta si agent vyžádá znovu, doplňky appka nainstaluje sama
při prvním startu Linuxu.

**Doplňky.** Prohlížeč (Chromium s písmy) není v balíčku. Appka ho na žádost
agenta a po souhlasu uživatele, nebo z Nastavení, nainstaluje `apt-get` do
systémové části. `apt` běží v síťovém prostoru `system` Linuxu, kterému appka
povolí jen výchozí seznam domén. Nainstalované doplňky, jejich balíčky
a zabrané místo jsou v `state.yaml` (`installed_addons`), odmítnuté
v `denied_addons`. Chromium běží v Linuxu pod uživatelem `bmb-browser`
v síťovém prostoru projektu se svým sandboxem, ne na počítači.

Po dobu instalace doplňku zapisuje emulátor na Windows a Ubuntu systémovou
část (`system.qcow2`) bez vyprazdňování na disk počítače. Instalace je tak
asi třikrát rychlejší. Appka to zapne přes řídicí rozhraní emulátoru (QMP,
soket `qmp` vedle soketů portů). Před zapnutím zapíše do `state.yaml` čas
`system_disk_unsafe_since`. Po instalaci spustí v Linuxu `sync`, zápis vrátí
na výchozí a údaj smaže. Když zápis vrátit nejde, Linux řádně vypne. Datový
disk s domovy (`data.qcow2`) se nepřepíná nikdy. Odinstalace ani instalace
balíčků pro agenta se nezrychlují. Na macOS emulátor QEMU není a instalace
tam běží s výchozím zápisem.

Když se Linux nespustí, agent dostane důvod a další příkaz to zkusí znovu.
Spadne-li, rozpracované příkazy skončí chybou a spustí ho zase další příkaz.

## Obnova zámků balíčků

Linux pro příkazy se skládá z balíčků Debianu ze snímku `snapshot.debian.org`
(`package/image-debian.lock`) a z `uv` (`package/uv.lock`), QEMU pro Ubuntu
z balíčků Alpine a QEMU pro Windows z balíčků MSYS2, vše v přesných verzích
zapsaných v `package/*.lock`. Repozitáře Alpine a MSYS2 starší verze časem
smažou; sestavení pak skončí chybou, která balíčky vyjmenuje, a jinou verzi
nevezme.
Hotových vydání se to netýká.

Před každým vydáním, aby neslo i bezpečnostní opravy balíčků:

1. `make update-locks` (asi 30 minut, potřebuje `gpg`, `gh` přihlášené ke GitHubu
   a Python 3.14): posune snímek Debianu na dnešek v témže vydání a sestaví
   obraz pro oba procesory, vezme poslední vydání `uv` a ověří jeho atestaci
   (`gh attestation verify`), zjistí aktuální verze Alpine a MSYS2, ověří
   podpisy a vypíše změny. Když něco selže, zámky zůstanou původní.
2. `make prebuilt` sestaví obraz Linuxu a QEMU pro Windows.
3. `sh scripts/test_vm.sh <složka>` a `BOXMYBOT_VM=<složka> cargo test --test linux`
   vyzkouší emulátor i jeho izolaci. Změnilo-li se QEMU pro Windows, vyzkoušejte
   ve Windows i `--test`.
4. Na každém podporovaném systému s rychlou virtualizací (Windows s WHPX,
   Ubuntu s KVM, macOS): `python3 scripts/measure_project_files.py <appka> <složka projektů>`
   změří tutéž složku projektu z Linuxu přes datový port a přímo v systému
   počítače a vypíše poměry (z Linuxu zápis a náhodné čtení nejvýš 10×,
   čtení 1 GiB nejvýš 20× pomaleji, `git status` do 1 s, ve Windows do 4 s). V pomalém režimu (TCG) stropy
   neplatí a skript měření odmítne. Projekt `measure-files` je jednou potřeba povolit v okně.
   Nesplněné kritérium skončí chybou, výsledky jdou do popisu vydání.
   Volba `--files-transport ssh` slouží už jen k diagnostice.
5. `make check dist` a změněné zámky uložte do repozitáře.

Balíčky MSYS2 smí být podepsané jen klíči správců z `package/vm/msys2-packagers.asc`.
Přibude-li nový správce, příkaz skončí chybou podpisu; klíč doplňte až po
porovnání otisku s https://github.com/msys2/MSYS2-keyring.

## Nová verze

Appka se sama neaktualizuje. Novější instalátor se spustí přes nainstalovanou
verzi: běžící appku ukončí a vymění, nastavení a data nechá být.

Soubory `settings.yaml`, `projects.yaml` a `state.yaml` nesou na prvním řádku
verzi formátu (`format: 1`), datový disk Linuxu ji má v souboru `data-format`
vedle sebe. Převody formátu mezi verzemi appka nemá. Najde-li při startu starší
nebo neznámý formát, nad daty se nespustí a v okně nabídne „Začít znovu“: obsah
složek s nastavením a daty appky přesune do podsložky `backup-<čas>` v každé
z nich (kromě záznamů o činnosti), nic nesmaže a začne čistě. Složky projektů
v kořenovém adresáři se nemění. Ze zálohy jde stará data ručně vrátit.

Běží-li při startu ještě appka starší verze (třeba spuštěná po přihlášení),
nová verze ji nejdřív ukončí stejně jako před aktualizací: běží-li příkazy
agentů na pozadí, stará appka se zeptá, zda je ukončit. Když uživatel odmítne,
nová verze se nespustí. „Začít znovu“ běžící appku ukončí stejně a data
přesune až potom. Verzi běžícího jádra pozná podle souboru `core.version`
ve složce mezipaměti appky; jádro bez něj je starší než 0.3.0.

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
| `state.yaml`: vnitřní stav appky na tomto počítači, mimo jiné poslední změřená velikost domova každého projektu; u povolených projektů jen otisk SHA-256 tokenu agenta, ne token | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `logs/`: záznamy o činnosti a o pádech pro diagnostiku (§Záznamy o činnosti); smí se smazat | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `linux\data.qcow2`: disk Linuxu s domovy projektů, roste podle potřeby až do 32 GB; po vypnutí Linuxu se zmenší, pokud by to uvolnilo víc než 1 GB (`qemu-img` v AppContaineru emulátoru, do nového souboru a výměna) | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `linux\system.qcow2`: zapisovatelná vrstva systémové části Linuxu (balíčky agenta a doplňky), roste podle potřeby až do 16 GB; po změně obrazu novou verzí appky se založí znovu | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `templates.yaml` a `templates\<id>.zip`: přidané šablony projektů | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
| `profile-uploads\<id>.tar.zst.age`: zašifrovaný profil prohlížeče čekající na odeslání do zálohy; `profile-imports\<id>.tar.zst.age`: profil ze zálohy čekající na rozbalení při příštím startu Linuxu | `%LOCALAPPDATA%\naseapka\boxmybot\data\` |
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
- Příkazy agenta v Linuxu jen na povolené adresy (výchozí: balíčky Debianu
  `deb.debian.org` a `security.debian.org`, balíčky a verze Pythonu `pypi.org`,
  `files.pythonhosted.org`, `releases.astral.sh`). `install_package`
  a instalace doplňků stahují z oficiálního repozitáře Debianu přes tutéž
  kontrolu, jen s výchozím seznamem.
- Vzdálené servery projektů (SFTP, FTPS), které nastavil a potvrdil uživatel;
  spojení otevírá appka přímo z počítače. Nahrává složku projektu, nebo
  vydanou verzi, kterou přečte gitem v Linuxu. Hesla a klíče jsou ve Správci
  pověření.
- Kontrola „Zkontrolovat, že vše funguje“ otevře spojení na `pypi.org` přímo
  z appky a z Linuxu a zkusí spojení na `example.com`, které appka musí
  zablokovat.

Ruční okno prohlížeče projektu je stránka appky na `127.0.0.1` s náhodným
portem a náhodným 128bitovým klíčem v adrese; bez klíče nic nevrátí a zvenku
počítače není dosažitelná. Otevře ji uživatel tlačítkem Otevřít prohlížeč
ve svém běžném prohlížeči. Prohlížeč v ní běží v Linuxu se stejnými pravidly
sítě jako příkazy projektu.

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

Dokud uživatel neprošel úvodní obrazovkou (souhlas s licencí), kontrola se
nespustí: `--test` vypíše „Finish setup in the BoxMyBot window first.“
a skončí kódem 1.

## Samooprava

Před instalací nebo odinstalací doplňku, instalací balíčku pro agenta
a výměnou systémové části Linuxu zapíše appka do `state.yaml` položku
`pending_operations` a po skončení ji smaže. Zbude-li po pádu nebo výpadku
proudu, appka při dalším startu:

- u výměny systémové části ji provede znovu;
- u doplňků a balíčků při nejbližším startu Linuxu dokončí nebo vrátí
  rozpracovanou práci správce balíčků (`dpkg --configure -a`, `apt-get -f
  install`, `dpkg --audit`); balíček pro agenta se nezapíše jako
  nainstalovaný;
- zkontroluje disk systémové části programem `qemu-img check -r all`
  (také když zbyl údaj `system_disk_unsafe_since`);
- skončí-li start Linuxu dřív, než Linux odpoví (emulátor skončí nebo se
  nenaváže řídicí spojení), zkontroluje disk systémové části stejně i bez
  záznamu; obraz, který nejde otevřít, je poškozená systémová část.

Poškozená systémová část (chyba kontroly disku, souborového systému při
startu Linuxu nebo správce balíčků) se vytvoří znovu nad obrazem z instalačního balíčku; doplňky se nainstalují
znovu, datový disk s domovy a profily prohlížeče se nemění. Co appka
udělala, ukáže okno jako položku se Zavřít a záznamy obsahují událost
`repair_done` (výsledek `system_made_again`), obojí až když nová systémová
část naběhne. Když nenaběhne ani ona, okno ukáže jen chybu, záznamy
obsahují `repair_done` s výsledkem `failed` a další starty ji znovu nevytvářejí, dokud uživatel neklikne Opravit
v diagnostice.

Při přerušené instalaci nebo aktualizaci programu zůstane na místě instalace
vždy úplná stará, nebo nová verze. Na Linuxu a macOS se adresáře vymění
jedním krokem a zbytky `<místo>.new` a `<místo>.old` appka smaže při startu;
ve Windows instalaci dokončí položka `RunOnce` nebo další start appky, dokud
chybí značka `install-complete`.

U neúspěšného kroku diagnostiky nabídne okno Opravit: u kroků Linux,
Soubory a Příkaz vytvoří systémovou část znovu, u selhaného doplňku ho
odinstaluje a nainstaluje znovu, a diagnostiku spustí znovu. Selže-li krok
i potom, nabídne Opravit appku (stažení a přeinstalace stejné verze;
nastavení, hesla, disky Linuxu i projekty zůstanou, je-li venku novější
verze, nabídne aktualizaci) a Nahlásit problém. Opravit appku je i v
Nastavení. Projekt, jehož tři příkazy po sobě skončí kódem 126 nebo 127,
nebo jehož domov má při startu Linuxu rozbitý odkaz `.venv/bin/python`,
ukáže v detailu chybu s Opravit, které obnoví jeho prostředí (smaže domov
projektu, složka projektu zůstane).

Nahlásit problém otevře poštovní program se zprávou na
`podpora@naseapka.cz`; appka sama nic neodesílá. Se zaškrtnutou přílohou
nejdřív uloží soubor záznamů (výchozí složka Stažené soubory) a do zprávy
připíše, kam ho uložila. Bez poštovního programu zůstává Zkopírovat text.

## Zálohy

Projekty se zapnutou zálohou jsou v soukromých repozitářích na GitHubu
uživatele s celou historií. Stavy do nich odesílá agent běžným `git push`,
přepsat nebo smazat historii na GitHubu nejde. Bez zálohy zůstává projekt jen
ve složce na počítači.

Záloha nastavení (zapíná se v Nastavení nebo po připojení GitHubu) ukládá do
soukromého repozitáře `boxmybot-settings` nastavení, seznam projektů, výjimky
sítě, vzdálené servery, jména tajemství a přidané šablony. Repozitář má
složku `machines/<id počítače>/` s nastavením každého počítače (název, složka
projektů, stažené projekty) a složku `shared/` se sdíleným nastavením
(`app.json`, `projects/<id projektu>.json`, `templates/`, `secrets.age`,
`profiles/`). Sdílené položky nesou čas a počítač poslední změny; appka je
čte při spuštění, každou minutu a před každým zápisem a slučuje po položkách,
platí novější změna. Hesla, hodnoty tajemství a profily prohlížeče jdou do
zálohy jen se zapnutou zálohou hesel, zašifrované formátem age
(`shared/secrets.age`, `shared/profiles/*.tar.zst.age`). Klíč vznikne
z obnovovacího kódu, který zná jen uživatel; appka si pamatuje jen odvozený
klíč ve Správci pověření. Appka zálohu aktualizuje do 30 s po změně. Při chybě
to zkusí znovu po 1, 5 a pak každých 30 minut. Poslední společný stav pro
slučování drží v souboru `settings-backup-base.json` v lokálních datech appky
(jen kontrolní součty, žádné hodnoty); jeho smazání nevadí, appka se při
příští synchronizaci řídí stavem v repozitáři.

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
Obnovit ze zálohy a vybrat projekty ke stažení. Vybrané projekty se zálohou se
stáhnou, povolené adresy a servery platí až po potvrzení v detailu projektu
a bez obnovovacího kódu se hesla zadávají znovu. Nevybrané projekty jdou
stáhnout později tlačítkem Stáhnout projekt ze zálohy v seznamu projektů.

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

- Ve virtuálním počítači bez rychlé virtualizace (vnořený virtuál, kde WHPX
  není) běží Linux řádově pomaleji: instalace Prohlížeče tam trvá 8–10 minut,
  na skutečném počítači v softwarovém režimu asi 3 minuty a s WHPX asi
  40 s (`doc/development.md` §Doba instalace doplňku).
- Samooprava neověřuje domovy projektů při startu Linuxu (neplatný odkaz
  `.venv`); chybu projektu ukáže až po třech nespustitelných příkazech.
- Ve Windows appka nepozná, že chybí poštovní program, pokud systém místo
  chyby ukáže vlastní dialog s výběrem aplikace.

- Šablony projektů: další verze se ověřují podpisem klíčem autora (SSHSIG,
  Ed25519). Kdo získá soukromý klíč autora, vydá verzi, kterou appka přijme
  jako pravou; autor pak vydá šablonu znovu s novým `id`.
- Upozornění na neodeslané změny projektu vychází z času změny souborů, ne
  z gitu.
- Zip šablony odebrané ze seznamu zmizí z aktuálního stavu zálohy nastavení,
  v historii repozitáře ale zůstává.
- V Linuxu běží nejvýš jeden prohlížeč najednou (snímek stránky, ruční okno
  nebo prohlížeč agenta). Jiný projekt na něj čeká nejvýš 30 s a pak dostane
  `browser/busy`. Prohlížeč agenta skončí po 10 minutách bez volání, ruční
  okno 10 s po zavření záložky. Snímek stránky během relace prohlížeče
  téhož projektu nečeká a vrátí `browser/busy` s radou použít relaci.
- Ruční okno a prohlížeč agenta potřebují paměť Linuxu aspoň 1024 MB;
  výchozí je 512 MB. Při menší paměti Otevřít prohlížeč nabídne zvýšení na
  1024 MB s restartem Linuxu a agent dostane `browser/out_of_memory`.
  Ukončí-li Linux prohlížeč pro nedostatek paměti, okno to řekne a zbytky
  procesů se uklidí.
- Profil prohlížeče se zálohuje jen se zapnutou zálohou nastavení i hesel
  a jen do 90 MB zašifrovaného archivu; větší zůstane jen na tomto počítači.
  Služby mohou přihlášení obnoveného profilu zneplatnit.
- Novější změnu téže položky na dvou počítačích appka pozná podle času
  synchronizace, ne podle okamžiku úpravy; změny udělané do minuty od sebe
  mohou dopadnout opačně, než kdy je uživatel udělal.

- Appka nerozlišuje programy téhož uživatele Windows: připojit se a pracovat
  s projekty smí každý program, který přihlášený uživatel spustí. Po síti ani
  z jiného účtu se připojit nejde.
- Složka projektu se do Linuxu připojuje přímo po vyhrazeném sériovém portu
  emulátoru, bez šifrování (data neopouštějí počítač). Když volné porty
  dojdou (víc než zhruba 20 projektů najednou) nebo se port nepodaří
  spárovat, složka jde pomalejší cestou přes SSH; funguje stejně.
- Zápis mnoha malých souborů z Linuxu do složky projektu je pomalejší než
  v domově. Agent má pokyn držet balíčky a mezivýsledky v domově.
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
