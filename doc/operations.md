<!-- KOSTRA: tenhle dokument ještě nikdo nevyplnil; implementátor appky tuhle značku odstraní -->
<!--
Tenhle dokument je určený zákazníkovi, ne nám. Píše ho implementátor appky
ze specifikace a deklarací appky (architecture.md §Provozní dokumentace appky);
ručně se do něj nedopisuje. Fakta se neopisují — mají zdroj v deklaracích.
-->
# MCP Buddy — provoz

Desktopová appka s oknem pro Linux a Windows. Běží na stroji uživatele, ne na
serveru.

## Instalace

Appka se předává jako archiv s binárkou:

- Windows: instalátor `naseapka-mcp-buddy-<verze>-x86_64-windows-setup.exe`,
  nebo `naseapka-mcp-buddy-<verze>-x86_64-windows.zip`
- Linux: `naseapka-mcp-buddy-<verze>-x86_64-linux.tar.gz`

Archiv se rozbalí kamkoli a binárka spustí; instalátor appku nainstaluje
pro aktuálního uživatele bez práv správce. Verzi ukáže okno „O aplikaci“
nebo `naseapka-mcp-buddy --version`.

Appka potřebuje Windows 10 (sestavení 17763 a novější) nebo 11, procesor
x86-64 se 4 jádry a 8 GB paměti. Instalátor vyjmenuje, co počítač nesplňuje,
a nechá na uživateli, zda pokračovat.

Po instalaci se appka spouští po přihlášení na pozadí jako ikona v oznamovací
oblasti; vypíná se to v okně Nastavení. Zavřením okna appka neskončí, ukončí ji
položka „Ukončit“ v nabídce ikony.

_Jak se k uživateli soubor dostane a jak se aktualizuje (ručně, nebo
automaticky, pokud ji appka má)._

## Kde má appka svoje

Nastavení, data, místní data a cache leží v uživatelských adresářích, ne vedle binárky:
na Windows `%APPDATA%\naseapka\naseapka-mcp-buddy\` (nastavení a data) a
`%LOCALAPPDATA%\naseapka\naseapka-mcp-buddy\` (místní data a cache), na Linuxu
`$XDG_CONFIG_HOME/naseapka-mcp-buddy/`, `$XDG_DATA_HOME/naseapka-mcp-buddy/` a
`$XDG_CACHE_HOME/naseapka-mcp-buddy/`. Odinstalace je ponechá.

_Co v nich appka drží; u místních dat i jak velká mohou být a zda se zálohují._

## Přístupové údaje

_Které jsou potřeba, k čemu a **kde se každý získá**. Hodnoty tady nikdy
nejsou._

## Co appka volá ven

_Které cizí služby a proč._

## Zálohy

_Co z adresářů výš má smysl zálohovat a jak se to vrací zpátky._

## Známé limity

- Instalátor počítá logické procesory, takže dvoujádrový procesor se čtyřmi
  vlákny neohlásí.
- Ve složce projektu nejde z Linuxu vytvořit odkaz (symlink), jen v domově.
- Upozornění appky se zobrazují pod odesílatelem „Windows PowerShell“.
- Zákaz spouštění ve Správci úloh Windows appka nevidí.

_Co appka vědomě neumí. Známý limit není vada, pokud je pojmenovaný._
