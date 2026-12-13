# MCP Buddy — provoz

Desktopová appka pro Windows. Běží na počítači uživatele, ne na serveru.
Linuxový balíček slouží jen vývoji a testům.

Appka je ve vývoji. Zatím umí vybrat složku pro projekty, ukázat jejich seznam,
běžet na pozadí s ikonou a připojenému agentovi dovolí pracovat se soubory
a spouštět příkazy v Linuxu. Návod k propojení s agentem, přístup Linuxu
k internetu ani záloha na GitHub v ní ještě nejsou. Tenhle dokument popisuje současný stav.

## Instalace

Appka potřebuje Windows 10 (sestavení 17763 a novější) nebo 11, procesor
x86-64 se 4 jádry a 8 GB paměti. Instalátor vyjmenuje, co počítač nesplňuje,
a nechá na uživateli, zda pokračovat.

- Instalátor `naseapka-mcp-buddy-<verze>-x86_64-windows-setup.exe` nainstaluje
  appku pro aktuálního uživatele bez práv správce do
  `%LOCALAPPDATA%\Programs\naseapka-mcp-buddy\`.
- Archiv `naseapka-mcp-buddy-<verze>-x86_64-windows.zip` stačí rozbalit
  a spustit `naseapka-mcp-buddy.exe`.

Programy nejsou digitálně podepsané, postup při varování Windows je
v `README.md`. Verzi ukáže okno „O aplikaci“.

## Běh na pozadí

Appka běží jako ikona v oznamovací oblasti. Zavřením okna neskončí, ukončí ji
položka „Ukončit“ v nabídce ikony. Při prvním startu po instalaci si zapne
spouštění po přihlášení; uživatel ho vypne v okně Nastavení.

## Linux

Příkazy agenta běží v malém Linuxu v emulátoru QEMU, který je v balíčku
appky. Spustí ho první příkaz agenta a vypne se sám po 30 minutách bez práce,
při ukončení appky hned. Proces `qemu-system-x86_64.exe` běží v izolaci
Windows (AppContainer): nemá síť a kromě svých souborů nic nepřečte. Nejde-li
izolace vytvořit, Linux se nespustí. Z projektů vidí jen ty, ve kterých agent
pracuje, a soubory mu podává appka.

Když se Linux nespustí, agent dostane důvod a další příkaz to zkusí znovu.
Spadne-li, rozpracované příkazy skončí chybou a spustí ho zase další příkaz.

## Nová verze

Appka se sama neaktualizuje. Novější instalátor se spustí přes nainstalovanou
verzi: běžící appku ukončí a vymění, nastavení a data nechá být.

## Odinstalace

Odinstaluje se v nastavení Windows mezi nainstalovanými aplikacemi. Nastavení
a data zůstanou, pokud uživatel nezaškrtne „Smazat i moje data a nastavení“.
Spouštění po
přihlášení se zruší vždy. Složka s projekty se nemaže nikdy.

## Kde má appka svoje

| Co | Kde ve Windows |
|---|---|
| `settings.yaml`: složka pro projekty, vzhled a další volby | `%APPDATA%\naseapka\naseapka-mcp-buddy\config\` |
| `state.yaml`: vnitřní stav appky na tomto počítači; u povolených projektů jen otisk SHA-256 tokenu agenta, ne token | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\data\` |
| `crash.log`: záznam pádu appky (chyba a místo v kódu) pro diagnostiku; smí se smazat | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\data\` |
| `linux\data.qcow2`: disk Linuxu s domovy projektů, roste podle potřeby až do 32 GB; po vypnutí Linuxu se zmenší, pokud by to uvolnilo víc než 1 GB (`qemu-img` v AppContaineru emulátoru, do nového souboru a výměna) | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\data\` |
| `linux\sizes.json`: poslední zjištěné velikosti domovů a disku Linuxu pro okno; smí se smazat | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\data\` |
| pomocné soubory běžící appky, jdou kdykoli vytvořit znovu | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\cache\` |
| spouštění po přihlášení | registr, `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |

Soubory projektů jsou jen ve složce, kterou uživatel vybral. Appka si do ní
nic svého neukládá. Git a výchozí `.gitignore` v ní založí jen na žádost
agenta. Kromě disku Linuxu mají soubory appky řádově kilobajty.

## Přístupové údaje

Appka zatím žádné nepotřebuje a žádné neukládá.

## Co appka volá ven

Nic. Odkaz na web NašíApky v okně „O aplikaci“ otevře až uživatel ve svém
prohlížeči.

## Zálohy

Appka sama nic nezálohuje. Zálohovat má smysl složku s projekty a případně
`settings.yaml`. Nastavení se obnoví tak, že se appka ukončí a soubor se vrátí
na původní místo. Bez něj appka jen znovu nabídne výběr složky. `state.yaml`
patří k jednomu počítači a na jiný se nepřenáší, stejně jako disk Linuxu.
V něm jsou jen nástroje a dočasné soubory, které agent umí připravit znovu.
Nejde-li Linux spustit kvůli poškozenému disku, stačí appku ukončit a složku
`linux` smazat.

Poškozený `settings.yaml` appka nepřepíše, nespustí se s ním a řekne to
v okénku s chybou. Pomůže soubor opravit, nebo smazat a složku vybrat znovu.

## Známé limity

- Appka nerozlišuje programy téhož uživatele Windows: připojit se a pracovat
  s projekty smí každý program, který přihlášený uživatel spustí. Po síti ani
  z jiného účtu se připojit nejde.
- Zápis mnoha malých souborů z Linuxu do složky projektu je pomalý, desítky
  milisekund na soubor. Agent má pokyn držet balíčky a mezivýsledky v domově.
- Projekty jsou v Linuxu oddělené uživateli. Kdo by v něm získal práva správce,
  viděl by domovy všech projektů a připojené složky povolených projektů, nic
  dalšího na počítači.
- Jádro jednou za minutu porovná uživatele v Linuxu se záznamy v `state.yaml`.
  Uživatele bez záznamu i s domovem samo smaže a zapíše to do výstupu jádra.
  `~/tmp` je v paměti Linuxu (nejvýš 1 GB na projekt) a nezapisuje se na disk.
- První spuštění Linuxu po instalaci může zdržet antivirus, který čte nové
  soubory.
- Příkazy v Linuxu se zatím nedostanou na internet.
- Instalátor počítá logické procesory, takže dvoujádrový procesor se čtyřmi
  vlákny neohlásí.
- Upozornění appky se zobrazují pod odesílatelem „Windows PowerShell“.
- Zákaz spouštění ve Správci úloh Windows appka nevidí.
- Složka pro projekty nesmí být na síti ani obsahovat soubory appky, tedy ani
  celá domovská složka uživatele.
