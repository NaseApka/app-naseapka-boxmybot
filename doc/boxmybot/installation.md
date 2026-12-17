# Instalace a odinstalace

Instalační soubor dostanete od NašíApky. Appka se zatím nikde veřejně nestahuje.

## Windows

### Co počítač potřebuje

| Požadavek | Jak ho zjistit |
|---|---|
| Windows 11, nebo Windows 10 se sestavením 17763 či novějším | stiskněte klávesy Windows + R, napište `winver` a potvrďte |
| procesor Intel nebo AMD, ne ARM | Nastavení → Systém → O systému (Informace), řádek **Typ systému**: má tam být „x64“ |
| aspoň 4 jádra procesoru | Správce úloh → Výkon → Procesor, řádek **Jádra** |
| aspoň 8 GB paměti | Nastavení → Systém → O systému (Informace), řádek **Nainstalovaná paměť RAM** |

Práva správce nejsou potřeba.

### Instalace

1. Spusťte soubor `boxmybot-0.1.0-x86_64-windows-setup.exe`.
2. Windows nejspíš ukáže modré okno **Systém Windows ochránil váš počítač**.
   Objevuje se proto, že program není digitálně podepsaný. Pokud máte soubor
   přímo od NašíApky, klikněte na **Další informace** a pak na
   **Přesto spustit**.
3. Nesplňuje-li počítač některý požadavek, instalátor ho vyjmenuje a zeptá se,
   zda pokračovat. Na slabším počítači appka nemusí fungovat správně.
4. Dokončete průvodce. Appku najdete v nabídce Start jako **BoxMyBot**.

### První spuštění

1. Appka nabídne složku `BoxMyBot` ve vaší uživatelské složce. Nechte ji, nebo
   tlačítkem **Vybrat jinou složku** zvolte jinou.
2. Zkontrolujte seznam podsložek. Ke všem získá agent přístup, včetně práva
   soubory měnit a mazat. Nevybírejte proto složku se soukromými dokumenty.
3. Potvrďte tlačítkem **Použít tuto složku**.

Složka nesmí být na síťovém disku a nejde použít celou uživatelskou složku,
protože v ní má appka vlastní nastavení.

Zavřením okna appka neskončí. Běží dál jako ikona vedle hodin (někdy schovaná
pod šipkou) a ukončíte ji volbou **Ukončit** v nabídce ikony. Po přihlášení do
Windows se spouští sama, vypnout to jde v **Nastavení**.

### Když instalaci nebo spuštění brání antivirus

Antivirus nevypínejte. Povolte v něm jen BoxMyBot. Postup vám poradí agent,
kterému pošlete tento text a doplníte název svého antiviru:

> Nainstaloval jsem program BoxMyBot od firmy NašeApka do složky
> `%LOCALAPPDATA%\Programs\boxmybot`. Můj antivirus (doplňte název)
> ho blokuje. Napiš mi krok za krokem, jak v něm povolit jen tento program.
> Antivirus nechci vypnout.

### Instalace nové verze

Appka se sama neaktualizuje (automatická aktualizace: **Zatím nefunguje**).

1. Od NašíApky si vezměte novější instalační soubor a spusťte ho. Starou verzi
   předem neodinstalovávejte.
2. Instalátor běžící appku ukončí a vymění. Příkazy, které agent právě
   spouštěl, se přeruší.
3. Nastavení, projekty a Linux zůstanou. Agenta případně restartujte.

### Odinstalace

1. Otevřete Nastavení Windows → Aplikace → Nainstalované aplikace (ve
   Windows 10 **Aplikace a funkce**), najděte BoxMyBot a zvolte
   **Odinstalovat**.
2. Odinstalátor nabídne volbu **Smazat i moje data a nastavení** a ukáže,
   kolik místa zabírají. Bez zaškrtnutí zůstanou pro příští instalaci.
3. Propojení v agentovi si odeberte sami, viz
   [odebrání propojení](connecting-agents.md#odebrání-propojení). Odinstalátor
   vám to v této verzi nepřipomene.

| Co | Bez zaškrtnutí | Se zaškrtnutím |
|---|---|---|
| program a spouštění po přihlášení | smaže se | smaže se |
| nastavení, Linux a domovy projektů | zůstane | smaže se |
| složka s vašimi projekty | zůstane | zůstane |
| propojení nastavené v agentovi | zůstane | zůstane |

## Linux

Appka se ověřuje a testuje jen na **Ubuntu 26.04 LTS** s procesorem x86-64.
Na jiných distribucích a verzích Linuxu může fungovat, ale neručíme za to.
Chcete-li ji provozovat na jiném systému, nebo pomoct s jejím ověřením, dejte
nám vědět na podpora@naseapka.cz.

### Co počítač potřebuje

| Požadavek | Jak ho zjistit |
|---|---|
| Ubuntu 26.04 LTS (jinde jen s upozorněním, viz výše) | v terminálu příkaz `cat /etc/os-release` |
| procesor x86-64 | příkaz `uname -m`, má vypsat `x86_64` |
| aspoň 4 logické procesory | příkaz `nproc` |
| aspoň 8 GB paměti | příkaz `free -h`, řádek **Mem**, sloupec **total** |

Práva správce nejsou potřeba.

### Instalace

1. Otevřete terminál (klávesy Ctrl + Alt + T).
2. Vložte instalační příkaz, který dostanete od NašíApky, a potvrďte ho.
3. Na jiném systému než Ubuntu 26.04 LTS skript jen vypíše upozornění, že tam
   appka není ověřená, a pokračuje v instalaci.
4. Appka se nainstaluje do `~/.local/lib/boxmybot/`, objeví se v seznamu
   aplikací jako **BoxMyBot** a spustí se. První spuštění je stejné jako ve
   Windows (viz výše).

### Instalace nové verze a odinstalace

Novou verzi nainstalujete stejným příkazem. Odinstalovat jde tlačítkem
**Odinstalovat BoxMyBot** v Nastavení appky. Smaže program, položku
v seznamu aplikací a spouštění po přihlášení.

## Mac

**Zatím nefunguje.** Verze pro Mac se ještě nevydává, postup níže popisuje plán.

### Co počítač bude potřebovat

Procesor Apple (M1 nebo novější), macOS 15 nebo novější, 8 GB paměti a 4 jádra
procesoru. Procesor, paměť i verzi systému ukáže nabídka Apple v levém horním
rohu → **O tomto Macu**. Na Macu s procesorem Intel nebo se starším macOS appku
systém nespustí a ukáže vlastní hlášku.

### Plánovaný postup

1. Otevřít Terminál (Launchpad → Jiné → Terminál) a vložit instalační příkaz,
   který dostanete od NašíApky. Skript ověří procesor, verzi macOS, paměť
   a dostupnost virtualizace, appku nainstaluje do `~/Applications` bez hesla
   správce a spustí ji.
2. Appka běží jako ikona v horní liště. Kliknutím na ikonu se otevře menu,
   okno otevře položka **Otevřít**. Při prvním startu appka požádá
   o povolení upozornění.
3. Appku spuštěnou přímo ze staženého `.dmg` nebo odjinud než ze složky
   Aplikace macOS nespustí; appka ukáže hlášku s výzvou nainstalovat ji
   příkazem.
4. Novou verzi appka nainstaluje sama tlačítkem v Nastavení, nebo stačí znovu
   spustit instalační příkaz. Data i propojení zůstanou.
5. Odinstalovat tlačítkem **Odinstalovat BoxMyBot** v nastavení appky. Pouhé
   přesunutí do koše by nechalo v počítači data i uložené přihlašovací údaje.
