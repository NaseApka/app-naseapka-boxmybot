# Omezení a známé problémy

Funkce, které v této verzi ještě nejsou, vyjmenovává
[přehled toho, co zatím nefunguje](capabilities.md#co-zatím-nefunguje). Zde je,
s čím je potřeba počítat u toho, co funguje.

## Bezpečnost

- **Appka nerozlišuje programy pod vaším účtem.** K projektům se přes ni dostane
  každý program, který na počítači spustíte pod svým účtem. Programům, kterým
  nevěříte, to nedovolte tím, že je nebudete spouštět.
- **Povolené projekty od sebe v Linuxu odděluje jen uživatelský účet Linuxu.**
  Kdyby příkaz využil chybu Linuxu a získal práva správce, viděl by všechny
  povolené projekty a domovy všech projektů v Linuxu, i nepovolených. Projekty, které agentovi
  povolené nemáte, Linux nedostane. K ničemu dalšímu v počítači by se nedostal.
- **Appka soubory projektu před změnou nechrání.** Co agent přepíše nebo smaže,
  nejde v MCP Buddy vrátit, pokud to není v historii gitu. Do projektu dávejte
  kopie, ne jediné originály, a ukládejte práci do verzí.

## Počítač a instalace

- **Windows 10 jen s rozšířenými bezpečnostními aktualizacemi (ESU)
  a nejdéle do 12. 10. 2027.** Bez nich Windows 10 nedostávají opravy
  zabezpečení.
- **Verze pro Windows není podepsaná**, proto Windows při instalaci varuje.
  Postup je v [instalaci](installation.md#instalace).
- **Instalátor nepozná dvoujádrový procesor se čtyřmi vlákny.** Takový počítač
  požadavky nesplňuje, ale varování se neukáže. Ověřte si počet jader sami.
- **Macy s procesorem Intel a systém starší než macOS 15 podporované nebudou.**
  Systém na nich appku odmítne vlastní hláškou. Verze pro Mac zatím nefunguje.
- **Upozornění appky se ve Windows zobrazují pod názvem „Windows PowerShell“.**
- Zakážete-li spouštění appky ve Správci úloh, okno appky to neukáže.
- Složka pro projekty nesmí být na síťovém disku.

## Rychlost

- **Příkazy jsou pomalejší než přímo v počítači**, protože Linux běží
  v softwarovém emulátoru.
- **Zápis mnoha malých souborů do projektu je pomalý**, desítky milisekund na
  soubor. Agent má pokyn držet stažené balíčky a pomocné soubory v domově
  projektu, kde to neplatí.
- **První spuštění Linuxu po instalaci může trvat déle**, když nové soubory
  kontroluje antivirus.
- Linux se po 30 minutách bez práce vypne a další příkaz chvíli čeká na jeho
  start. Příkazy na pozadí vypnutí brání.

## Práce agenta

- **Příkazy mají internet jen na povolené adresy.** Bez ptaní jen balíčky pro
  Python (PyPI) a Alpine Linux. GitHub a npm je potřeba povolit. Spojení na
  nepovolenou adresu appka hned ukončí a agent se to dozví i s důvodem.
- **Adresy povolujete v detailu projektu** (kliknutím na projekt v okně), potvrzením
  žádosti agenta, nebo zápisem do souboru `projects.yaml`. Protokol, port
  a zablokovaná spojení ukazuje jen pokročilý režim okna (Nastavení).
- **Ikona v liště zatím nezmění vzhled, když agent na něco čeká.** Žádost ohlásí
  systémové upozornění a je nahoře v okně.
- **Web z Linuxu je vidět jen na tomto počítači.** Agent ho zpřístupní na adrese
  `http://localhost:<číslo>/`; z telefonu ani jiného počítače v síti se neotevře.
  Zpřístupnění skončí s vypnutím Linuxu nebo serveru, agent ho pak zpřístupní
  znovu na stejné adrese.
- **Ve složce projektu nejdou vytvářet odkazy na soubory** (symlinky). Agent
  použije kopii. Existující odkaz, který vede mimo projekt, appka odmítne.
- **Nejde mít dva soubory, které se liší jen velikostí písmen**, například
  `Obrazek.png` a `obrazek.png`.
- **Příkaz `git init` v projektu selže**, stejně tak stažení cizího repozitáře do
  něj. Git zakládá nástroj appky.
- **Git před prvním uložením verze chce jméno a e-mail.** Agent je musí uvést
  u příkazu, trvale v projektu nastavit nejdou.
- **Programy, které sledují změny souborů, nemusí zaznamenat změnu provedenou ve
  Windows.** Agent je má po takové změně restartovat.
- **Po vypnutí Linuxu se zapomenou příkazy na pozadí i jejich výstup.**
- Nejdelší čekání na jeden příkaz je 200 sekund. Delší práce patří na pozadí.
- Přejmenovanou nebo přesunutou složku appka do minuty pozná jako chybějící
  a nabídne ji připojit k nové složce. Kdo to odmítne, má z přejmenované
  složky nový projekt s prázdným domovem.
- Soubory v `~/tmp` zmizí s vypnutím Linuxu, včetně celých výstupů příkazů.
