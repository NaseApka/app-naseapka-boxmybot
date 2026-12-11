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

1. Spusťte soubor `naseapka-mcp-buddy-0.1.0-x86_64-windows-setup.exe`.
2. Windows nejspíš ukáže modré okno **Systém Windows ochránil váš počítač**.
   Objevuje se proto, že program není digitálně podepsaný. Pokud máte soubor
   přímo od NašíApky, klikněte na **Další informace** a pak na
   **Přesto spustit**.
3. Nesplňuje-li počítač některý požadavek, instalátor ho vyjmenuje a zeptá se,
   zda pokračovat. Na slabším počítači appka nemusí fungovat správně.
4. Dokončete průvodce. Appku najdete v nabídce Start jako **MCP Buddy**.

### První spuštění

1. Appka nabídne složku `MCP Buddy` ve vaší uživatelské složce. Nechte ji, nebo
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

Antivirus nevypínejte. Povolte v něm jen MCP Buddy. Postup vám poradí agent,
kterému pošlete tento text a doplníte název svého antiviru:

> Nainstaloval jsem program MCP Buddy od firmy NašeApka do složky
> `%LOCALAPPDATA%\Programs\naseapka-mcp-buddy`. Můj antivirus (doplňte název)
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
   Windows 10 **Aplikace a funkce**), najděte MCP Buddy a zvolte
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

## Mac

**Zatím nefunguje.** Verze pro Mac se ještě nevydává, postup níže popisuje plán.

### Co počítač bude potřebovat

Procesor Apple (M1 nebo novější), macOS 15 nebo novější, 8 GB paměti a 4 jádra
procesoru. Procesor, paměť i verzi systému ukáže nabídka Apple v levém horním
rohu → **O tomto Macu**. Na Macu s procesorem Intel nebo se starším macOS appku
systém nespustí a ukáže vlastní hlášku.

### Plánovaný postup

1. Otevřít stažený soubor `.dmg` a appku přetáhnout do složky **Aplikace**.
   Bude-li systém chtít heslo správce, které nemáte, poslouží stejně složka
   Aplikace ve vaší domovské složce.
2. Při prvním spuštění potvrdit dotaz, zda otevřít appku staženou z internetu.
   Verze pro Mac bude podepsaná a ověřená Applem.
3. Novou verzi nainstalovat přetažením přes starou, po ukončení appky.
4. Odinstalovat tlačítkem **Odinstalovat MCP Buddy** v nastavení appky. Pouhé
   přesunutí do koše by nechalo v počítači data i uložené přihlašovací údaje.
