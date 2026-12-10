# MCP Buddy — provoz

Desktopová appka pro Windows. Běží na počítači uživatele, ne na serveru.
Linuxový balíček slouží jen vývoji a testům.

Appka je ve vývoji. Zatím umí vybrat složku pro projekty, ukázat jejich seznam
a běžet na pozadí s ikonou. Návod k propojení s agentem, Linux pro příkazy ani
záloha na GitHub v ní ještě nejsou. Tenhle dokument popisuje současný stav.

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
| `state.yaml`: vnitřní stav appky na tomto počítači | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\data\` |
| pomocné soubory běžící appky, jdou kdykoli vytvořit znovu | `%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\cache\` |
| spouštění po přihlášení | registr, `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |

Soubory projektů jsou jen ve složce, kterou uživatel vybral. Appka si do ní
nic svého neukládá. Git a výchozí `.gitignore` v ní založí jen na žádost
agenta. Soubory appky mají řádově kilobajty.

## Přístupové údaje

Appka zatím žádné nepotřebuje a žádné neukládá.

## Co appka volá ven

Nic. Odkaz na web NašíApky v okně „O aplikaci“ otevře až uživatel ve svém
prohlížeči.

## Zálohy

Appka sama nic nezálohuje. Zálohovat má smysl složku s projekty a případně
`settings.yaml`. Nastavení se obnoví tak, že se appka ukončí a soubor se vrátí
na původní místo. Bez něj appka jen znovu nabídne výběr složky. `state.yaml`
patří k jednomu počítači a na jiný se nepřenáší.

Poškozený `settings.yaml` appka nepřepíše, nespustí se s ním a řekne to
v okénku s chybou. Pomůže soubor opravit, nebo smazat a složku vybrat znovu.

## Známé limity

- Appka nerozlišuje programy téhož uživatele Windows: připojit se a pracovat
  s projekty smí každý program, který přihlášený uživatel spustí. Po síti ani
  z jiného účtu se připojit nejde.
- Instalátor počítá logické procesory, takže dvoujádrový procesor se čtyřmi
  vlákny neohlásí.
- Upozornění appky se zobrazují pod odesílatelem „Windows PowerShell“.
- Zákaz spouštění ve Správci úloh Windows appka nevidí.
- Složka pro projekty nesmí být na síti ani obsahovat soubory appky, tedy ani
  celá domovská složka uživatele.
