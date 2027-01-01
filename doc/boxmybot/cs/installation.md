# Instalace a odinstalace

Appka se instaluje jedním příkazem. Ten nejdřív zkontroluje, jestli počítač
splňuje požadavky, a teprve potom appku stáhne. Práva správce nejsou potřeba.
Příkazy fungují až po prvním vydání appky.

<a id="install"></a>

## Instalace podle systému

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Když se instalace nepovede: [co s tím](#install-failed).

<a id="install-failed"></a>

## Když instalace selže

Hláška na konci řekne krok a kód, například „krok download-package, kód
download-failed“. Dosavadní verze appky, pokud ji máte, zůstane. Zkontrolujte
připojení k internetu a zkuste příkaz znovu. Nepomůže-li to, opište krok a kód,
připište svůj systém a pošlete je na podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Co potřebuje počítač s Windows

| Požadavek | Jak ho zjistit |
|---|---|
| Windows 11, nebo Windows 10 se sestavením 17763 či novějším | stiskněte klávesy Windows + R, napište `winver` a potvrďte |
| procesor Intel nebo AMD, ne ARM | Nastavení → Systém → O systému (Informace), řádek **Typ systému**: má tam být „x64“ |
| aspoň 4 jádra procesoru | Správce úloh → Výkon → Procesor, řádek **Jádra** |
| aspoň 8 GB paměti | Nastavení → Systém → O systému (Informace), řádek **Nainstalovaná paměť RAM** |

Práva správce nejsou potřeba.

<a id="windows-steps"></a>

### Postup ve Windows

1. Otevřete PowerShell: stiskněte klávesu Windows, napište `powershell`
   a potvrďte.
2. Vložte tento příkaz a potvrďte ho:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Nesplňuje-li počítač některý požadavek, příkaz ho vyjmenuje a zeptá se,
   zda pokračovat. Na slabším počítači appka nemusí fungovat správně.
4. Windows mohou ukázat modré okno **Systém Windows ochránil váš počítač**,
   protože program není digitálně podepsaný. Klikněte na **Další informace**
   a pak na **Přesto spustit**.
5. Appka se po instalaci sama otevře. Příště ji najdete v nabídce Start jako
   **BoxMyBot**.

Stejnou instalaci udělá i soubor `boxmybot-0.3.5-x86_64-windows-setup.exe`
z vydání appky.

<a id="first-start"></a>

### První spuštění

1. Úvodní obrazovka vás přivítá. Tlačítkem **Zobrazit licenci** si přečtete
   licenci, tlačítkem **Pokračovat** s ní souhlasíte.
2. Vyberte složku pro projekty:

   - Appka nabídne složku `BoxMyBot` ve vaší uživatelské složce. Nechte ji, nebo
     tlačítkem **Vybrat jinou složku** zvolte jinou.
   - Zkontrolujte seznam podsložek. Ke všem získá agent přístup, včetně práva
     soubory měnit a mazat. Nevybírejte proto složku se soukromými dokumenty.
   - Potvrďte tlačítkem **Použít tuto složku**.

Složka nesmí být na síťovém disku a nejde použít celou uživatelskou složku,
protože v ní má appka vlastní nastavení.

Zavřením okna appka neskončí. Běží dál jako ikona vedle hodin (někdy schovaná
pod šipkou) a ukončíte ji volbou **Ukončit** v nabídce ikony. Po přihlášení do
Windows se spouští sama, vypnout to jde v **Nastavení**.

<a id="antivirus"></a>

### Když instalaci nebo spuštění brání antivirus

Antivirus nevypínejte. Povolte v něm jen BoxMyBot. Postup vám poradí agent,
kterému pošlete tento text a doplníte název svého antiviru:

> Nainstaloval jsem program BoxMyBot od firmy NašeApka do složky
> `%LOCALAPPDATA%\Programs\boxmybot`. Můj antivirus (doplňte název)
> ho blokuje. Napiš mi krok za krokem, jak v něm povolit jen tento program.
> Antivirus nechci vypnout.

<a id="windows-update"></a>

### Nová verze ve Windows

Appka na novou verzi upozorní v okně. Instalaci spustíte tam, nebo znovu
příkazem pro instalaci. Starou verzi předem neodinstalovávejte. Příkazy, které
agent právě spouštěl, se přeruší. Nastavení, projekty a domovy projektů
v Linuxu zůstanou. Přinese-li nová verze nový Linux, programy, které si agent
doinstaloval, zmizí a agent si o ně řekne znovu; nainstalované doplňky appka
při prvním spuštění Linuxu nainstaluje znovu sama.

<a id="windows-uninstall"></a>

### Odinstalace ve Windows

1. Otevřete Nastavení Windows → Aplikace → Nainstalované aplikace (ve
   Windows 10 **Aplikace a funkce**), najděte BoxMyBot a zvolte
   **Odinstalovat**.
2. Odinstalátor nabídne volbu **Smazat i moje data a nastavení** a ukáže,
   kolik místa zabírají. Bez zaškrtnutí zůstanou pro příští instalaci.
3. Propojení v agentovi si odeberte sami, viz
   [odebrání propojení](connecting-agents.md#disconnect). Postup ukáže i poslední
   stránka odinstalátoru.

| Co | Bez zaškrtnutí | Se zaškrtnutím |
|---|---|---|
| program a spouštění po přihlášení | smaže se | smaže se |
| uložená hesla a záznamy o činnosti | smaže se | smaže se |
| nastavení, Linux a domovy projektů | zůstane | smaže se |
| složka s vašimi projekty | zůstane | zůstane |
| propojení nastavené v agentovi | zůstane | zůstane |

<a id="logs"></a>

### Záznamy o činnosti

Appka si v počítači vede záznamy o tom, co dělala a co se nepovedlo. Nikam je
sama neposílá a staré maže. Obsahují časy, názvy spuštěných programů, adresy
vzdálených serverů a domény. Hesla, obsah souborů ani výstup příkazů v nich nejsou.

Když potřebujete pomoct, otevřete v appce **Nastavení → Záznamy**. Tlačítkem
**Prohlédnout obsah** se podíváte, co v záznamech je, a tlačítkem **Uložit do
souboru** je uložíte pro podporu nebo svou AI. Odinstalace záznamy smaže vždy.

<a id="install-linux"></a>

## Linux

Appka se ověřuje a testuje jen na **Ubuntu 26.04 LTS** s procesorem x86-64.
Na jiných distribucích a verzích Linuxu může fungovat, ale neručíme za to.
Chcete-li ji provozovat na jiném systému, nebo pomoct s jejím ověřením, dejte
nám vědět na podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Co potřebuje počítač s Linuxem

| Požadavek | Jak ho zjistit |
|---|---|
| Ubuntu 26.04 LTS (jinde jen s upozorněním, viz výše) | v terminálu příkaz `cat /etc/os-release` |
| procesor x86-64 | příkaz `uname -m`, má vypsat `x86_64` |
| aspoň 4 logické procesory | příkaz `nproc` |
| aspoň 8 GB paměti | příkaz `free -h`, řádek **Mem**, sloupec **total** |

Práva správce nejsou potřeba.

<a id="linux-steps"></a>

### Postup na Linuxu

1. Otevřete terminál (klávesy Ctrl + Alt + T).
2. Vložte tento příkaz a potvrďte ho:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. Na jiném systému než Ubuntu 26.04 LTS příkaz jen upozorní, že tam appka
   není ověřená, a pokračuje v instalaci.
4. Appka se nainstaluje do `~/.local/lib/boxmybot/`, objeví se v seznamu
   aplikací jako **BoxMyBot** a spustí se.
   [První spuštění](#first-start) je stejné jako ve Windows.

<a id="linux-update-and-uninstall"></a>

### Nová verze a odinstalace na Linuxu

Novou verzi nainstalujete stejným příkazem. Odinstalovat jde tlačítkem
**Odinstalovat BoxMyBot** v Nastavení appky. Smaže program, uložená hesla,
záznamy o činnosti, položku v seznamu aplikací a spouštění po přihlášení. Na
konci okénko potvrdí, že je hotovo, a řekne, co zůstalo; když se něco smazat
nepodaří, vypíše co.

<a id="install-macos"></a>

## Mac

Verze pro Mac se vydává od první verze s balíčkem `.dmg`. Instalace příkazem
na čistém Macu zatím nebyla vyzkoušená.

<a id="macos-requirements"></a>

### Co potřebuje Mac

Procesor Apple (M1 nebo novější), macOS 15 nebo novější, 8 GB paměti a 4 jádra
procesoru. Procesor, paměť i verzi systému ukáže nabídka Apple v levém horním
rohu → **O tomto Macu**. Na Macu s procesorem Intel nebo se starším macOS appku
systém nespustí a ukáže vlastní hlášku.

<a id="macos-steps"></a>

### Postup na Macu

1. Otevřít Terminál (Launchpad → Jiné → Terminál) a vložit tento příkaz:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. Příkaz ověří procesor, verzi macOS, paměť a dostupnost virtualizace, appku
   nainstaluje do `~/Applications` bez hesla správce a spustí ji.
3. Appka běží jako ikona v horní liště. Kliknutím na ikonu se otevře menu,
   okno otevře položka **Otevřít**. Při prvním startu appka požádá
   o povolení upozornění.
4. Appku spuštěnou přímo ze staženého `.dmg` nebo odjinud než ze složky
   Aplikace macOS nespustí; appka ukáže hlášku s výzvou nainstalovat ji
   příkazem.
5. Novou verzi appka nainstaluje sama tlačítkem v Nastavení, nebo stačí znovu
   spustit instalační příkaz. Data i propojení zůstanou.
6. Odinstalovat tlačítkem **Odinstalovat BoxMyBot** v nastavení appky. Pouhé
   přesunutí do koše by nechalo v počítači data i uložené přihlašovací údaje.
